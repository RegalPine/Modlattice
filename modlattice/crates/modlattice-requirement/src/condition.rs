//! 条件表达式（MLT-05-03 §5）。
//!
//! ## 递归结构的 P0 表达
//!
//! MLT-05-03 §5.4 要求支持 AND / OR / NOT / Nested Expression。ARCH-004 §5.4 的
//! Record / Union / Optional 属阶段 2 P2-7 承接项，本切片不引入新类型系统。
//! 因此本模块用「递归对象 + 枚举 kind」在现有类型集合（object + array + string）内表达：
//!
//! - `kind = AND / OR`：`children.len() ≥ 2`
//! - `kind = NOT`：`children.len() = 1`
//! - `kind = ATOMIC`：`children.len() = 0`，必须携带 `predicate`
//!
//! ## 与 Formalize 的关系
//!
//! `AtomicPredicate` 的 `expression` 是**结构化文本**而非 DSL：MLT-05-03 §5.5 明确
//! "复杂条件应采用结构化表达"，但正式的形式化语言（OCL / DMN）属"暂缓"清单
//! （MLT-05-03 §14 暂缓：复杂形式化验证语言；该暂缓已由 MLT-FV 形式化验证独立轨道承接，见 MLT-ADR-025）。本 P0 只保证条件可序列化、可追踪、
//! 可按结构遍历；语义级判定留给后续切片与阶段 3 Agent 能力。

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::RequirementFailure;

/// 条件组合类型（MLT-05-03 §5.4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConditionKind {
    /// 合取：所有子条件成立。
    And,
    /// 析取：至少一个子条件成立。
    Or,
    /// 取反：唯一子条件不成立时整体成立。
    Not,
    /// 原子：不可再分的最小条件单元。
    Atomic,
}

impl ConditionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ConditionKind::And => "AND",
            ConditionKind::Or => "OR",
            ConditionKind::Not => "NOT",
            ConditionKind::Atomic => "ATOMIC",
        }
    }

    pub const ALL: [ConditionKind; 4] = [
        ConditionKind::And,
        ConditionKind::Or,
        ConditionKind::Not,
        ConditionKind::Atomic,
    ];

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == text)
    }
}

/// 原子谓词：结构化文本 + 可选对象引用。
///
/// - `subject`：条件指向的对象（如"订单状态"）。
/// - `predicate`：判断表达式（如"= PAID"），阶段 2 P0 只做原文承载，不做解析。
/// - `attribute`：可选属性名（如 `order.status`），为后续 P2-7 类型系统扩展留位。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AtomicPredicate {
    /// 条件主体（人读文本，非空）。
    pub subject: String,
    /// 判断表达式文本。
    pub predicate: String,
    /// 可选的正式属性路径（点分小写）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<String>,
}

impl AtomicPredicate {
    pub fn new(
        subject: impl Into<String>,
        predicate: impl Into<String>,
        attribute: Option<String>,
    ) -> DomainResult<Self> {
        let subject = subject.into();
        let predicate = predicate.into();
        if subject.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.condition.subject_non_empty",
                "原子条件的 subject 不能为空白（MLT-05-03 §5.5）",
            ));
        }
        if predicate.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.condition.predicate_non_empty",
                "原子条件的 predicate 不能为空白（MLT-05-03 §5.5）",
            ));
        }
        Ok(Self {
            subject,
            predicate,
            attribute: attribute.filter(|text| !text.trim().is_empty()),
        })
    }
}

/// 条件表达式：递归结构（MLT-05-03 §5.4）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ConditionExpression {
    /// 组合类型。
    pub kind: ConditionKind,
    /// 子条件；组合节点非空、原子节点为空。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<ConditionExpression>,
    /// 原子条件携带的谓词；组合节点必须为 None。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predicate: Option<AtomicPredicate>,
}

impl ConditionExpression {
    /// 构造 AND 组合，子节点数不足 2 即失败。
    pub fn and(children: Vec<ConditionExpression>) -> DomainResult<Self> {
        Self::compose(ConditionKind::And, children, 2, usize::MAX)
    }

    /// 构造 OR 组合，子节点数不足 2 即失败。
    pub fn or(children: Vec<ConditionExpression>) -> DomainResult<Self> {
        Self::compose(ConditionKind::Or, children, 2, usize::MAX)
    }

