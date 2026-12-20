//! # modlattice-storage-sqlite
//!
//! SQLite 适配器（MLT-IMPL-06 §7 / ADR-004 / ADR-014）。rusqlite(bundled) 主选，
//! 数据目录 = `repo.db`（+ WAL 伴生）+ `content/`（两位前缀 + tmp→rename）。
//!
//! ## 职责
//!
//! - [`pragma`]：PRAGMA 基线与施加顺序（ADR-004 §6）。
//! - [`migrations`]：内嵌迁移脚本 + `schema_migrations` 账本 + 摘要比对（§11）。
//! - [`content`]：内容寻址目录（ADR-014）。
//! - [`store`]：[`store::SqliteStore`] 连接建立、事务边界与十个 Port trait 的实现
//!   （`model_store` / `schema_store` / `version_store` / `execution_store` /
//!   `trace_store` / `backup_store` 各自承接一组端口）。
//!
//! ## 非职责
//!
//! 不依赖 `modlattice-application` 与 `modlattice-runtime`（MLT-IMPL-02 §5.2 反向依赖禁令）；
//! 不把 SQL 形状泄漏到 Port（`modlattice-repository` 侧只见领域 newtype）；
//! 不在本层判定业务规则（状态机允许什么转换、主体有无权限属应用与领域侧，ADR-005）。

pub mod backup_store;
pub mod content;
pub mod execution_store;
pub mod journal_store;
pub mod migrations;
pub mod model_store;
pub mod pragma;
pub mod project_store;
pub mod provenance_store;
pub mod registry_store;
pub mod schema_store;
pub mod security_store;
pub mod store;
pub mod trace_store;
pub mod version_store;
pub mod workspace_store;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-storage-sqlite";

// 公共 API 显式收口（MLT-IMPL-02 §15）：实现类型只暴露构造与运维入口，
// 上层经 `modlattice-repository` 的 Port trait 取用能力。
pub use content::ContentDir;
pub use migrations::{Migration, MigrationReport, ledger};
pub use pragma::{CurrentPragmas, PragmaBaseline, Synchronous};
pub use store::SqliteStore;
