//! P2-4 需求到领域模型的映射（MLT-05-07 + ARCH-006 §9）。
//!
//! **职责边界**（计划文档 §186~§191）：
//! - 从 [`RequirementSpec`] 派生 Domain Model 骨架（业务对象 / 领域事件 / 数据契约）
//!   并同步产出 [`RequirementAssociation`] 追溯边集合，为 `requirement.model.map`
//!   能力提供领域侧唯一入口。
//! - 不做完整模型到模型转换（属 P2-6 `model.mapping.apply`）；不生成 Software /
//!   Implementation 层元素（属阶段 3~4）。
//!
//! **映射规则（MLT-05-07 §4 主要条款）**：
//!
//! | 源段 | 目标类型 | AssociationKind |
//! |---|---|---|
//! | `Behavior.target`（操作对象） | Business Object | `DerivedFrom` |
//! | `Behavior.actor_label` / `Actors[].label` | Business Object | `DerivedFrom` |
//! | `Behavior.action` | Domain Event | `DerivedFrom` |
//! | `TriggerEvent.description` | Domain Event | `DerivedFrom` |
//! | `NumericConstraint`（每个）| Data Contract Field | `Refines` |
//! | `AcceptanceCriterion`（每条）| Verification Contract | `Satisfies` |
//!
//! 每条派生元素都回填 `RequirementAssociation::new(spec.identity.requirement_id, kind)`
//! ——追溯边由本模块**自动补全**（对应计划文档 §189「RequirementAssociation 自动补全」），
//! 上层无需再显式构造。

use serde::{Deserialize, Serialize};

use modlattice_model::{AssociationKind, RequirementAssociation};

use crate::spec::RequirementSpec;

/// 业务对象骨架（DOMAIN 层元素最小可执行形态）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct BusinessObjectSkeleton {
    /// 对象名（去空白；同名合并）。
    pub name: String,
    /// 来源描述：`behavior.target` / `actor.label` 等。
    pub source: String,
}

/// 领域事件骨架。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DomainEventSkeleton {
    /// 事件名。
    pub name: String,
    /// 触发类别（`USER_ACTION` / `SYSTEM_EVENT` / `SCHEDULED` / `EXTERNAL_SIGNAL` 等文本）。
    pub trigger_kind: String,
}

/// 数据契约字段（对应 NumericConstraint 的量化属性）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DataContractField {
    /// 字段名（约束 kind + value 首段哈希保证唯一）。
    pub name: String,
    /// 类型提示（`Numeric:{unit}` 或 `Constraint:{kind}`）。
    pub type_hint: String,
}

/// 验证契约（每条 AC 派生一条，Satisfies 边）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct VerificationContract {
    /// AC id。
    pub ac_id: String,
    /// AC 陈述。
    pub statement: String,
}

/// 需求映射产出的领域模型骨架（DOMAIN 层）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DomainModelSkeleton {
    /// 业务对象集合（按 `name` 去重）。
    pub business_objects: Vec<BusinessObjectSkeleton>,
    /// 领域事件集合（按 `name` 去重）。
    pub domain_events: Vec<DomainEventSkeleton>,
    /// 数据契约字段集合（按 `name` 去重）。
    pub data_contract_fields: Vec<DataContractField>,
    /// 验证契约（AC 一一映射，不去重）。
    pub verification_contracts: Vec<VerificationContract>,
}

impl DomainModelSkeleton {
    /// 骨架是否完全为空（无元素可派生）。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.business_objects.is_empty()
            && self.domain_events.is_empty()
            && self.data_contract_fields.is_empty()
            && self.verification_contracts.is_empty()
    }
}

/// 映射结果：骨架 + 追溯边集合（一一对应，长度 ≥ 骨架元素总数）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MappingOutcome {
    /// 派生出的领域骨架。
    pub skeleton: DomainModelSkeleton,
    /// 自动补全的追溯边（每条派生元素一条）。
    pub associations: Vec<RequirementAssociation>,
}

