//! 数据库结构迁移（MLT-IMPL-06 §11）。
//!
//! ## 三条硬约束的落点
//!
//! 1. **「迁移脚本随版本发布」** → SQL 经 [`include_str!`] 内嵌进二进制，不依赖运行时
//!    能找到 `migrations/` 目录（嵌入式部署下目录常常不存在）。
//! 2. **「顺序执行、重复执行幂等」** → [`apply`] 按 `version` 升序，已记录在
//!    `schema_migrations` 的版本直接跳过；单条迁移在**自己的事务**里执行，失败即回滚，
//!    版本号不会被写入 → 下次启动从同一位置重试（§11「失败时保留可恢复状态」）。
//! 3. **「已应用的迁移不得被静默改写」** → 每条迁移的 SHA-256 落 `checksum` 列，
//!    重放时比对；不一致说明「发布出去的脚本被改过」，返回 `MigrationFailure` 而不是继续。
//!
//! ## 与业务 Schema Version 的分离
//!
//! 本模块的 `version` 是**数据库结构版本**（单调递增整数），`schemas.schema_version` 是
//! **业务 Schema 版本**（语义化字符串）。§11 末条要求两者不得混淆，因此本模块
//! 全程使用 [`DbVersion`]，不复用 `SchemaVersion` 类型。

use rusqlite::{Connection, OptionalExtension};
use sha2::{Digest, Sha256};

use modlattice_repository::{RepositoryError, RepositoryResult};

/// 数据库结构版本（§11：与业务 Schema Version 分离的独立词表）。
pub type DbVersion = u32;

/// 一条内嵌迁移。
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    /// 结构版本，必须严格递增且从 1 起。
    pub version: DbVersion,
    /// 脚本名（审计用，与文件名一致）。
    pub name: &'static str,
    /// 完整 SQL（多语句，以 `;` 分隔）。
    pub sql: &'static str,
}

impl Migration {
    /// 脚本内容的 SHA-256 十六进制摘要。
    pub fn checksum(&self) -> String {
        checksum(self.sql)
    }
}

/// 计算脚本摘要（同 [`Migration::checksum`]，供测试与巡检复用）。
pub fn checksum(sql: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(sql.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        // 手写十六进制：避免为此再引一个编码 crate（kernel 的 ContentDigest 同口径）。
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// 阶段 1 的全部迁移，按 `version` 升序。
///
/// 新增迁移只能**追加**：修改已发布脚本会被 [`apply`] 的摘要比对拦下。
pub static MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "0001_init",
        sql: include_str!("../migrations/0001_init.sql"),
    },
    Migration {
        version: 2,
        name: "0002_workspace",
        sql: include_str!("../migrations/0002_workspace.sql"),
    },
    Migration {
        version: 3,
        name: "0003_traceability_enhancement",
        sql: include_str!("../migrations/0003_traceability_enhancement.sql"),
    },
    Migration {
        version: 4,
        name: "0004_provenance_and_execution_enhancement",
        sql: include_str!("../migrations/0004_provenance_and_execution_enhancement.sql"),
    },
    Migration {
        version: 5,
        name: "0005_security_foundation",
        sql: include_str!("../migrations/0005_security_foundation.sql"),
    },
    Migration {
        version: 6,
        name: "0006_delegation_and_mcp_security",
        sql: include_str!("../migrations/0006_delegation_and_mcp_security.sql"),
    },
    Migration {
        version: 7,
        name: "0007_audit_and_security_events",
        sql: include_str!("../migrations/0007_audit_and_security_events.sql"),
    },
    Migration {
        version: 8,
        name: "0008_execution_consistency",
        sql: include_str!("../migrations/0008_execution_consistency.sql"),
    },
    Migration {
        version: 9,
        name: "0009_identity_and_approval_binding",
        sql: include_str!("../migrations/0009_identity_and_approval_binding.sql"),
    },
    Migration {
        version: 10,
        name: "0010_generation_and_project_baseline",
        sql: include_str!("../migrations/0010_generation_and_project_baseline.sql"),
    },
    Migration {
        version: 11,
        name: "0011_prototype_and_mapping",
        sql: include_str!("../migrations/0011_prototype_and_mapping.sql"),
    },
    Migration {
        version: 12,
        name: "0012_project_baseline_freeze",
        sql: include_str!("../migrations/0012_project_baseline_freeze.sql"),
    },
    Migration {
        version: 13,
        name: "0013_durable_dispatch",
        sql: include_str!("../migrations/0013_durable_dispatch.sql"),
    },
    Migration {
        version: 14,
        name: "0014_approval_decision_audit",
        sql: include_str!("../migrations/0014_approval_decision_audit.sql"),
    },
    Migration {
        version: 15,
        name: "0015_tenant_scope",
        sql: include_str!("../migrations/0015_tenant_scope.sql"),
    },
    Migration {
        version: 16,
        name: "0016_prototype_content_ref",
        sql: include_str!("../migrations/0016_prototype_content_ref.sql"),
    },
];

