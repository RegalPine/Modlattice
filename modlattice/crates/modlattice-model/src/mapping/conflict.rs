//! 映射冲突与裁决（MLT-MODEL-04 §9、§10）。
//!
//! 映射执行期间可能产生多种冲突（目标碰撞、类型不兼容、基数违规等），
//! 冲突一律**记录不静默覆盖**（§9「禁止最后写入覆盖」，与 `IdentityMapping`
//! 冲突报错不覆盖纪律一致）。
//!
//! 裁决记录逐字段镜像 `modlattice-requirement::clarification::DecisionRecord` 形状
//! （option/rationale/decided_by/decided_at/evidence_refs），满足「含来源与责任」判据。

use serde::{Deserialize, Serialize};

// ─────────────────────────────────────────────────────────────────────────────
// MappingConflictKind
// ─────────────────────────────────────────────────────────────────────────────

/// 映射冲突类型（MLT-MODEL-04 §10.1，9 值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum MappingConflictKind {
    /// 目标碰撞：多条映射写入同一目标元素/属性。
    TargetCollision,
    /// 类型不兼容：源类型与目标类型语义不匹配。
    TypeIncompatibility,
    /// 身份冲突：同一源元素被映射到不同目标身份。
    IdentityConflict,
    /// 基数违规：映射违反 1:1 / 1:N / N:1 声明。
    CardinalityViolation,
    /// 方向冲突：双向映射两个方向产生矛盾结论。
    DirectionContradiction,
    /// 循环依赖：映射链形成环路。
    CircularDependency,
    /// 缺失转换：源元素无对应规则但不在允许忽略集内。
    MissingTransformation,
    /// 版本不兼容：映射引用的模型版本与参与模型不一致。
    VersionMismatch,
    /// 不支持的映射：映射种类超出当前能力边界。
    UnsupportedMapping,
}

impl MappingConflictKind {
    /// 全部取值。
    pub const ALL: [MappingConflictKind; 9] = [
        MappingConflictKind::TargetCollision,
        MappingConflictKind::TypeIncompatibility,
        MappingConflictKind::IdentityConflict,
        MappingConflictKind::CardinalityViolation,
        MappingConflictKind::DirectionContradiction,
        MappingConflictKind::CircularDependency,
        MappingConflictKind::MissingTransformation,
        MappingConflictKind::VersionMismatch,
        MappingConflictKind::UnsupportedMapping,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            MappingConflictKind::TargetCollision => "TARGET_COLLISION",
            MappingConflictKind::TypeIncompatibility => "TYPE_INCOMPATIBILITY",
            MappingConflictKind::IdentityConflict => "IDENTITY_CONFLICT",
            MappingConflictKind::CardinalityViolation => "CARDINALITY_VIOLATION",
            MappingConflictKind::DirectionContradiction => "DIRECTION_CONTRADICTION",
            MappingConflictKind::CircularDependency => "CIRCULAR_DEPENDENCY",
            MappingConflictKind::MissingTransformation => "MISSING_TRANSFORMATION",
            MappingConflictKind::VersionMismatch => "VERSION_MISMATCH",
            MappingConflictKind::UnsupportedMapping => "UNSUPPORTED_MAPPING",
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AdjudicationOption
// ─────────────────────────────────────────────────────────────────────────────

/// 裁决选项（MLT-MODEL-04 §10.2，6 值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum AdjudicationOption {
    /// 接受源侧结论。
    AcceptSource,
    /// 接受目标侧结论。
    AcceptTarget,
    /// 合并两侧（需明确合并策略）。
    Merge,
    /// 搁置（保留冲突不处理，后续人工决策）。
    Defer,
    /// 拒绝映射（标记为无效）。
    Reject,
    /// 升级人工审查。
    ManualReview,
}

impl AdjudicationOption {
    /// 全部取值。
    pub const ALL: [AdjudicationOption; 6] = [
        AdjudicationOption::AcceptSource,
        AdjudicationOption::AcceptTarget,
        AdjudicationOption::Merge,
        AdjudicationOption::Defer,
        AdjudicationOption::Reject,
        AdjudicationOption::ManualReview,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            AdjudicationOption::AcceptSource => "ACCEPT_SOURCE",
            AdjudicationOption::AcceptTarget => "ACCEPT_TARGET",
            AdjudicationOption::Merge => "MERGE",
            AdjudicationOption::Defer => "DEFER",
            AdjudicationOption::Reject => "REJECT",
            AdjudicationOption::ManualReview => "MANUAL_REVIEW",
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// DecisionRecord
// ─────────────────────────────────────────────────────────────────────────────

/// 裁决记录（镜像 requirement 侧 `clarification::DecisionRecord` 形状）。
///
/// 每条冲突的处置结论必须包含：谁做的、为什么、依据什么证据。
/// `rationale` 与 `decided_by` 必填非空（构造校验）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionRecord {
    /// 裁决选项。
    pub option: AdjudicationOption,
    /// 裁决理由（必填非空）。
    pub rationale: String,
    /// 决策者标识（必填非空）。
    pub decided_by: String,
    /// 决策时间（RFC 3339 文本）。
    pub decided_at: String,
    /// 关联证据引用列表。
    pub evidence_refs: Vec<String>,
}

impl DecisionRecord {
    /// 构造裁决记录，校验 rationale 与 decided_by 非空。
    ///
    /// 空值时返回 `None`（调用方应映射为领域错误）。
    pub fn new(
        option: AdjudicationOption,
        rationale: impl Into<String>,
        decided_by: impl Into<String>,
        decided_at: impl Into<String>,
        evidence_refs: Vec<String>,
    ) -> Option<Self> {
        let rationale = rationale.into();
        let decided_by = decided_by.into();
        if rationale.trim().is_empty() || decided_by.trim().is_empty() {
            return None;
        }
        Some(Self {
            option,
            rationale,
            decided_by,
            decided_at: decided_at.into(),
            evidence_refs,
        })
    }
}
