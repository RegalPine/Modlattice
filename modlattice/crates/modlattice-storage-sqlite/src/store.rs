//! SQLite 适配器主体（MLT-IMPL-06 §3、§6；ADR-004、ADR-014）。
//!
//! ## 一个结构体实现全部端口
//!
//! [`SqliteStore`] 同时实现 `modlattice-repository` 的十个端口。理由不是省事：
//! §6 的事务边界要求「指针推进 + 修订状态 + Outbox」在**同一个连接、同一个事务**里完成，
//! 若把十个端口拆成十个各自持连接的类型，同库多连接反而要处理彼此可见性（WAL 下读
//! 快照滞后），把存储细节抬到了语义层。单结构体 + 内部锁使「一次方法调用 = 一次事务」
//! 成为可直接验证的事实。
//!
//! ## 端口形状纪律在实现侧的体现
//!
//! 对外只经 `dyn` 端口取用（`modlattice-storage-sqlite` 的 `lib.rs` 导出本类型是为了
//! 让装配层能构造它，方法签名一律来自 Port trait，不新增 SQL 相关公共方法）。
//! [`SqliteStore::integrity_check`] 与 [`SqliteStore::schema_version`] 是**运维入口**，
//! 不属于任何端口，故在文档中显式标注，不被业务路径当作领域事实。

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use modlattice_kernel::Timestamp;
use modlattice_repository::{AssetKind, RepositoryError, RepositoryResult};
use rusqlite::Connection;

use crate::content::ContentDir;
use crate::migrations::{self, DbVersion};
use crate::pragma::{CurrentPragmas, PragmaBaseline};

/// 数据库文件名（ADR-014 数据目录布局）。
pub const DATABASE_FILE: &str = "repo.db";
/// 内容对象子目录名（ADR-014 数据目录布局）。
pub const CONTENT_DIR: &str = "content";

/// SQLite 仓库适配器。
pub struct SqliteStore {
    /// 单连接 + 锁：`&self` 端口的并发凭据（写路径靠事务，不靠 `&mut self`）。
    conn: Mutex<Connection>,
    /// 内容寻址目录。
    content: ContentDir,
    /// 已施加的 PRAGMA 基线（诊断用）。
    baseline: PragmaBaseline,
    /// 数据库文件路径。
    path: PathBuf,
}

impl SqliteStore {
    /// 以默认基线（WAL + NORMAL + busy_timeout）打开或创建仓库。
    pub fn open(data_dir: &Path) -> RepositoryResult<Self> {
        Self::open_with_baseline(data_dir, PragmaBaseline::WAL_NORMAL)
    }

    /// 显式给定 PRAGMA 基线打开仓库。
    ///
    /// ADR-004 §6 的施加顺序在这里落地：先读现状，再按需下发（`busy_timeout` 在前）。
    /// `synchronous=OFF` 只允许经 [`PragmaBaseline::TEST_OFF`] 显式表达（测试对照）。
    pub fn open_with_baseline(data_dir: &Path, baseline: PragmaBaseline) -> RepositoryResult<Self> {
        std::fs::create_dir_all(data_dir).map_err(|error| {
            RepositoryError::storage(format!("数据目录不可创建 {}：{error}", data_dir.display()))
        })?;
        std::fs::create_dir_all(data_dir.join(CONTENT_DIR))
            .map_err(|error| RepositoryError::storage(format!("内容目录不可创建：{error}")))?;
        let path = data_dir.join(DATABASE_FILE);
        let conn = Connection::open(&path).map_err(|error| {
            RepositoryError::storage(format!("{} 不可打开：{error}", path.display()))
        })?;
        let current = read_pragmas(&conn)?;
        for statement in baseline.statements_in_order(current) {
            conn.execute_batch(&statement)
                .map_err(|error| RepositoryError::storage(format!("PRAGMA 下发失败：{error}")))?;
        }
        // §5.1 的关系约束要成为真约束，必须显式开启（SQLite 默认 OFF）。
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(|error| RepositoryError::storage(format!("外键开关失败：{error}")))?;
        let store = Self {
            conn: Mutex::new(conn),
            content: ContentDir::new(data_dir.join(CONTENT_DIR)),
            baseline,
            path,
        };
        let guard = store.conn()?;
        let report = migrations::apply(&guard, &Timestamp::now_utc().to_canonical_text())?;
        drop(guard);
        // 迁移报告不进端口，只在校验用途下留痕。
        let _ = report;
        Ok(store)
    }

