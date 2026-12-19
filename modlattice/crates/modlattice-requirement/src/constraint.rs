//! 约束（MLT-05-03 §7）。
//!
//! ## 数值约束六字段齐（§7.3）
//!
//! MLT-05-03 §7.3 要求数值约束必须尽可能明确：**数值、单位、比较运算符、适用条件、
//! 测试环境、测量方法**六要素。本模块把这条要求落到类型层：[`NumericConstraint`] 六字段
//! 全必填（除 `applicability` 允许"无额外条件"显式书写），缺一即构造失败。
//!
//! ## 非数值约束
//!
//! [`Constraint`] 的 `statement` 是人读文本，配合 `kind` 与 `scope` 承载所有六类约束
//! （Business / Technical / Data / Security / Regulatory / Operational）；当 `kind` 是
//! 技术性/数据/安全等类型且需要量化时，可选携带 `numeric` 字段做量化说明。**不强制**
//! 所有约束都数值化，避免过度约束非定量语义（§14 暂缓：全领域约束推理）。

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::RequirementFailure;

/// 约束类别六值，对齐 MLT-05-03 §7.1。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConstraintKind {
    /// 业务约束。
    Business,
    /// 技术约束。
    Technical,
    /// 数据约束。
    Data,
    /// 安全约束。
    Security,
    /// 合规约束。
    Regulatory,
    /// 运维约束。
    Operational,
}

impl ConstraintKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ConstraintKind::Business => "BUSINESS",
            ConstraintKind::Technical => "TECHNICAL",
            ConstraintKind::Data => "DATA",
            ConstraintKind::Security => "SECURITY",
            ConstraintKind::Regulatory => "REGULATORY",
            ConstraintKind::Operational => "OPERATIONAL",
        }
    }
    pub const ALL: [ConstraintKind; 6] = [
        ConstraintKind::Business,
        ConstraintKind::Technical,
        ConstraintKind::Data,
        ConstraintKind::Security,
        ConstraintKind::Regulatory,
        ConstraintKind::Operational,
    ];
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == text)
    }
}

/// 比较运算符（MLT-05-03 §7.3 "比较运算符"字段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Comparator {
    /// ≤（不超过）。
    LessOrEqual,
    /// <
    Less,
    /// ≥（不低于）。
    GreaterOrEqual,
    /// >
    Greater,
    /// =
    Equal,
    /// ∈ 区间
    InRange,
}

impl Comparator {
    pub fn as_str(self) -> &'static str {
        match self {
            Comparator::LessOrEqual => "LTE",
            Comparator::Less => "LT",
            Comparator::GreaterOrEqual => "GTE",
            Comparator::Greater => "GT",
            Comparator::Equal => "EQ",
            Comparator::InRange => "IN_RANGE",
        }
    }
    pub const ALL: [Comparator; 6] = [
        Comparator::LessOrEqual,
        Comparator::Less,
        Comparator::GreaterOrEqual,
        Comparator::Greater,
        Comparator::Equal,
        Comparator::InRange,
    ];
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == text)
    }
}

/// 数值约束六字段齐（MLT-05-03 §7.3）。
///
/// 六字段任一为空白即构造失败。`value` 使用字符串文本承载数值 + 区间边界，避免
/// 引入 Union/Optional 类型（属 P2-7 类型系统承接）；`unit` 是人读单位（如 `ms`
/// / `req/s` / `%`），阶段 2 P0 不做单位规范化。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct NumericConstraint {
    /// 数值或区间文本（如 `500` / `[200, 500]`）。
    pub value: String,
    /// 单位（如 `ms` / `req/s` / `%` / `bytes`）。
    pub unit: String,
    /// 比较运算符。
    pub operator: Comparator,
    /// 适用条件（如"指定测试负载下"）。
    pub applicability: String,
    /// 测试环境（如"生产镜像 + 8C16G 单机"）。
    pub test_environment: String,
    /// 测量方法（如"P95 响应时间，取 10000 次采样"）。
    pub measurement_method: String,
}

impl NumericConstraint {
    /// 六字段齐才构造成功；任一空白即 `BUSINESS_RULE_VIOLATION`。
    pub fn new(
        value: impl Into<String>,
        unit: impl Into<String>,
        operator: Comparator,
        applicability: impl Into<String>,
        test_environment: impl Into<String>,
        measurement_method: impl Into<String>,
    ) -> DomainResult<Self> {
        let value = value.into();
        let unit = unit.into();
        let applicability = applicability.into();
        let test_environment = test_environment.into();
        let measurement_method = measurement_method.into();
        let checks = [
            ("value", &value),
            ("unit", &unit),
            ("applicability", &applicability),
            ("testEnvironment", &test_environment),
            ("measurementMethod", &measurement_method),
        ];
        for (name, text) in &checks {
            if text.trim().is_empty() {
                return Err(RequirementFailure::business_rule(
                    "requirement.constraint.quantified",
                    &format!("数值约束缺 `{name}` 字段（MLT-05-03 §7.3）"),
                ));
            }
        }
        Ok(Self {
            value,
            unit,
            operator,
            applicability,
            test_environment,
            measurement_method,
        })
    }
}

