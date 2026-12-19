//! POC-03 Repository & Traceability 端口层（ARCH-005 / ARCH-015 §9）。
//!
//! 设计纪律：
//! - **不暴露 SQL / 事务对象**（ARCH-005），端口只表达领域契约，为 SQLite→PostgreSQL 预留方言层。
//! - 写入采用 ARCH-005 §6.2 **两阶段协议**：`prepare`(T1 PREPARED) → 内容提交不可变位置 → `commit`(T2
//!   比较 current_revision==expected_revision + 原子更新指针 + COMMITTED + Outbox)。
//! - 内容寻址（content_hash）与 DB 指针分离，支持 **DB↔文件不一致检测**（R-007）。
//! - 执行状态一律引用 MLT-ARCH-014 §8.1 的 **11 态**，不自造状态集合（ARCH-011 §7.3 第四套仅登记）。

use poc01_domain_core::error::DomainError;
use poc01_domain_core::identity::{AssetId, BaselineId, ModelId, RevisionId, SchemaId, VersionId};

pub mod content;
pub mod hash;

pub use content::{FsContentStore, MemContentStore};
pub use hash::sha256_hex;

/// 写入状态（ARCH-005 §6.3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteState {
    Prepared,
    Committed,
    Failed,
    RecoveryRequired,
}

impl WriteState {
    pub fn as_str(&self) -> &'static str {
        match self {
            WriteState::Prepared => "PREPARED",
            WriteState::Committed => "COMMITTED",
            WriteState::Failed => "FAILED",
            WriteState::RecoveryRequired => "RECOVERY_REQUIRED",
        }
    }
    pub fn from_storage(s: &str) -> Option<Self> {
        Some(match s {
            "PREPARED" => WriteState::Prepared,
            "COMMITTED" => WriteState::Committed,
            "FAILED" => WriteState::Failed,
            "RECOVERY_REQUIRED" => WriteState::RecoveryRequired,
            _ => return None,
        })
    }
}

/// 执行状态（MLT-ARCH-014 §8.1 唯一定义来源，共 11 态，此处逐项转录，不自造）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionStatus {
    Accepted,
    Pending,
    Authorized,
    Rejected,
    Running,
    CancelRequested,
    Cancelled,
    TimedOut,
    NeedsRecovery,
    Succeeded,
    Failed,
}

impl ExecutionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ExecutionStatus::Accepted => "ACCEPTED",
            ExecutionStatus::Pending => "PENDING",
            ExecutionStatus::Authorized => "AUTHORIZED",
            ExecutionStatus::Rejected => "REJECTED",
            ExecutionStatus::Running => "RUNNING",
            ExecutionStatus::CancelRequested => "CANCEL_REQUESTED",
            ExecutionStatus::Cancelled => "CANCELLED",
            ExecutionStatus::TimedOut => "TIMED_OUT",
            ExecutionStatus::NeedsRecovery => "NEEDS_RECOVERY",
            ExecutionStatus::Succeeded => "SUCCEEDED",
            ExecutionStatus::Failed => "FAILED",
        }
    }
    pub fn from_storage(s: &str) -> Option<Self> {
        Some(match s {
            "ACCEPTED" => ExecutionStatus::Accepted,
            "PENDING" => ExecutionStatus::Pending,
            "AUTHORIZED" => ExecutionStatus::Authorized,
            "REJECTED" => ExecutionStatus::Rejected,
            "RUNNING" => ExecutionStatus::Running,
            "CANCEL_REQUESTED" => ExecutionStatus::CancelRequested,
            "CANCELLED" => ExecutionStatus::Cancelled,
            "TIMED_OUT" => ExecutionStatus::TimedOut,
            "NEEDS_RECOVERY" => ExecutionStatus::NeedsRecovery,
            "SUCCEEDED" => ExecutionStatus::Succeeded,
            "FAILED" => ExecutionStatus::Failed,
            _ => return None,
        })
    }
    /// §8.1：SUCCEEDED/FAILED/CANCELLED/REJECTED/TIMED_OUT 为终态。
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            ExecutionStatus::Succeeded
                | ExecutionStatus::Failed
                | ExecutionStatus::Cancelled
                | ExecutionStatus::Rejected
                | ExecutionStatus::TimedOut
        )
    }
}

/// 待写入的新模型修订（内容已规范化并计算哈希）。
#[derive(Debug, Clone)]
pub struct NewModel {
    pub model_id: ModelId,
    pub schema_id: SchemaId,
    pub schema_version: u32,
    /// 规范化 JSON 文本（写入不可变内容位置）。
    pub content: String,
    /// 内容 SHA-256 十六进制摘要（内容寻址键）。
    pub content_hash: String,
}

/// 已提交的正式模型版本（只返回 COMMITTED，ARCH-005 §6.2）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommittedModel {
    pub model_id: ModelId,
    pub revision_id: RevisionId,
    pub schema_id: SchemaId,
    pub schema_version: u32,
    pub content_hash: String,
    pub content: String,
}

/// Outbox 待投递事件记录（ARCH-005 §6.5，消费者按 event_id 去重）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxEntry {
    pub event_id: String,
    pub revision_id: RevisionId,
    pub payload: String,
    pub delivered: bool,
}

/// 恢复结果报告（按 revision_id + content_hash 幂等）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecoveryReport {
    pub committed: usize,
    pub marked_failed: usize,
    pub pending_recovery: usize,
}

/// 内容存储（不可变位置，键为 content_hash）。分离 DB 指针与内容，支持不一致检测。
pub trait ContentStore {
    fn put(&mut self, content_hash: &str, content: &str) -> Result<(), DomainError>;
    fn get(&self, content_hash: &str) -> Result<Option<String>, DomainError>;
    fn exists(&self, content_hash: &str) -> bool;
}