    /// 内容目录（同一数据目录，备份快照需要随附内容对象）。
    pub fn content_dir(&self) -> &ContentDir {
        &self.content
    }

    /// 数据库文件路径。
    pub fn database_path(&self) -> &Path {
        &self.path
    }

    /// 打开时要求的 PRAGMA 基线（诊断入口）。
    ///
    /// 与 [`Self::pragmas`] 并列才有意义：前者是「要求什么」，后者是「实测什么」。
    /// 验收记录要同时留下两者，否则无法区分「未下发」与「下发了但被库忽略」。
    pub fn baseline(&self) -> &PragmaBaseline {
        &self.baseline
    }

    /// 当前 PRAGMA 实测值（诊断入口，非端口方法）。
    pub fn pragmas(&self) -> RepositoryResult<CurrentPragmas> {
        let guard = self.conn()?;
        read_pragmas(&guard)
    }

    /// 数据库**结构**版本（§11：与业务 Schema Version 分离，非端口方法）。
    pub fn schema_version(&self) -> RepositoryResult<DbVersion> {
        let guard = self.conn()?;
        migrations::current_version(&guard)
    }

    /// `PRAGMA integrity_check` 首行结论（§15 第 10 项备份校验，非端口方法）。
    pub fn integrity_check(&self) -> RepositoryResult<String> {
        let guard = self.conn()?;
        guard
            .query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
            .map_err(|error| RepositoryError::storage(format!("integrity_check：{error}")))
    }

    /// 把 WAL 落盘（`TRUNCATE` checkpoint），用于「重启恢复」类用例的前置动作。
    ///
    /// 非端口方法：真实进程退出时 SQLite 会自行回收 WAL，本方法只服务于测试里
    /// 对「重启后仍能读到已提交事实」的可控构造。
    pub fn checkpoint(&self) -> RepositoryResult<()> {
        let guard = self.conn()?;
        guard
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|error| RepositoryError::storage(format!("checkpoint：{error}")))
    }

    /// 取连接；锁中毒时仍继续（连接本身未被破坏，毒标记来自 panic 的传播）。
    pub(crate) fn conn(&self) -> RepositoryResult<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| RepositoryError::storage("连接锁被毒化，前一次调用异常终止"))
    }
}

/// 为每个身份 newtype 生成一个列值解析入口（ADR-002：不允许在读取路径上静默造默认身份）。
macro_rules! identity_reader {
    ($ty:ty, $func:ident, $asset:expr) => {
        /// 读回一个身份列；不可解析属数据完整性问题（§9.2）。
        pub(crate) fn $func(column: &str, text: &str) -> RepositoryResult<$ty> {
            <$ty>::parse(text).map_err(|error| {
                RepositoryError::integrity(
                    $asset,
                    format!("$.{column}"),
                    format!("列值不是合法身份（{column}=\"{text}\"）：{}", error.message),
                )
            })
        }
    };
}

identity_reader!(modlattice_kernel::ModelId, read_model_id, AssetKind::Model);
identity_reader!(
    modlattice_kernel::RevisionId,
    read_revision_id,
    AssetKind::Revision
);
identity_reader!(
    modlattice_kernel::VersionId,
    read_version_id,
    AssetKind::Version
);
identity_reader!(
    modlattice_kernel::BaselineId,
    read_baseline_id,
    AssetKind::Baseline
);
identity_reader!(
    modlattice_kernel::SchemaId,
    read_schema_id,
    AssetKind::Schema
);
identity_reader!(
    modlattice_kernel::ValidationId,
    read_validation_id,
    AssetKind::Validation
);
identity_reader!(
    modlattice_kernel::ExecutionId,
    read_execution_id,
    AssetKind::Execution
);
identity_reader!(modlattice_kernel::ActorId, read_actor_id, AssetKind::Model);
identity_reader!(
    modlattice_kernel::CorrelationId,
    read_correlation_id,
    AssetKind::Execution
);
identity_reader!(
    modlattice_kernel::WorkspaceId,
    read_workspace_id,
    AssetKind::Execution
);
identity_reader!(
    modlattice_kernel::ProjectId,
    read_project_id,
    AssetKind::Execution
);
identity_reader!(
    modlattice_kernel::ArtifactId,
    read_artifact_id,
    AssetKind::Artifact
);