/// 一条约束：`kind` + `statement` + `scope` + `source` + `verification` + `severity`
/// 六要素齐（MLT-05-03 §7.2）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Constraint {
    /// 约束业务身份（UUIDv7 文本，聚合内唯一）。
    pub id: String,
    /// 约束类别。
    pub kind: ConstraintKind,
    /// 约束陈述文本。
    pub statement: String,
    /// 作用范围（如 "订单查询接口"）。
    pub scope: String,
    /// 来源（合规编号、业务方、标准条款等）。
    pub source: String,
    /// 验证方法文本。
    pub verification: String,
    /// 严重级别文本（`MUST` / `SHOULD` / `MAY`；P0 用字符串避免新增 Union）。
    pub severity: String,
    /// 可选的数值约束（当约束可量化时携带）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub numeric: Option<NumericConstraint>,
}

impl Constraint {
    /// 必填六字段非空；`id` 与 `statement` 是核心。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<String>,
        kind: ConstraintKind,
        statement: impl Into<String>,
        scope: impl Into<String>,
        source: impl Into<String>,
        verification: impl Into<String>,
        severity: impl Into<String>,
        numeric: Option<NumericConstraint>,
    ) -> DomainResult<Self> {
        let id = id.into();
        let statement = statement.into();
        let scope = scope.into();
        let source = source.into();
        let verification = verification.into();
        let severity = severity.into();
        let checks = [
            ("id", &id),
            ("statement", &statement),
            ("scope", &scope),
            ("source", &source),
            ("verification", &verification),
            ("severity", &severity),
        ];
        for (name, text) in &checks {
            if text.trim().is_empty() {
                return Err(RequirementFailure::missing_field(
                    name,
                    "Constraint 六要素齐（MLT-05-03 §7.2）",
                ));
            }
        }
        Ok(Self {
            id,
            kind,
            statement,
            scope,
            source,
            verification,
            severity,
            numeric,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn constraint_kind_vocabulary_has_six() {
        let rendered: Vec<&str> = ConstraintKind::ALL
            .iter()
            .copied()
            .map(ConstraintKind::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec![
                "BUSINESS",
                "TECHNICAL",
                "DATA",
                "SECURITY",
                "REGULATORY",
                "OPERATIONAL"
            ]
        );
    }

    #[test]
    fn numeric_requires_all_six_fields() {
        // 缺 measurementMethod。
        let err = NumericConstraint::new(
            "500",
            "ms",
            Comparator::LessOrEqual,
            "指定测试负载下",
            "生产镜像",
            "   ",
        )
        .unwrap_err();
        assert_eq!(err.code, modlattice_kernel::code::BUSINESS_RULE_VIOLATION);
        assert!(err.message.contains("measurementMethod"));
    }

    #[test]
    fn numeric_ok_when_all_present() {
        let n = NumericConstraint::new(
            "500",
            "ms",
            Comparator::LessOrEqual,
            "指定测试负载下",
            "生产镜像 8C16G 单机",
            "P95 响应时间，10000 次采样",
        )
        .unwrap();
        assert_eq!(n.operator, Comparator::LessOrEqual);
        assert_eq!(n.value, "500");
    }

    #[test]
    fn constraint_requires_six_core_fields() {
        let err = Constraint::new(
            "c-1",
            ConstraintKind::Security,
            "",
            "登录",
            "内部标准",
            "渗透测试",
            "MUST",
            None,
        )
        .unwrap_err();
        assert_eq!(err.code, modlattice_kernel::code::INVALID_ARGUMENT);
        assert!(err.message.contains("statement"));
    }

    #[test]
    fn constraint_serde_skips_absent_numeric() {
        let c = Constraint::new(
            "c-2",
            ConstraintKind::Business,
            "订单 30 分钟未支付即作废",
            "订单生命周期",
            "PM 决策",
            "端到端流程验证",
            "MUST",
            None,
        )
        .unwrap();
        let value = serde_json::to_value(&c).unwrap();
        assert!(value.get("numeric").is_none());
        assert_eq!(value["kind"], serde_json::json!("BUSINESS"));
    }

    #[test]
    fn comparator_serde_shape_is_stable() {
        let n = NumericConstraint::new(
            "[200, 500]",
            "ms",
            Comparator::InRange,
            "峰值负载",
            "K8s 3 节点",
            "P95 采样 1000 次",
        )
        .unwrap();
        let value = serde_json::to_value(&n).unwrap();
        assert_eq!(value["operator"], serde_json::json!("IN_RANGE"));
    }
}
