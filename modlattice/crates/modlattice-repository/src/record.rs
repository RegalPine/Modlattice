//! 端口侧的记录与值对象（MLT-IMPL-06 §4 持久化对象分类）。
//!
//! 这里放两类东西：
//!
//! 1. **端口自己的入参与凭据**（[`PendingRevision`]、[`CommitReceipt`]、[`ModelUpdate`]）——
//!    它们不是领域对象，是「一次持久化意图」的形状；
//! 2. **读侧投影**（[`ModelRecord`]、[`ModelSummary`]、[`RevisionMeta`]、[`Inconsistency`]…）——
//!    它们是从存储还原出的领域对象加上无法进领域对象的存储事实（`row_version`）。
//!
//! ## 为什么读侧要带 `row_version`
//!
//! §10 的乐观并发控制需要「调用方基于的模型状态仍然有效」这一判据。领域侧的
//! `ModelRevision::base_revision` 只覆盖修订链，改名、改状态、改关联同样需要冲突检测，
//! 故端口在读取时把存储侧 `row_version` 一并返回，更新时由调用方回传（[`ModelUpdate`]）。
//! 该字段是**存储并发凭据**，不得进入领域对象与内容摘要（IMPL-04 §4.2 表）。

use modlattice_kernel::{ActorId, EventId, ModelId, RevisionId, Timestamp};
use modlattice_model::{Model, ModelRevision};

use crate::error::{RepositoryError, RepositoryResult};
use crate::state::{RecoveryOutcome, RevisionState};

/// 一次两阶段写入的意图（ADR-004 §3）。
///
/// `expected_current` 是 CAS 的比较值：`None` 表示「当前指针必须为空」（模型首条修订）。
/// 该字段与 `revision.base_revision()` 语义不同——前者是**并发凭据**（调用方声明它看到了什么），
/// 后者是**领域事实**（这条修订派生自哪条）。二者由适配器交叉校验：不一致即冲突。
#[derive(Debug, Clone, PartialEq)]
pub struct PendingRevision {
    /// 待写入的修订（内容、摘要、序号、基线均已在领域侧成立）。
    pub revision: ModelRevision,
    /// CAS 比较值：调用方认为的当前修订。
    pub expected_current: Option<RevisionId>,
}

impl PendingRevision {
    /// 以「新建模型的首条修订」构造（当前指针必须为空）。
    pub fn initial(revision: ModelRevision) -> Self {
        Self {
            revision,
            expected_current: None,
        }
    }

    /// 以「在 `base` 之后追加修订」构造。
    pub fn after(base: RevisionId, revision: ModelRevision) -> Self {
        Self {
            revision,
            expected_current: Some(base),
        }
    }

    /// 落内容存储的字节：canonical v1 文本（ADR-017 唯一口径）。
    ///
    /// 之所以是 canonical 文本而不是 `Serialize` 形态：`ModelRevision::content_digest()`
    /// 的来源是 `ModelContent::digest()` → `canonical::digest()`，只有同一串字节
    /// 才能让「内容寻址键 == 摘要」成立，进而让 §15 第 7 项（摘要校验）与
    /// §15 第 11 项（损坏识别）有可验证的判据。
    pub fn canonical_bytes(&self) -> RepositoryResult<Vec<u8>> {
        Ok(crate::content_store::canonical_content_text(self.revision.content())?.into_bytes())
    }
}

/// 提交回执（一次 `commit` 产生的可追溯凭据）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReceipt {
    /// 被提交的修订。
    pub revision_id: RevisionId,
    /// 所属模型。
    pub model_id: ModelId,
    /// 提交后的当前指针（与 `revision_id` 相同，显式返回以免调用方假设）。
    pub current_revision: RevisionId,
    /// 同事务写出的 Outbox 事件身份（ADR-005：Outbox 与状态变更同事务）。
    pub event_id: EventId,
    /// 提交时间。
    pub committed_at: Timestamp,
}

/// 模型元数据的受控更新（§10 乐观并发的非修订路径）。
///
/// 只覆盖「不改内容」的三类改动：改名、改说明性元数据、生命周期转换。
/// 内容改写必须走 [`PendingRevision`]，否则会出现「元数据说改过、修订链没有」的断裂。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelUpdate {
    /// 目标模型。
    pub model_id: ModelId,
    /// 调用方持有的并发凭据；`None` 表示不做 row_version 比较（仅内部装配使用）。
    pub expected_row_version: Option<u64>,
    /// 更新后的模型（领域侧已完成校验与状态转换）。
    pub model: Model,
}