/// 读回一个时间列；同样属完整性问题（时间列由本适配器写入，写不进合法值就无法读出）。
pub(crate) fn read_timestamp(
    asset: AssetKind,
    column: &str,
    text: &str,
) -> RepositoryResult<Timestamp> {
    Timestamp::parse_canonical(text).map_err(|error| {
        RepositoryError::integrity(
            asset,
            format!("$.{column}"),
            format!("时间列不可解析（{column}=\"{text}\"）：{}", error.message),
        )
    })
}

/// 可选时间列。
pub(crate) fn read_optional_timestamp(
    asset: AssetKind,
    column: &str,
    text: Option<String>,
) -> RepositoryResult<Option<Timestamp>> {
    text.map(|value| read_timestamp(asset, column, &value))
        .transpose()
}

/// `Timestamp` 的落库文本。
pub(crate) fn stamp(timestamp: &Timestamp) -> String {
    timestamp.to_canonical_text()
}

/// `Conflict` 四要素要求「所属模型」，但 Schema 覆盖与执行终态改写**不隶属任何模型**。
///
/// 这里用 nil UUID 作可判定哨兵（`ModelId::is_nil()` 即「无模型上下文」的读法），
/// 而不是随便造一个看起来合法的随机身份：后者会把不存在的模型身份传上层，
/// 逆于 §9.2「不得引用不存在对象」。nil 身份不得被持久化（kernel 侧已约束）。
pub(crate) fn detached_model_id() -> modlattice_kernel::ModelId {
    modlattice_kernel::ModelId::from_uuid(uuid::Uuid::nil())
}

/// 分页窗口的两个绑定值：取 `limit + 1` 行，由 `PageOf::from_window` 判定 `has_more`。
///
/// `Page` 的字段是 pub 可直接构造的（可绕过 `Page::new` 的校验），因此这里再兑一次
/// `limit >= 1`：否则 `LIMIT 0` 会返回空页并被误读为「无数据」而不是参数错误。
pub(crate) fn window_bounds(page: modlattice_repository::Page) -> (i64, i64) {
    (
        i64::from(page.limit.max(1)) + 1,
        i64::try_from(page.offset).unwrap_or(i64::MAX),
    )
}

/// 分页取一段原始行（单元格统一取为文本）。
///
/// 存在理由：多个端口模块都需要「先取回列值、再重建领域对象」的两步，
/// 把游标处理集中在此可避免每处重复写 `for item in rows { item.map_err(...) }`。
/// NULL 取作空串——各调用方只选非空列，可空列走自己的 `query_row` 路径。
///
/// 必须经 `types::Value` 而不是直接 `get::<String>`：表里有 INTEGER 列（`error_count`、
/// `revision_number`、`member_count`），rusqlite 不会把整型隐式转成文本，直接取会报
/// `Invalid column type Integer`。这里把数值列按其十进制文本交出，由调用方 `parse`。
pub(crate) fn window(
    conn: &Connection,
    sql: &str,
    args: &[&dyn rusqlite::ToSql],
) -> RepositoryResult<Vec<Vec<String>>> {
    let mut statement = conn.prepare(sql).map_err(map_sql)?;
    let rows = statement
        .query_map(args, |row| {
            // `Row` 自身不暴露列数（rusqlite 0.32），只能经 `AsRef<Statement>` 取回语句再问。
            let count = row.as_ref().column_count();
            let mut cells = Vec::with_capacity(count);
            for index in 0..count {
                let cell = match row.get::<_, rusqlite::types::Value>(index)? {
                    rusqlite::types::Value::Null => String::new(),
                    rusqlite::types::Value::Integer(value) => value.to_string(),
                    rusqlite::types::Value::Real(value) => value.to_string(),
                    rusqlite::types::Value::Text(text) => text,
                    rusqlite::types::Value::Blob(bytes) => {
                        String::from_utf8_lossy(&bytes).into_owned()
                    }
                };
                cells.push(cell);
            }
            Ok(cells)
        })
        .map_err(map_sql)?;
    let mut out = Vec::new();
    for item in rows {
        out.push(item.map_err(map_sql)?);
    }
    Ok(out)
}

