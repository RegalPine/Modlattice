//! 需求行为与预期结果（MLT-05-03 §6）。
//!
//! ## 行为与结果分离（§6.3）
//!
//! 「系统应处理订单」不够，必须写清行为与可观察结果。本模块把这条纪律落到类型层：
//! [`Behavior`] 与 [`ExpectedOutcome`] 是两个独立结构，`Behavior` 不含 `outcome` 字段，
//! `ExpectedOutcome` 不含 `action` 字段，从形态上逼迫分离。

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::RequirementFailure;

/// 行为：执行主体 + 操作对象 + 操作类型 + 执行条件（可选）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Behavior {
    /// 执行主体（Actor.label 或 Actor.reference 文本）。
    pub actor_label: String,
    /// 操作对象。
    pub target: String,
    /// 操作类型文本（如"创建"、"查询"、"发送"）。
    pub action: String,
    /// 执行条件（可选，如"仅在订单未支付时"）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
}

impl Behavior {
    /// 前三个字段必填且非空；condition 可选，出现即非空白。
    pub fn new(
        actor_label: impl Into<String>,
        target: impl Into<String>,
        action: impl Into<String>,
        condition: Option<String>,
    ) -> DomainResult<Self> {
        let actor_label = actor_label.into();
        let target = target.into();
        let action = action.into();
        for (name, text) in [
            ("actorLabel", &actor_label),
            ("target", &target),
            ("action", &action),
        ] {
            if text.trim().is_empty() {
                return Err(RequirementFailure::business_rule(
                    "requirement.behavior.triple_required",
                    &format!("Behavior 的 `{name}` 不能为空白（MLT-05-03 §6.1）"),
                ));
            }
        }
        Ok(Self {
            actor_label,
            target,
            action,
            condition: condition.filter(|text| !text.trim().is_empty()),
        })
    }
}

/// 预期结果：状态变化 / 数据变化 / 业务事件 / 通知 / 外部交互 / 可观察输出（§6.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OutcomeKind {
    /// 状态变化。
    StateChange,
    /// 数据变化。
    DataChange,
    /// 业务事件。
    BusinessEvent,
    /// 通知。
    Notification,
    /// 外部系统交互。
    ExternalInteraction,
    /// 可观察输出。
    ObservableOutput,
}

impl OutcomeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            OutcomeKind::StateChange => "STATE_CHANGE",
            OutcomeKind::DataChange => "DATA_CHANGE",
            OutcomeKind::BusinessEvent => "BUSINESS_EVENT",
            OutcomeKind::Notification => "NOTIFICATION",
            OutcomeKind::ExternalInteraction => "EXTERNAL_INTERACTION",
            OutcomeKind::ObservableOutput => "OBSERVABLE_OUTPUT",
        }
    }
    pub const ALL: [OutcomeKind; 6] = [
        OutcomeKind::StateChange,
        OutcomeKind::DataChange,
        OutcomeKind::BusinessEvent,
        OutcomeKind::Notification,
        OutcomeKind::ExternalInteraction,
        OutcomeKind::ObservableOutput,
    ];
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == text)
    }
}

/// 一条预期结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ExpectedOutcome {
    /// 结果类别。
    pub kind: OutcomeKind,
    /// 结果描述（非空）。
    pub description: String,
}

impl ExpectedOutcome {
    pub fn new(kind: OutcomeKind, description: impl Into<String>) -> DomainResult<Self> {
        let description = description.into();
        if description.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.outcome.description_non_empty",
                "预期结果描述不能为空白（MLT-05-03 §6.2）",
            ));
        }
        Ok(Self { kind, description })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn behavior_requires_actor_target_action() {
        assert!(Behavior::new("", "订单", "查询", None).is_err());
        assert!(Behavior::new("用户", "  ", "查询", None).is_err());
        assert!(Behavior::new("用户", "订单", "", None).is_err());
        assert!(Behavior::new("用户", "订单", "查询", Some("已支付".into())).is_ok());
    }

    #[test]
    fn outcome_kind_vocabulary_is_six() {
        let rendered: Vec<&str> = OutcomeKind::ALL
            .iter()
            .copied()
            .map(OutcomeKind::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec![
                "STATE_CHANGE",
                "DATA_CHANGE",
                "BUSINESS_EVENT",
                "NOTIFICATION",
                "EXTERNAL_INTERACTION",
                "OBSERVABLE_OUTPUT"
            ]
        );
    }

    #[test]
    fn outcome_description_must_be_non_blank() {
        assert!(ExpectedOutcome::new(OutcomeKind::Notification, "   ").is_err());
    }
}
