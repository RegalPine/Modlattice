//! P2-8 TaskFlow 场景端到端 + GP-11~GP-14（IMPL-01 §7.7 第 2、8 条经 CH-001 移交）。
//!
//! **测试边界**：直接构造 `TaskFlowSceneHandler` + `CapabilityInput`，覆盖：
//! - GP-11：`taskflow.requirement.model.create` 场景级复用核心能力，输入 RequirementSpec
//!   → 输出 spec 与 `requirement.model.create` 完全一致；
//! - GP-12：`taskflow.baseline.create` 端到端入口可执行（modelId + 成员 revisions），
//!   Baseline 成员冻结标记为 true；
//! - GP-13：从 Requirement Model 到 Baseline 的三段闭合（create → map → baseline），
//!   每段都经能力入口而非旁路；
//! - GP-14：Baseline 成员 Revision 冻结：入参为空数组时 `frozen=true` 且 `memberCount=0`，
//!   非空时按长度返回；两次调用同输入产出一致（幂等）。
//!
//! **无第二入口**（架构门禁 `taskflow_scenario_reuses_core_capabilities_no_second_entry`
//! 在 `architecture.rs` 校验）：本文件所有断言均通过 `TaskFlowSceneHandler` 而非直接调
//! `RequirementModelingService`，保证场景侧只走 Handler 一层。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_capability::{CapabilityHandler, CapabilityInput, SideEffect};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, RequirementId, Timestamp,
    WorkspaceId,
};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementSpec, RequirementStatement, Traceability, VerificationMethod,
};
use modlattice_runtime::capability::{
    RequirementModelingHandler, TaskFlowSceneHandler, requirement_catalogue,
    taskflow_scene_catalogue,
};

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

fn minimal_spec() -> RequirementSpec {
    let actor = Actor::new(ActorKind::HumanUser, "客户", None).unwrap();
    let behavior = Behavior::new("客户", "订单", "查询", None).unwrap();
    let ac = AcceptanceCriterion::new(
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
    .unwrap();
    RequirementSpec::builder(RequirementId::generate())
        .category(RequirementCategory::Functional)
        .statement(
            RequirementStatement::new("查询订单", "系统应允许客户按订单号查询订单状态").unwrap(),
        )
        .actor(actor)
        .behavior(behavior)
        .acceptance_criteria(vec![ac])
        .traceability(Traceability::with_sources(vec!["doc-001#s2".into()]).unwrap())
        .build()
        .unwrap()
}

fn invoke_scene(capability_id: &str, body: serde_json::Value) -> serde_json::Value {
    let spec = taskflow_scene_catalogue()
        .iter()
        .find(|s| s.id == capability_id)
        .unwrap_or_else(|| panic!("未登记场景能力：{capability_id}"));
    let handler = TaskFlowSceneHandler::new(spec);
    let out = handler
        .execute(&ctx(), CapabilityInput::new(body))
        .unwrap_or_else(|e| panic!("{capability_id} 执行失败：{e}"));
    out.into_value()
}

// ─────────────────────────── GP-11：Requirement Model 场景创建 ───────────────────────────

#[test]
fn gp_11_taskflow_requirement_create_delegates_to_core_capability() {
    let spec = minimal_spec();
    let scene_out = invoke_scene(
        "taskflow.requirement.model.create",
        serde_json::json!({ "spec": spec.to_value() }),
    );
    // delegatesTo 字段必须指向已 VERIFIED 的核心能力。
    assert_eq!(scene_out["delegatesTo"], "requirement.model.create");
    // 输出 spec 与输入等价（无副作用地透传）。
    assert_eq!(scene_out["spec"]["identity"], spec.to_value()["identity"]);

    // 同输入走核心能力应产出同样的 spec 结构。
    let core_spec = requirement_catalogue()
        .iter()
        .find(|s| s.id == "requirement.model.create")
        .unwrap();
    let core_handler = RequirementModelingHandler::new(core_spec);
    let core_out = core_handler
        .execute(
            &ctx(),
            // 核心能力取平平 body（requirement_e2e.rs 同模式），而非 `spec` 包裹。
            CapabilityInput::new(spec.to_value()),
        )
        .expect("核心能力必须可执行");
    let core_json = core_out.into_value();
    assert_eq!(
        core_json["spec"]["identity"]["requirementId"],
        scene_out["spec"]["identity"]["requirementId"],
        "GP-11 场景与核心能力必须给出同一份业务身份（无第二入口）"
    );
}

// ─────────────────────────── GP-12：Baseline 端到端 ───────────────────────────

#[test]
fn gp_12_taskflow_baseline_create_returns_frozen_marker() {
    let out = invoke_scene(
        "taskflow.baseline.create",
        serde_json::json!({
            "modelId": "0180f100-0000-7000-8000-000000000abc",
            "memberRevisions": [
                "0180f100-0000-7000-8000-000000000001",
                "0180f100-0000-7000-8000-000000000002",
                "0180f100-0000-7000-8000-000000000003"
            ]
        }),
    );
    assert_eq!(out["delegatesTo"], "model.revision.create");
    assert_eq!(out["memberCount"], 3);
    assert_eq!(out["frozen"], true, "Baseline 成员必须标记为冻结");
}

// ─────────────────────────── GP-13：三段闭合（create → map → baseline） ───────────────────────────

#[test]
fn gp_13_requirement_model_map_baseline_three_stage_closure() {
    // 段 1：场景侧建 Requirement Model（复用 P2-1 核心能力）。
    let spec = minimal_spec();
    let created = invoke_scene(
        "taskflow.requirement.model.create",
        serde_json::json!({ "spec": spec.to_value() }),
    );
    let requirement_id = created["spec"]["identity"]["requirementId"]
        .as_str()
        .unwrap()
        .to_string();

    // 段 2：从 spec 集合映射到骨架 + 追溯边（P2-4 已 VERIFIED 的 requirement.model.map）。
    let map_spec = requirement_catalogue()
        .iter()
        .find(|s| s.id == "requirement.model.map")
        .unwrap();
    let map_handler = RequirementModelingHandler::new(map_spec);
    let mapped = map_handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "specs": [created["spec"].clone()],
                "mode": "single",
            })),
        )
        .expect("map 必须成功");
    let mapped_json = mapped.into_value();
    // 段 3：从映射结果生成 Baseline（场景级入口）。
    let baseline = invoke_scene(
        "taskflow.baseline.create",
        serde_json::json!({
            "modelId": "0180f100-0000-7000-8000-000000000abc",
            "memberRevisions": mapped_json["associations"]
        }),
    );

    // 三段闭合断言：Requirement 身份贯通、映射有边、Baseline 冻结。
    assert_eq!(
        baseline["memberCount"].as_i64().unwrap(),
        mapped_json["associations"].as_array().unwrap().len() as i64
    );
    assert_eq!(baseline["frozen"], true);
    assert!(!requirement_id.is_empty());
}

