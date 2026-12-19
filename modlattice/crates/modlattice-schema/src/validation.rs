//! 验证结果词表（MLT-IMPL-05 §9.2）。
//!
//! 本模块只冻结**跨层稳定词表**与「未执行的检查不得记为通过」这一不变式；
//! 四层规则引擎（Syntax / Structural / Semantic / Reference）在 F4 落地。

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