/// 读侧模型投影：领域聚合 + 存储并发凭据。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelRecord {
    /// 领域对象（已从存储列重建并复检不变量）。
    pub model: Model,
    /// 当前修订指针。
    pub current_revision: Option<RevisionId>,
    /// 存储并发凭据。
    pub row_version: u64,
}

/// 列表查询的轻量投影（不把 content 读进内存，§12 分页场景）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSummary {
    /// 模型身份。
    pub model_id: ModelId,
    /// 名称。
    pub name: String,
    /// 模型类型键。
    pub model_type: String,
    /// 生命周期状态文本（`DRAFT`/…/`ARCHIVED`，取自 model 词表）。
    pub status: String,
    /// 绑定 Schema 身份文本。
    pub schema_id: String,
    /// 当前修订。
    pub current_revision: Option<RevisionId>,
    /// 创建时间。
    pub created_at: Timestamp,
    /// 更新时间。
    pub updated_at: Timestamp,
    /// 修订条数（一次 JOIN 计数，供 UI 与巡检）。
    pub revision_count: u64,
}

/// 修订历史的轻量投影（§12「查询 Revision 历史」）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionMeta {
    /// 修订身份。
    pub revision_id: RevisionId,
    /// 所属模型。
    pub model_id: ModelId,
    /// 序号。
    pub revision_number: u64,
    /// 基线修订。
    pub base_revision: Option<RevisionId>,
    /// 内容摘要文本。
    pub content_digest: String,
    /// 写入状态。
    pub state: RevisionState,
    /// 变更说明。
    pub change_summary: String,
    /// 创建时间与创建主体。
    pub created: (Timestamp, ActorId),
}

/// 一致性缺陷的类别（§9.2 一致性原则的逐条可判定形态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InconsistencyKind {
    /// 元数据已 COMMITTED 但内容对象缺失（§9.2「摘要与内容一致」被破坏）。
    ContentMissing,
    /// 内容存在但重新计算的摘要与记录不符（内容被改写或写坏）。
    DigestMismatch,
    /// `models.current_revision_id` 指向不存在或非 COMMITTED 的修订。
    DanglingPointer,
    /// 存在 COMMITTED 修订但其 `base_revision` 缺失/不成立（孤立修订）。
    OrphanRevision,
}

impl InconsistencyKind {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            InconsistencyKind::ContentMissing => "CONTENT_MISSING",
            InconsistencyKind::DigestMismatch => "DIGEST_MISMATCH",
            InconsistencyKind::DanglingPointer => "DANGLING_POINTER",
            InconsistencyKind::OrphanRevision => "ORPHAN_REVISION",
        }
    }

    /// 词表，供测试断言未增删。
    pub const ALL: [InconsistencyKind; 4] = [
        InconsistencyKind::ContentMissing,
        InconsistencyKind::DigestMismatch,
        InconsistencyKind::DanglingPointer,
        InconsistencyKind::OrphanRevision,
    ];
}

/// 单条不一致检测结果（`detect_inconsistency()` 的元素）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inconsistency {
    /// 出问题的修订。
    pub revision_id: RevisionId,
    /// 所属模型。
    pub model_id: ModelId,
    /// 缺陷类别。
    pub kind: InconsistencyKind,
    /// 可操作说明（不含绝对路径与敏感信息）。
    pub detail: String,
}

/// `recover()` 的逐条结论（ADR-004 §5 三分支的落点记录）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryEntry {
    /// 被处置的修订。
    pub revision_id: RevisionId,
    /// 所属模型。
    pub model_id: ModelId,
    /// 三分支判定结果。
    pub outcome: RecoveryOutcome,
}

/// `recover()` 的汇总报告（ADR-004 §5）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecoveryReport {
    /// 幂等续提交成功的修订数。
    pub committed: usize,
    /// 判定为 FAILED 的修订数（基线不符，不得复活）。
    pub marked_failed: usize,
    /// 仍需外部恢复检查的修订数（内容缺失）。
    pub pending_recovery: usize,
    /// 逐条结论，按修订身份升序（可复现）。
    pub entries: Vec<RecoveryEntry>,
}

