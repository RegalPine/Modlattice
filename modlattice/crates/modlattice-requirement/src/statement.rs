//! 需求陈述（MLT-05-03 §3.1 / MLT-05-02 §7）。
//!
//! 结构化承载 `name`（人读名称）与 `statement`（规范化陈述）两个字段。二者都不是身份，
//! 身份走 [`crate::RequirementId`]（ADR-002）。
//!
//! ## 规范化句式（MLT-05-02 §7.2）
//!
//! 本模块**不**强制句式匹配（属 P2-3 语义层），只保证：
//! - `name` 非空、长度 ≤ 200
//! - `statement` 非空、长度 ≤ 2000（IMPL-08 §7 已有的 title/description 上限的镜像）
//! - 二者去空白后仍有内容（防止"全空白"绕过必填）

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::RequirementFailure;

/// 名称上限（IMPL-08 §7 / IMPL-04 §5）。
pub const NAME_MAX_LEN: usize = 200;
/// 陈述上限。
pub const STATEMENT_MAX_LEN: usize = 2000;

/// 需求陈述：`name` + `statement` 两个必填字段。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RequirementStatement {
    /// 需求名称（人读、短文本）。
    pub name: String,
    /// 规范化需求陈述（完整语句）。
    pub statement: String,
}

impl RequirementStatement {
    pub fn new(name: impl Into<String>, statement: impl Into<String>) -> DomainResult<Self> {
        let name = name.into();
        let statement = statement.into();
        if name.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.statement.name_non_empty",
                "需求名称去空白后仍须有内容（MLT-05-03 §3.1）",
            ));
        }
        if name.chars().count() > NAME_MAX_LEN {
            return Err(RequirementFailure::out_of_range(
                "name",
                &name.chars().count().to_string(),
                &format!("≤ {NAME_MAX_LEN}"),
            ));
        }
        if statement.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.statement.body_non_empty",
                "规范化陈述去空白后仍须有内容（MLT-05-03 §3.1）",
            ));
        }
        if statement.chars().count() > STATEMENT_MAX_LEN {
            return Err(RequirementFailure::out_of_range(
                "statement",
                &statement.chars().count().to_string(),
                &format!("≤ {STATEMENT_MAX_LEN}"),
            ));
        }
        Ok(Self { name, statement })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn both_fields_must_be_non_blank() {
        assert!(RequirementStatement::new("", "陈述").is_err());
        assert!(RequirementStatement::new("   ", "陈述").is_err());
        assert!(RequirementStatement::new("查询", "").is_err());
        assert!(RequirementStatement::new("查询", "   ").is_err());
    }

    #[test]
    fn length_caps_are_enforced() {
        let long_name = "x".repeat(NAME_MAX_LEN + 1);
        assert!(RequirementStatement::new(long_name, "ok").is_err());
        let long_statement = "y".repeat(STATEMENT_MAX_LEN + 1);
        assert!(RequirementStatement::new("ok", long_statement).is_err());
        // 边界值本身通过。
        assert!(
            RequirementStatement::new("z".repeat(NAME_MAX_LEN), "w".repeat(STATEMENT_MAX_LEN))
                .is_ok()
        );
    }

    #[test]
    fn serde_shape_is_camel_case_deny_unknown() {
        let s = RequirementStatement::new("查询", "系统应允许用户查询订单").unwrap();
        let value = serde_json::to_value(&s).unwrap();
        assert_eq!(
            value,
            serde_json::json!({ "name": "查询", "statement": "系统应允许用户查询订单" })
        );
        assert!(
            serde_json::from_value::<RequirementStatement>(
                serde_json::json!({ "name": "a", "statement": "b", "extra": 1 })
            )
            .is_err()
        );
    }
}
