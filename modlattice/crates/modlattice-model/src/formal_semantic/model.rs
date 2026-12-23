//! FSIR 核心语义对象（MLT-MODEL-POC-13 §3 / MDP6-01，A07）。
//!
//! 承载「模型侧形式化语义中间表示（Formal Semantic IR）」的核心本体：语义类型
//! （[`SemanticType`]）、语义实体（[`SemanticEntity`]）、语义关系（[`SemanticRelation`]）、
//! 逻辑约束（[`LogicalConstraint`]）、语义上下文（[`SemanticContext`]）与顶层聚合
//! [`FormalSemanticModel`]。
//!
//! ## 落点与零第二套（计划 §9 / MC-09 / ADR-029 第 5 条）
//!
//! 全部落在 `modlattice-model::formal_semantic` 子模块——**零新建 crate、零改 `CRATES`/
//! `deps-check` 分组/Cargo.toml members、零新增对 `modlattice-formal` 的依赖边**。本模块
//! 只定义语义对象与领域不变式，不承载执行；模型→FV 的义务产出与衔接在
//! `modlattice-runtime::capability::formal_fsir`（单向：FSIR 产出 → FV 内核消费）。
//!
//! ## 身份纪律（§3.2、§3.5；承接计划 §14 身份稳定性闸）
//!
//! [`FormalSemanticModel`] 只以 `ModelId` + `RevisionId` 引用源模型，**绝不引用可变的
//! 模型名称或文件路径**；[`SemanticEntity`] 身份用 kernel `EntityId`，不依赖显示名。
//! 摘要口径唯一：`to_value()` → `modlattice_kernel::canonical` + `ContentDigest`（ADR-017）。

use modlattice_kernel::{DomainResult, EntityId, ModelId, RevisionId};
use serde::{Deserialize, Serialize};

use crate::error::ModelFailure;

// ─────────────────────────────────────────────────────────────────────────────
// SemanticType（§3.4，九类）
// ─────────────────────────────────────────────────────────────────────────────

/// 语义类型类别（MLT-MODEL-POC-13 §3.4，9 值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum SemanticTypeKind {
    /// 原始类型（布尔、整数、字符串等）。
    Primitive,
    /// 枚举类型。
    Enumeration,
    /// 记录类型（具名字段积）。
    Record,
    /// 和类型（标签并）。
    SumType,
    /// 引用类型（指向实体）。
    Reference,
    /// 集合类型（列表/集合/映射）。
    Collection,
    /// 函数类型。
    Function,
    /// 状态类型。
    StateType,
    /// 关系类型。
    RelationType,
}

impl SemanticTypeKind {
    /// 全部取值。
    pub const ALL: [SemanticTypeKind; 9] = [
        SemanticTypeKind::Primitive,
        SemanticTypeKind::Enumeration,
        SemanticTypeKind::Record,
        SemanticTypeKind::SumType,
        SemanticTypeKind::Reference,
        SemanticTypeKind::Collection,
        SemanticTypeKind::Function,
        SemanticTypeKind::StateType,
        SemanticTypeKind::RelationType,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            SemanticTypeKind::Primitive => "PRIMITIVE",
            SemanticTypeKind::Enumeration => "ENUMERATION",
            SemanticTypeKind::Record => "RECORD",
            SemanticTypeKind::SumType => "SUM_TYPE",
            SemanticTypeKind::Reference => "REFERENCE",
            SemanticTypeKind::Collection => "COLLECTION",
            SemanticTypeKind::Function => "FUNCTION",
            SemanticTypeKind::StateType => "STATE_TYPE",
            SemanticTypeKind::RelationType => "RELATION_TYPE",
        }
    }
}

/// 语义类型定义（§3.4）。`native_type_ref` 记录其与原生模型类型的映射来源。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SemanticType {
    /// 类型身份（EntityId，不依赖名称）。
    pub type_id: EntityId,
    /// 类型类别。
    pub kind: SemanticTypeKind,
    /// 可读名（展示用，非身份来源）。
    pub name: String,
    /// 原生类型引用（来源语言/元模型的类型标识；无则为 None，须由缺口登记）。
    pub native_type_ref: Option<String>,
}

// ─────────────────────────────────────────────────────────────────────────────
// SemanticRelation（§3.6，首期十类）
// ─────────────────────────────────────────────────────────────────────────────

/// 语义关系类别（MLT-MODEL-POC-13 §3.6，首期 10 值）。
///
/// 关系类型只是形式化表达的分类，不意味着所有原生关系都能直接映射为同一逻辑关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum SemanticRelationKind {
    /// 关联。
    Association,
    /// 泛化。
    Generalization,
    /// 依赖。
    Dependency,
    /// 包含。
    Containment,
    /// 持有。
    Ownership,
    /// 引用。
    Reference,
    /// 追溯。
    Traceability,
    /// 因果。
    Causal,
    /// 时序。
    Temporal,
    /// 转换。
    Transition,
}