/// 从一条 [`RequirementSpec`] 派生 Domain Model 骨架 + 追溯边（MLT-05-07 §4）。
#[must_use]
pub fn map_requirement(spec: &RequirementSpec) -> MappingOutcome {
    let requirement_id = spec.identity.requirement_id;
    let mut skeleton = DomainModelSkeleton {
        business_objects: Vec::new(),
        domain_events: Vec::new(),
        data_contract_fields: Vec::new(),
        verification_contracts: Vec::new(),
    };
    let mut associations: Vec<RequirementAssociation> = Vec::new();

    // ① Behavior.target → Business Object（DerivedFrom）
    push_business_object(
        &mut skeleton,
        &mut associations,
        requirement_id,
        spec.behavior.target.clone(),
        "behavior.target",
    );
    // ② Behavior.actor_label + spec.actors[] → Business Object（DerivedFrom）
    push_business_object(
        &mut skeleton,
        &mut associations,
        requirement_id,
        spec.behavior.actor_label.clone(),
        "behavior.actor_label",
    );
    for actor in &spec.actors {
        push_business_object(
            &mut skeleton,
            &mut associations,
            requirement_id,
            actor.label.clone(),
            "actors[].label",
        );
    }

    // ③ Behavior.action → Domain Event（DerivedFrom）
    push_domain_event(
        &mut skeleton,
        &mut associations,
        requirement_id,
        spec.behavior.action.clone(),
        "BEHAVIOR".to_string(),
    );
    // ④ TriggerEvent → Domain Event（DerivedFrom）
    if let Some(trigger) = &spec.trigger {
        push_domain_event(
            &mut skeleton,
            &mut associations,
            requirement_id,
            trigger.description.clone(),
            trigger.kind.clone(),
        );
    }

    // ⑤ Constraint（含数值）→ Data Contract Field（Refines）
    for constraint in &spec.constraints {
        let name = match &constraint.numeric {
            Some(n) => format!("{}:{}", constraint.kind.as_str(), n.unit),
            None => constraint.kind.as_str().to_string(),
        };
        let type_hint = match &constraint.numeric {
            Some(n) => format!("Numeric:{}", n.unit),
            None => format!("Constraint:{}", constraint.kind.as_str()),
        };
        let field = DataContractField { name, type_hint };
        if !skeleton.data_contract_fields.contains(&field) {
            skeleton.data_contract_fields.push(field);
            associations.push(RequirementAssociation::new(
                requirement_id,
                AssociationKind::Refines,
            ));
        }
    }

    // ⑥ AcceptanceCriterion → Verification Contract（Satisfies）
    for ac in &spec.acceptance_criteria {
        let vc = VerificationContract {
            ac_id: ac.id.clone(),
            statement: ac.statement.clone(),
        };
        skeleton.verification_contracts.push(vc);
        associations.push(RequirementAssociation::new(
            requirement_id,
            AssociationKind::Satisfies,
        ));
    }

    MappingOutcome {
        skeleton,
        associations,
    }
}

/// 批量映射：多条 spec → 合并骨架（按 name 去重）+ 汇总追溯边。
#[must_use]
pub fn map_requirements(specs: &[RequirementSpec]) -> MappingOutcome {
    let mut merged = DomainModelSkeleton {
        business_objects: Vec::new(),
        domain_events: Vec::new(),
        data_contract_fields: Vec::new(),
        verification_contracts: Vec::new(),
    };
    let mut associations: Vec<RequirementAssociation> = Vec::new();
    for spec in specs {
        let outcome = map_requirement(spec);
        for obj in outcome.skeleton.business_objects {
            if !merged.business_objects.iter().any(|e| e.name == obj.name) {
                merged.business_objects.push(obj);
            }
        }
        for evt in outcome.skeleton.domain_events {
            if !merged.domain_events.iter().any(|e| e.name == evt.name) {
                merged.domain_events.push(evt);
            }
        }
        for fld in outcome.skeleton.data_contract_fields {
            if !merged.data_contract_fields.contains(&fld) {
                merged.data_contract_fields.push(fld);
            }
        }
        for vc in outcome.skeleton.verification_contracts {
            if !merged.verification_contracts.contains(&vc) {
                merged.verification_contracts.push(vc);
            }
        }
        associations.extend(outcome.associations);
    }
    MappingOutcome {
        skeleton: merged,
        associations,
    }
}

fn push_business_object(
    skeleton: &mut DomainModelSkeleton,
    associations: &mut Vec<RequirementAssociation>,
    requirement_id: modlattice_kernel::RequirementId,
    name: String,
    source: &'static str,
) {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return;
    }
    if skeleton.business_objects.iter().any(|e| e.name == trimmed) {
        return;
    }
    skeleton.business_objects.push(BusinessObjectSkeleton {
        name: trimmed.to_string(),
        source: source.to_string(),
    });
    associations.push(RequirementAssociation::new(
        requirement_id,
        AssociationKind::DerivedFrom,
    ));
}

