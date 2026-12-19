//! P2-7 端到端：`model.validate.semantic` + `model.quality.gate`（MLT-07-03/05 + ARCH-004 §5.2/§5.4）。
//!
//! **测试边界**：直接构造 `ModelMappingHandler` + `CapabilityInput`，覆盖：
//! - 8 类 ExtendedType 的形态判定（正例 + 反例）；
//! - 未知 / 非字符串 typeText 的 ERROR；
//! - 门禁阈值三档（maxError / maxWarning / maxInfo）与 blockedBy 输出；
//! - 幂等契约（同输入同输出）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_capability::{CapabilityHandler, CapabilityInput, SideEffect};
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

// ─────────────────────────── 用例 1：ExtendedType 全 8 类正例 ───────────────────────────

#[test]
fn validate_accepts_all_eight_extended_types() {
    let instance = serde_json::json!({
        "amount": 42,
        "sla": "PT1H30M",
        "orderId": "0180f100-0000-7000-8000-000000000abc",
        "docs": "https://example.com/spec",
        "tags": ["a", "b"],
        "unique": ["x", "y"],
        "metadata": { "k": "v" },
        "kind": "Money"
    });
    let field_types = serde_json::json!({
        "amount": "number",
        "sla": "duration",
        "orderId": "identifier",
        "docs": "uri",
        "tags": "list",
        "unique": "set",
        "metadata": "map",
        "kind": "domain-type"
    });
    let out = invoke(
        "model.validate.semantic",
        serde_json::json!({ "instance": instance, "fieldTypes": field_types }),
    );
    assert_eq!(out["passed"], true, "issues: {}", out["issues"]);
    assert_eq!(out["issues"].as_array().unwrap().len(), 0);
}

// ─────────────────────────── 用例 2：shape 不匹配 → ERROR ───────────────────────────

#[test]
fn validate_flags_shape_mismatch_as_error() {
    let instance = serde_json::json!({
        "amount": "not-a-number",
        "sla": "30 minutes",
        "tags": "should-be-array"
    });
    let field_types = serde_json::json!({
        "amount": "number",
        "sla": "duration",
        "tags": "list"
    });
    let out = invoke(
        "model.validate.semantic",
        serde_json::json!({ "instance": instance, "fieldTypes": field_types }),
    );
    assert_eq!(out["passed"], false);
    let issues = out["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 3);
    for issue in issues {
        assert_eq!(issue["severity"], "ERROR");
    }
}

// ─────────────────────────── 用例 3：未知 ExtendedType 报错 ───────────────────────────

#[test]
fn validate_rejects_unknown_extended_type() {
    let instance = serde_json::json!({ "x": 1 });
    let field_types = serde_json::json!({ "x": "decimal" }); // decimal 属 PrimitiveType，不属 ExtendedType。
    let out = invoke(
        "model.validate.semantic",
        serde_json::json!({ "instance": instance, "fieldTypes": field_types }),
    );
    let issues = out["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 1);
    assert_eq!(
        issues[0]["ruleKey"],
        "model.validate.extended_type_declared"
    );
    assert!(issues[0]["message"].as_str().unwrap().contains("ARCH-004"));
}

// ─────────────────────────── 用例 4：非字符串 typeText 报错 ───────────────────────────

#[test]
fn validate_rejects_non_string_type_text() {
    let instance = serde_json::json!({ "x": 1 });
    let field_types = serde_json::json!({ "x": 42 });
    let out = invoke(
        "model.validate.semantic",
        serde_json::json!({ "instance": instance, "fieldTypes": field_types }),
    );
    let issues = out["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 1);
    assert_eq!(
        issues[0]["ruleKey"],
        "model.validate.extended_type_declared"
    );
    assert!(
        issues[0]["message"]
            .as_str()
            .unwrap()
            .contains("必须为字符串")
    );
}

// ─────────────────────────── 用例 5：门禁阈值判定（默认 0/5/20） ───────────────────────────

#[test]
fn gate_blocks_when_any_error_present() {
    let issues = serde_json::json!([
        { "severity": "ERROR", "ruleKey": "r1" },
        { "severity": "WARNING", "ruleKey": "r2" },
        { "severity": "INFO", "ruleKey": "r3" }
    ]);
    let out = invoke(
        "model.quality.gate",
        serde_json::json!({ "issues": issues }),
    );
    assert_eq!(out["approved"], false);
    assert_eq!(out["counts"]["ERROR"], 1);
    assert_eq!(out["counts"]["WARNING"], 1);
    assert_eq!(out["counts"]["INFO"], 1);
    assert_eq!(out["blockedBy"].as_array().unwrap(), &vec!["ERROR"]);
}

// ─────────────────────────── 用例 6：自定义阈值放行 ───────────────────────────

#[test]
fn gate_honors_custom_thresholds() {
    let issues = serde_json::json!([
        { "severity": "ERROR" },
        { "severity": "WARNING" },
        { "severity": "WARNING" }
    ]);
    let out = invoke(
        "model.quality.gate",
        serde_json::json!({
            "issues": issues,
            "thresholds": { "maxError": 1, "maxWarning": 5, "maxInfo": 10 }
        }),
    );
    assert_eq!(out["approved"], true);
    assert_eq!(out["blockedBy"].as_array().unwrap().len(), 0);
}

// ─────────────────────────── 用例 7：空 issues 默认放行 ───────────────────────────

#[test]
fn gate_approves_clean_report() {
    let out = invoke("model.quality.gate", serde_json::json!({ "issues": [] }));
    assert_eq!(out["approved"], true);
    assert_eq!(out["counts"]["ERROR"], 0);
}

// ─────────────────────────── 用例 8：validate 契约登记形态 R0/ReadOnly/None ───────────────────────────

#[test]
fn validate_and_gate_are_r0_readonly() {
    for id in ["model.validate.semantic", "model.quality.gate"] {
        let spec = model_catalogue().iter().find(|s| s.id == id).unwrap();
        assert!(
            matches!(spec.risk, modlattice_capability::RiskLevel::R0),
            "{id}"
        );
        assert!(matches!(spec.side_effect, SideEffect::ReadOnly), "{id}");
        assert!(
            matches!(
                spec.idempotency,
                modlattice_capability::IdempotencyPolicy::None
            ),
            "{id}"
        );
    }
}

// ─────────────────────────── 用例 9：validate 幂等（同输入同输出） ───────────────────────────

#[test]
fn validate_is_pure_function() {
    let body = serde_json::json!({
        "instance": { "amount": "wrong" },
        "fieldTypes": { "amount": "number" }
    });
    let a = invoke("model.validate.semantic", body.clone());
    let b = invoke("model.validate.semantic", body);
    assert_eq!(a["passed"], b["passed"]);
    assert_eq!(a["issues"], b["issues"]);
}
