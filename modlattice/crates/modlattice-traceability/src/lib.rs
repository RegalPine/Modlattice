//! # modlattice-traceability
//!
//! 追踪查询引擎（MLT-ARCH-011 §10~§12）：正向/反向追踪查询、影响分析、覆盖分析、完整性检查。
//!
//! ## 职责
//!
//! - [`query`]：七种标准追踪查询（ARCH-011 §10.1）。
//! - [`impact`]：影响分析（ARCH-011 §11），BFS 传播，五种影响类型。
//! - [`coverage`]：覆盖分析（ARCH-011 §12），五级覆盖状态，防虚假覆盖。
//! - [`integrity`]：追踪完整性检查（ARCH-011 §12.3 / §14）。
//!
//! ## 非职责
//!
//! 1. 不依赖 model/capability/security（依赖纪律由 `architecture.rs` 禁令 12 强制）。
//! 2. 不定义存储实现（由 `modlattice-storage-sqlite` 提供）。
//! 3. 不承载安全策略或授权判定（属 `modlattice-security`）。
//!
//! ## 依赖纪律
//!
//! 本 crate 依赖 `modlattice-kernel` + `modlattice-repository`，不依赖 model/capability/security。

pub mod coverage;
pub mod impact;
pub mod integrity;
pub mod query;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-traceability";

pub use coverage::{
    CoverageAnalysisResult, CoverageAnalyzer, CoverageStatus, ProjectCoverage, RequirementCoverage,
};
pub use impact::{ImpactAnalysisResult, ImpactAnalyzer, ImpactType};
pub use integrity::{IntegrityIssue, IntegrityIssueKind, TraceIntegrityChecker};
pub use query::{
    CompletenessStatus, Direction, TraceQueryBounds, TraceQueryEngine, TraceQueryResult,
};