/// `schema_migrations` 表自身（§11 列清单：version / applied_at / checksum）。
const LEDGER_DDL: &str = "CREATE TABLE IF NOT EXISTS schema_migrations (
    version    INTEGER NOT NULL PRIMARY KEY,
    applied_at TEXT    NOT NULL,
    checksum   TEXT    NOT NULL
)";

/// 一次迁移执行的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationReport {
    /// 迁移前库内已记录的最高版本（空库为 0）。
    pub from: DbVersion,
    /// 迁移后的最高版本。
    pub to: DbVersion,
    /// 本次实际应用的版本号（升序）。
    pub applied: Vec<DbVersion>,
    /// 因已存在而跳过的版本号（升序）。
    pub skipped: Vec<DbVersion>,
}

impl MigrationReport {
    /// 是否没有产生任何结构变更。
    pub fn is_noop(&self) -> bool {
        self.applied.is_empty()
    }
}

/// 读取当前结构版本；账本表不存在（全新库）时返回 0。
pub fn current_version(conn: &Connection) -> RepositoryResult<DbVersion> {
    let ledger_exists: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'schema_migrations'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(map_sql)?
        .unwrap_or(0)
        > 0;
    if !ledger_exists {
        return Ok(0);
    }
    conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get::<_, i64>(0),
    )
    .optional()
    .map_err(map_sql)?
    .map(|value| value as DbVersion)
    .ok_or_else(|| RepositoryError::migration("ledger", "账本表存在却读不出最高版本，状态不可判定"))
}

/// 按顺序应用全部未执行的迁移。
///
/// 每条迁移单独成事务；任一条失败即返回 `MigrationFailure`，此前已成功的部分保持已提交
/// （结构版本账本是单调的，回滚到旧结构反而会造成数据丢失）。
pub fn apply(conn: &Connection, applied_at: &str) -> RepositoryResult<MigrationReport> {
    debug_assert!(
        MIGRATIONS
            .windows(2)
            .all(|pair| pair[0].version < pair[1].version),
        "迁移表必须严格递增，否则顺序执行语义不成立"
    );
    conn.execute(LEDGER_DDL, []).map_err(map_sql)?;
    let from = current_version(conn)?;
    let mut report = MigrationReport {
        from,
        to: from,
        applied: Vec::new(),
        skipped: Vec::new(),
    };

    for migration in MIGRATIONS {
        if migration.version <= from {
            verify_checksum(conn, migration)?;
            report.skipped.push(migration.version);
            continue;
        }
        let tx = conn.unchecked_transaction().map_err(|error| {
            RepositoryError::migration(migration.version.to_string(), error.to_string())
        })?;
        // `execute_batch` 在事务内：任一语句失败 → 整条迁移回滚（§11 可恢复状态）。
        tx.execute_batch(migration.sql).map_err(|error| {
            RepositoryError::migration(
                migration.version.to_string(),
                format!("{}：{}", migration.name, error),
            )
        })?;
        let version = i64::from(migration.version);
        let applied: DbVersion = migration.version;
        tx.execute(
            "INSERT INTO schema_migrations(version, applied_at, checksum) VALUES (?1, ?2, ?3)",
            rusqlite::params![version, applied_at, migration.checksum()],
        )
        .map_err(|error| {
            RepositoryError::migration(migration.version.to_string(), format!("账本写入：{error}"))
        })?;
        tx.commit().map_err(|error| {
            RepositoryError::migration(migration.version.to_string(), format!("提交：{error}"))
        })?;
        report.applied.push(applied);
        report.to = migration.version;
    }
    Ok(report)
}

