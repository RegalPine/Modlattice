//! # modlattice-storage-sqlite
//!
//! SQLite 适配器（MLT-IMPL-06 §7 / ADR-004 / ADR-014）。rusqlite(bundled) 主选，
//! 数据目录 = `repo.db`（+ WAL 伴生）+ `content/`（两位前缀 + tmp→rename）。
//!
//! ## 职责
//!
//! - `pragma`：PRAGMA 基线与施加顺序（已落地，F5 的连接建立路径直接复用）。
//! - `adapter` / `content_store` / `migrations` / `backup`：F5 落地。
//!
//! ## 非职责
//!
//! 不依赖 `modlattice-application` 与 `modlattice-runtime`（MLT-IMPL-02 §5.2 反向依赖禁令）；
//! 不把 SQL 形状泄漏到 Port（`modlattice-repository` 侧只见领域 newtype）。

pub mod pragma;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-storage-sqlite";

// 公共 API 显式收口（MLT-IMPL-02 §15）：adapter 实现类型不对外暴露，
// 上层只经 `modlattice-repository` 的 Port trait 取用。
pub use pragma::{CurrentPragmas, PragmaBaseline, Synchronous};
