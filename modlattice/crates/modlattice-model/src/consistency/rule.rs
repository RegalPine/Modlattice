//! 一致性规则类型（MLT-MODEL-07 §5）。
//!
//! [`ConsistencyRuleKind`] 定义 11 种规则类型（§5.2），[`ConsistencySeverity`] 定义
//! 4 档严重程度（§5.3），[`ConsistencyScope`] 定义检查作用域。

use serde::{Deserialize, Serialize};

/// 一致性规则类型（MLT-MODEL-07 §5.2，11 值词表锁死）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ConsistencyRuleKind {
    /// 身份一致性：跨模型元素身份可追溯且唯一。
    IdentityConsistency,
    /// 追溯一致性：映射关系引用的元素实际存在。
    TraceabilityConsistency,
    /// 结构一致性：层级/组合/边界关系在各模型间保持。
    StructuralConsistency,
    /// 类型一致性：映射两端类型语义兼容。
    TypeConsistency,
    /// 基数一致性：映射声明的基数（1:1/1:N/N:M）实际满足。
    CardinalityConsistency,
    /// 语义一致性：业务意图在映射两端等价。
    SemanticConsistency,
    /// 行为一致性：流程/状态机的行为不产生矛盾。
    BehavioralConsistency,
    /// 细化一致性：细化关系保持父级约束。
    RefinementConsistency,
    /// 约束一致性：显式约束在所有参与模型中同时满足。
    ConstraintConsistency,
    /// 覆盖一致性：映射覆盖率满足声明阈值。
    CoverageConsistency,
    /// 版本一致性：引用的模型修订/版本钉定有效。
    VersionConsistency,
}

impl ConsistencyRuleKind {
    /// 全部取值。
    pub const ALL: [ConsistencyRuleKind; 11] = [
        ConsistencyRuleKind::IdentityConsistency,
        ConsistencyRuleKind::TraceabilityConsistency,
        ConsistencyRuleKind::StructuralConsistency,
        ConsistencyRuleKind::TypeConsistency,
        ConsistencyRuleKind::CardinalityConsistency,
        ConsistencyRuleKind::SemanticConsistency,
        ConsistencyRuleKind::BehavioralConsistency,
        ConsistencyRuleKind::RefinementConsistency,
        ConsistencyRuleKind::ConstraintConsistency,
        ConsistencyRuleKind::CoverageConsistency,
        ConsistencyRuleKind::VersionConsistency,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            ConsistencyRuleKind::IdentityConsistency => "IDENTITY_CONSISTENCY",
            ConsistencyRuleKind::TraceabilityConsistency => "TRACEABILITY_CONSISTENCY",
            ConsistencyRuleKind::StructuralConsistency => "STRUCTURAL_CONSISTENCY",
            ConsistencyRuleKind::TypeConsistency => "TYPE_CONSISTENCY",
            ConsistencyRuleKind::CardinalityConsistency => "CARDINALITY_CONSISTENCY",
            ConsistencyRuleKind::SemanticConsistency => "SEMANTIC_CONSISTENCY",
            ConsistencyRuleKind::BehavioralConsistency => "BEHAVIORAL_CONSISTENCY",
            ConsistencyRuleKind::RefinementConsistency => "REFINEMENT_CONSISTENCY",
            ConsistencyRuleKind::ConstraintConsistency => "CONSTRAINT_CONSISTENCY",
            ConsistencyRuleKind::CoverageConsistency => "COVERAGE_CONSISTENCY",
            ConsistencyRuleKind::VersionConsistency => "VERSION_CONSISTENCY",
        }
    }
}

/// 规则严重程度（MLT-MODEL-07 §5.3，4 值）。
///
/// 严重程度是治理策略，不代表数学证明结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConsistencySeverity {
    /// 信息性：记录但不影响判定。
    Info,
    /// 警告：不阻塞但应关注。
    Warning,
    /// 错误：必须处理才能继续。
    Error,
    /// 严重：阻塞性违规。
    Critical,
}

impl ConsistencySeverity {
    /// 全部取值。
    pub const ALL: [ConsistencySeverity; 4] = [
        ConsistencySeverity::Info,
        ConsistencySeverity::Warning,
        ConsistencySeverity::Error,
        ConsistencySeverity::Critical,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            ConsistencySeverity::Info => "INFO",
            ConsistencySeverity::Warning => "WARNING",
            ConsistencySeverity::Error => "ERROR",
            ConsistencySeverity::Critical => "CRITICAL",
        }
    }
}

/// 一致性检查作用域。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConsistencyScope {
    /// 单模型内部一致性。
    IntraModel,
    /// 跨模型一致性。
    CrossModel,
    /// 全局一致性（所有参与模型联合检查）。
    Global,
}
