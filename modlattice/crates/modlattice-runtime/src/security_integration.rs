//! 安全与追踪集成装配（阶段 6 交付）。
//!
//! 将 `modlattice-security` 的授权服务与 `modlattice-traceability` 的查询引擎
//! 接入 runtime 装配层，提供统一构造入口。

pub use modlattice_security::{AuthorizationService, SecurityContext, SecurityContextBuilder};
pub use modlattice_traceability::{CoverageAnalyzer, ImpactAnalyzer, TraceQueryEngine};
