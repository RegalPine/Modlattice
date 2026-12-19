//! P2-6 端到端：`model.mapping.apply` + `model.element.derive`（MLT-07-04 主要章节）。
//!
//! **测试边界**：直接构造 `ModelMappingHandler` + `CapabilityInput`，覆盖两类契约
//! 转换路径 + 追溯元数据落地 + 装配自检。与 `requirement_mapping_e2e.rs` 同层，无 Mock。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_capability::{CapabilityHandler, CapabilityInput, RiskLevel, SideEffect};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
};
use modlattice_runtime::capability::model::{ModelMappingHandler, model_catalogue};

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

fn invoke(capability_id: &str, body: serde_json::Value) -> serde_json::Value {
    let spec = model_catalogue()
        .iter()
        .find(|s| s.id == capability_id)
        .unwrap_or_else(|| panic!("未登记能力：{capability_id}"));
    let handler = ModelMappingHandler::new(spec);
    let out = handler
        .execute(&ctx(), CapabilityInput::new(body))
        .unwrap_or_else(|e| panic!("{capability_id} 执行失败：{e}"));
    out.into_value()
}

// ─────────────────────────── 用例 1：apply 三种规则联合作用 ───────────────────────────

#[test]
fn apply_composes_rename_filter_copy() {
    let source = serde_json::json!({
        "businessObjects": [
            { "name": "订单", "source": "behavior.target" },
            { "name": "客户", "source": "behavior.actor" }
        ],
        "domainEvents": [
            { "name": "下单", "kind": "STALE" },
            { "name": "取消", "kind": "FRESH" }
        ]
    });
    let rules = serde_json::json!([
        { "kind": "RENAME", "field": "businessObjects", "from": "name", "to": "label" },
        { "kind": "FILTER", "field": "domainEvents", "from": "kind", "to": "STALE" },
        { "kind": "COPY", "from": "businessObjects", "to": "domainEntities" }
    ]);
    let out = invoke(
        "model.mapping.apply",
        serde_json::json!({ "sourceSkeleton": source, "mappingRules": rules }),
    );
    assert_eq!(out["appliedCount"], 3);
    let bo = out["targetSkeleton"]["businessObjects"].as_array().unwrap();
    assert_eq!(bo[0]["label"], "订单");
    let de = out["targetSkeleton"]["domainEvents"].as_array().unwrap();
    assert_eq!(de.len(), 1);
    assert_eq!(de[0]["name"], "取消");
    let ent = out["targetSkeleton"]["domainEntities"].as_array().unwrap();
    assert_eq!(ent.len(), 2);
}

// ─────────────────────────── 用例 2：apply 空规则被拒 ───────────────────────────

#[test]
fn apply_empty_rules_is_rejected() {
    let spec = model_catalogue()
        .iter()
        .find(|s| s.id == "model.mapping.apply")
        .unwrap();
    let handler = ModelMappingHandler::new(spec);
    let err = handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "sourceSkeleton": {},
                "mappingRules": []
            })),
        )
        .expect_err("空规则应被拒绝");
    assert!(err.message().contains("至少一条"));
}

// ─────────────────────────── 用例 3：apply 未知 kind 被拒 ───────────────────────────

#[test]
fn apply_unknown_rule_kind_is_rejected() {
    let spec = model_catalogue()
        .iter()
        .find(|s| s.id == "model.mapping.apply")
        .unwrap();
    let handler = ModelMappingHandler::new(spec);
    let err = handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "sourceSkeleton": {},
                "mappingRules": [{ "kind": "BOGUS" }]
            })),
        )
        .expect_err("未知规则 kind 应被拒绝");
    assert!(err.message().contains("BOGUS"));
}

// ─────────────────────────── 用例 4：derive RENAME ───────────────────────────

#[test]
fn derive_rename_carries_traceability_metadata() {
    let out = invoke(
        "model.element.derive",
        serde_json::json!({
            "sourceElement": { "id": "a", "name": "订单" },
            "derivationKind": "RENAME",
            "params": { "from": "name", "to": "label" }
        }),
    );
    let derived = out.get("derivedElement").unwrap();
    assert_eq!(derived["label"], "订单");
    assert!(derived.get("name").is_none());
    assert_eq!(derived["_derivedFrom"]["kind"], "RENAME");
    assert_eq!(derived["_derivedFrom"]["source"]["id"], "a");
}

// ─────────────────────────── 用例 5：derive WRAP ───────────────────────────

#[test]
fn derive_wrap_nests_source() {
    let out = invoke(
        "model.element.derive",
        serde_json::json!({
            "sourceElement": { "id": "x" },
            "derivationKind": "WRAP",
            "params": { "wrapper": "payload" }
        }),
    );
    let derived = out.get("derivedElement").unwrap();
    assert_eq!(derived["payload"]["id"], "x");
    assert_eq!(derived["_derivedFrom"]["kind"], "WRAP");
}

// ─────────────────────────── 用例 6：derive PROJECT ───────────────────────────

#[test]
fn derive_project_keeps_only_declared_fields() {
    let out = invoke(
        "model.element.derive",
        serde_json::json!({
            "sourceElement": { "id": "y", "name": "n", "extra": 1 },
            "derivationKind": "PROJECT",
            "params": { "fields": ["id", "name"] }
        }),
    );
    let derived = out.get("derivedElement").unwrap();
    assert_eq!(derived["id"], "y");
    assert_eq!(derived["name"], "n");
    assert!(derived.get("extra").is_none());
}

// ─────────────────────────── 用例 7：derive 未知 kind 被拒 ───────────────────────────

#[test]
fn derive_unknown_kind_is_rejected() {
    let spec = model_catalogue()
        .iter()
        .find(|s| s.id == "model.element.derive")
        .unwrap();
    let handler = ModelMappingHandler::new(spec);
    let err = handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "sourceElement": {},
                "derivationKind": "NOPE"
            })),
        )
        .expect_err("未知派生 kind 应被拒绝");
    assert!(err.message().contains("NOPE"));
}

// ─────────────────────────── 用例 8：契约登记形态 ───────────────────────────

#[test]
fn model_capabilities_risk_and_side_effect_are_consistent() {
    for spec in model_catalogue() {
        let definition = spec.definition().unwrap();
        assert_eq!(
            definition.category(),
            modlattice_capability::CapabilityCategory::Model
        );
        if matches!(spec.side_effect, SideEffect::ReadOnly) {
            assert!(
                matches!(spec.risk, RiskLevel::R0),
                "{} ReadOnly 应对应 R0",
                spec.id
            );
        } else {
            assert!(
                matches!(spec.risk, RiskLevel::R1),
                "{} 非 ReadOnly 应对应 R1",
                spec.id
            );
        }
    }
}

// ─────────────────────────── 用例 9：apply 幂等（同输入同输出） ───────────────────────────

#[test]
fn apply_is_pure_function_idempotent() {
    let source = serde_json::json!({
        "businessObjects": [{ "name": "订单" }]
    });
    let rules = serde_json::json!([
        { "kind": "RENAME", "field": "businessObjects", "from": "name", "to": "label" }
    ]);
    let body = serde_json::json!({ "sourceSkeleton": source, "mappingRules": rules });
    let out_a = invoke("model.mapping.apply", body.clone());
    let out_b = invoke("model.mapping.apply", body);
    assert_eq!(out_a["targetSkeleton"], out_b["targetSkeleton"]);
}