impl RecoveryReport {
    /// 是否一切收敛（无待恢复项）。
    pub fn is_clean(&self) -> bool {
        self.pending_recovery == 0
    }

    /// 累计一个判定结果（适配器复用，避免各处手写三分支计数）。
    pub fn record(&mut self, entry: RecoveryEntry) {
        match entry.outcome {
            RecoveryOutcome::IdempotentCommit => self.committed += 1,
            RecoveryOutcome::BaseMismatch => self.marked_failed += 1,
            RecoveryOutcome::ContentMissing => self.pending_recovery += 1,
        }
        self.entries.push(entry);
    }
}

/// Outbox 待投递事件（§5 `outbox` 表；消费者按 `event_id` 去重）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxEntry {
    /// 事件身份（去重键）。
    pub event_id: EventId,
    /// 事件类型稳定名（如 `model.revision.committed`）。
    pub event_type: String,
    /// 关联模型。
    pub model_id: ModelId,
    /// 关联修订。
    pub revision_id: RevisionId,
    /// 事件信封 JSON 文本（kernel `EventEnvelope` 的序列化形态）。
    pub payload: String,
    /// 产生时间。
    pub created_at: Timestamp,
    /// 是否已投递。
    pub delivered: bool,
}

/// 追溯关系类型（MLT-ARCH-011 §5.2 十三种关系类型）。
///
/// 阶段 1 的四种旧类型（`RequirementToModel` / `ModelToModel` / `ModelToArtifact` /
/// `RevisionToVersion`）保留为**已弃用兼容变体**，存储层读回旧值时自动映射到新类型。
/// 新代码应直接使用 ARCH-011 语义类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TraceKind {
    // ── ARCH-011 §5.2 十三种标准关系类型 ──
    /// 来源于（需求→模型、模型→模型等派生关系）。
    DerivedFrom,
    /// 细化自（模型细化、需求分解）。
    RefinedFrom,
    /// 实现（模型元素→工程实现）。
    Implements,
    /// 落地实现（抽象→具体）。
    Realizes,
    /// 映射到（模型→映射规则→原型）。
    MapsTo,
    /// 由某次生成产生（工件→生成活动）。
    GeneratedBy,
    /// 由某项验证检查（模型/工件→验证结果）。
    ValidatedBy,
    /// 由某项验证活动确认。
    VerifiedBy,
    /// 由测试覆盖。
    TestedBy,
    /// 依赖。
    DependsOn,
    /// 修改（变更→受影响资产）。
    Modifies,
    /// 替代（新版本替代旧版本）。
    Supersedes,
    /// 引用（通用引用关系）。
    References,
    // ── 阶段 1 遗留变体（已弃用，存储层兼容映射） ──
    /// 需求 → 模型（已弃用：新代码使用 `DerivedFrom`）。
    #[doc(hidden)]
    RequirementToModel,
    /// 模型 → 模型（已弃用：新代码使用 `RefinedFrom`）。
    #[doc(hidden)]
    ModelToModel,
    /// 模型 → 工件（已弃用：新代码使用 `GeneratedBy`）。
    #[doc(hidden)]
    ModelToArtifact,
    /// 修订 → 版本（已弃用：新代码使用 `References`）。
    #[doc(hidden)]
    RevisionToVersion,
}

