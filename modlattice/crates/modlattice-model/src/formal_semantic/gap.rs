//! 语义缺口显式登记（MLT-MODEL-POC-13 §10.3 / MDP6-01）。
//!
//! 计划 §14 零静默丢弃闸要求：形式化映射任一环节未能表达的语义**必须显式登记为缺口**，
//! 不得以默认值或推测静默补全（§10.3）。[`SemanticGap`] 即该登记的类型载体；
//! [`FormalSemanticModel`](super::model::FormalSemanticModel) 聚合 `gaps` 字段承载它们。

use modlattice_kernel::EntityId;
use serde::{Deserialize, Serialize};

/// 语义缺口成因（MLT-MODEL-POC-13 §10.3，六类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GapCause {
    /// 源语言特性超出目标形式化表达能力。
    LanguageExpressiveness,
    /// 源模型信息不足（缺类型/约束/边界）。
    InsufficientSourceInfo,
    /// 需要抽象/近似才能表达。
    AbstractionRequired,
    /// 语义本身存在歧义，无法唯一确定。
    SemanticAmbiguity,
    /// 明确不在本次形式化范围内。
    OutOfScope,
    /// 后端工具能力限制（如 TLA+ 缺环境）。
    BackendLimitation,
}

impl GapCause {
    /// 全部取值。
    pub const ALL: [GapCause; 6] = [
        GapCause::LanguageExpressiveness,
        GapCause::InsufficientSourceInfo,
        GapCause::AbstractionRequired,
        GapCause::SemanticAmbiguity,
        GapCause::OutOfScope,
        GapCause::BackendLimitation,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            GapCause::LanguageExpressiveness => "LANGUAGE_EXPRESSIVENESS",
            GapCause::InsufficientSourceInfo => "INSUFFICIENT_SOURCE_INFO",
            GapCause::AbstractionRequired => "ABSTRACTION_REQUIRED",
            GapCause::SemanticAmbiguity => "SEMANTIC_AMBIGUITY",
            GapCause::OutOfScope => "OUT_OF_SCOPE",
            GapCause::BackendLimitation => "BACKEND_LIMITATION",
        }
    }
}

/// 一条语义缺口记录（§10.3）。
///
/// 每条缺口必须可追溯到受影响语义类别与成因，且不得为空描述——这是「显式登记而非
/// 静默补全」判据（MDP6-01）的类型层落地。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SemanticGap {
    /// 缺口身份。
    pub gap_id: EntityId,
    /// 受影响的语义类别标识（对齐 [`SemanticCoverage`](super::coverage::SemanticCoverage) 类别）。
    pub affected_category: String,
    /// 缺口成因。
    pub cause: GapCause,
    /// 缺口说明（非空）。
    pub description: String,
    /// 关联的源元素引用（可空，用于反例/追溯定位）。
    pub source_element_refs: Vec<String>,
}

impl SemanticGap {
    /// 新建一条缺口登记。空描述视为无效（不得以空占位冒充登记）。
    #[must_use]
    pub fn new(
        affected_category: impl Into<String>,
        cause: GapCause,
        description: impl Into<String>,
        source_element_refs: Vec<String>,
    ) -> Option<Self> {
        let description = description.into();
        if description.trim().is_empty() {
            return None;
        }
        Some(Self {
            gap_id: EntityId::now_v7(),
            affected_category: affected_category.into(),
            cause,
            description,
            source_element_refs,
        })
    }
}
