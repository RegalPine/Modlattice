//! # modlattice-model
//!
//! 模型资产层（MLT-IMPL-04 / MLT-ARCH-003）。`Model` 的身份、层级、内容、修订、
//! 版本、基线与生命周期在此定义。
//!
//! ## 职责
//!
//! 定义模型资产（Model）的**身份、层级、内容、修订、版本、基线与生命周期**，并保证
//! 七条领域规则在类型层与构造期成立：身份与可读文本分离、修订不可原地改、版本必须
//! 钉定到确定修订、基线成员不可静默改集、引用不得指向「最新」、内容可规范化摘要、
//! 状态只能由领域操作改变（MLT-IMPL-04 §16）。
//!
//! ## 模块地图（对 MLT-IMPL-04 §14）
//!
//! | 模块 | §14 / §N | 内容 |
//! |---|---|---|
//! | [`identity`] | §4 | [`ModelIdentity`]：只有身份、没有名称入口 |
//! | [`entity`] | §3、§5 | [`Model`] 聚合 + [`ModelMetadata`] / [`ModelName`] / [`Slug`] |
//! | [`content`] | §7 | [`ModelContent`] + [`SchemaReference`]（版本必填） |
//! | [`element`] | MLT-04-02 §5.4 | [`ElementId`] / [`ModelElement`] / [`ModelRelationship`] / [`ModelDocument`] |
//! | [`model_type`] | §6 | [`ModelTypeKey`] / [`ModelTypeRegistry`]（类型≠层级） |
//! | [`revision`] | §8 | [`ModelRevision`]（创建后不可原地改） |
//! | [`version`] | §9 | [`ModelVersion`] / [`VersionLabel`]（必须引用确定修订） |
//! | [`baseline`] | §10 | [`ModelBaseline`] / [`BaselineMember`]（成员集合不可静默改） |
//! | [`mod@reference`] | §13 | [`ModelReference`] + [`ModelAssociations`]（钉定，无「最新」） |
//! | [`lifecycle`] | §12 | [`ModelStatus`] 六态转换表 |
//! | [`layer`] | §6 | [`ModelLayer`] 四层级（Project Instance 不入层级） |
//! | [`language`] | MLT-MODEL-02 / IMPL-05 | [`LanguageId`] / [`MetamodelRegistry`] / 语言 Adapter 契约（MDP3-04、MDP4-*） |
//! | [`mapping`] | MLT-MODEL-04 | [`MappingDefinition`] / [`MappingKind`] / [`MappingRule`] / [`DecisionRecord`]（MDP5-*） |
//! | [`consistency`] | MLT-MODEL-07 | [`ConsistencyLayer`] / [`ConsistencyRuleKind`] / [`ConsistencyReport`]（MDP5-*） |
//! | [`formal_semantic`] | MLT-MODEL-POC-13 | [`FormalSemanticModel`] / [`FormalizationMapping`] / [`SemanticCoverage`] / [`TrustLevel`]（MDP6-*） |
//! | [`formal_semantic`] | MLT-MODEL-POC-16/17 | [`ReproductionGrade`] / [`ChangeClass`] / [`InvalidationDecision`] / [`ConsistencyCacheKey`]（MDP7-*） |
//! | [`error`] | §14 | [`ModelFailure`]：错误配对复用 kernel 词表，不新增码 |
//!
//! ## 三条贯穿全 crate 的纪律
//!
//! 1. **身份与可读文本分离**：`ModelId` / `ElementId` 由分配或内容派生得到，`name`/`slug`/
//!    路径/自增主键都不是身份来源（§4.1、§4.2；编译期证据是 [`ModelIdentity`] 与
//!    [`ModelRevision`] 上的 `compile_fail` 文档测试）。
//! 2. **摘要只有一个口径**：一律走 `modlattice_kernel::canonical`（ADR-017），本 crate 不
//!    实现第二套序列化器，因此「规范化序列化确定性」继承 F2 的属性测试与金标锁定。
//! 3. **Revision / Version / Baseline 是三张表而不是一个字段**（§11）：三个类型各自有身份、
//!    各自有不可变性规则，互相之间只以 ID 引用。
//!
//! ## 非职责
//!
//! 不依赖 SQLite、REST、MCP（MLT-IMPL-02 §5.2），由 `scripts/deps-check.py` 与
//! `crates/modlattice-runtime/tests/architecture.rs` 双向强制；不定义错误分类（复用 kernel）；
//! 不做 Schema 校验（归 modlattice-schema，ADR-018）；不定义执行状态（归 modlattice-capability，
//! 生命周期词表与执行词表不得混用，见 `architecture.rs` 的跨词表断言）。
//!
//! ## 序列化文本的两套约定（刻意区分）
//!
//! `Serialize`/`Deserialize` 形态是本 crate 与仓储之间的**结构镜像**（字段名跟随 Rust 命名，
//! 未知字段一律拒绝）；`to_value()` 产出的是**对外契约文本**（camelCase 固定键，进内容摘要与
//! Evidence）。两者不互换：摘要输入只认 `to_value()` 的形状。

