//! # modlattice-security
//!
//! 安全层（MLT-ARCH-012）：统一主体模型、SecurityContext、RBAC/ABAC 授权、审计事件。
//!
//! ## 职责
//!
//! - [`principal`]：统一主体模型（6 种 PrincipalType、6 种 PrincipalStatus）。
//! - [`security_context`]：不可变 SecurityContext（ARCH-012 §15）。
//! - [`rbac`]：RBAC 角色模型（7 种角色）。
//! - [`abac`]：ABAC 策略接口与默认实现。
//! - [`authorization_service`]：统一授权服务（RBAC → ABAC → Default Deny）。
//! - [`delegation`]：Agent 委托治理（ARCH-012 §7）。
//! - [`mcp_security`]：MCP 安全约束（ARCH-012 §8）。
//! - [`approval`]：审批记录与策略（ARCH-012 §9）。
//! - [`audit`]：审计事件模型与服务（ARCH-012 §13）。
//! - [`security_event`]：安全事件模型（9 种类型、4 级严重度）。
//! - [`data_classification`]：数据分类与敏感字段过滤（ARCH-012 §12）。
//!
//! ## 非职责
//!
//! 1. 不依赖 model/repository/capability（依赖纪律由 `architecture.rs` 禁令 11 强制）。
//! 2. 不定义存储实现（由 `modlattice-storage-sqlite` 提供）。
//! 3. 不承载追踪查询或影响分析（属 `modlattice-traceability`）。
//!
//! ## 依赖纪律
//!
//! 本 crate **只依赖** `modlattice-kernel`（+ `serde`），不得依赖 model/repository/capability。
//! 由 `architecture.rs` + `deps-check.py` 强制。

pub mod abac;
pub mod approval;
pub mod audit;
pub mod authentication;
pub mod authorization_service;
pub mod data_classification;
pub mod delegation;
pub mod error;
pub mod mcp_security;
pub mod principal;
pub mod rbac;
pub mod security_context;
pub mod security_event;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-security";

// 公共 API 显式收口。
pub use abac::{AbacContext, AbacPolicy, AuthorizationDecision as AbacDecision, DefaultAbacPolicy};
pub use approval::{ApprovalDecision, ApprovalPolicy, ApprovalRecord};
pub use audit::{AuditDecision, AuditEvent, AuditEventType, AuditFilter, AuditService};
pub use authentication::{
    Authenticator, BearerToken, DEFAULT_MAX_TTL_SECS, IssuedSession, SessionId, SessionSpec,
    VerifiedIdentity,
};
pub use authorization_service::{AuthorizationInput, AuthorizationResult, AuthorizationService};
pub use data_classification::{DataClassification, SensitiveFieldFilter};
pub use delegation::{AgentDelegation, DelegationChain, RevocationStatus};
pub use error::SecurityError;
pub use mcp_security::{McpClientIdentity, McpRequestValidator, ToolSecurityMetadata};
pub use principal::{
    AgentIdentity, AuthenticationMethod, Principal, PrincipalStatus, PrincipalType,
};
pub use rbac::{Role, RoleAssignment, RoleScope, has_permission};
pub use security_context::{SecurityContext, SecurityContextBuilder};
pub use security_event::{
    SecurityEvent, SecurityEventHandler, SecurityEventSeverity, SecurityEventType,
};
