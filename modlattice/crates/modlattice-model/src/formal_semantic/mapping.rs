//! 形式化映射与映射状态词表（MLT-MODEL-POC-13 §5.2、§5.3、§5.4 / MDP6-02）。
//!
//! [`FormalizationMapping`] 描述「原生模型元素类型 → FSIR 语义类型」的一条形式化对应，
//! 携带源语言、元模型版本、前后条件、假设/抽象引用、覆盖策略、保真度、版本与状态。
//! 它是 FSIR → FV 义务产出的**追溯锚点**：反例回映射（Step G）与追溯落边（VALIDATED/ACTIVE）
//! 都以本类型的源元素引用为入口。
//!
//! ## 词表避让（计划 §9 门禁红线）
//!
//! [`MappingStatus`] 取自 POC-13 §5.4 九态。其中 `REJECTED` 与 `modlattice-capability` 的
//! 执行态 `REJECTED` 字面量**同名**，会被 `architecture.rs` 的
//! `lifecycle_and_execution_vocabularies_stay_disjoint`（对 modlattice-model 全部源码扫描
//! 禁现 11 个执行态带引号字面量）判越界。故此处以 `MAP_REJECTED` 前缀避让，其余八态不碰撞。

use modlattice_kernel::EntityId;
use serde::{Deserialize, Serialize};

use crate::formal_semantic::coverage::FormalizationFidelity;

// ─────────────────────────────────────────────────────────────────────────────
// MappingStatus（§5.4，九态，REJECTED→MAP_REJECTED 避让执行态）
// ─────────────────────────────────────────────────────────────────────────────

/// 形式化映射状态（MLT-MODEL-POC-13 §5.4，9 值）。
///
/// Agent 生成的映射默认 [`Proposed`](MappingStatus::Proposed)；未经校验和批准，不得直接
/// 成为正式形式化映射（§5.4 尾两句）。[`Active`](MappingStatus::Active) 与
/// [`Validated`](MappingStatus::Validated) 是可落追溯边（`TraceKind::ValidatedBy`）的态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum MappingStatus {
    /// 已提出（Agent 默认态，未校验）。
    Proposed,
    /// 已校验（工具或人工确认映射正确）。
    Validated,
    /// 生效中（当前采用的正式映射）。
    Active,
    /// 部分成立（覆盖不完整或存在已知缺口）。
    Partial,
    /// 需复核（语义漂移或依赖变更触发复审）。
    NeedsReview,
    /// 无效（不满足前置条件或已损坏）。
    Invalid,
    /// 过期（源元模型版本已前进）。
    Stale,
    /// 被否决（评审驳回）。序列化为 `MAP_REJECTED` 以避让执行态 `REJECTED`。
    #[serde(rename = "MAP_REJECTED")]
    Rejected,
    /// 已被取代（存在更新版本的映射）。
    Superseded,
}

impl MappingStatus {
    /// 全部取值。
    pub const ALL: [MappingStatus; 9] = [
        MappingStatus::Proposed,
        MappingStatus::Validated,
        MappingStatus::Active,
        MappingStatus::Partial,
        MappingStatus::NeedsReview,
        MappingStatus::Invalid,
        MappingStatus::Stale,
        MappingStatus::Rejected,
        MappingStatus::Superseded,
    ];

    /// 稳定文本（进契约与摘要，`Rejected` 返回 `MAP_REJECTED`）。
    pub fn as_str(self) -> &'static str {
        match self {
            MappingStatus::Proposed => "PROPOSED",
            MappingStatus::Validated => "VALIDATED",
            MappingStatus::Active => "ACTIVE",
            MappingStatus::Partial => "PARTIAL",
            MappingStatus::NeedsReview => "NEEDS_REVIEW",
            MappingStatus::Invalid => "INVALID",
            MappingStatus::Stale => "STALE",
            MappingStatus::Rejected => "MAP_REJECTED",
            MappingStatus::Superseded => "SUPERSEDED",
        }
    }

    /// 是否为可落追溯边的成熟态（VALIDATED / ACTIVE）。
    #[must_use]
    pub fn is_traceable(self) -> bool {
        matches!(self, MappingStatus::Validated | MappingStatus::Active)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// CoveragePolicy（§5.2 CoveragePolicy）
// ─────────────────────────────────────────────────────────────────────────────

/// 覆盖策略（§5.2 字段）。声明本映射「至少要把语义覆盖到什么程度」才可交付。
///
/// 与 [`FormalizationFidelity`]（实际达到的保真度）配对使用：策略是要求，保真度是结果，
/// 二者不等同。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum CoveragePolicy {
    /// 仅要求来源可追溯（对应 F1 下限）。
    TraceabilityOnly,
    /// 要求结构与类型映射到位（对应 F2 下限）。
    StructuralRequired,
    /// 要求逻辑语义映射到位（对应 F3 下限）。
    LogicalRequired,
    /// 要求行为语义映射到位（对应 F4 下限）。
    BehavioralRequired,
}