impl TraceKind {
    /// 稳定标识串（列值，ARCH-011 §5.2 关系类型键）。
    pub fn as_str(self) -> &'static str {
        match self {
            TraceKind::DerivedFrom => "DERIVED_FROM",
            TraceKind::RefinedFrom => "REFINED_FROM",
            TraceKind::Implements => "IMPLEMENTS",
            TraceKind::Realizes => "REALIZES",
            TraceKind::MapsTo => "MAPS_TO",
            TraceKind::GeneratedBy => "GENERATED_BY",
            TraceKind::ValidatedBy => "VALIDATED_BY",
            TraceKind::VerifiedBy => "VERIFIED_BY",
            TraceKind::TestedBy => "TESTED_BY",
            TraceKind::DependsOn => "DEPENDS_ON",
            TraceKind::Modifies => "MODIFIES",
            TraceKind::Supersedes => "SUPERSEDES",
            TraceKind::References => "REFERENCES",
            // 遗留变体映射到旧存储值（只用于写回兼容；新代码不走此分支）。
            TraceKind::RequirementToModel => "REQ_MODEL",
            TraceKind::ModelToModel => "MODEL_MODEL",
            TraceKind::ModelToArtifact => "MODEL_ARTIFACT",
            TraceKind::RevisionToVersion => "REVISION_VERSION",
        }
    }

    /// 从列值还原：旧取值自动映射到新类型（迁移兼容），未知取值不得静默归类。
    pub fn from_storage(text: &str) -> RepositoryResult<Self> {
        Ok(match text {
            // ARCH-011 §5.2 十三种标准类型。
            "DERIVED_FROM" => TraceKind::DerivedFrom,
            "REFINED_FROM" => TraceKind::RefinedFrom,
            "IMPLEMENTS" => TraceKind::Implements,
            "REALIZES" => TraceKind::Realizes,
            "MAPS_TO" => TraceKind::MapsTo,
            "GENERATED_BY" => TraceKind::GeneratedBy,
            "VALIDATED_BY" => TraceKind::ValidatedBy,
            "VERIFIED_BY" => TraceKind::VerifiedBy,
            "TESTED_BY" => TraceKind::TestedBy,
            "DEPENDS_ON" => TraceKind::DependsOn,
            "MODIFIES" => TraceKind::Modifies,
            "SUPERSEDES" => TraceKind::Supersedes,
            "REFERENCES" => TraceKind::References,
            // 阶段 1 遗留存储值 → 映射到对应 ARCH-011 类型。
            "REQ_MODEL" => TraceKind::DerivedFrom,
            "MODEL_MODEL" => TraceKind::RefinedFrom,
            "MODEL_ARTIFACT" => TraceKind::GeneratedBy,
            "REVISION_VERSION" => TraceKind::References,
            other => {
                return Err(RepositoryError::integrity(
                    crate::error::AssetKind::Trace,
                    other.to_string(),
                    "未知追溯关系类型，不得静默归类",
                ));
            }
        })
    }

    /// 是否为阶段 1 遗留变体（诊断用，不应出现在新代码写入路径）。
    pub fn is_legacy(self) -> bool {
        matches!(
            self,
            TraceKind::RequirementToModel
                | TraceKind::ModelToModel
                | TraceKind::ModelToArtifact
                | TraceKind::RevisionToVersion
        )
    }

    /// 规范化：遗留变体映射到对应的 ARCH-011 标准类型。
    pub fn normalized(self) -> Self {
        match self {
            TraceKind::RequirementToModel => TraceKind::DerivedFrom,
            TraceKind::ModelToModel => TraceKind::RefinedFrom,
            TraceKind::ModelToArtifact => TraceKind::GeneratedBy,
            TraceKind::RevisionToVersion => TraceKind::References,
            other => other,
        }
    }

    /// ARCH-011 §5.2 标准关系类型词表（13 种，不含遗留变体）。
    pub const ALL: [TraceKind; 13] = [
        TraceKind::DerivedFrom,
        TraceKind::RefinedFrom,
        TraceKind::Implements,
        TraceKind::Realizes,
        TraceKind::MapsTo,
        TraceKind::GeneratedBy,
        TraceKind::ValidatedBy,
        TraceKind::VerifiedBy,
        TraceKind::TestedBy,
        TraceKind::DependsOn,
        TraceKind::Modifies,
        TraceKind::Supersedes,
        TraceKind::References,
    ];
}

/// 追溯关系状态（MLT-ARCH-011 §5.4）。
///
/// 关系失效时保留历史记录和失效原因，不直接物理删除。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TraceRelationshipStatus {
    /// 已提议（Agent Proposed 关系初始状态）。
    Proposed,
    /// 活跃（已确认的正式追踪关系）。
    Active,
    /// 已失效（因资产变更或替代关系而失效）。
    Invalidated,
    /// 已替代（被更新的关系替代）。
    Superseded,
    /// 已归档（历史保留但不再参与活跃查询）。
    Archived,
}

