//! Requirement 错误构造点封装（ADR-002 复用 kernel 错误分类，不新增稳定码）。
//!
//! ## 为什么不新增码
//!
//! IMPL-01 §9.2 与 ADR-002 已把错误码收敛到 kernel 层，`requirement` 域沿用现有码即可：
//! - `INVALID_STATE`（状态转换非法，`code::INVALID_STATE`）
//! - `INVALID_ARGUMENT`（必填缺失 / 参数形态非法，`code::INVALID_ARGUMENT`）
//! - `INVALID_VALUE`（枚举越界 / 值不符合类型口径，`code::INVALID_VALUE`）
//! - `VALIDATION_FAILED`（通用不变式失败，`code::VALIDATION_FAILED`）
//! - `BUSINESS_RULE_VIOLATION`（业务约束未满足，`code::BUSINESS_RULE_VIOLATION`）
//! - `VERSION_CONFLICT`（聚合内唯一性冲突，`code::VERSION_CONFLICT`）
//!
//! 若为「需求语义」单开一码段（如 `REQUIREMENT_*`），会与 BASE-05 §CONS-002 Error Catalog
//! 的规划冲突，属"悄悄改变已冻结语义"（IMPL-01 §9.3 变更治理禁令）。
//!
//! ## 与 model 侧 `ModelFailure` 的对称性
//!
//! [`RequirementFailure`] 是构造期辅助：把「错误配对 + 语境化消息」集中在此，让调用点
//! 不必各自拼装 `DomainError { category, code, message, … }`。它不携带额外信息。

use modlattice_kernel::{DomainError, ErrorCategory, code};

/// Requirement 领域侧的稳定错误配对：一条方法对应 kernel 里唯一一类 (category, code) 组合。
///
/// 结构体本身不出现，只提供关联函数；所有函数返回 `DomainError`，因此 `?` 直接可用。
pub struct RequirementFailure;

impl RequirementFailure {
    /// 状态迁移非法：目标态不在源态允许的边集内。
    pub fn invalid_state(source: &str, target: &str, allowed: &str) -> DomainError {
        DomainError::new(
            ErrorCategory::Conflict,
            code::INVALID_STATE,
            format!(
                "RequirementStatus 不允许从 {source} 直接进入 {target}；允许目标为 [{allowed}]"
            ),
        )
    }

    /// 必填字段缺失。
    pub fn missing_field(field: &str, context: &str) -> DomainError {
        DomainError::new(
            ErrorCategory::Validation,
            code::INVALID_ARGUMENT,
            format!("`{field}` 缺失（{context}）"),
        )
        .with_path(format!("$.{field}"))
    }

    /// 字段形态非法（文本、身份、URL 等）。
    pub fn invalid_field(field: &str, reason: &str) -> DomainError {
        DomainError::new(
            ErrorCategory::Validation,
            code::INVALID_ARGUMENT,
            format!("`{field}` 形态非法：{reason}"),
        )
        .with_path(format!("$.{field}"))
    }

    /// 值域越界（枚举候选、数值区间、集合长度）。
    pub fn out_of_range(field: &str, observed: &str, expected: &str) -> DomainError {
        DomainError::new(
            ErrorCategory::Validation,
            code::INVALID_VALUE,
            format!("`{field}` 值 `{observed}` 越出词表（期望 {expected}）"),
        )
        .with_path(format!("$.{field}"))
    }

    /// 结构不变式违反：如 AND 无子节点、NOT 多子节点、ATOMIC 有子节点。
    pub fn invariant(violated: &str, detail: &str) -> DomainError {
        DomainError::new(
            ErrorCategory::Validation,
            code::VALIDATION_FAILED,
            format!("Requirement 不变式违反：{violated} —— {detail}"),
        )
    }

    /// 业务约束未满足：例如 AC 的 expectedResult 空文本、Behavior 未绑 Actor。
    pub fn business_rule(rule: &str, detail: &str) -> DomainError {
        DomainError::new(
            ErrorCategory::Validation,
            code::BUSINESS_RULE_VIOLATION,
            format!("业务约束 `{rule}` 未满足：{detail}"),
        )
    }

    /// 唯一性冲突：如 AcceptanceCriterion ID 重复。
    pub fn duplicate(key: &str, value: &str) -> DomainError {
        DomainError::new(
            ErrorCategory::Conflict,
            code::VERSION_CONFLICT,
            format!("`{key}` 出现重复值 `{value}`，聚合内必须唯一"),
        )
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// 每条构造点必须锁定唯一 (category, code) 组合，测试防漂移（ADR-002 的机器化落点）。
    #[test]
    fn each_factory_pins_a_stable_pair() {
        let e = RequirementFailure::invalid_state("DRAFT", "CONFIRMED", "IN_REVIEW");
        assert_eq!(e.category, ErrorCategory::Conflict);
        assert_eq!(e.code, code::INVALID_STATE);

        let e = RequirementFailure::missing_field("statement", "RequirementSpec::build");
        assert_eq!(e.category, ErrorCategory::Validation);
        assert_eq!(e.code, code::INVALID_ARGUMENT);
        assert_eq!(e.path.as_deref(), Some("$.statement"));

        let e = RequirementFailure::invalid_field("id", "不是 UUID");
        assert_eq!(e.code, code::INVALID_ARGUMENT);

        let e = RequirementFailure::out_of_range("kind", "SOMETHING", "ActorKind");
        assert_eq!(e.code, code::INVALID_VALUE);

        let e = RequirementFailure::invariant("NOT 只允许 1 个子节点", "实际 3 个");
        assert_eq!(e.code, code::VALIDATION_FAILED);

        let e = RequirementFailure::business_rule(
            "requirement.acceptance.observability",
            "expectedResult 为空白",
        );
        assert_eq!(e.code, code::BUSINESS_RULE_VIOLATION);

        let e = RequirementFailure::duplicate("acceptance.id", "abc");
        assert_eq!(e.category, ErrorCategory::Conflict);
        assert_eq!(e.code, code::VERSION_CONFLICT);
    }
}
