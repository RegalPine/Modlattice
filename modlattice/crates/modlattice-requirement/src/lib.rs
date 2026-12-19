//! # modlattice-requirement
//!
//! Requirement 领域对象与领域规则层（MLT-05-03 / MLT-02-02 §5.1 / MLT-04-02 §5~§8）。
//!
//! ## 职责
//!
//! 定义结构化 Requirement 的**领域对象与不变式**：身份、生命周期、Actor / Context /
//! Trigger / Preconditions / Behavior / Postconditions / Constraints / AcceptanceCriteria /
//! Traceability 十二段结构（MLT-05-03 §2.1），并保证以下纪律在类型层与构造期成立：
//!
//! 1. **Requirement 生命周期七态由 MLT-02-02 §5.1 权威给出**：
//!    `Imported → Analyzing → Draft → InReview → Confirmed → Superseded/Archived`；
//!    InReview 可退回 Draft。状态转换必须经领域操作，不得由外部字段赋值绕过。
//! 2. **业务身份与模型资产身份分离**：`RequirementId` 是需求业务身份（kernel 单点定义，
//!    ADR-002 已锁），与承载它的 `ModelId` 独立；二者不得互相替代。
//! 3. **数值约束六字段齐**：`NumericConstraint` 的 value/unit/operator/applicability/
//!    testEnvironment/measurementMethod 缺一即构造失败（MLT-05-03 §7.3）。
//! 4. **验收状态 WAIVED 必带授权记录**：`WaiverRecord` 的 reason + authorizedBy 必填
//!    （MLT-05-03 §11.3）。
//! 5. **条件表达式递归结构**：AND / OR / NOT / ATOMIC 四类，`children` 与 `predicate`
//!    互斥，`NOT` 必须恰有一个子节点（MLT-05-03 §5.4）。
//! 6. **追溯至少一条来源引用**：`sourceReferences.len() ≥ 1`（MLT-05-03 §3.2 属性必需）。
//!
//! ## 词表隔离纪律
//!
//! Requirement 生命周期七态（本 crate）与 MLT-IMPL-04 §12 Model 六态、MLT-ARCH-014 §8.1
//! 执行十一态**是三套独立词表**，不得混用。交叉断言在
//! `modlattice-runtime/tests/architecture.rs::requirement_vocabulary_stays_within_layer`
//! 集中校验，本 crate 不引用 execution/model 状态枚举。
//!
//! ## 非职责
//!
//! 1. **不定义 Schema 契约文档结构**：契约文本走 `modlattice-schema`（ADR-018），本 crate
//!    只暴露可反序列化的值对象与聚合根。
//! 2. **不做 Capability 装配**：应用服务归 `modlattice-application`，装配归
//!    `modlattice-runtime`（ADR-005 应用服务是唯一能力入口，本 crate 不做 Handler）。
//! 3. **不定义错误码**：错误分类与稳定码复用 `modlattice_kernel::error`（ADR-002）；
//!    本 crate 的 [`RequirementFailure`] 只做「错误构造点 + 语境化消息」的封装。
//! 4. **不做持久化**：Requirement 资产以 `Model + ModelRevision + ModelContent` 承载
//!    （F5 已 VERIFIED），本 crate 不建独立表也不引入 Repository 端口。
//!
//! ## 模块地图
//!
//! | 模块 | 权威条款 | 内容 |
//! |---|---|---|
//! | [`status`] | MLT-02-02 §5.1 | [`RequirementStatus`] 七态转换表 |
//! | [`classification`] | MLT-05-02 §6.1 | [`RequirementCategory`] 九类主分类 + 辅助标签 |
//! | [`actor`] | MLT-05-03 §4.1 | [`ActorKind`] 六值 + [`Actor`] 值对象 |
//! | [`condition`] | MLT-05-03 §5 | [`ConditionExpression`] 递归结构（AND/OR/NOT/ATOMIC） |
//! | [`constraint`] | MLT-05-03 §7 | [`ConstraintKind`] 六值 + [`NumericConstraint`] + [`Constraint`] |
//! | [`acceptance`] | MLT-05-03 §8/§11 | [`AcceptanceCriterion`] + [`GivenWhenThen`] + [`AcceptanceStatus`] 五值 + [`VerificationMethod`] 四值 + [`WaiverRecord`] |
//! | [`statement`] | MLT-05-03 §3.1 | [`RequirementStatement`] 规范化陈述 |
//! | [`behavior`] | MLT-05-03 §6 | [`Behavior`] + [`ExpectedOutcome`] |
//! | [`traceability`] | MLT-05-03 §3.2 / §11.2 | [`Traceability`]（sourceReferences + evidenceRefs） |
//! | [`spec`] | MLT-05-03 §2.1 | [`RequirementSpec`] 聚合根（12 段结构） |
//! | [`error`] | ADR-002 | [`RequirementFailure`] 构造点封装 |
//!
//! ## 三条贯穿全 crate 的纪律
//!
//! 1. **身份只有一个来源**：`RequirementId` 由 kernel 单点定义（ADR-002），本 crate 只再导出，
//!    不建第二个 newtype。
//! 2. **值对象一律拒绝未定义字段**：serde 侧 `deny_unknown_fields`，避免契约文本漂移被静默吸收。
//! 3. **状态迁移只在类型层暴露合法目标**：任何 setter 都不存在，转换必须经
//!    [`RequirementStatus::transition_to`]；非法目标返回 kernel `Conflict / INVALID_STATE`。