impl TraceRelationshipStatus {
    /// 稳定标识串（列值）。
    pub fn as_str(self) -> &'static str {
        match self {
            TraceRelationshipStatus::Proposed => "PROPOSED",
            TraceRelationshipStatus::Active => "ACTIVE",
            TraceRelationshipStatus::Invalidated => "INVALIDATED",
            TraceRelationshipStatus::Superseded => "SUPERSEDED",
            TraceRelationshipStatus::Archived => "ARCHIVED",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> RepositoryResult<Self> {
        Ok(match text {
            "PROPOSED" => TraceRelationshipStatus::Proposed,
            "ACTIVE" => TraceRelationshipStatus::Active,
            "INVALIDATED" => TraceRelationshipStatus::Invalidated,
            "SUPERSEDED" => TraceRelationshipStatus::Superseded,
            "ARCHIVED" => TraceRelationshipStatus::Archived,
            other => {
                return Err(RepositoryError::integrity(
                    crate::error::AssetKind::Trace,
                    other.to_string(),
                    "未知追溯关系状态",
                ));
            }
        })
    }

    /// 词表（5 种）。
    pub const ALL: [TraceRelationshipStatus; 5] = [
        TraceRelationshipStatus::Proposed,
        TraceRelationshipStatus::Active,
        TraceRelationshipStatus::Invalidated,
        TraceRelationshipStatus::Superseded,
        TraceRelationshipStatus::Archived,
    ];

    /// 是否参与活跃查询（`Active` 和 `Proposed` 参与，其余不参与）。
    pub fn is_active_queryable(self) -> bool {
        matches!(
            self,
            TraceRelationshipStatus::Active | TraceRelationshipStatus::Proposed
        )
    }
}

/// 追溯关系来源（MLT-ARCH-011 §5.3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TraceOrigin {
    /// 系统自动建立。
    SystemGenerated,
    /// 由正式规则推导。
    RuleDerived,
    /// Agent 提出，尚待确认。
    AgentProposed,
    /// 用户确认。
    UserConfirmed,
    /// 从外部数据导入。
    Imported,
    /// 人工创建。
    ManuallyCreated,
}

impl TraceOrigin {
    /// 稳定标识串（列值）。
    pub fn as_str(self) -> &'static str {
        match self {
            TraceOrigin::SystemGenerated => "SYSTEM_GENERATED",
            TraceOrigin::RuleDerived => "RULE_DERIVED",
            TraceOrigin::AgentProposed => "AGENT_PROPOSED",
            TraceOrigin::UserConfirmed => "USER_CONFIRMED",
            TraceOrigin::Imported => "IMPORTED",
            TraceOrigin::ManuallyCreated => "MANUALLY_CREATED",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> RepositoryResult<Self> {
        Ok(match text {
            "SYSTEM_GENERATED" => TraceOrigin::SystemGenerated,
            "RULE_DERIVED" => TraceOrigin::RuleDerived,
            "AGENT_PROPOSED" => TraceOrigin::AgentProposed,
            "USER_CONFIRMED" => TraceOrigin::UserConfirmed,
            "IMPORTED" => TraceOrigin::Imported,
            "MANUALLY_CREATED" => TraceOrigin::ManuallyCreated,
            other => {
                return Err(RepositoryError::integrity(
                    crate::error::AssetKind::Trace,
                    other.to_string(),
                    "未知追溯来源",
                ));
            }
        })
    }

    /// 词表（6 种）。
    pub const ALL: [TraceOrigin; 6] = [
        TraceOrigin::SystemGenerated,
        TraceOrigin::RuleDerived,
        TraceOrigin::AgentProposed,
        TraceOrigin::UserConfirmed,
        TraceOrigin::Imported,
        TraceOrigin::ManuallyCreated,
    ];
}

/// 单条追溯边。端点用文本身份（`RequirementId`/`ModelId`/`ArtifactId` 属不同 newtype，
/// 端口以「文本 + 类别」承载，避免为追溯引入一个 union 领域类型）。
///
/// 阶段 6 扩展（MLT-ARCH-011 §5.1）：新增关系身份、状态、来源、执行关联与版本引用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEdge {
    /// 起点身份文本。
    pub from_id: String,
    /// 终点身份文本。
    pub to_id: String,
    /// 边类型（ARCH-011 §5.2 十三种标准类型之一）。
    pub kind: TraceKind,
    /// 登记时间。
    pub created_at: Timestamp,
    /// 关系身份（全局唯一，用于失效/替代操作的定位键）。
    pub relationship_id: String,
    /// 关系状态（默认 `Active`）。
    pub status: TraceRelationshipStatus,
    /// 关系来源（默认 `SystemGenerated`）。
    pub origin: TraceOrigin,
    /// 产生该关系的执行活动（可空：手动创建的关系无执行关联）。
    pub execution_id: Option<String>,
    /// 关联的资产版本引用（可空：并非所有关系都需要版本感知）。
    pub version_ref: Option<String>,
}

