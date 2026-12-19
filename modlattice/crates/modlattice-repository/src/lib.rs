//! # modlattice-repository
//!
//! 模型仓库端口层（MLT-IMPL-06 / MLT-ARCH-005）。只定义 Port 与写入状态机，
//! **不出现** SQL、Connection、Transaction、自增主键（ADR-004 端口形状纪律）。
//!
//! ## 职责
//!
//! - `state`：两阶段写入的修订状态机（已落地，语义来源 ADR-004 §3）。
//! - `ports`：`ModelRepository`/`SchemaRepository`/`VersionRepository`/
//!   `BaselineRepository`/`ValidationResultRepository`/`TraceRepository`/
//!   `ExecutionRepository`/`EvidenceRepository`/`BackupRepository`/`ContentStore`
//!   —— F5 按 MLT-IMPL-06 §4 落地，形状继承 `poc/poc03-repo-port`。
//!
//! ## 非职责
//!
//! 不依赖任何 SQLite 实现 crate（MLT-IMPL-02 §5.3 第 6 条：Port 与 Adapter 不得混合定义）。

pub mod state;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-repository";

// 公共 API 显式收口（MLT-IMPL-02 §15）。
pub use state::{RecoveryOutcome, RevisionState};
