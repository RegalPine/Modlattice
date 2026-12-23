//! # modlattice-capability
//!
//! Capability 注册与统一执行（MLT-IMPL-07 / MLT-ARCH-006）。
//!
//! ## 职责
//!
//! - `status`：执行状态机十一态（已落地，唯一权威 MLT-ARCH-014 §8.1）。
//! - `definition` / `identity` / `registry` / `discovery` / `handler` / `executor` /
//!   `execution` / `idempotency`：F6 按 MLT-IMPL-07 §12 落地。
//!
//! ## 非职责
//!
//! 不依赖 MCP 协议实现（MLT-IMPL-02 §5.2）；不引入 async 运行时——端口一律同步
//! `fn`，async 只在阶段 3 的协议边界适配层出现（ADR-016）；不自造权限体系，
//! 只暴露 `PermissionCheckPort` 钩子（真实 RBAC/ABAC/Delegation 属阶段 6，ADR-011）。
//!
//! ## 状态词表纪律
//!
//! **严禁**引入 MLT-ARCH-011 §7.3 的第四套执行状态（PARTIAL/RECOVERING/RECOVERED）：
//! 该并入与否属未裁决项（RISK-LEDGER R-1），阶段 1 一律以 ARCH-014 §8.1 十一态为准，
//! 纪律与 POC-03/POC-06 的 `status_vocabulary_is_reused_not_invented` 一致。

pub mod definition;
pub mod discovery;
pub mod error;
pub mod execution;
pub mod executor;
pub mod handler;
pub mod idempotency;
pub mod identity;
pub mod permission;
pub mod registry;
pub mod status;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-capability";

// 公共 API 显式收口（MLT-IMPL-02 §15）：状态机词表与迁移守卫是对外契约，
// `allowed_next` / `can_transition_to` 等细节留在 `status` 模块内供测试取用。
pub use definition::{
    CapabilityCategory, CapabilityDefinition, CapabilityDefinitionBuilder, CapabilityStatus,
    ExecutionMode, RiskLevel, SideEffect, TimeoutPolicy,
};
pub use discovery::{Availability, CapabilityDescriptor, CapabilityQuery};
pub use error::{CapabilityError, CapabilityErrorKind, CapabilityResult};
pub use execution::{
    BusinessOutcome, CapabilityExecutionRequest, CapabilityExecutionResult, EvidenceEntry,
    EvidenceLedger, ExecutionDraft, ExecutionFinalization, ExecutionJournal, ExecutionType,
    business_outcome,
};
pub use executor::{
    CancellationSignal, CapabilityExecutor, CapabilityExecutorService,
    EVIDENCE_TYPE_CAPABILITY_EXECUTION, ExecutorBuilder, subject_label,
};
pub use handler::{
    CapabilityHandler, CapabilityInput, CapabilityOutput, ContractValidator, HandlerResolver,
    RESERVED_INPUT_KEYS, StructuralValidator, contract_violation, forged_identity_field,
    forgery_error, lift_domain_error,
};
pub use idempotency::{IdempotencyDecision, IdempotencyPolicy, PriorExecution, decide};
pub use identity::{
    CapabilityId, CapabilityMatrixRef, CapabilityProvenance, CapabilityVersion, HandlerId,
    VersionCompatibility,
};
pub use permission::{
    ApprovalOutcome, ApprovalRecord, AuthorizationDecision, AuthorizationRequest, Delegation,
    DelegationResolver, DenyAll, GrantRecord, PermissionCheckPort, PolicyGate,
    is_delegated_subject,
};
pub use registry::{
    CapabilityCatalog, CapabilityRegistry, CatalogRegistry, HandlerLinkage, InMemoryRegistry,
    Registration, StoredCapability, check_definition, registration_conflict, unresolved,
    verify_linkage,
};
pub use status::{ExecutionStatus, ensure_transition};