/// 比对既有记录的摘要；不一致即拒绝继续（防止「改历史脚本」蒙混过关）。
fn verify_checksum(conn: &Connection, migration: &Migration) -> RepositoryResult<()> {
    let recorded = conn
        .query_row(
            "SELECT checksum FROM schema_migrations WHERE version = ?1",
            rusqlite::params![i64::from(migration.version)],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(map_sql)?;
    match recorded.as_deref() {
        None => Err(RepositoryError::migration(
            migration.version.to_string(),
            "账本缺失该版本的记录，库状态不可信",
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

/// 结构版本账本的原始行（供备份校验与诊断输出）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerRow {
    /// 结构版本。
    pub version: DbVersion,
    /// 应用时间文本。
    pub applied_at: String,
    /// 脚本摘要。
    pub checksum: String,
}

/// 读取账本全部行（按版本升序，§12「显式排序」）。
pub fn ledger(conn: &Connection) -> RepositoryResult<Vec<LedgerRow>> {
    let mut statement = conn
        .prepare("SELECT version, applied_at, checksum FROM schema_migrations ORDER BY version ASC")
        .map_err(map_sql)?;
    let rows = statement
        .query_map([], |row| {
            Ok(LedgerRow {
                version: row.get::<_, i64>(0)? as DbVersion,
                applied_at: row.get(1)?,
                checksum: row.get(2)?,
            })
        })
        .map_err(map_sql)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(map_sql)
}

/// SQL 层错误统一落 `StorageFailure`（§13 七类中的存储不可用）。
fn map_sql(error: rusqlite::Error) -> RepositoryError {
    RepositoryError::storage(error.to_string())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn checksum_is_stable_and_sixty_four_hex_chars() {
        let first = checksum("CREATE TABLE t (a TEXT);");
        let second = checksum("CREATE TABLE t (a TEXT);");
        assert_eq!(first, second);
        assert_eq!(first.len(), 64);
        assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(first, checksum("CREATE TABLE t (b TEXT);"));
    }

    #[test]
    fn migration_table_is_strictly_increasing_and_starts_at_one() {
        assert!(!MIGRATIONS.is_empty());
        assert_eq!(MIGRATIONS[0].version, 1);
        for pair in MIGRATIONS.windows(2) {
            assert!(
                pair[0].version < pair[1].version,
                "{:?} 顺序非法",
                pair[0].name
            );
        }
    }

    #[test]
    fn applying_to_fresh_database_reaches_latest_version() {
        let conn = Connection::open_in_memory().unwrap();
        let report = apply(&conn, "2026-01-01T00:00:00Z").unwrap();
        assert_eq!(report.from, 0);
        assert_eq!(report.to, MIGRATIONS[MIGRATIONS.len() - 1].version);
        assert_eq!(report.applied.len(), MIGRATIONS.len());
        assert!(report.skipped.is_empty());
        assert_eq!(ledger(&conn).unwrap().len(), MIGRATIONS.len());
    }

    #[test]
    fn reapplication_is_idempotent() {
        let conn = Connection::open_in_memory().unwrap();
        apply(&conn, "2026-01-01T00:00:00Z").unwrap();
        let again = apply(&conn, "2026-01-02T00:00:00Z").unwrap();
        assert!(again.is_noop(), "重复执行必须全部跳过：{again:?}");
        assert_eq!(again.skipped.len(), MIGRATIONS.len());
        assert_eq!(again.from, again.to);
    }

    #[test]
    fn tampered_script_is_rejected() {
        let conn = Connection::open_in_memory().unwrap();
        apply(&conn, "2026-01-01T00:00:00Z").unwrap();
        // 直接把账本里的摘要改成别的值，模拟「发布后改写脚本」被识破。
        conn.execute(
            "UPDATE schema_migrations SET checksum = ?1 WHERE version = 1",
            rusqlite::params!["0".repeat(64)],
        )
        .unwrap();
        let error = apply(&conn, "2026-01-03T00:00:00Z").expect_err("改写必须被拦下");
        assert_eq!(error.as_str(), "MigrationFailure");
        assert!(error.to_string().contains("被改写"), "{error}");
    }

    #[test]
    fn init_script_creates_every_specified_table_and_six_unique_indexes() {
        let conn = Connection::open_in_memory().unwrap();
        apply(&conn, "2026-01-01T00:00:00Z").unwrap();
        let names = object_names(&conn, "table");
        for expected in [
            "models",
            "model_revisions",
            "model_versions",
            "model_baselines",
            "model_baseline_members",
            "schemas",
            "validation_results",
            "capability_definitions",
            "capability_registrations",
            "executions",
            "execution_evidence",
            "outbox",
            "traces",
            "schema_migrations",
            "provenance_records",
            "provenance_sources",
            // 阶段 6 安全治理表。
            "principals",
            "agent_identities",
            "role_assignments",
            "delegations",
            "approvals",
            "mcp_clients",
            "tool_security_metadata",
            "audit_events",
            "security_events",
            // B03 身份与凭据表（只存摘要，不存原始秘密）。
            "credentials",
            "tenants",
            // B06 生成 DB 索引表 + B07 Project Baseline 预留表。
            "generation_plans",
            "generation_artifacts",
            "generation_records",
            "project_baselines",
            // B06 Prototype Registry 权威化 + Model/Prototype Mapping 分表。
            "prototype_definitions",
            "prototype_versions",
            "prototype_mappings",
            "model_mappings",
            // B08 持久派发队列。
            "dispatch_queue",
        ] {
            assert!(
                names.iter().any(|n| n == expected),
                "缺少表 {expected}：{names:?}"
            );
        }
        let unique: Vec<String> = object_names(&conn, "index")
            .into_iter()
            .filter(|name| name.starts_with("ux_"))
            .collect();
        // §5.2 六条唯一索引 + 幂等键 + 阶段 6 追溯关系 ID + B03 活动凭据摘要 + B06 生成产物键，共 10 条。
        assert_eq!(unique.len(), 10, "唯一索引集合异常：{unique:?}");
        for expected in [
            "ux_models_model_id",
            "ux_revisions_revision_id",
            "ux_revisions_model_number",
            "ux_versions_model_label",
            "ux_baseline_members",
            "ux_schemas_version",
            "ux_traces_relationship_id",
            "ux_credentials_active_digest",
            "ux_generation_artifact_key",
        ] {
            assert!(
                unique.iter().any(|n| n == expected),
                "缺少唯一索引 {expected}"
            );
        }
    }

    fn object_names(conn: &Connection, kind: &str) -> Vec<String> {
        let mut statement = conn
            .prepare(&format!(
                "SELECT name FROM sqlite_master WHERE type = '{kind}' ORDER BY name ASC"
            ))
            .unwrap();
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    }
}