/// 追溯链查询结果。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraceChain {
    /// 命中的模型身份（升序，去重）。
    pub models: Vec<String>,
    /// 命中的工件身份（升序，去重）。
    pub artifacts: Vec<String>,
}

// ===== 阶段 6 新增：Provenance 与执行类型（ARCH-011 §7.2 / §8） =====

/// 执行类型（MLT-ARCH-011 §7.2 十种执行活动分类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExecutionType {
    /// 需求分析。
    RequirementAnalysis,
    /// 模型转换。
    ModelTransformation,
    /// 模型验证。
    ModelValidation,
    /// 原型验证。
    PrototypeValidation,
    /// 工程生成。
    Generation,
    /// 同步。
    Synchronization,
    /// 构建。
    Build,
    /// 测试。
    Test,
    /// 验证。
    Verification,
    /// 交付。
    Delivery,
}

impl ExecutionType {
    /// 稳定标识串（列值）。
    pub fn as_str(self) -> &'static str {
        match self {
            ExecutionType::RequirementAnalysis => "REQUIREMENT_ANALYSIS",
            ExecutionType::ModelTransformation => "MODEL_TRANSFORMATION",
            ExecutionType::ModelValidation => "MODEL_VALIDATION",
            ExecutionType::PrototypeValidation => "PROTOTYPE_VALIDATION",
            ExecutionType::Generation => "GENERATION",
            ExecutionType::Synchronization => "SYNCHRONIZATION",
            ExecutionType::Build => "BUILD",
            ExecutionType::Test => "TEST",
            ExecutionType::Verification => "VERIFICATION",
            ExecutionType::Delivery => "DELIVERY",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> RepositoryResult<Self> {
        Ok(match text {
            "REQUIREMENT_ANALYSIS" => ExecutionType::RequirementAnalysis,
            "MODEL_TRANSFORMATION" => ExecutionType::ModelTransformation,
            "MODEL_VALIDATION" => ExecutionType::ModelValidation,
            "PROTOTYPE_VALIDATION" => ExecutionType::PrototypeValidation,
            "GENERATION" => ExecutionType::Generation,
            "SYNCHRONIZATION" => ExecutionType::Synchronization,
            "BUILD" => ExecutionType::Build,
            "TEST" => ExecutionType::Test,
            "VERIFICATION" => ExecutionType::Verification,
            "DELIVERY" => ExecutionType::Delivery,
            other => {
                return Err(RepositoryError::integrity(
                    crate::error::AssetKind::Execution,
                    other.to_string(),
                    "未知执行类型",
                ));
            }
        })
    }

    /// 词表（10 种）。
    pub const ALL: [ExecutionType; 10] = [
        ExecutionType::RequirementAnalysis,
        ExecutionType::ModelTransformation,
        ExecutionType::ModelValidation,
        ExecutionType::PrototypeValidation,
        ExecutionType::Generation,
        ExecutionType::Synchronization,
        ExecutionType::Build,
        ExecutionType::Test,
        ExecutionType::Verification,
        ExecutionType::Delivery,
    ];
}

/// 来源记录类型（MLT-ARCH-011 §8.1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProvenanceType {
    /// 派生（需求→模型、模型→模型）。
    Derived,
    /// 生成（模型→工件）。
    Generated,
    /// 转换（模型转换、映射）。
    Transformed,
    /// 映射（模型→映射规则→原型）。
    Mapped,
    /// 验证（验证活动产生的来源记录）。
    Validated,
}

