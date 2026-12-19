//! RequirementSpec 聚合根（MLT-05-03 §2.1 十二段结构）。
//!
//! ## 十二段职责
//!
//! | # | 段名 | 承载类型 | 必填 | 权威条款 |
//! |---|---|---|---|---|
//! | 1 | Identity | [`RequirementIdentity`]（requirement_id + 状态 + 时间戳） | 是 | §3.1 |
//! | 2 | Classification | [`RequirementCategory`] + `Vec<AssistTag>` | 是 | MLT-05-02 §6 |
//! | 3 | Statement | [`RequirementStatement`]（name + statement） | 是 | §3.1 |
//! | 4 | Context | `Vec<String>` 业务背景 + 作用范围 | 否 | §4.2 |
//! | 5 | Actors | `Vec<Actor>` | 是（≥1） | §4.1 |
//! | 6 | Trigger | [`TriggerEvent`] | 否 | §5.1 |
//! | 7 | Preconditions | `Vec<ConditionExpression>` | 否 | §5.2 |
//! | 8 | Behavior | [`Behavior`] | 是 | §6.1 |
//! | 9 | Postconditions | `Vec<PostconditionEntry>` | 否 | §6.2 / §5.3 |
//! | 10 | Constraints | `Vec<Constraint>` | 否 | §7 |
//! | 11 | AcceptanceCriteria | `Vec<AcceptanceCriterion>` | 是（≥1，§10） | §8 |
//! | 12 | Traceability | [`Traceability`] | 是 | §3.2 |
//!
//! ## 摘要单口径（ADR-017）
//!
//! [`RequirementSpec::to_value`] 输出 `serde_json::Value`，交由 `modlattice_schema::serialization`
//! 的 canonical 摘要通道（`content_digest`）计算哈希；本模块**不**自建 sha2 / 排序逻辑，
//! 避免出现第二套摘要实现。
//!
//! ## Builder 与校验的分工
//!
//! - 值对象（[`crate::Actor`] / [`crate::Constraint`] 等）在自身 `new` 里落**局部不变式**；
//! - [`RequirementSpecBuilder::build`] 落**跨段不变式**：AC 至少 1 条、Actor 至少 1 条、
//!   AC ID 唯一、Constraint ID 唯一。跨段判定无法在单值对象里做，只能收敛到聚合层。

use std::collections::HashSet;

use modlattice_kernel::{DomainResult, RequirementId};
use serde::{Deserialize, Serialize};

use crate::acceptance::AcceptanceCriterion;
use crate::actor::Actor;
use crate::behavior::Behavior;
use crate::classification::{AssistTag, RequirementCategory};
use crate::condition::ConditionExpression;
use crate::constraint::Constraint;
use crate::error::RequirementFailure;
use crate::statement::RequirementStatement;
use crate::status::RequirementStatus;
use crate::traceability::Traceability;

/// 需求身份段（§3.1）：业务 ID + 状态 + 版本号。
///
/// 与承载它的 `ModelId` 独立（ADR-002 双身份分离）：同一条 Requirement 在不同
/// Baseline 里 `revision` 递增，但 `requirement_id` 恒定。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RequirementIdentity {
    /// 业务身份（kernel UUID 文本形式）。
    pub requirement_id: RequirementId,
    /// 当前生命周期状态。
    pub status: RequirementStatus,
    /// 版本号（从 1 起递增；由应用服务在修订落库时对齐 `ModelRevision`）。
    pub revision: u64,
}

impl RequirementIdentity {
    pub fn new(requirement_id: RequirementId) -> Self {
        Self {
            requirement_id,
            status: RequirementStatus::initial(),
            revision: 1,
        }
    }
}

/// 触发事件段（§5.1）：什么导致本需求被激活。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TriggerEvent {
    /// 触发类别文本（`USER_ACTION` / `SYSTEM_EVENT` / `SCHEDULED` / `EXTERNAL_SIGNAL`）；
    /// P2-1 不做枚举化（§14 暂缓：完整触发分类学）。
    pub kind: String,
    /// 触发描述（非空）。
    pub description: String,
}