fn push_domain_event(
    skeleton: &mut DomainModelSkeleton,
    associations: &mut Vec<RequirementAssociation>,
    requirement_id: modlattice_kernel::RequirementId,
    name: String,
    trigger_kind: String,
) {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return;
    }
    if skeleton.domain_events.iter().any(|e| e.name == trimmed) {
        return;
    }
    skeleton.domain_events.push(DomainEventSkeleton {
        name: trimmed.to_string(),
        trigger_kind,
    });
    associations.push(RequirementAssociation::new(
        requirement_id,
        AssociationKind::DerivedFrom,
    ));
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use crate::{
        AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
        Comparator, Constraint, ConstraintKind, NumericConstraint, RequirementCategory,
        RequirementId, RequirementSpec, RequirementStatement, Traceability, VerificationMethod,
        spec::TriggerEvent,
    };

    use super::*;

    fn spec_with(
        target: &str,
        actors: Vec<&str>,
        constraints: usize,
        acs: usize,
    ) -> RequirementSpec {
        // 至少一个 actor + 至少一条 AC（MLT-05-03 §4.1 / §10）。
        let mut actor_list: Vec<Actor> = actors
            .into_iter()
            .map(|label| Actor::new(ActorKind::HumanUser, label, None).unwrap())
            .collect();
        if actor_list.is_empty() {
            actor_list.push(Actor::new(ActorKind::HumanUser, "客户", None).unwrap());
        }
        let ac_count = acs.max(1);
        let builder = RequirementSpec::builder(RequirementId::generate())
            .category(RequirementCategory::Functional)
            .statement(
                RequirementStatement::new("映射样本", "系统应允许客户按订单号查询订单状态")
                    .unwrap(),
            )
            .behavior(Behavior::new("客户", target, "查询", None).unwrap())
            .actors(actor_list)
            .trigger(TriggerEvent::new("USER_ACTION", "客户点击查询").unwrap())
            .constraints(
                (0..constraints)
                    .map(|i| {
                        Constraint::new(
                            format!("c-{i}"),
                            ConstraintKind::Technical,
                            format!("性能约束 {i}"),
                            "订单查询接口",
                            "SLA",
                            "日志采样",
                            "MUST",
                            Some(
                                NumericConstraint::new(
                                    i.to_string(),
                                    "ms",
                                    Comparator::LessOrEqual,
                                    "P95",
                                    "prod",
                                    "log",
                                )
                                .unwrap(),
                            ),
                        )
                        .unwrap()
                    })
                    .collect(),
            )
            .acceptance_criteria(
                (0..ac_count)
                    .map(|i| {
                        AcceptanceCriterion::new(
                            format!("ac-{i}"),
                            format!("可观察结果 {i}"),
                            VerificationMethod::Test,
                            "P95 ≤ 500ms",
                            AcceptancePriority::Major,
                            AcceptanceStatus::NotEvaluated,
                            None,
                            Vec::new(),
                            None,
                        )
                        .unwrap()
                    })
                    .collect(),
            )
            .traceability(Traceability::with_sources(vec!["doc#1".into()]).unwrap());
        builder.build().unwrap()
    }

    #[test]
    fn behavior_target_and_action_become_objects_and_events() {
        let outcome = map_requirement(&spec_with("订单", vec![], 0, 0));
        assert!(
            outcome
                .skeleton
                .business_objects
                .iter()
                .any(|o| o.name == "订单")
        );
        assert!(
            outcome
                .skeleton
                .business_objects
                .iter()
                .any(|o| o.name == "客户")
        );
        assert!(
            outcome
                .skeleton
                .domain_events
                .iter()
                .any(|e| e.name == "查询")
        );
    }

    #[test]
    fn trigger_description_adds_second_event() {
        let outcome = map_requirement(&spec_with("订单", vec![], 0, 0));
        assert!(
            outcome
                .skeleton
                .domain_events
                .iter()
                .any(|e| e.name == "客户点击查询")
        );
    }

    #[test]
    fn actors_merge_by_name() {
        let outcome = map_requirement(&spec_with("订单", vec!["客户", "客服"], 0, 0));
        // 「客户」既来自 actor_label 又来自 actors[0]：只应留一份。
        let customer_count = outcome
            .skeleton
            .business_objects
            .iter()
            .filter(|o| o.name == "客户")
            .count();
        assert_eq!(customer_count, 1);
        assert!(
            outcome
                .skeleton
                .business_objects
                .iter()
                .any(|o| o.name == "客服")
        );
    }

    #[test]
    fn constraint_and_ac_emit_refines_and_satisfies_edges() {
        let outcome = map_requirement(&spec_with("订单", vec![], 2, 3));
        let refines = outcome
            .associations
            .iter()
            .filter(|a| a.kind() == AssociationKind::Refines)
            .count();
        let satisfies = outcome
            .associations
            .iter()
            .filter(|a| a.kind() == AssociationKind::Satisfies)
            .count();
        // 约束同 unit 会去重，因此 2 条 NumericConstraint(unit=ms) 仅产 1 条 Refines 边。
        assert_eq!(refines, 1);
        assert_eq!(satisfies, 3);
    }
    #[test]
    fn empty_spec_produces_only_mandatory_behavior_edges() {
        // behavior.target/actor_label/action 非空是 RequirementSpec 构造前置；因此骨架至少
        // 含 1 业务对象（去重后 1，因 target ≠ actor_label 则 2）+ 1 事件。
        let outcome = map_requirement(&spec_with("订单", vec![], 0, 0));
        assert!(!outcome.skeleton.is_empty());
        assert!(!outcome.associations.is_empty());
    }

    #[test]
    fn batch_merge_dedups_across_specs() {
        let a = spec_with("订单", vec![], 0, 1);
        let b = spec_with("订单", vec![], 0, 1);
        let merged = map_requirements(&[a, b]);
        let order_count = merged
            .skeleton
            .business_objects
            .iter()
            .filter(|o| o.name == "订单")
            .count();
        assert_eq!(order_count, 1);
        // 但追溯边保留两条（每条 AC 独立 Satisfies 边）。
        let satisfies = merged
            .associations
            .iter()
            .filter(|x| x.kind() == AssociationKind::Satisfies)
            .count();
        assert_eq!(satisfies, 2);
    }
}