impl CoveragePolicy {
    /// 全部取值。
    pub const ALL: [CoveragePolicy; 4] = [
        CoveragePolicy::TraceabilityOnly,
        CoveragePolicy::StructuralRequired,
        CoveragePolicy::LogicalRequired,
        CoveragePolicy::BehavioralRequired,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            CoveragePolicy::TraceabilityOnly => "TRACEABILITY_ONLY",
            CoveragePolicy::StructuralRequired => "STRUCTURAL_REQUIRED",
            CoveragePolicy::LogicalRequired => "LOGICAL_REQUIRED",
            CoveragePolicy::BehavioralRequired => "BEHAVIORAL_REQUIRED",
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// FormalizationMapping（§5.2）
// ─────────────────────────────────────────────────────────────────────────────

/// 一条形式化映射（MLT-MODEL-POC-13 §5.2）。
///
/// 身份用 kernel [`EntityId`]（`mapping_id`），不以源语言名/元素名作身份来源。
/// `source_element_refs` 承载回指原生模型元素的身份文本，供反例回映射（Step G）与追溯落边
/// 使用；构造期校验源语言与版本非空（§5.3 规则 1、2）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormalizationMapping {
    /// 映射身份。
    pub mapping_id: EntityId,
    /// 源语言标识（非空）。
    pub source_language: String,
    /// 源元模型版本（非空，§5.3 规则 2）。
    pub source_metamodel_version: String,
    /// 源元素类型（§5.2 SourceElementTypes）。
    pub source_element_types: Vec<String>,
    /// 目标语义类型引用（指向 [`SemanticType`](super::model::SemanticType) 的 EntityId）。
    pub target_semantic_types: Vec<EntityId>,
    /// 转换规则文本（§5.3 规则 4）。
    pub transformation_rules: Vec<String>,
    /// 前置条件（§5.3 规则 5）。
    pub preconditions: Vec<String>,
    /// 后置条件（§5.3 规则 6）。
    pub postconditions: Vec<String>,
    /// 依赖的假设引用。
    pub assumption_refs: Vec<EntityId>,
    /// 依赖的抽象引用。
    pub abstraction_refs: Vec<EntityId>,
    /// 回指的源元素身份（反例定位/追溯锚点）。
    pub source_element_refs: Vec<String>,
    /// 覆盖策略（要求）。
    pub coverage_policy: CoveragePolicy,
    /// 实际达到的保真度（结果，与覆盖分离度量）。
    pub fidelity: FormalizationFidelity,
    /// 版本（用于增量失效判断，§5.2 Version）。
    pub version: String,
    /// 映射状态（默认 [`Proposed`](MappingStatus::Proposed)）。
    pub status: MappingStatus,
}

impl FormalizationMapping {
    /// 新建一条映射（状态默认 `Proposed`）。校验源语言与元模型版本非空（§5.3）。
    ///
    /// 保真度默认 [`F1`](FormalizationFidelity::F1)——仅建立来源追踪，与「Agent 生成默认
    /// PROPOSED、未经校验不得成为正式映射」的纪律一致。
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        source_language: impl Into<String>,
        source_metamodel_version: impl Into<String>,
        source_element_types: Vec<String>,
        target_semantic_types: Vec<EntityId>,
        source_element_refs: Vec<String>,
        coverage_policy: CoveragePolicy,
        version: impl Into<String>,
    ) -> Option<Self> {
        let source_language = source_language.into();
        let source_metamodel_version = source_metamodel_version.into();
        let version = version.into();
        if source_language.trim().is_empty()
            || source_metamodel_version.trim().is_empty()
            || version.trim().is_empty()
        {
            return None;
        }
        Some(Self {
            mapping_id: EntityId::now_v7(),
            source_language,
            source_metamodel_version,
            source_element_types,
            target_semantic_types,
            transformation_rules: Vec::new(),
            preconditions: Vec::new(),
            postconditions: Vec::new(),
            assumption_refs: Vec::new(),
            abstraction_refs: Vec::new(),
            source_element_refs,
            coverage_policy,
            fidelity: FormalizationFidelity::F1,
            version,
            status: MappingStatus::Proposed,
        })
    }

    /// 是否已达「正式映射」门槛（非 Proposed 且非负向态），用于义务产出的准入过滤。
    #[must_use]
    pub fn is_formal(&self) -> bool {
        matches!(
            self.status,
            MappingStatus::Validated | MappingStatus::Active | MappingStatus::Partial
        )
    }
}