impl ProvenanceType {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ProvenanceType::Derived => "DERIVED",
            ProvenanceType::Generated => "GENERATED",
            ProvenanceType::Transformed => "TRANSFORMED",
            ProvenanceType::Mapped => "MAPPED",
            ProvenanceType::Validated => "VALIDATED",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> RepositoryResult<Self> {
        Ok(match text {
            "DERIVED" => ProvenanceType::Derived,
            "GENERATED" => ProvenanceType::Generated,
            "TRANSFORMED" => ProvenanceType::Transformed,
            "MAPPED" => ProvenanceType::Mapped,
            "VALIDATED" => ProvenanceType::Validated,
            other => {
                return Err(RepositoryError::integrity(
                    crate::error::AssetKind::Trace,
                    other.to_string(),
                    "未知来源类型",
                ));
            }
        })
    }

    /// 词表（5 种）。
    pub const ALL: [ProvenanceType; 5] = [
        ProvenanceType::Derived,
        ProvenanceType::Generated,
        ProvenanceType::Transformed,
        ProvenanceType::Mapped,
        ProvenanceType::Validated,
    ];
}

/// 来源完整性状态（MLT-ARCH-011 §8.3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProvenanceCompleteness {
    /// 未追踪（无来源记录）。
    Untraced,
    /// 部分追踪（有来源但不完整）。
    PartiallyTraced,
    /// 完整追踪（所有预期来源均已记录）。
    FullyTraced,
}

impl ProvenanceCompleteness {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ProvenanceCompleteness::Untraced => "UNTRACED",
            ProvenanceCompleteness::PartiallyTraced => "PARTIALLY_TRACED",
            ProvenanceCompleteness::FullyTraced => "FULLY_TRACED",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> RepositoryResult<Self> {
        Ok(match text {
            "UNTRACED" => ProvenanceCompleteness::Untraced,
            "PARTIALLY_TRACED" => ProvenanceCompleteness::PartiallyTraced,
            "FULLY_TRACED" => ProvenanceCompleteness::FullyTraced,
            other => {
                return Err(RepositoryError::integrity(
                    crate::error::AssetKind::Trace,
                    other.to_string(),
                    "未知来源完整性状态",
                ));
            }
        })
    }

    /// 词表（3 种）。
    pub const ALL: [ProvenanceCompleteness; 3] = [
        ProvenanceCompleteness::Untraced,
        ProvenanceCompleteness::PartiallyTraced,
        ProvenanceCompleteness::FullyTraced,
    ];
}

