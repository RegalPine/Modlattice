//! PostgreSQL 结构迁移（B10 §340）。
//!
//! 三条硬约束与 SQLite 权威 [`modlattice_storage_sqlite`] 同口径，但用 PG 方言实现：
//!
//! 1. **随版本发布** → 脚本经 [`include_str!`] 内嵌进二进制。
//! 2. **顺序、幂等** → 按 `version` 升序；已记录版本跳过；PG 的 DDL 可事务化，
//!    因此每条迁移整体放进一个事务，失败即回滚（结构不半变），版本号不落账本 → 下次重试。
//! 3. **已应用脚本不得静默改写** → 每条迁移 SHA-256 落 `schema_migrations.checksum`，
//!    重放比对，不一致判 `MigrationFailure`。
//!
//! 另加 **并发迁移互斥**：整个 apply 期间持有 `pg_advisory_lock`，多个 Server 实例
//! 同时启动时串行化，杜绝「两个进程都判定未应用同一条」的竞争。

use postgres::{Client, Row};
use sha2::{Digest, Sha256};

use modlattice_repository::{RepositoryError, RepositoryResult};

/// 迁移互斥用的 advisory lock 键（固定常量，全局唯一约定）。
const MIGRATION_LOCK_KEY: i64 = 0x4D4C_5442_3130_0001;

/// 数据库结构版本（与业务 Schema Version 分离）。
pub type DbVersion = u32;

/// 一条内嵌迁移。
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    /// 结构版本，严格递增且从 1 起。
    pub version: DbVersion,
    /// 脚本名（审计用）。
    pub name: &'static str,
    /// 完整 SQL。
    pub sql: &'static str,
}

impl Migration {
    /// 脚本内容 SHA-256 十六进制摘要。
    #[must_use]
    pub fn checksum(&self) -> String {
        checksum(self.sql)
    }
}

/// 计算脚本摘要（与 [`Migration::checksum`] 同口径，供测试与巡检复用）。
#[must_use]
pub fn checksum(sql: &str) -> String {
    let digest = Sha256::digest(sql.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// 全部迁移，按 `version` 升序。新增迁移只能追加。
pub static MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "0001_core",
        sql: include_str!("../migrations/0001_core.sql"),
    },
    Migration {
        version: 2,
        name: "0002_security_identity",
        sql: include_str!("../migrations/0002_security_identity.sql"),
    },
    Migration {
        version: 3,
        name: "0003_provenance",
        sql: include_str!("../migrations/0003_provenance.sql"),
    },
    Migration {
        version: 4,
        name: "0004_trace",
        sql: include_str!("../migrations/0004_trace.sql"),
    },
    Migration {
        version: 5,
        name: "0005_mapping",
        sql: include_str!("../migrations/0005_mapping.sql"),
    },
    Migration {
        version: 6,
        name: "0006_workspace_journal",
        sql: include_str!("../migrations/0006_workspace_journal.sql"),
    },
    Migration {
        version: 7,
        name: "0007_workspace_artifact",
        sql: include_str!("../migrations/0007_workspace_artifact.sql"),
    },
    Migration {
        version: 8,
        name: "0008_schema_validation",
        sql: include_str!("../migrations/0008_schema_validation.sql"),
    },
];

/// `schema_migrations` 账本表自身。
const LEDGER_DDL: &str = "CREATE TABLE IF NOT EXISTS schema_migrations (
    version    INTEGER     NOT NULL PRIMARY KEY,
    applied_at TIMESTAMPTZ NOT NULL,
    checksum   TEXT        NOT NULL
)";

/// 一次迁移执行结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationReport {
    /// 迁移前库内最高版本（空库为 0）。
    pub from: DbVersion,
    /// 迁移后最高版本。
    pub to: DbVersion,
    /// 本次实际应用版本（升序）。
    pub applied: Vec<DbVersion>,
    /// 因已存在而跳过版本（升序）。
    pub skipped: Vec<DbVersion>,
}

impl MigrationReport {
    /// 是否无结构变更。
    #[must_use]
    pub fn is_noop(&self) -> bool {
        self.applied.is_empty()
    }
}

/// 读取当前结构版本；账本表不存在（全新库）时返回 0。
pub fn current_version(client: &mut Client) -> RepositoryResult<DbVersion> {
    let exists = !client
        .query(
            "SELECT 1 FROM information_schema.tables
             WHERE table_schema = 'public' AND table_name = 'schema_migrations'",
            &[],
        )
        .map_err(map_sql)?
        .is_empty();
    if !exists {
        return Ok(0);
    }
    let row: Row = client
        .query_one(
            "SELECT COALESCE(MAX(version), 0)::int FROM schema_migrations",
            &[],
        )
        .map_err(map_sql)?;
    Ok(row.get::<_, i32>(0) as DbVersion)
}

