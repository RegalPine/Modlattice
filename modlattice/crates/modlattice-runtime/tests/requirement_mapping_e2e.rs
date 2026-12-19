//! P2-4 端到端：`requirement.model.map` 能力（MLT-05-07 §4 + ARCH-006 §9）。
//!
//! **测试边界**：直接构造 `RequirementModelingHandler` + `CapabilityInput`，验证
//! Handler → `map_requirement` / `map_requirements` → 骨架 + 追溯边集合的三段收敛；
//! 与仓储层的 `RequirementAssociation` 落地属 P2-6 完整转换链路，本文件只做契约侧
//! 断言（延续 `requirement_e2e.rs` / `requirement_source_e2e.rs` 的零 Mock 纪律）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_capability::{CapabilityHandler, CapabilityInput, SideEffect};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    Comparator, Constraint, ConstraintKind, NumericConstraint, RequirementCategory, RequirementId,
    RequirementSpec, RequirementStatement, Traceability, VerificationMethod,
};
use modlattice_runtime::capability::requirement::{
    RequirementModelingHandler, requirement_catalogue,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn unique_tag() -> String {
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("p24-{}-{seq}", std::process::id())
}

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

fn spec_with(
    target: &str,
    actor: &str,
    action: &str,
    constraints: usize,
    acs: usize,
) -> RequirementSpec {
    let actor_obj = Actor::new(ActorKind::HumanUser, actor, None).unwrap();
    let behavior = Behavior::new(actor, target, action, None).unwrap();
    let ac_list: Vec<AcceptanceCriterion> = (0..acs.max(1))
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
        .collect();
    let constraints_list: Vec<Constraint> = (0..constraints)
        .map(|i| {
            Constraint::new(
                format!("c-{i}"),
                ConstraintKind::Technical,
                format!("性能约束 {i}"),
                "查询接口",
                "SLA",
                "日志",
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
        .collect();
    RequirementSpec::builder(RequirementId::generate())
        .category(RequirementCategory::Functional)
        .statement(
            RequirementStatement::new("映射样本", "系统应允许客户按订单号查询订单状态").unwrap(),
        )
        .actor(actor_obj)
        .behavior(behavior)
        .constraints(constraints_list)
        .acceptance_criteria(ac_list)
        .traceability(Traceability::with_sources(vec!["doc#1".into()]).unwrap())
        .build()
        .unwrap()
}

fn invoke(body: serde_json::Value) -> serde_json::Value {
    let spec = requirement_catalogue()
        .iter()
        .find(|s| s.id == "requirement.model.map")
        .expect("requirement.model.map 必须登记");
    let handler = RequirementModelingHandler::new(spec);
    let out = handler
        .execute(&ctx(), CapabilityInput::new(body))
        .expect("requirement.model.map 执行失败");
    out.into_value()
}

// ─────────────────────────── 用例 1：单条映射 happy path ───────────────────────────

#[test]
fn map_single_spec_emits_business_objects_and_events() {
    let spec = spec_with("订单", "客户", "查询", 0, 1);
    let out = invoke(serde_json::json!({
        "specs": [spec.to_value()],
        "mode": "single",
    }));
    let skeleton = out.get("skeleton").unwrap();
    let objects = skeleton.get("businessObjects").unwrap().as_array().unwrap();
    let events = skeleton.get("domainEvents").unwrap().as_array().unwrap();
    assert!(objects.iter().any(|o| o["name"] == "订单"));
    assert!(objects.iter().any(|o| o["name"] == "客户"));
    assert!(events.iter().any(|e| e["name"] == "查询"));
    assert_eq!(out["mode"], "single");
    assert_eq!(out["inputCount"], 1);
}

// ─────────────────────────── 用例 2：追溯边自动补全 ───────────────────────────

#[test]
fn associations_are_automatically_emitted() {
    let spec = spec_with("订单", "客户", "查询", 2, 3);
    let out = invoke(serde_json::json!({
        "specs": [spec.to_value()],
        "mode": "single",
    }));
    let assocs = out.get("associations").unwrap().as_array().unwrap();
    let satisfies = assocs.iter().filter(|a| a["kind"] == "SATISFIES").count();
    let refines = assocs.iter().filter(|a| a["kind"] == "REFINES").count();
    let derived = assocs
        .iter()
        .filter(|a| a["kind"] == "DERIVED_FROM")
        .count();
    // 3 条 AC → 3 SATISFIES；2 条约束同 unit=ms 去重 → 1 REFINES；
    // 至少 3 条 DERIVED_FROM（target + actor_label + action）。
    assert_eq!(satisfies, 3);
    assert_eq!(refines, 1);
    assert!(
        derived >= 3,
        "DERIVED_FROM 应覆盖 target/actor/action，实测 {derived}"
    );
}

// ─────────────────────────── 用例 3：批量映射按 name 合并 ───────────────────────────

#[test]
fn batch_mode_merges_by_name() {
    let a = spec_with("订单", "客户", "查询", 0, 1);
    let b = spec_with("订单", "客户", "取消", 0, 1);
    let out = invoke(serde_json::json!({
        "specs": [a.to_value(), b.to_value()],
        "mode": "batch",
    }));
    let objects = out["skeleton"]["businessObjects"].as_array().unwrap();
    let events = out["skeleton"]["domainEvents"].as_array().unwrap();
    // 订单在两条 spec 中同名 → 合并去重只留一份。
    let order_count = objects.iter().filter(|o| o["name"] == "订单").count();
    assert_eq!(order_count, 1);
    // 查询 / 取消 是两个不同 event。
    assert_eq!(events.len(), 2);
    assert_eq!(out["inputCount"], 2);
}

// ─────────────────────────── 用例 4：association 保留每条 spec 的 requirement_id ───────────────────────────

#[test]
fn associations_carry_distinct_requirement_ids() {
    let a = spec_with("订单", "客户", "查询", 0, 1);
    let b = spec_with("库存", "仓库", "盘点", 0, 1);
    let a_id = a.identity.requirement_id.to_text();
    let b_id = b.identity.requirement_id.to_text();
    let out = invoke(serde_json::json!({
        "specs": [a.to_value(), b.to_value()],
    }));
    let assocs = out["associations"].as_array().unwrap();
    let from_a = assocs
        .iter()
        .filter(|x| x["requirementId"] == a_id.as_str())
        .count();
    let from_b = assocs
        .iter()
        .filter(|x| x["requirementId"] == b_id.as_str())
        .count();
    assert!(from_a >= 3, "spec A 应至少 3 条追溯边，实测 {from_a}");
    assert!(from_b >= 3, "spec B 应至少 3 条追溯边，实测 {from_b}");
}

// ─────────────────────────── 用例 5：空 specs 拒绝 ───────────────────────────

#[test]
fn empty_specs_array_is_rejected() {
    let spec = requirement_catalogue()
        .iter()
        .find(|s| s.id == "requirement.model.map")
        .unwrap();
    let handler = RequirementModelingHandler::new(spec);
    let err = handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({ "specs": [] })),
        )
        .expect_err("空 specs 应被拒绝");
    assert!(
        err.message().contains("至少一条") || err.message().contains("minItems"),
        "错误消息应给出规格提示，实测：{}",
        err.message()
    );
}

// ─────────────────────────── 用例 6：缺 specs 字段拒绝 ───────────────────────────

#[test]
fn missing_specs_field_is_rejected() {
    let spec = requirement_catalogue()
        .iter()
        .find(|s| s.id == "requirement.model.map")
        .unwrap();
    let handler = RequirementModelingHandler::new(spec);
    let err = handler
        .execute(&ctx(), CapabilityInput::new(serde_json::json!({})))
        .expect_err("缺 specs 应被拒绝");
    let _ = unique_tag();
    assert!(err.message().contains("specs"));
}

// ─────────────────────────── 用例 7：契约登记形态 ───────────────────────────

#[test]
fn catalogue_row_is_r1_model_mutation_with_request_key() {
    let spec = requirement_catalogue()
        .iter()
        .find(|s| s.id == "requirement.model.map")
        .unwrap();
    assert_eq!(spec.permission, "requirement:model-map");
    assert!(matches!(spec.side_effect, SideEffect::ModelMutation));
    let definition = spec.definition().unwrap();
    assert_eq!(
        definition.risk_level(),
        modlattice_capability::RiskLevel::R1
    );
}

// ─────────────────────────── 用例 8：single 模式忽略第二项 ───────────────────────────

#[test]
fn single_mode_only_maps_first_spec() {
    let a = spec_with("订单", "客户", "查询", 0, 1);
    let b = spec_with("库存", "仓库", "盘点", 0, 1);
    let out = invoke(serde_json::json!({
        "specs": [a.to_value(), b.to_value()],
        "mode": "single",
    }));
    // single 模式下只处理 specs[0]：不应出现「库存」业务对象。
    let objects = out["skeleton"]["businessObjects"].as_array().unwrap();
    assert!(!objects.iter().any(|o| o["name"] == "库存"));
    assert_eq!(out["inputCount"], 2);
}