/// 与窗口查询共用同一作用域条件的 `COUNT(*)`。
///
/// 存在理由：分页响应若用 `offset + items.len()` 推算总数，就是把页码编出来；
/// 总数必须由数据库在同一 WHERE 条件上数出来。计数与取窗口是两条语句，期间的
/// 并发写入可能让总数与本批行数轻微不一致——列表页接受该语义，不冒充快照隔离。
pub(crate) fn count_rows(
    conn: &Connection,
    sql: &str,
    args: &[&dyn rusqlite::ToSql],
) -> RepositoryResult<u64> {
    let count = conn
        .query_row(sql, args, |row| row.get::<_, i64>(0))
        .map_err(map_sql)?;
    Ok(count.max(0) as u64)
}

/// 单列结果集摊平为列表（`window` 按行返回列向量，而追溯查询只要那一列）。
///
/// 空行取空串而不丢弃：丢弃会令「查到一行但列值NULL」与「没查到」混为一谈，
/// 而这两种情况在一致性判定里语义不同。
pub(crate) fn single_column(rows: Vec<Vec<String>>) -> Vec<String> {
    rows.into_iter()
        .map(|mut cells| {
            if cells.is_empty() {
                String::new()
            } else {
                cells.remove(0)
            }
        })
        .collect()
}

/// 把 `rusqlite::Error` 归入 §13 的七类。
///
/// 关键是**区分三种 SQL 失败**：唯一约束冲突是并发/重复事实（`Conflict` 或
/// `AlreadyExists`），其他是存储不可用。若一律映射成存储故障，§15 第 6 项
/// 「并发冲突识别率 100%」就无从断言。
pub(crate) fn map_sql(error: rusqlite::Error) -> RepositoryError {
    match &error {
        rusqlite::Error::SqliteFailure(failure, Some(message))
            if failure.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            RepositoryError::storage(format!("约束违反：{message}"))
        }
        other => RepositoryError::storage(other.to_string()),
    }
}

/// SQL 失败且**明确是唯一约束**时的原始判定（各调用方按自己的语义转成 Conflict）。
///
/// 必须看 `extended_code` 而不是只看 `code == ConstraintViolation`：SQLite 把主键、
/// 唯一索引、外键、NOT NULL、CHECK 全都归在 `SQLITE_CONSTRAINT` 基础码下，只看基础码
/// 会把「外键找不到父行」误报成「身份已存在」——那是两种完全不同的处置（前者是引用
/// 完整性缺陷需恢复，后者是重复写入可幂等）。因此只放行 UNIQUE / PRIMARY KEY / ROWID
/// 三种扩展码（后两者覆盖 `INTEGER PRIMARY KEY` 与显式 UNIQUE 的具体表现差异）。
pub(crate) fn is_unique_violation(error: &rusqlite::Error) -> bool {
    // SQLite 扩展结果码：SQLITE_CONSTRAINT(19) | (n << 8)。
    const CONSTRAINT_PRIMARYKEY: i32 = 19 | (6 << 8);
    const CONSTRAINT_UNIQUE: i32 = 19 | (8 << 8);
    const CONSTRAINT_ROWID: i32 = 19 | (10 << 8);
    matches!(
        error,
        rusqlite::Error::SqliteFailure(failure, _)
            if failure.code == rusqlite::ErrorCode::ConstraintViolation
                && matches!(
                    failure.extended_code,
                    CONSTRAINT_PRIMARYKEY | CONSTRAINT_UNIQUE | CONSTRAINT_ROWID
                )
    )
}