pub mod baseline;
pub mod consistency;
pub mod content;
pub mod element;
pub mod entity;
pub mod error;
pub mod formal_semantic;
pub mod identity;
pub mod language;
pub mod layer;
pub mod lifecycle;
pub mod mapping;
pub mod model_type;
mod naming;
pub mod reference;
pub mod revision;
pub mod version;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-model";

// 公共 API 显式收口（MLT-IMPL-02 §15）：模块内部项不默认成为 API。
pub use baseline::{BaselineMember, ModelBaseline};
pub use consistency::{
    ConsistencyFinding, ConsistencyLayer, ConsistencyReport, ConsistencyRuleKind, ConsistencyScope,
    ConsistencySeverity, ConsistencyStatus,
};
pub use content::{
    ContentDigest, MediaType, ModelContent, NativeContentReference, SchemaReference, SchemaVersion,
};
pub use element::ELEMENT_NAMESPACE;
pub use element::{
    ElementId, ElementKind, IdentityMapping, IdentityOrigin, ModelDocument, ModelElement,
    ModelRelationship, NativeElementIdentity, RelationshipKind,
};
pub use entity::{AuditStamp, Model, ModelMetadata, ModelMetadataBuilder, ModelName, Slug};
pub use error::ModelFailure;
pub use formal_semantic::{
    Abstraction, Assumption, AssumptionStatus, BackendCapabilityMatrix, BackendSupport,
    CategoryCoverage, ChangeClass, ConsistencyCacheKey, ConsistencyCacheKeyError,
    ConsistencyCacheKeyInput, CoverageAssessment, CoveragePolicy, DiagnosticVerdict, EngineVerdict,
    EvidenceAssessment, FailureFacts, FormalSemanticModel, FormalizationDiagnosis,
    FormalizationFailureClass, FormalizationFidelity, FormalizationMapping, FsirBackend,
    FsirBuildStatus, GapCause, InvalidationDecision, LogicalConstraint, MappingStatus, ProofStatus,
    ReproductionGrade, SemanticContext, SemanticCoverage, SemanticEntity, SemanticGap,
    SemanticRelation, SemanticRelationKind, SemanticType, SemanticTypeKind, SourceModelReference,
    TrustAssessment, TrustEvidence, TrustLevel,
};
pub use formal_semantic::{
    MAX_IMPACT_REFS, MAX_RELATIONS_CHECK, assess, assess_reproduction, classify,
    impact_refs_truncated, invalidation_rule, locate_source_element,
};
pub use identity::ModelIdentity;
pub use language::roundtrip::{compare_documents, native_preservation_holds};
pub use language::{
    AdapterContext, AdapterDescriptor, AdapterDiagnostic, AdapterError, AdapterFailure,
    AdapterRegistry, AdapterResolver, BpmnAdapter, C4Adapter, DiagnosticCode, DiagnosticSet,
    DiagnosticSeverity, Fidelity, FidelityReport, FormatTag, LanguageAdapter, LanguageId,
    MetamodelDefinition, MetamodelId, MetamodelReference, MetamodelRegistry, MetamodelVersion,
    NativeTypeReference, ParseCompleteness, ParseOutcome, ResolvedAdapter, RoundTripDiff,
    RoundTripKind, SemanticLoss, SourceLocation, UmlAdapter,
};
pub use layer::ModelLayer;
pub use lifecycle::ModelStatus;
pub use mapping::{
    AdjudicationOption, DecisionRecord, MappingConflictKind, MappingDefinition, MappingDirection,
    MappingKind, MappingRule, RuleStatus,
};
pub use model_type::{ModelTypeDefinition, ModelTypeKey, ModelTypeRegistry};
pub use reference::{
    AssociationKind, ModelAssociation, ModelAssociations, ModelReference, PinnedTarget,
    RequirementAssociation,
};
pub use revision::{ModelRevision, RevisionRestore};
pub use version::{ModelVersion, VersionLabel, VersionRestore};

// kernel 身份与值对象的便利性再导出：这些类型的**定义**仍在 kernel（ADR-002 要求身份体系
// 单点定义），此处只是让上层不必为取一个 ModelId 而额外依赖 kernel。
pub use modlattice_kernel::{
    ActorId, BaselineId, EntityId, ModelId, RequirementId, RevisionId, RevisionNumber, SchemaId,
    Timestamp, VersionId,
};