impl TriggerEvent {
    pub fn new(kind: impl Into<String>, description: impl Into<String>) -> DomainResult<Self> {
        let kind = kind.into();
        let description = description.into();
        if kind.trim().is_empty() || description.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.trigger.pair",
                "TriggerEvent 的 kind 与 description 均不得为空（MLT-05-03 §5.1）",
            ));
        }
        Ok(Self { kind, description })
    }
}

/// 后置条件条目（§6.2 / §5.3）：预期结果 + 可选条件表达式。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PostconditionEntry {
    /// 后置条件表达式（可选，缺省即"行为成功后必然"）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<ConditionExpression>,
    /// 预期结果文本（复用 behavior 模块的 ExpectedOutcome 结构）。
    pub outcome: crate::behavior::ExpectedOutcome,
}

/// Requirement 十二段聚合根（MLT-05-03 §2.1）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RequirementSpec {
    /// 段 1：身份。
    pub identity: RequirementIdentity,
    /// 段 2：分类。
    pub category: RequirementCategory,
    /// 段 2 附加：辅助标签（可空，但每个标签合法）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assist_tags: Vec<AssistTag>,
    /// 段 3：陈述。
    pub statement: RequirementStatement,
    /// 段 4：业务背景 + 作用范围。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context: Vec<String>,
    /// 段 5：主体（≥1）。
    pub actors: Vec<Actor>,
    /// 段 6：触发（可选）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<TriggerEvent>,
    /// 段 7：前置条件（可选）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub preconditions: Vec<ConditionExpression>,
    /// 段 8：行为。
    pub behavior: Behavior,
    /// 段 9：后置条件（可选）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub postconditions: Vec<PostconditionEntry>,
    /// 段 10：约束（可选）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<Constraint>,
    /// 段 11：验收标准（≥1，§10 硬约束）。
    pub acceptance_criteria: Vec<AcceptanceCriterion>,
    /// 段 12：追溯（source_references ≥ 1）。
    pub traceability: Traceability,
}

impl RequirementSpec {
    /// 起始一个 builder；`requirement_id` 是聚合根唯一的身份来源。
    pub fn builder(requirement_id: RequirementId) -> RequirementSpecBuilder {
        RequirementSpecBuilder::new(requirement_id)
    }

    /// 序列化为 `serde_json::Value`（供 canonical 摘要 + 契约验证 + Capability 输出复用）。
    ///
    /// 摘要单口径纪律：本方法**只**产出 `Value`，不计算 hash；hash 由
    /// `modlattice_schema::serialization::content_digest` 单点提供（ADR-017）。
    pub fn to_value(&self) -> serde_json::Value {
        // 值对象的 `Serialize` 派生保证形状稳定；理论上不会失败（无 IO / 无循环引用），
        // 失败时回退 `Value::Null`，避免引入 panic 路径（与 ADR-016 全同步、可预测失败一致）。
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }

    /// 反向：从 `Value` 还原（契约文本 → 领域对象）。
    pub fn from_value(value: &serde_json::Value) -> DomainResult<Self> {
        serde_json::from_value(value.clone()).map_err(|err| {
            RequirementFailure::invalid_field("requirement.spec", &format!("反序列化失败: {err}"))
        })
    }

    /// 语义化 ID 文本（供追溯 / 日志展示；不是身份，仅是渲染结果）。
    pub fn display_name(&self) -> &str {
        &self.statement.name
    }
}

/// RequirementSpec 构造器：把十二段字段以链式方式装配，最后 `build` 落跨段不变式。
#[derive(Debug, Clone)]
pub struct RequirementSpecBuilder {
    identity: RequirementIdentity,
    category: Option<RequirementCategory>,
    assist_tags: Vec<AssistTag>,
    statement: Option<RequirementStatement>,
    context: Vec<String>,
    actors: Vec<Actor>,
    trigger: Option<TriggerEvent>,
    preconditions: Vec<ConditionExpression>,
    behavior: Option<Behavior>,
    postconditions: Vec<PostconditionEntry>,
    constraints: Vec<Constraint>,
    acceptance_criteria: Vec<AcceptanceCriterion>,
    traceability: Option<Traceability>,
}

