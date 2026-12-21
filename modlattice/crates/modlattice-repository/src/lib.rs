//! # modlattice-repository
//!
//! 模型仓库端口层（MLT-IMPL-06 / MLT-ARCH-005）。只定义 Port、写入状态机与端口侧记录，
//! **不出现** SQL、Connection、Transaction、自增主键（§3.3 + ADR-004 端口形状纪律）。
//!
//! ## 职责
//!
//! - [`state`]：两阶段写入的修订状态机与 `recover()` 三分支结论（语义来源 ADR-004 §3、§5）。
//! - [`error`]：§13 的七类仓储内部错误 + 到 MLT-14-01 §9.3 分类与 ARCH-014 §8.3 稳定码的映射。
//! - [`query`]：§12 的过滤、分页与**显式排序**口径（排序键白名单即禁无限制动态 SQL 的落点）。
//! - [`record`]：端口入参与读侧投影（CAS 凭据、回执、不一致条目、Outbox 行、追溯边）。
//! - [`content_store`]：内容寻址存储端口（ADR-014）与 canonical 文本口径（ADR-017）。
//! - 十一个端口 trait：[`ModelRepository`]、[`SchemaRepository`]、[`ValidationResultRepository`]、
//!   [`VersionRepository`]、[`BaselineRepository`]、[`TraceRepository`]、[`ExecutionRepository`]、
//!   [`EvidenceRepository`]、[`BackupRepository`]、[`ContentStore`]、[`CapabilityRegistryRepository`]。
//!   第十一个端口对应 MLT-IMPL-07 §15 P0-11「SQLite 持久化适配」（F6 落地）。
//!
//! ## 非职责
//!
//! 1. 不依赖任何 SQLite 实现 crate（MLT-IMPL-02 §5.3 第 6 条：Port 与 Adapter 不得混合定义），
//!    由 `scripts/deps-check.py` 与 `crates/modlattice-runtime/tests/architecture.rs` 双向强制。
//! 2. 不拥有领域业务规则（§2）：状态是否允许发布、验证是否通过、主体是否有权限一律不在本层判定，
//!    留给应用服务（ADR-005）。
//! 3. 不提供事务句柄与批量 SQL：原子性以「一个方法 = 一个 §9.1 原子操作」的形状提供。
//! 4. 不定义状态词表：生命周期六态在 model、验证四态在 schema、执行十一态在 capability，
//!    本 crate 只引用（复制词表即造出第四套，RISK-LEDGER R-1）。
//!
//! ## 依赖偏离说明（已登记）
//!
//! MLT-IMPL-02 §5.2 给 repository 行的允许依赖写的是「kernel、model 的必要契约」，本 crate
//! 另依赖 `modlattice-schema`（Schema/Validation 契约）与 `modlattice-capability`
//! （执行十一态契约）。二者仍是单向向下的领域契约依赖，不产生环、不触碰基础设施；
//! 取舍理由与影响记录在 `docs/implementation/F5-evidence.md`。

pub mod approval_repository;
pub mod audit_repository;
pub mod backup_repository;
pub mod capability_repository;
pub mod content_store;
pub mod credential_repository;
pub mod delegation_repository;
pub mod dispatch_repository;
pub mod error;
pub mod execution_repository;
pub mod generation_repository;
pub mod journal_repository;
pub mod mapping_repository;
pub mod model_repository;
pub mod principal_repository;
pub mod project_baseline_repository;
pub mod project_repository;
pub mod prototype_repository;
pub mod provenance_repository;
pub mod query;
pub mod record;
pub mod role_repository;
pub mod schema_repository;
pub mod security_event_repository;
pub mod state;
pub mod tenant_repository;
pub mod trace_repository;
pub mod version_repository;
pub mod workspace_repository;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-repository";

// 公共 API 显式收口（MLT-IMPL-02 §15）。
pub use approval_repository::{ApprovalRecord, ApprovalRepository};
pub use audit_repository::{AuditEventRecord, AuditRepository};
pub use backup_repository::{BackupReceipt, BackupRepository, BackupVerification};
pub use capability_repository::{CapabilityRegistryRepository, RegisteredCapability};
pub use content_store::{ContentStore, LoadedContent, canonical_content_text};
pub use credential_repository::{CredentialRecord, CredentialRepository};
pub use delegation_repository::{DelegationRecord, DelegationRepository};
pub use dispatch_repository::{DispatchRepository, DispatchState, DispatchTask};
pub use error::{AssetKind, ConflictKind, RepositoryError, RepositoryResult};
pub use execution_repository::{
    EvidenceRecord, EvidenceRepository, ExecutionFilter, ExecutionRecord, ExecutionRepository,
};
pub use generation_repository::{
    GenerationArtifactRecord, GenerationPlanRecord, GenerationRecord, GenerationRepository,
    ownership_text,
};
pub use journal_repository::{
    JournalEntryRecord, JournalExecutionStatusRecord, JournalOperationTypeRecord,
    WorkspaceJournalRepository,
};
pub use mapping_repository::{MappingRepository, ModelMappingRecord, PrototypeMappingRecord};
pub use model_repository::ModelRepository;
pub use principal_repository::{PrincipalRecord, PrincipalRepository};
pub use project_baseline_repository::{
    FrozenArtifactRecord, ProjectBaselineRecord, ProjectBaselineRepository,
};
pub use project_repository::{ProjectLifecycleStatusRecord, ProjectRecord, ProjectRepository};
pub use prototype_repository::{
    CandidateDescriptor, DiscoveryRequest, PrototypeRegistryRepository, PrototypeSelection,
    PrototypeVersionRecord,
};
pub use provenance_repository::ProvenanceRepository;
pub use query::{HistorySort, ModelFilter, ModelSort, Page, PageOf};
pub use record::{
    CommitReceipt, ExecutionType, Inconsistency, InconsistencyKind, ModelRecord, ModelSummary,
    ModelUpdate, OutboxEntry, PendingRevision, ProvenanceCompleteness, ProvenanceRecord,
    ProvenanceType, RecoveryEntry, RecoveryReport, RevisionMeta, TraceChain, TraceEdge, TraceKind,
    TraceOrigin, TraceRelationshipStatus,
};
pub use role_repository::{RoleAssignmentRecord, RoleAssignmentRepository};
pub use schema_repository::{
    SchemaRepository, SchemaSummary, ValidationResultRepository, ValidationSummary,
};
pub use security_event_repository::{SecurityEventRecord, SecurityEventRepository};
pub use state::{RecoveryOutcome, RevisionState};
pub use tenant_repository::{TenantRecord, TenantRepository};
pub use trace_repository::{
    TraceRepository, edge as trace_edge, edge_full as trace_edge_full, validate_identity_text,
};
pub use version_repository::{BaselineRepository, BaselineSummary, VersionRepository};
pub use workspace_repository::{
    ArtifactRecord, ArtifactRepository, WorkspaceRecord, WorkspaceRepository, WorkspaceTypeRecord,
};