impl SemanticRelationKind {
    /// 全部取值。
    pub const ALL: [SemanticRelationKind; 10] = [
        SemanticRelationKind::Association,
        SemanticRelationKind::Generalization,
        SemanticRelationKind::Dependency,
        SemanticRelationKind::Containment,
        SemanticRelationKind::Ownership,
        SemanticRelationKind::Reference,
        SemanticRelationKind::Traceability,
        SemanticRelationKind::Causal,
        SemanticRelationKind::Temporal,
        SemanticRelationKind::Transition,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            SemanticRelationKind::Association => "ASSOCIATION",
            SemanticRelationKind::Generalization => "GENERALIZATION",
            SemanticRelationKind::Dependency => "DEPENDENCY",
            SemanticRelationKind::Containment => "CONTAINMENT",
            SemanticRelationKind::Ownership => "OWNERSHIP",
            SemanticRelationKind::Reference => "REFERENCE",
            SemanticRelationKind::Traceability => "TRACEABILITY",
            SemanticRelationKind::Causal => "CAUSAL",
            SemanticRelationKind::Temporal => "TEMPORAL",
            SemanticRelationKind::Transition => "TRANSITION",
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// SemanticEntity / SemanticRelation / LogicalConstraint
// ─────────────────────────────────────────────────────────────────────────────

/// 语义实体（§3.5）。身份不依赖名称；`source_element_refs` 回指原生元素以支撑反例定位。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SemanticEntity {
    /// 实体身份（EntityId）。
    pub entity_id: EntityId,
    /// 实体类型。
    pub type_id: EntityId,
    /// 属性投影（JSON 对象）。
    pub properties: serde_json::Value,
    /// 源元素引用（原生模型元素身份文本列表，用于反例回映射；可为空）。
    pub source_element_refs: Vec<String>,
}

impl SemanticEntity {
    /// 构造语义实体，校验属性为 JSON 对象（与 [`crate::ModelElement`] 同纪律）。
    pub fn new(
        entity_id: EntityId,
        type_id: EntityId,
        properties: serde_json::Value,
        source_element_refs: Vec<String>,
    ) -> DomainResult<Self> {
        if !properties.is_object() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "SemanticEntity",
                "属性集合必须是 JSON 对象，不得是数组或标量",
                "$.properties",
            ));
        }
        Ok(Self {
            entity_id,
            type_id,
            properties,
            source_element_refs,
        })
    }
}

/// 语义关系（§3.6）。连接两个语义实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SemanticRelation {
    /// 关系身份。
    pub relation_id: EntityId,
    /// 关系类别。
    pub kind: SemanticRelationKind,
    /// 源实体。
    pub from_entity: EntityId,
    /// 目标实体。
    pub to_entity: EntityId,
}

/// 逻辑约束（§4.2：前置/后置/不变量/业务规则）。
///
/// 约束必须绑定实际类型、变量域与语义上下文（§4.2 尾句），此处以 `context_id` 钉定
/// 上下文、以 `expression` 承载已解析的逻辑式文本，**不得仅保存未经解析的数学字符串**
/// ——故构造期要求 `bound_type_refs` 非空。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogicalConstraint {
    /// 约束身份。
    pub constraint_id: EntityId,
    /// 所属语义上下文。
    pub context_id: EntityId,
    /// 已绑定的类型引用（非空，§4.2）。
    pub bound_type_refs: Vec<EntityId>,
    /// 约束类别（PRE/POST/INVARIANT/RULE 的稳定文本）。
    pub constraint_kind: String,
    /// 逻辑表达式文本（已解析形态）。
    pub expression: String,
}

impl LogicalConstraint {
    /// 构造逻辑约束，校验类型绑定非空（§4.2「必须绑定实际类型」）。
    pub fn new(
        constraint_id: EntityId,
        context_id: EntityId,
        bound_type_refs: Vec<EntityId>,
        constraint_kind: impl Into<String>,
        expression: impl Into<String>,
    ) -> DomainResult<Self> {
        if bound_type_refs.is_empty() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "LogicalConstraint",
                "约束必须绑定至少一个实际类型（§4.2），不得仅存未解析字符串",
                "$.boundTypeRefs",
            ));
        }
        Ok(Self {
            constraint_id,
            context_id,
            bound_type_refs,
            constraint_kind: constraint_kind.into(),
            expression: expression.into(),
        })
    }
}

/// 语义上下文（§3.3）。形式化定义不得脱离上下文独立存在。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SemanticContext {
    /// 上下文身份。
    pub context_id: EntityId,
    /// 领域。
    pub domain: String,
    /// 系统边界。
    pub system_boundary: String,
    /// 环境。
    pub environment: String,
    /// 时间模型。
    pub time_model: String,
    /// 状态模型。
    pub state_model: String,
    /// 并发模型。
    pub concurrency_model: String,
}