/// 加锁并按顺序应用全部未执行迁移。
///
/// 全流程持有 `pg_advisory_lock`；每条迁移单独事务，失败回滚并返回 `MigrationFailure`。
/// 账本时间由数据库 `now()` 决定（跨节点一致由 PG 时钟权威，不在应用侧伪造）。
pub fn apply(client: &mut Client) -> RepositoryResult<MigrationReport> {
    debug_assert!(
        MIGRATIONS
            .windows(2)
            .all(|pair| pair[0].version < pair[1].version),
        "迁移表必须严格递增"
    );
    client
        .query_one("SELECT pg_advisory_lock($1)", &[&MIGRATION_LOCK_KEY])
        .map_err(map_sql)?;
    let result = apply_locked(client);
    // 无论成功失败都释放锁；释放失败不再掩盖原始错误。
    let _ = client.query_one("SELECT pg_advisory_unlock($1)", &[&MIGRATION_LOCK_KEY]);
    result
}

fn apply_locked(client: &mut Client) -> RepositoryResult<MigrationReport> {
    client.execute(LEDGER_DDL, &[]).map_err(map_sql)?;
    let from = current_version(client)?;
    let mut report = MigrationReport {
        from,
        to: from,
        applied: Vec::new(),
        skipped: Vec::new(),
    };
    for migration in MIGRATIONS {
        if migration.version <= from {
            verify_checksum(client, migration)?;
            report.skipped.push(migration.version);
            continue;
        }
        let mut tx = client.transaction().map_err(|error| {
            RepositoryError::migration(migration.version.to_string(), error.to_string())
        })?;
        tx.batch_execute(migration.sql).map_err(|error| {
            RepositoryError::migration(
                migration.version.to_string(),
                format!("{}：{error}", migration.name),
            )
        })?;
        tx.execute(
            "INSERT INTO schema_migrations(version, applied_at, checksum) VALUES ($1, now(), $2)",
            &[&version_param(migration.version), &migration.checksum()],
        )
        .map_err(|error| {
            RepositoryError::migration(migration.version.to_string(), format!("账本写入：{error}"))
        })?;
        tx.commit().map_err(|error| {
            RepositoryError::migration(migration.version.to_string(), format!("提交：{error}"))
        })?;
        report.applied.push(migration.version);
        report.to = migration.version;
    }
    Ok(report)
}

fn verify_checksum(client: &mut Client, migration: &Migration) -> RepositoryResult<()> {
    let recorded = client
        .query_opt(
            "SELECT checksum FROM schema_migrations WHERE version = $1",
            &[&version_param(migration.version)],
        )
        .map_err(map_sql)?
        .map(|row| row.get::<_, String>(0));
    match recorded.as_deref() {
        None => Err(RepositoryError::migration(
            migration.version.to_string(),
            "账本缺失该版本记录，库状态不可信",
        )),
        Some(text) if text != migration.checksum() => Err(RepositoryError::migration(
            migration.version.to_string(),
            format!(
                "已发布脚本被改写：账本摘要 {text}，当前摘要 {}",
                migration.checksum()
            ),
        )),
        Some(_) => Ok(()),
    }
}

/// 账本原始行（供备份校验与诊断）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerRow {
    /// 结构版本。
    pub version: DbVersion,
    /// 应用时间文本。
    pub applied_at: String,
    /// 脚本摘要。
    pub checksum: String,
}

/// 读取账本全部行（按版本升序）。
pub fn ledger(client: &mut Client) -> RepositoryResult<Vec<LedgerRow>> {
    let rows = client
        .query(
            "SELECT version, applied_at::text, checksum FROM schema_migrations ORDER BY version ASC",
            &[],
        )
        .map_err(map_sql)?;
    Ok(rows
        .into_iter()
        .map(|row| LedgerRow {
            version: row.get::<_, i32>(0) as DbVersion,
            applied_at: row.get(1),
            checksum: row.get(2),
        })
        .collect())
}

fn map_sql(error: postgres::Error) -> RepositoryError {
    RepositoryError::storage(error.to_string())
}

/// 结构版本（u32）转 PG `INTEGER`（i32）参数；版本远小于 i32 上限。
#[allow(clippy::cast_possible_truncation)]
fn version_param(version: DbVersion) -> i32 {
    version as i32
}