// 领域值对象的 `new()` / `parse()` / `as_str()` / `ALL` 等方法遵循同一命名模式（镜像
// `modlattice-model::lifecycle::ModelStatus` 风格），逐条写 doc 属重复噪声；故本 crate
// 在模块层统一 allow。对外 API 的语义约束集中在每个类型的 struct-level doc 与 lib.rs
// 顶部模块地图，不在每个 fn 上重复。
#![allow(missing_docs)]

pub mod acceptance;
pub mod actor;
pub mod analysis;
pub mod behavior;
pub mod clarification;
pub mod classification;
pub mod condition;
pub mod constraint;
pub mod error;
pub mod extraction;
pub mod mapping;
pub mod source;
pub mod spec;
pub mod statement;
pub mod status;
pub mod traceability;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-requirement";

/// `requirement.spec` 契约的 Schema JSON（以 `include_str!` 直接嵌入，保证与 crate
/// 同演进）。runtime 装配时传给 `modlattice_schema::SchemaLoader::load_json_text`，
/// 与 `taskflow/src/schemas.rs` 的 `PROJECT_SCHEMA_TEXT` / `TASK_SCHEMA_TEXT` 同模式。
pub const REQUIREMENT_SCHEMA_TEXT: &str = include_str!("../schemas/requirement.schema.json");

// ---------------------------------------------------------------------------
// 公共 API 显式收口（MLT-IMPL-02 §15）：模块内部项不默认成为 API。
// ---------------------------------------------------------------------------

pub use acceptance::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, GivenWhenThen, VerificationMethod,
    WaiverRecord,
};
pub use actor::{Actor, ActorKind};
pub use analysis::{
    VAGUE_TERMS, detect_all, detect_ambiguity, detect_completeness, detect_conflict,
    detect_verifiability,
};
pub use behavior::{Behavior, ExpectedOutcome};
pub use clarification::{
    AnalysisDimension, ClarificationId, ClarificationItem, ClarificationSeverity,
    ClarificationStatus, DecisionOption, DecisionRecord, Finding,
};
pub use classification::{AssistTag, RequirementCategory};
pub use condition::{AtomicPredicate, ConditionExpression, ConditionKind};
pub use constraint::{Comparator, Constraint, ConstraintKind, NumericConstraint};
pub use error::RequirementFailure;
pub use extraction::{
    ACTION_VERBS, ExtractionReport, RejectReason, RequirementDraft, extract_all, extract_one,
    to_spec_input,
};
pub use mapping::{
    BusinessObjectSkeleton, DataContractField, DomainEventSkeleton, DomainModelSkeleton,
    MappingOutcome, VerificationContract, map_requirement, map_requirements,
};
pub use source::{
    CsvParser, DocumentParser, LlmParserStub, MarkdownParser, PlainTextParser, RawRequirement,
    SourceId, SourceKind, SourceLocator, dedup_by_digest,
};
pub use spec::{RequirementSpec, RequirementSpecBuilder};
pub use statement::RequirementStatement;
pub use status::RequirementStatus;
pub use traceability::Traceability;

// kernel 身份与值对象的便利性再导出：这些类型的**定义**仍在 kernel（ADR-002 要求身份体系
// 单点定义），此处只是让上层不必为取一个 RequirementId 而额外依赖 kernel。
pub use modlattice_kernel::{EntityId, ModelId, RequirementId, Timestamp};