/// 模型仓库端口：两阶段写入 + 乐观并发 + 幂等恢复 + Outbox。
pub trait ModelRepository {
    /// T1：写入 PREPARED 修订与内容引用（内容尚未确认提交）。
    fn prepare(&mut self, model: &NewModel) -> Result<RevisionId, DomainError>;

    /// 协议第 3 步：把内容提交到不可变位置（键为 content_hash），与 DB 指针分离。
    fn write_content(&mut self, model: &NewModel) -> Result<(), DomainError>;

    /// T2：校验 `current_revision == expected_revision` 后原子更新指针 + COMMITTED + Outbox。
    /// 首次创建以「当前指针不存在」为比较条件（expected = None）。冲突返回 Conflict 分类。
    fn commit(
        &mut self,
        revision: &RevisionId,
        expected: Option<&RevisionId>,
    ) -> Result<(), DomainError>;

    fn current_revision(&self, model_id: &ModelId) -> Result<Option<RevisionId>, DomainError>;
    fn revision_state(&self, revision: &RevisionId) -> Result<Option<WriteState>, DomainError>;

    /// 只返回 COMMITTED 修订；若元数据 COMMITTED 但内容缺失 → 检测为存储不一致（NotFound/Conflict）。
    fn load_committed(&self, model_id: &ModelId) -> Result<Option<CommittedModel>, DomainError>;

    /// DB↔文件不一致检测：列出元数据 COMMITTED 但内容缺失的修订。
    fn detect_inconsistency(&self) -> Result<Vec<RevisionId>, DomainError>;

    /// 崩溃恢复：按 revision_id + content_hash 幂等处理 PREPARED/RECOVERY_REQUIRED。
    fn recover(&mut self) -> Result<RecoveryReport, DomainError>;

    fn outbox(&self) -> Result<Vec<OutboxEntry>, DomainError>;
    fn mark_delivered(&mut self, event_id: &str) -> Result<(), DomainError>;
}

/// 追溯关系类型（ARCH-015 §9 Traceability 最小集）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceKind {
    RequirementToModel,
    ModelToArtifact,
    ModelToModel,
}

impl TraceKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            TraceKind::RequirementToModel => "REQ_MODEL",
            TraceKind::ModelToArtifact => "MODEL_ARTIFACT",
            TraceKind::ModelToModel => "MODEL_MODEL",
        }
    }
    pub fn from_storage(s: &str) -> Option<Self> {
        Some(match s {
            "REQ_MODEL" => TraceKind::RequirementToModel,
            "MODEL_ARTIFACT" => TraceKind::ModelToArtifact,
            "MODEL_MODEL" => TraceKind::ModelToModel,
            _ => return None,
        })
    }
}

/// 单条追溯边。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEdge {
    pub from: AssetId,
    pub to: AssetId,
    pub kind: TraceKind,
}

/// Requirement→Model→Artifact 追溯链查询结果。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraceChain {
    pub models: Vec<AssetId>,
    pub artifacts: Vec<AssetId>,
}

/// 追溯仓库端口（最小查询 Requirement→Model→Artifact）。
pub trait TraceRepository {
    fn link(&mut self, edge: &TraceEdge) -> Result<(), DomainError>;
    /// 从需求出发解析：满足该需求的模型 + 这些模型产出的工件。
    fn trace_from_requirement(&self, requirement: &AssetId) -> Result<TraceChain, DomainError>;
}

/// 执行记录 + Evidence Registry 端口（ARCH-015 §9 Execution Record / Evidence）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionRecord {
    pub execution_id: String,
    pub model_id: ModelId,
    pub status: ExecutionStatus,
    pub evidence: Option<String>,
    pub baseline: Option<BaselineId>,
    pub version: Option<VersionId>,
}

pub trait ExecutionRepository {
    fn insert(&mut self, record: &ExecutionRecord) -> Result<(), DomainError>;
    fn update_status(
        &mut self,
        execution_id: &str,
        status: ExecutionStatus,
        evidence: Option<&str>,
    ) -> Result<(), DomainError>;
    fn get(&self, execution_id: &str) -> Result<Option<ExecutionRecord>, DomainError>;
}

/// Evidence Registry 记录（ARCH-015 §9 证据登记：执行产物按内容哈希登记，可校验完整性）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceRecord {
    /// 证据唯一键（内容由调用方给定，通常 `report://{execution_id}`）。
    pub evidence_id: String,
    pub execution_id: String,
    /// 证据内容 SHA-256 十六进制（完整性凭据，R-007 同源机制）。
    pub content_hash: String,
    /// 证据存放位置（URI 或相对路径）。
    pub uri: String,
}

/// 证据仓库端口：登记 / 校验 / 按执行检索。与内容存储一样内容寻址，指针与内容分离。
pub trait EvidenceRepository {
    fn register(&mut self, evidence: &EvidenceRecord) -> Result<(), DomainError>;
    /// 校验登记的 content_hash 与实际内容是否一致（篡改/缺失 → false）。
    fn verify(&self, evidence_id: &str, content: &str) -> Result<bool, DomainError>;
    fn list_for_execution(&self, execution_id: &str) -> Result<Vec<EvidenceRecord>, DomainError>;
}

/// 备份/还原端口（ARCH-015 §9「备份与恢复」最小可验证面）。
/// 适配器只需把自身状态导出到目标目录并可从该目录重开，不要求在线热备。
pub trait BackupRepository {
    /// 导出为一致性快照（含 PREPARED/COMMITTED/Outbox 全量状态），返回快照标识。
    fn snapshot(&self, dest_dir: &std::path::Path) -> Result<String, DomainError>;
}
