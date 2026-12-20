//! # modlattice-workspace
//!
//! Project Workspace 生命周期、Artifact Registry、文件扫描/快照/差异分析、
//! 增量同步/冲突处理、Journal 恢复（MLT-ARCH-010 / MLT-09-01~05）。
//!
//! ## 职责
//!
//! - [`project`]：Project 生命周期（5 态）与元数据。
//! - [`workspace`]：Workspace 管理、Runtime（统一文件操作入口）、路径安全。
//! - [`artifact`]：Artifact Registry、统一文件归属（5 类，解决 R-4 口径问题）。
//! - [`scanner`]：文件扫描引擎 + SHA-256 内容哈希。
//! - [`snapshot`]：Workspace 快照（6 种类型）+ 差异分析。
//! - [`sync`]：增量同步计划、冲突检测（8 类）、解决策略（5 种）、变更模型、影响分析。
//! - [`journal`]：追加式 JSONL 日志 + 恢复管理。
//!
//! ## 关键约束
//!
//! - **文件操作唯一入口**：所有 FS 操作必须经 `WorkspaceRuntime`。
//! - **NEEDS_RECOVERY 区分**：本 crate 的 `WorkspaceRecoveryStatus::NeedsRecovery`
//!   是 Workspace 状态，与 capability crate 的 `ExecutionStatus::NeedsRecovery`
//!   是不同对象的不同状态，不得混用。
//! - **同步方向限定**：首期仅 Model → Project。
//! - **默认冲突策略**：KEEP_USER / MANUAL_RESOLUTION。
//! - **DELETE_CANDIDATE ≠ DELETE**：删除候选需独立授权。
//!
//! ## 词表隔离纪律
//!
//! Project 生命周期五态 vs Execution 十一态（ARCH-014 §8.1）vs Prototype 六态
//! （ARCH-008 §6.3）是三个不同对象的状态词表，不得混用。
//!
//! ## 非职责
//!
//! 不依赖 SQLite、MCP；不定义执行状态（唯一权威 ARCH-014 §8.1 十一态）；
//! 不实现 Repository Port 的 SQLite Adapter（归 modlattice-storage-sqlite）。

pub mod artifact;
pub mod error;
pub mod journal;
pub mod project;
pub mod scanner;
pub mod snapshot;
pub mod sync;
pub mod workspace;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-workspace";

// 公共 API 显式收口（MLT-IMPL-02 §15）。
pub use artifact::{
    ArtifactRecord, ArtifactRecordBuilder, ArtifactRegistry, ArtifactType, GenerationStatus,
    WorkspaceFileOwnership,
};
pub use error::WorkspaceFailure;
pub use journal::{
    JournalEntry, JournalExecutionStatus, JournalOperationType, RecoveryAssessment,
    RecoveryManager, RestoreSafety, WorkspaceJournal, WorkspaceRecoveryStatus,
};
pub use project::{
    BaselineFreezeFailure, FreezeRequest, FrozenArtifact, ProjectBaseline, ProjectLifecycleStatus,
    ProjectMetadata, ProjectService, TransitionError,
};
pub use scanner::{ContentHasher, FileScanner, ScanResult, ScannedFile};
pub use snapshot::{
    ChangeType, DiffAnalyzer, DiffEntry, DiffResult, SnapshotFile, SnapshotManager, SnapshotType,
    WorkspaceSnapshot,
};
pub use sync::{
    ArtifactMetadataSyncReport, AttributionStatus, ChangeRequest, ChangeRequestStatus,
    ChangeSource, ConflictResolver, ConflictType, ImpactAnalyzer, ImpactDirection, ImpactItem,
    ImpactLevel, ImpactReport, ResolutionGrant, ResolutionOutcome, ResolutionStatus,
    ResolutionStrategy, SyncConflict, SyncConflictDetector, SyncOperation, SyncOperationType,
    SyncPlanBuilder, SynchronizationContext, SynchronizationEngine, SynchronizationPlan,
    WorkspaceChange, WorkspaceChangeDetector,
};
pub use workspace::{
    AccessPolicy, FileOperationResult, WorkspaceDescriptor, WorkspaceManager, WorkspaceRoot,
    WorkspaceRuntime, WorkspaceType,
};

// kernel 身份的便利性再导出。
pub use modlattice_kernel::{ArtifactId, ProjectId, WorkspaceId};