/// 源模型引用（§3.2：必须含源模型 ID 与 Revision ID，禁名称/路径）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceModelReference {
    /// 源模型标识。
    pub model_id: ModelId,
    /// 钉定的源修订标识。
    pub revision_id: RevisionId,
}

// ─────────────────────────────────────────────────────────────────────────────
// FormalSemanticModel（§3.2 顶层聚合）
// ─────────────────────────────────────────────────────────────────────────────

/// 形式化语义模型：一次完整的形式化语义资产（§3.2）。
///
/// 聚合语义上下文、类型定义、实体、关系、约束、假设、抽象、映射与覆盖登记。
/// `status` 为 FSIR 自身的构建态（非执行态、非模型生命周期态），词表隔离由
/// `architecture.rs` 的跨词表断言与 `fsir` 词表锁测试共同保证。
///
/// ## 身份不依赖名称（§3.2 / 计划 §14 身份稳定性闸）
///
/// 不存在「从名称/路径构造 FSIR 身份」的入口——源引用只接受 `ModelId` + `RevisionId`。下面的
/// `compile_fail` 即锁死这一点：
///
/// ```compile_fail
/// use modlattice_model::FormalSemanticModel;
/// // 无 `from_name`：FSIR 身份不得由显示名派生（§3.2）。
/// let _ = FormalSemanticModel::from_name("订单模型");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormalSemanticModel {
    /// 形式化模型身份（EntityId，不依赖名称）。
    pub formal_model_id: EntityId,
    /// 源模型引用（含 Revision，§3.2）。
    pub source_refs: Vec<SourceModelReference>,
    /// 源基线标识（可空）。
    pub source_baseline_id: Option<String>,
    /// 语义上下文集合。
    pub contexts: Vec<SemanticContext>,
    /// 语义类型定义集合。
    pub type_definitions: Vec<SemanticType>,
    /// 语义实体集合。
    pub entities: Vec<SemanticEntity>,
    /// 语义关系集合。
    pub relations: Vec<SemanticRelation>,
    /// 逻辑约束集合。
    pub constraints: Vec<LogicalConstraint>,
    /// 形式化映射集合（§3.2 FormalizationMappings）。
    pub mappings: Vec<crate::formal_semantic::mapping::FormalizationMapping>,
    /// 语义覆盖登记（缺口显式列出，非静默补全）。
    pub gaps: Vec<crate::formal_semantic::gap::SemanticGap>,
    /// FSIR 构建态。
    pub status: FsirBuildStatus,
    /// 版本（语义版本字符串，用于增量失效判断）。
    pub version: String,
}

impl FormalSemanticModel {
    /// 新建一份形式化语义模型（自动生成随机身份，构建态默认 `Draft`）。
    #[must_use]
    pub fn new(source_refs: Vec<SourceModelReference>, version: impl Into<String>) -> Self {
        Self {
            formal_model_id: EntityId::now_v7(),
            source_refs,
            source_baseline_id: None,
            contexts: Vec::new(),
            type_definitions: Vec::new(),
            entities: Vec::new(),
            relations: Vec::new(),
            constraints: Vec::new(),
            mappings: Vec::new(),
            gaps: Vec::new(),
            status: FsirBuildStatus::Draft,
            version: version.into(),
        }
    }

    /// 是否存在未登记的语义缺口对应项（用于义务产出前的完整性自检）。
    #[must_use]
    pub fn has_gaps(&self) -> bool {
        !self.gaps.is_empty()
    }

    /// 契约文本（camelCase，进摘要与义务产出的单一口径）。
    ///
    /// # Errors
    ///
    /// 序列化失败时返回领域错误（理论上仅当含非序列化值时发生）。
    pub fn to_value(&self) -> DomainResult<serde_json::Value> {
        serde_json::to_value(self).map_err(|e| {
            ModelFailure::InvariantViolation.error("FormalSemanticModel", e.to_string())
        })
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// FsirBuildStatus（FSIR 自身构建态，独立词表）
// ─────────────────────────────────────────────────────────────────────────────

/// FSIR 构建态（描述形式化语义模型自身的成熟度，非执行态、非模型生命周期）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum FsirBuildStatus {
    /// 草稿（对象仍在收集）。
    Draft,
    /// 已装配（核心对象齐备，待校验）。
    Assembled,
    /// 已就绪（可产出义务喂 FV 内核）。
    Ready,
}

impl FsirBuildStatus {
    /// 全部取值。
    pub const ALL: [FsirBuildStatus; 3] = [
        FsirBuildStatus::Draft,
        FsirBuildStatus::Assembled,
        FsirBuildStatus::Ready,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            FsirBuildStatus::Draft => "FSIR_DRAFT",
            FsirBuildStatus::Assembled => "FSIR_ASSEMBLED",
            FsirBuildStatus::Ready => "FSIR_READY",
        }
    }
}