#[allow(missing_docs)]
impl RequirementSpecBuilder {
    fn new(requirement_id: RequirementId) -> Self {
        Self {
            identity: RequirementIdentity::new(requirement_id),
            category: None,
            assist_tags: Vec::new(),
            statement: None,
            context: Vec::new(),
            actors: Vec::new(),
            trigger: None,
            preconditions: Vec::new(),
            behavior: None,
            postconditions: Vec::new(),
            constraints: Vec::new(),
            acceptance_criteria: Vec::new(),
            traceability: None,
        }
    }

    pub fn status(mut self, status: RequirementStatus) -> Self {
        self.identity.status = status;
        self
    }

    pub fn revision(mut self, revision: u64) -> Self {
        self.identity.revision = revision.max(1);
        self
    }

    pub fn category(mut self, category: RequirementCategory) -> Self {
        self.category = Some(category);
        self
    }

    pub fn assist_tags(mut self, tags: Vec<AssistTag>) -> Self {
        self.assist_tags = tags;
        self
    }

    pub fn statement(mut self, statement: RequirementStatement) -> Self {
        self.statement = Some(statement);
        self
    }

    pub fn context(mut self, context: Vec<String>) -> Self {
        self.context = context
            .into_iter()
            .filter(|text| !text.trim().is_empty())
            .collect();
        self
    }

    pub fn actor(mut self, actor: Actor) -> Self {
        self.actors.push(actor);
        self
    }

    pub fn actors(mut self, actors: Vec<Actor>) -> Self {
        self.actors = actors;
        self
    }

    pub fn trigger(mut self, trigger: TriggerEvent) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn preconditions(mut self, preconditions: Vec<ConditionExpression>) -> Self {
        self.preconditions = preconditions;
        self
    }

    pub fn behavior(mut self, behavior: Behavior) -> Self {
        self.behavior = Some(behavior);
        self
    }

    pub fn postconditions(mut self, postconditions: Vec<PostconditionEntry>) -> Self {
        self.postconditions = postconditions;
        self
    }

    pub fn constraints(mut self, constraints: Vec<Constraint>) -> Self {
        self.constraints = constraints;
        self
    }

    pub fn acceptance_criteria(mut self, criteria: Vec<AcceptanceCriterion>) -> Self {
        self.acceptance_criteria = criteria;
        self
    }

    pub fn traceability(mut self, traceability: Traceability) -> Self {
        self.traceability = Some(traceability);
        self
    }