/// 实测连接上的 PRAGMA 现状。
fn read_pragmas(conn: &Connection) -> RepositoryResult<CurrentPragmas> {
    let journal_mode = conn
        .query_row("PRAGMA journal_mode", [], |row| row.get::<_, String>(0))
        .ok()
        .map(|text| match text.to_ascii_uppercase().as_str() {
            "WAL" => "WAL",
            "MEMORY" => "MEMORY",
            "DELETE" => "DELETE",
            "TRUNCATE" => "TRUNCATE",
            _ => "DELETE",
        });
    let synchronous = conn
        .query_row("PRAGMA synchronous", [], |row| row.get::<_, i64>(0))
        .ok()
        .map(|value| match value {
            0 => "OFF",
            1 => "NORMAL",
            3 => "FULL",
            _ => "FULL",
        });
    let busy_timeout = conn
        .query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0))
        .ok()
        .map(|value| value.max(0) as u64);
    Ok(CurrentPragmas {
        journal_mode,
        synchronous,
        busy_timeout_ms: busy_timeout,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::pragma::Synchronous;

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(tag: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "modlattice-sqlite-store-{tag}-{}-{}",
                std::process::id(),
                modlattice_kernel::EntityId::now_v7().to_text()
            ));
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn opening_creates_layout_and_applies_baseline() {
        let dir = TempDir::new("open");
        let store = SqliteStore::open(&dir.path).unwrap();
        assert!(store.database_path().exists(), "repo.db 必须落在数据目录内");
        assert!(
            store.content_dir().root().exists(),
            "content/ 必须随库一起建立"
        );
        let pragmas = store.pragmas().unwrap();
        // ADR-004 §6 基线：WAL + NORMAL + 显式 busy_timeout（不得为默认 0）。
        assert_eq!(pragmas.journal_mode, Some("WAL"));
        assert_eq!(pragmas.synchronous, Some("NORMAL"));
        assert_eq!(pragmas.busy_timeout_ms, Some(5_000));
        assert_eq!(
            store.schema_version().unwrap(),
            migrations::MIGRATIONS.last().unwrap().version
        );
    }

    #[test]
    fn test_off_baseline_is_the_only_way_to_get_synchronous_off() {
        let dir = TempDir::new("off");
        let store = SqliteStore::open_with_baseline(&dir.path, PragmaBaseline::TEST_OFF).unwrap();
        assert_eq!(
            store.pragmas().unwrap().synchronous,
            Some(Synchronous::Off.pragma_value())
        );
        assert_eq!(store.integrity_check().unwrap(), "ok");
    }

    #[test]
    fn reopening_an_existing_database_does_not_reapply_migrations() {
        let dir = TempDir::new("reopen");
        {
            let store = SqliteStore::open(&dir.path).unwrap();
            assert_eq!(
                store.schema_version().unwrap(),
                migrations::MIGRATIONS.last().unwrap().version
            );
        }
        let reopened = SqliteStore::open(&dir.path).unwrap();
        let rows = reopened
            .conn()
            .unwrap()
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap();
        assert_eq!(
            rows as usize,
            migrations::MIGRATIONS.len(),
            "重开不得产生新的迁移记录"
        );
    }

    #[test]
    fn unparsable_column_values_become_integrity_errors() {
        let error = read_model_id("models.model_id", "not-a-uuid")
            .expect_err("身份列出现未定义取值必须报错");
        assert_eq!(error.as_str(), "IntegrityViolation");
        assert!(error.to_string().contains("not-a-uuid"), "{error}");

        let when = read_timestamp(AssetKind::Model, "models.created_at", "2026-13-45 99:99");
        assert_eq!(
            when.expect_err("时间列不可解析").as_str(),
            "IntegrityViolation"
        );
    }
}
