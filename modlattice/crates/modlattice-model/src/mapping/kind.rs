//! 映射种类与方向（MLT-MODEL-04 §4.2、§4.3）。
//!
//! [`MappingKind`] 回答「这条映射属于哪类语义关系」，共 8 值，词表锁死（§4.2）；
//! [`MappingDirection`] 回答「映射沿哪个方向流动」，共 5 值（§4.3）。
//!
//! 双向映射不意味着两个方向能够无损互逆——必须分别定义规则与保真度（§4.3 尾句）。

use serde::{Deserialize, Serialize};

// ─────────────────────────────────────────────────────────────────────────────
// MappingKind
// ─────────────────────────────────────────────────────────────────────────────

/// 映射种类（MLT-MODEL-04 §4.2，8 值词表锁死，不得擅自增删）。
///
/// 注意与生成轨道的边界：本枚举不含「生成」语义。`TraceKind::GeneratedBy`（工件→生成
/// 活动）属生成轨道而非映射轨道（MLT-MODEL-04 §2.4 映射与 Generation 的边界）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum MappingKind {
    /// 身份映射：原生标识↔统一身份的对齐。
    Identity,
    /// 追溯映射：跨模型的可追踪关系声明。
    Traceability,
    /// 语义映射：不同语言对同一业务概念的等价声明。
    Semantic,
    /// 结构映射：层级/组合/分解的结构对应。
    Structural,
    /// 行为映射：流程/状态机/活动之间的行为对应。
    Behavioral,
    /// 细化映射：抽象→具体的层次关系。
    Refinement,
    /// 投影映射：完整模型→视图/切片的有向映射。
    Projection,
    /// 变换映射：模型→模型的整体结构变换。
    Transformation,
}

impl MappingKind {
    /// 全部取值（转换表与测试遍历用）。
    pub const ALL: [MappingKind; 8] = [
        MappingKind::Identity,
        MappingKind::Traceability,
        MappingKind::Semantic,
        MappingKind::Structural,
        MappingKind::Behavioral,
        MappingKind::Refinement,
        MappingKind::Projection,
        MappingKind::Transformation,
    ];

    /// 稳定文本（进契约与摘要，避免依赖 Debug 形态）。
    pub fn as_str(self) -> &'static str {
        match self {
            MappingKind::Identity => "IDENTITY",
            MappingKind::Traceability => "TRACEABILITY",
            MappingKind::Semantic => "SEMANTIC",
            MappingKind::Structural => "STRUCTURAL",
            MappingKind::Behavioral => "BEHAVIORAL",
            MappingKind::Refinement => "REFINEMENT",
            MappingKind::Projection => "PROJECTION",
            MappingKind::Transformation => "TRANSFORMATION",
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// MappingDirection
// ─────────────────────────────────────────────────────────────────────────────

/// 映射方向（MLT-MODEL-04 §4.3，5 值词表锁死）。
///
/// 双向映射（[`Bidirectional`](MappingDirection::Bidirectional)）不意味着两个方向无损
/// 互逆——每个方向必须分别定义规则与保真度。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum MappingDirection {
    /// 源→目标（单向）。
    SourceToTarget,
    /// 目标→源（反向查询/逆向映射）。
    TargetToSource,
    /// 双向（两个方向各自有规则）。
    Bidirectional,
    /// 多源→一目标（汇聚）。
    MultiSourceToOne,
    /// 一源→多目标（分发）。
    OneToMultiTarget,
}

impl MappingDirection {
    /// 全部取值。
    pub const ALL: [MappingDirection; 5] = [
        MappingDirection::SourceToTarget,
        MappingDirection::TargetToSource,
        MappingDirection::Bidirectional,
        MappingDirection::MultiSourceToOne,
        MappingDirection::OneToMultiTarget,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            MappingDirection::SourceToTarget => "SOURCE_TO_TARGET",
            MappingDirection::TargetToSource => "TARGET_TO_SOURCE",
            MappingDirection::Bidirectional => "BIDIRECTIONAL",
            MappingDirection::MultiSourceToOne => "MULTI_SOURCE_TO_ONE",
            MappingDirection::OneToMultiTarget => "ONE_TO_MULTI_TARGET",
        }
    }

    /// 是否包含正向（源→目标）语义。
    pub fn has_forward(self) -> bool {
        matches!(
            self,
            MappingDirection::SourceToTarget
                | MappingDirection::Bidirectional
                | MappingDirection::MultiSourceToOne
                | MappingDirection::OneToMultiTarget
        )
    }

    /// 是否包含反向（目标→源）语义。
    pub fn has_backward(self) -> bool {
        matches!(
            self,
            MappingDirection::TargetToSource | MappingDirection::Bidirectional
        )
    }
}