    /// 构造 NOT 组合，子节点必须恰为 1。
    ///
    /// `not` 与 `std::ops::Not::not` 同名但语义不同：本方法属于条件树的构造子，
    /// 而非运算符重载（条件取反在业务语义上就是包一层 NOT）。
    #[allow(clippy::should_implement_trait)]
    pub fn not(child: ConditionExpression) -> DomainResult<Self> {
        Self::compose(ConditionKind::Not, vec![child], 1, 1)
    }

    /// 构造原子条件。
    pub fn atomic(predicate: AtomicPredicate) -> DomainResult<Self> {
        Ok(Self {
            kind: ConditionKind::Atomic,
            children: Vec::new(),
            predicate: Some(predicate),
        })
    }

    fn compose(
        kind: ConditionKind,
        children: Vec<ConditionExpression>,
        min: usize,
        max: usize,
    ) -> DomainResult<Self> {
        let len = children.len();
        if len < min || len > max {
            return Err(RequirementFailure::invariant(
                kind.as_str(),
                &format!("子节点数 = {len}，期望落在 [{min}, {max}]"),
            ));
        }
        Ok(Self {
            kind,
            children,
            predicate: None,
        })
    }

    /// 递归深度（原子 = 1；组合 = 1 + max(child.depth())）。用于防御性上限校验。
    pub fn depth(&self) -> usize {
        1 + self.children.iter().map(Self::depth).max().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn atom(text: &str) -> AtomicPredicate {
        AtomicPredicate::new(text, "= PAID", None).unwrap()
    }

    #[test]
    fn condition_kind_vocabulary_is_four() {
        let rendered: Vec<&str> = ConditionKind::ALL
            .iter()
            .copied()
            .map(ConditionKind::as_str)
            .collect();
        assert_eq!(rendered, vec!["AND", "OR", "NOT", "ATOMIC"]);
    }

    #[test]
    fn and_or_require_at_least_two_children() {
        let single = ConditionExpression::atomic(atom("a")).unwrap();
        assert!(ConditionExpression::and(vec![single.clone()]).is_err());
        assert!(ConditionExpression::or(vec![single.clone()]).is_err());
        let second = ConditionExpression::atomic(atom("b")).unwrap();
        assert!(ConditionExpression::and(vec![single, second]).is_ok());
    }

    #[test]
    fn not_requires_exactly_one_child() {
        let a = ConditionExpression::atomic(atom("a")).unwrap();
        let b = ConditionExpression::atomic(atom("b")).unwrap();
        assert!(ConditionExpression::not(a.clone()).is_ok());
        assert!(ConditionExpression::compose(ConditionKind::Not, vec![a, b], 1, 1).is_err());
    }

    #[test]
    fn atomic_carries_predicate_and_composition_does_not() {
        let leaf = ConditionExpression::atomic(atom("x")).unwrap();
        assert_eq!(leaf.kind, ConditionKind::Atomic);
        assert!(leaf.predicate.is_some());
        assert!(leaf.children.is_empty());
        let not = ConditionExpression::not(leaf).unwrap();
        assert_eq!(not.kind, ConditionKind::Not);
        assert!(not.predicate.is_none());
        assert_eq!(not.children.len(), 1);
    }

    #[test]
    fn atomic_predicate_rejects_blank_fields() {
        assert!(AtomicPredicate::new("", "= X", None).is_err());
        assert!(AtomicPredicate::new("   ", "= X", None).is_err());
        assert!(AtomicPredicate::new("订单", "  ", None).is_err());
    }

    #[test]
    fn depth_counts_recursively() {
        let a = ConditionExpression::atomic(atom("a")).unwrap();
        let b = ConditionExpression::atomic(atom("b")).unwrap();
        let inner = ConditionExpression::and(vec![a, b]).unwrap();
        let outer = ConditionExpression::not(inner).unwrap();
        assert_eq!(outer.depth(), 3);
    }

    #[test]
    fn serde_shape_is_camel_case_and_skips_empty_children() {
        let leaf = ConditionExpression::atomic(atom("a")).unwrap();
        let value = serde_json::to_value(&leaf).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "kind": "ATOMIC",
                "predicate": { "subject": "a", "predicate": "= PAID" }
            })
        );
        // 组合节点：children 存在、predicate 缺席。
        let b = ConditionExpression::atomic(atom("b")).unwrap();
        let combined = ConditionExpression::and(vec![leaf, b]).unwrap();
        let value = serde_json::to_value(&combined).unwrap();
        assert_eq!(value["kind"], serde_json::json!("AND"));
        assert!(value["children"].is_array());
        assert!(value.get("predicate").is_none());
    }
}
