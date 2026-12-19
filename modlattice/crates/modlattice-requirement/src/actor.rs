//! 需求主体 Actor（MLT-05-03 §4.1）。
//!
//! Actor 表示参与需求行为或受到需求影响的主体，**不等同于系统内部用户账户**（§4.1 末句）。
//! 六类词表严格对齐规范：Human User / Business Role / External System / Internal System /
//! AI Agent / Scheduled Process。
//!
//! ## Actor 不等于身份
//!
//! Actor 描述的是「谁在这个需求里做什么」，其身份字段 `label` 是人读文本，**不用于系统内
//! 关联**；系统内关联一律走 `ref` 字段（可选），指向 ActorId / RoleId / SystemId 等正式身份。

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::RequirementFailure;

/// Actor 类别六值，稳定串与 MLT-05-03 §4.1 逐项对齐。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActorKind {
    /// 人类用户。
    HumanUser,
    /// 业务角色（岗位、职能）。
    BusinessRole,
    /// 外部系统。
    ExternalSystem,
    /// 内部系统（本平台其他子系统）。
    InternalSystem,
    /// AI Agent（阶段 3 起正式接入，本切片仅落词表占位）。
    AiAgent,
    /// 定时/调度进程。
    ScheduledProcess,
}

impl ActorKind {
    /// 稳定串（契约文本）。
    pub fn as_str(self) -> &'static str {
        match self {
            ActorKind::HumanUser => "HUMAN_USER",
            ActorKind::BusinessRole => "BUSINESS_ROLE",
            ActorKind::ExternalSystem => "EXTERNAL_SYSTEM",
            ActorKind::InternalSystem => "INTERNAL_SYSTEM",
            ActorKind::AiAgent => "AI_AGENT",
            ActorKind::ScheduledProcess => "SCHEDULED_PROCESS",
        }
    }

    /// 全词表，顺序与 MLT-05-03 §4.1 列表一致。
    pub const ALL: [ActorKind; 6] = [
        ActorKind::HumanUser,
        ActorKind::BusinessRole,
        ActorKind::ExternalSystem,
        ActorKind::InternalSystem,
        ActorKind::AiAgent,
        ActorKind::ScheduledProcess,
    ];

    /// 反解，未知值返回 `None`。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == text)
    }
}

impl std::fmt::Display for ActorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Actor 值对象：`kind` 必填、`label` 非空、`reference` 可选。
///
/// `reference` 是正式系统内身份文本（ActorId 字符串等）；缺席即"仅业务描述、无系统内绑定"，
/// 合法（例如 Business Role 在早期需求阶段还没落到具体账户）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Actor {
    /// Actor 类别。
    pub kind: ActorKind,
    /// 人读标签；非空，去空白后仍须有内容。
    pub label: String,
    /// 可选：绑定的系统内身份文本（ActorId / RoleId / SystemId 等）。
    pub reference: Option<String>,
}

impl Actor {
    /// 构造一个 Actor；`label` 空白即失败（MLT-05-03 §4.1 要求 Actor 明确）。
    pub fn new(
        kind: ActorKind,
        label: impl Into<String>,
        reference: Option<String>,
    ) -> DomainResult<Self> {
        let label = label.into();
        if label.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.actor.label_non_empty",
                "Actor.label 去空白后仍须有内容（MLT-05-03 §4.1）",
            ));
        }
        let reference = reference.filter(|text| !text.trim().is_empty());
        Ok(Self {
            kind,
            label,
            reference,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn actor_kind_vocabulary_has_six_stable_values() {
        let rendered: Vec<&str> = ActorKind::ALL
            .iter()
            .copied()
            .map(ActorKind::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec![
                "HUMAN_USER",
                "BUSINESS_ROLE",
                "EXTERNAL_SYSTEM",
                "INTERNAL_SYSTEM",
                "AI_AGENT",
                "SCHEDULED_PROCESS"
            ]
        );
    }

    #[test]
    fn actor_kind_parse_is_inverse_of_as_str() {
        for kind in ActorKind::ALL {
            assert_eq!(ActorKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(ActorKind::parse("human_user"), None);
        assert_eq!(ActorKind::parse(""), None);
    }

    #[test]
    fn actor_rejects_blank_label() {
        let err = Actor::new(ActorKind::HumanUser, "   ", None).unwrap_err();
        assert_eq!(err.code, modlattice_kernel::code::BUSINESS_RULE_VIOLATION);
    }

    #[test]
    fn actor_blank_reference_is_normalized_to_none() {
        // 空 reference 不写入契约文本，避免 `{ "reference": "" }` 与 `{}` 两套等价形态并存。
        let actor = Actor::new(ActorKind::BusinessRole, "订单员", Some("   ".to_string())).unwrap();
        assert_eq!(actor.reference, None);
    }

    #[test]
    fn actor_serde_shape_is_camel_case_and_deny_unknown() {
        let actor = Actor::new(
            ActorKind::AiAgent,
            "需求分析 Agent",
            Some("agent-01".to_string()),
        )
        .unwrap();
        let value = serde_json::to_value(&actor).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "kind": "AI_AGENT",
                "label": "需求分析 Agent",
                "reference": "agent-01"
            })
        );
        // 未知字段必须被拒（lib.rs 三条纪律之一）。
        let err = serde_json::from_value::<Actor>(serde_json::json!({
            "kind": "HUMAN_USER", "label": "x", "extra": 1
        }))
        .unwrap_err();
        assert!(err.to_string().contains("extra"));
    }
}