    /// 收敛跨段不变式；缺段即 missing_field，重复 ID 即 duplicate。
    pub fn build(self) -> DomainResult<RequirementSpec> {
        let category = self
            .category
            .ok_or_else(|| RequirementFailure::missing_field("category", "MLT-05-03 §2.1 段 2"))?;
        let statement = self
            .statement
            .ok_or_else(|| RequirementFailure::missing_field("statement", "MLT-05-03 §2.1 段 3"))?;
        let behavior = self
            .behavior
            .ok_or_else(|| RequirementFailure::missing_field("behavior", "MLT-05-03 §2.1 段 8"))?;
        let traceability = self.traceability.ok_or_else(|| {
            RequirementFailure::missing_field("traceability", "MLT-05-03 §2.1 段 12")
        })?;

        if self.actors.is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.actor.min_one",
                "Requirement 至少一个 Actor（MLT-05-03 §4.1）",
            ));
        }
        if self.acceptance_criteria.is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.acceptance.min_one",
                "Requirement 至少一条 AC（MLT-05-03 §10 可验证性）",
            ));
        }

        // AC / Constraint ID 在聚合内唯一（AC 是追溯锚点，重复即破坏 §8.1 独立身份纪律）。
        let mut seen_ac: HashSet<&str> = HashSet::new();
        for ac in &self.acceptance_criteria {
            if !seen_ac.insert(ac.id.as_str()) {
                return Err(RequirementFailure::duplicate(
                    "acceptanceCriteria.id",
                    &ac.id,
                ));
            }
        }
        let mut seen_c: HashSet<&str> = HashSet::new();
        for c in &self.constraints {
            if !seen_c.insert(c.id.as_str()) {
                return Err(RequirementFailure::duplicate("constraints.id", &c.id));
            }
        }

        Ok(RequirementSpec {
            identity: self.identity,
            category,
            assist_tags: self.assist_tags,
            statement,
            context: self.context,
            actors: self.actors,
            trigger: self.trigger,
            preconditions: self.preconditions,
            behavior,
            postconditions: self.postconditions,
            constraints: self.constraints,
            acceptance_criteria: self.acceptance_criteria,
            traceability,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use crate::acceptance::{AcceptancePriority, AcceptanceStatus, VerificationMethod};
    use crate::actor::ActorKind;

    use super::*;

    fn new_id() -> RequirementId {
        RequirementId::generate()
    }

    fn minimal_actor() -> Actor {
        Actor::new(ActorKind::HumanUser, "客户", None).unwrap()
    }

    fn minimal_behavior() -> Behavior {
        Behavior::new("客户", "订单", "查询", None).unwrap()
    }

    fn minimal_ac() -> AcceptanceCriterion {
        AcceptanceCriterion::new(
            "ac-1",
            "查询响应可观察",
            VerificationMethod::Test,
            "P95 ≤ 500ms",
            AcceptancePriority::Major,
            AcceptanceStatus::NotEvaluated,
            None,
            Vec::new(),
            None,
        )
        .unwrap()
    }

    fn minimal_statement() -> RequirementStatement {
        RequirementStatement::new("查询订单", "系统应允许客户按订单号查询订单状态").unwrap()
    }

    fn minimal_traceability() -> Traceability {
        Traceability::with_sources(vec!["doc-001#section-2".into()]).unwrap()
    }

    fn base_builder() -> RequirementSpecBuilder {
        RequirementSpec::builder(new_id())
            .category(RequirementCategory::Functional)
            .statement(minimal_statement())
            .actor(minimal_actor())
            .behavior(minimal_behavior())
            .acceptance_criteria(vec![minimal_ac()])
            .traceability(minimal_traceability())
    }

    #[test]
    fn minimal_build_produces_seven_state_initial() {
        let spec = base_builder().build().unwrap();
        assert_eq!(spec.identity.status, RequirementStatus::Imported);
        assert_eq!(spec.identity.revision, 1);
        assert_eq!(spec.actors.len(), 1);
        assert_eq!(spec.acceptance_criteria.len(), 1);
    }

    #[test]
    fn missing_required_section_is_rejected() {
        let err = RequirementSpec::builder(new_id())
            .category(RequirementCategory::Functional)
            .statement(minimal_statement())
            .actor(minimal_actor())
            .behavior(minimal_behavior())
            .acceptance_criteria(vec![minimal_ac()])
            // 无 traceability
            .build()
            .unwrap_err();
        assert!(err.message.contains("traceability"));
    }

    #[test]
    fn empty_actors_rejected() {
        let err = RequirementSpec::builder(new_id())
            .category(RequirementCategory::Functional)
            .statement(minimal_statement())
            .behavior(minimal_behavior())
            .acceptance_criteria(vec![minimal_ac()])
            .traceability(minimal_traceability())
            .build()
            .unwrap_err();
        assert!(err.message.contains("actor.min_one"));
    }

    #[test]
    fn empty_acceptance_criteria_rejected() {
        let err = RequirementSpec::builder(new_id())
            .category(RequirementCategory::Functional)
            .statement(minimal_statement())
            .actor(minimal_actor())
            .behavior(minimal_behavior())
            .traceability(minimal_traceability())
            .build()
            .unwrap_err();
        assert!(err.message.contains("acceptance.min_one"));
    }

    #[test]
    fn duplicate_ac_id_is_rejected() {
        let err = base_builder()
            .acceptance_criteria(vec![minimal_ac(), minimal_ac()])
            .build()
            .unwrap_err();
        assert!(err.message.contains("acceptanceCriteria.id"));
    }

    #[test]
    fn to_value_is_camel_case_and_skips_optionals() {
        let spec = base_builder().build().unwrap();
        let value = spec.to_value();
        assert!(value.get("identity").is_some());
        assert!(value.get("acceptanceCriteria").is_some());
        // 未设置的可选段被 skip。
        assert!(value.get("trigger").is_none());
        assert!(value.get("constraints").is_none());
        assert!(value.get("context").is_none());
    }

    #[test]
    fn serde_roundtrip_preserves_structure() {
        let spec = base_builder().build().unwrap();
        let value = spec.to_value();
        let back = RequirementSpec::from_value(&value).unwrap();
        assert_eq!(spec, back);
    }
}
