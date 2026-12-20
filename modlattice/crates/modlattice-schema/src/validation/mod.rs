//! 验证（MLT-IMPL-05 §7.2 / §9）。
//!
//! ## 本模块的四层（§9.1）
//!
//! `Syntax / Structural / Semantic / Reference` 由 [`engine::ValidationEngine`] 依次执行，
//! 并把**每一层的执行状态**单独记入 [`validation_result::ValidationResult`]。
//! §9.1 的两条禁令在此落为可测性质：
//!
//! 1. 「验证结果必须明确每一类验证的执行状态」——`layer_results` 恒定四条；
//! 2. 「不能因结构验证通过就宣称模型有效」——整体 `status` 由四层聚合得出，
//!    任一非 `Passed` 都会把整体拉下 `Passed`。
//!
//! ## 已冻结的稳定词表
//!
//! [`Severity`] 与 [`ValidationStatus`] 是跨层词表（进持久化列值与对外契约），
//! 先于引擎冻结；「未执行的检查不得记为通过」这条不变式由 [`ValidationStatus::is_passed`] 表达。

mod engine;
mod rule;
mod validation_issue;
mod validation_result;
mod validator;

pub use engine::{ValidationEngine, ValidationRequest};
pub use rule::{
    EvaluationStrategy, RuleType, ValidationLayer, ValidationRule, ValidationRuleImplementation,
    ValidationRuleSet, rule_fn,
};
pub use validation_issue::{IssueLocation, ValidationIssue};
pub use validation_result::{EngineStamp, LayerResult, ValidationResult, ValidationResultBuilder};
pub use validator::{
    JsonSchemaValidator, SchemaValidator, StructuralFailure, normalize_instance_path,
};

use serde::{Deserialize, Serialize};

/// 问题严重度。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Severity {
    /// 阻断性问题。
    Error,
    /// 可继续但需知悉。
    Warning,
    /// 仅提示。
    Info,
}

/// 验证状态。`NOT_EXECUTED` 与 `PASSED` 是不同事实，不得互相替代。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValidationStatus {
    /// 全部已执行检查通过。
    Passed,
    /// 存在 `Severity::Error` 级问题。
    Failed,
    /// 部分检查通过、部分未通过或未执行。
    Partial,
    /// 检查未执行（前置缺失、超时、跳过）。
    NotExecuted,
}

impl ValidationStatus {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ValidationStatus::Passed => "PASSED",
            ValidationStatus::Failed => "FAILED",
            ValidationStatus::Partial => "PARTIAL",
            ValidationStatus::NotExecuted => "NOT_EXECUTED",
        }
    }

    /// 词表（供测试断言未增删）。
    pub const ALL: [ValidationStatus; 4] = [
        ValidationStatus::Passed,
        ValidationStatus::Failed,
        ValidationStatus::Partial,
        ValidationStatus::NotExecuted,
    ];

    /// 是否可对外表述为「验证通过」。
    ///
    /// 不变式（MLT-IMPL-05 §9.2）：**未执行的检查不得记为通过**，因此只有
    /// `Passed` 返回 `true`；`Partial` 与 `NOT_EXECUTED` 均不视为通过。
    pub fn is_passed(self) -> bool {
        matches!(self, ValidationStatus::Passed)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn not_executed_is_never_reported_as_passed() {
        for status in ValidationStatus::ALL {
            let passed = status.is_passed();
            assert_eq!(
                passed,
                status == ValidationStatus::Passed,
                "只有 PASSED 可表述为通过，实际 {status:?} -> {passed}"
            );
        }
    }

    #[test]
    fn status_vocabulary_is_stable() {
        let rendered: Vec<&str> = ValidationStatus::ALL
            .iter()
            .copied()
            .map(|s| s.as_str())
            .collect();
        assert_eq!(
            rendered,
            vec!["PASSED", "FAILED", "PARTIAL", "NOT_EXECUTED"]
        );
    }
}