/// 来源记录（MLT-ARCH-011 §8.1）。
///
/// 记录一个资产的形成过程与来源资产。一个工程文件可以有多个来源
/// （多来源关系：不能假设每个文件只能由一个模型元素生成）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceRecord {
    /// 来源记录身份。
    pub provenance_id: String,
    /// 目标资产引用（被记录来源的资产）。
    pub target_asset_ref: String,
    /// 来源资产引用列表（支持多来源）。
    pub source_asset_refs: Vec<String>,
    /// 产生此来源的转换/生成/映射活动引用（可空）。
    pub transformation_ref: Option<String>,
    /// 关联的执行活动（可空）。
    pub execution_id: Option<String>,
    /// 来源类型。
    pub provenance_type: ProvenanceType,
    /// 记录时间。
    pub created_at: Timestamp,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    #[test]
    fn trace_kind_round_trips_and_rejects_unknown() {
        // ARCH-011 §5.2 十三种标准关系类型全部可往返。
        for kind in TraceKind::ALL {
            assert_eq!(TraceKind::from_storage(kind.as_str()).unwrap(), kind);
        }
        assert_eq!(TraceKind::ALL.len(), 13);
        // 旧存储值自动映射到新类型（迁移兼容）。
        assert_eq!(
            TraceKind::from_storage("REQ_MODEL").unwrap(),
            TraceKind::DerivedFrom
        );
        assert_eq!(
            TraceKind::from_storage("MODEL_MODEL").unwrap(),
            TraceKind::RefinedFrom
        );
        assert_eq!(
            TraceKind::from_storage("MODEL_ARTIFACT").unwrap(),
            TraceKind::GeneratedBy
        );
        assert_eq!(
            TraceKind::from_storage("REVISION_VERSION").unwrap(),
            TraceKind::References
        );
        // 未知取值报错。
        let err = TraceKind::from_storage("REQ_TO_REQ").expect_err("未知取值必须报错");
        assert_eq!(err.as_str(), "IntegrityViolation");
        assert_eq!(err.code(), modlattice_kernel::code::RECOVERY_REQUIRED);
    }

    #[test]
    fn legacy_trace_kinds_normalize_to_arch011() {
        assert!(TraceKind::RequirementToModel.is_legacy());
        assert!(!TraceKind::DerivedFrom.is_legacy());
        assert_eq!(
            TraceKind::RequirementToModel.normalized(),
            TraceKind::DerivedFrom
        );
        assert_eq!(TraceKind::ModelToModel.normalized(), TraceKind::RefinedFrom);
        assert_eq!(
            TraceKind::ModelToArtifact.normalized(),
            TraceKind::GeneratedBy
        );
        assert_eq!(
            TraceKind::RevisionToVersion.normalized(),
            TraceKind::References
        );
    }

    #[test]
    fn relationship_status_round_trips() {
        for status in TraceRelationshipStatus::ALL {
            assert_eq!(
                TraceRelationshipStatus::from_storage(status.as_str()).unwrap(),
                status
            );
        }
        assert_eq!(TraceRelationshipStatus::ALL.len(), 5);
        assert!(TraceRelationshipStatus::Active.is_active_queryable());
        assert!(TraceRelationshipStatus::Proposed.is_active_queryable());
        assert!(!TraceRelationshipStatus::Invalidated.is_active_queryable());
        assert!(!TraceRelationshipStatus::Superseded.is_active_queryable());
        assert!(!TraceRelationshipStatus::Archived.is_active_queryable());
    }

    #[test]
    fn trace_origin_round_trips() {
        for origin in TraceOrigin::ALL {
            assert_eq!(TraceOrigin::from_storage(origin.as_str()).unwrap(), origin);
        }
        assert_eq!(TraceOrigin::ALL.len(), 6);
    }

    #[test]
    fn recovery_report_clean_means_nothing_pending() {
        let mut report = RecoveryReport::default();
        assert!(report.is_clean());
        report.pending_recovery = 1;
        assert!(!report.is_clean());
    }

    #[test]
    fn pending_revision_carries_cas_and_content_bytes() {
        // 该用例只用端口能构造的最小形状：PendingRevision 的 CAS 语义可判别。
        let base = RevisionId::new(EntityId::now_v7());
        let revision = sample_revision();
        let pending = PendingRevision::after(base, revision.clone());
        assert_eq!(pending.expected_current, Some(base));
        assert_eq!(pending.revision.revision_id(), revision.revision_id());
        assert!(
            PendingRevision::initial(revision.clone())
                .expected_current
                .is_none(),
            "首条修订的比较值必须是「指针为空」"
        );
        let bytes = pending.canonical_bytes().unwrap();
        assert_eq!(
            modlattice_kernel::ContentDigest::of_bytes(&bytes).to_hex(),
            revision.content_digest().to_hex(),
            "落内容存储的字节必须与修订摘要同源（ADR-017 canonical v1）"
        );
    }

    fn sample_revision() -> ModelRevision {
        use modlattice_kernel::{ActorId, SchemaId};
        use modlattice_model::{
            AuditStamp, ModelContent, ModelIdentity, ModelName, ModelTypeKey, SchemaReference,
            SchemaVersion,
        };

        let model_id = ModelId::new(EntityId::now_v7());
        let reference = SchemaReference::new(
            SchemaId::new(EntityId::now_v7()),
            SchemaVersion::new("1.0.0").unwrap(),
        );
        let content =
            ModelContent::new(reference, serde_json::json!({ "title": "record-probe" })).unwrap();
        let stamp = AuditStamp::new(ActorId::new(EntityId::now_v7()), Timestamp::now_utc());
        // 走 Model::revise 以复用领域侧的序号与摘要规则。
        let model = Model::establish(
            ModelIdentity::from_model_id(model_id),
            ModelName::new("record probe").unwrap(),
            ModelTypeKey::new("probe.type").unwrap(),
            content.clone(),
            stamp,
        )
        .unwrap();
        model.revise(None, "首次修订", stamp).unwrap()
    }
}