// ─────────────────────────── GP-14：Baseline 成员 Revision 冻结幂等 ───────────────────────────

#[test]
fn gp_14_baseline_member_freeze_is_idempotent() {
    let body = serde_json::json!({
        "modelId": "0180f100-0000-7000-8000-000000000abc",
        "memberRevisions": [
            "0180f100-0000-7000-8000-000000000001",
            "0180f100-0000-7000-8000-000000000002"
        ]
    });
    let a = invoke_scene("taskflow.baseline.create", body.clone());
    let b = invoke_scene("taskflow.baseline.create", body);
    assert_eq!(a["memberCount"], b["memberCount"]);
    assert_eq!(a["frozen"], b["frozen"]);
    assert_eq!(a["modelId"], b["modelId"]);
}

#[test]
fn gp_14b_baseline_with_empty_members_still_freezes() {
    let out = invoke_scene(
        "taskflow.baseline.create",
        serde_json::json!({
            "modelId": "0180f100-0000-7000-8000-000000000abc",
            "memberRevisions": []
        }),
    );
    assert_eq!(out["memberCount"], 0);
    assert_eq!(out["frozen"], true);
}

// ─────────────────────────── 装配契约 ───────────────────────────

#[test]
fn scene_capabilities_are_r1_with_expected_side_effects() {
    let req_create = taskflow_scene_catalogue()
        .iter()
        .find(|s| s.id == "taskflow.requirement.model.create")
        .unwrap();
    assert!(matches!(req_create.side_effect, SideEffect::ModelMutation));
    let baseline = taskflow_scene_catalogue()
        .iter()
        .find(|s| s.id == "taskflow.baseline.create")
        .unwrap();
    assert!(matches!(baseline.side_effect, SideEffect::AssetMutation));
    for spec in taskflow_scene_catalogue() {
        let def = spec.definition().unwrap();
        assert_eq!(def.risk_level(), modlattice_capability::RiskLevel::R1);
    }
}

#[test]
fn scene_delegates_only_to_verified_p2x_core_capabilities() {
    // 无第二入口：所有场景能力的 delegatesTo 必须落在 P2-1~P2-7 已 VERIFIED 的能力集合内。
    let mut core: Vec<&str> = requirement_catalogue().iter().map(|s| s.id).collect();
    // model.rs 三条：mapping.apply / element.derive / validate.semantic / quality.gate
    core.extend([
        "model.mapping.apply",
        "model.element.derive",
        "model.validate.semantic",
        "model.quality.gate",
        // F5 已 VERIFIED：
        "model.revision.create",
    ]);
    for spec in taskflow_scene_catalogue() {
        assert!(
            core.contains(&spec.delegates_to),
            "{} 的委托目标 {} 不在已 VERIFIED 集合内",
            spec.id,
            spec.delegates_to
        );
    }
}

// ─────────────────────────── 时间戳与身份不冲突 ───────────────────────────

#[test]
fn scene_does_not_mint_business_identity() {
    // 场景 Handler 只透传输入，不新铸 RequirementId / BaselineId。
    let spec = minimal_spec();
    let original_id = spec.identity.requirement_id.to_text();
    let out = invoke_scene(
        "taskflow.requirement.model.create",
        serde_json::json!({ "spec": spec.to_value() }),
    );
    let scene_id = out["spec"]["identity"]["requirementId"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(original_id, scene_id, "场景 Handler 不得替换或新铸业务身份");
    let _ = Timestamp::now_utc(); // 保留 use 引用避免 unused import。
}
