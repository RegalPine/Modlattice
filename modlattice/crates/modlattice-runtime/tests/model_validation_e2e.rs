//! P2-7 端到端：`model.validate.semantic` + `model.quality.gate`（MLT-07-03/05 + ARCH-004 §5.2/§5.4）。
//!
//! **B05／ADR-024 §Decision 3 后的口径**：本能力的判定不再由运行时粗筛产出，而是
//! 委托 `modlattice-schema::TypeResolver`。因此这里的反例覆盖的正是粗筛当年会放行的
//! 形态（`P1D2H`、含冒号但不是 URI、非空文本冒充标识符）。
//!
//! **测试边界**：直接构造 `ModelMappingHandler` + `CapabilityInput`，覆盖：
//! - 8 类 ExtendedType 的形态判定（正例 + 反例）+ 精确声明入口 `typeDeclarations`；
//! - 未知 / 非字符串 typeText 的 ERROR；
//! - 结论可归因（`engine` 与 `issues[].ruleId`）与契约版本 1.1.0；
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
    invoke_raw(capability_id, body).expect("能力执行应成功")
}

fn invoke_raw(
    capability_id: &str,
    body: serde_json::Value,
) -> Result<serde_json::Value, modlattice_capability::CapabilityError> {
    let spec = model_catalogue()
        .iter()
        .find(|s| s.id == capability_id)
        .unwrap_or_else(|| panic!("未登记能力：{capability_id}"));
    let handler = ModelMappingHandler::new(spec);
    handler
        .execute(&ctx(), CapabilityInput::new(body))
        .map(|out| out.into_value())
}

// ─────────────────── 用例 1：ExtendedType 全 8 类正例 ───────────────────

/// 一个已注册的领域类型定义（domain-type 必须指向它，而不是“文本非空即过”）。
fn money_definition() -> serde_json::Value {
    serde_json::to_value(
        modlattice_schema::TypeDefinition::scalar(
            "taskflow.money",
            modlattice_schema::PrimitiveType::String,
            "金额领域类型",
        )
        .unwrap(),
    )
    .unwrap()
}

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
        "kind": "taskflow.money"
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
        serde_json::json!({
            "instance": instance,
            "fieldTypes": field_types,
            // domain-type 的合法路径：给出完整声明 + 已注册定义。
            "typeDeclarations": {
                "kind": { "named": { "key": "taskflow.money" } }
            },
            "typeDefinitions": [money_definition()]
        }),
    );
    assert_eq!(out["passed"], true, "issues: {}", out["issues"]);
    assert_eq!(out["issues"].as_array().unwrap().len(), 0);
}

#[test]
fn semantic_validation_delegates_the_verdict_to_the_schema_engine() {
    // 第 8 条：结论必须可归因。`engine` 带引擎名/版本/方言与规则清单。
    let out = invoke(
        "model.validate.semantic",
        serde_json::json!({
            "instance": { "amount": 1 },
            "fieldTypes": { "amount": "number" }
        }),
    );
    assert_eq!(
        out["engine"]["dialect"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert!(
        out["engine"]["engine"]
            .as_str()
            .unwrap()
            .contains("modlattice-schema")
    );
    assert!(!out["engine"]["engineVersion"].as_str().unwrap().is_empty());
    assert_eq!(out["engine"]["rules"].as_array().unwrap().len(), 13);
    // 结论带规则锚点（§9.3）：不再只有一句人读消息。
    let bad = invoke(
        "model.validate.semantic",
        serde_json::json!({
            "instance": { "amount": "42" },
            "fieldTypes": { "amount": "number" }
        }),
    );
    assert_eq!(bad["passed"], false);
    assert_eq!(bad["issues"][0]["ruleId"], "rule.schema.text.format");
    assert_eq!(bad["issues"][0]["code"], "SCHEMA_VALIDATION_FAILED");
    // 旧契约的四个键仍在（1.0.0 形状保留）。
    for key in ["ruleKey", "severity", "path", "message"] {
        assert!(bad["issues"][0].get(key).is_some(), "{key} 不得丢");
    }
}

#[test]
fn the_coarse_runtime_probe_is_gone_and_the_contract_version_bumped() {
    // 粗筛当年放行的三种形态，现在必须逐个拒（这就是「迁回 schema」的可测证据）。
    for (field, type_text, value, message_part) in [
        ("sla", "duration", serde_json::json!("P1D2H"), "ISO-8601"),
        ("sla", "duration", serde_json::json!("P"), "ISO-8601"),
        (
            "docs",
            "uri",
            serde_json::json!("http://exa mple/x"),
            "RFC 3986",
        ),
        ("docs", "uri", serde_json::json!("%%%:x"), "RFC 3986"),
        (
            "orderId",
            "identifier",
            serde_json::json!("REQ-001"),
            "UUID",
        ),
    ] {
        let out = invoke(
            "model.validate.semantic",
            serde_json::json!({
                "instance": { field: value },
                "fieldTypes": { field: type_text }
            }),
        );
        assert_eq!(
            out["passed"], false,
            "{type_text} 放过 `{value}`：{}",
            out["issues"]
        );
        assert!(
            out["issues"][0]["message"]
                .as_str()
                .unwrap()
                .contains(message_part),
            "{type_text} → {:?}",
            out["issues"]
        );
    }
    // 契约版本：判定收紧走 1.1.0，其余 `model.*` 仍报 1.0.0。
    let specs = model_catalogue();
    let semantic = specs
        .iter()
        .find(|s| s.id == "model.validate.semantic")
        .unwrap();
    assert_eq!(
        semantic.version().unwrap().to_text(),
        modlattice_runtime::capability::model::SEMANTIC_VALIDATE_CONTRACT_VERSION
    );
    let gate = specs.iter().find(|s| s.id == "model.quality.gate").unwrap();
    assert_eq!(
        gate.version().unwrap().to_text(),
        modlattice_runtime::capability::model::MODEL_CAPABILITY_VERSION
    );
}

#[test]
fn precise_declarations_unlock_collection_and_record_semantics() {
    // 只有拿到完整 TypeRef 才能判 Set 去重、Map 键型与 Record 未知字段。
    let invoke_with = |declaration: serde_json::Value, value: serde_json::Value| {
        invoke(
            "model.validate.semantic",
            serde_json::json!({
                "instance": { "x": value },
                "fieldTypes": { "x": "set" },
                "typeDeclarations": { "x": declaration }
            }),
        )
    };
    let set = serde_json::json!({
        "set": { "of": { "base": { "base": "string" } } }
    });
    assert_eq!(
        invoke_with(set.clone(), serde_json::json!(["a", "b"]))["passed"],
        true
    );
    let duplicated = invoke_with(set, serde_json::json!(["a", "a"]));
    assert_eq!(duplicated["passed"], false, "Set 重复必须被拒");
    assert_eq!(
        duplicated["issues"][0]["ruleId"],
        "rule.schema.collection.cardinality"
    );

    let record = serde_json::json!({
        "record": {
            "fields": [{ "key": "id", "type": { "base": { "base": "string" } }, "required": true }],
            "unknownFields": "reject"
        }
    });
    let extra = invoke_with(
        record.clone(),
        serde_json::json!({ "id": "a", "surprise": 1 }),
    );
    assert_eq!(extra["passed"], false, "未知字段必须被拒");
    assert_eq!(
        extra["issues"][0]["ruleId"],
        "rule.schema.record.unknown_field"
    );
    assert_eq!(extra["issues"][0]["path"], "$.x.surprise");
    let missing = invoke_with(record, serde_json::json!({}));
    assert_eq!(missing["passed"], false, "必填字段缺失必须被拒");
    assert_eq!(missing["issues"][0]["ruleId"], "rule.schema.field.required");

    // 非法声明本身是输入错误，不得当成“模型内容有问题”混进 issues。
    let error = invoke_raw(
        "model.validate.semantic",
        serde_json::json!({
            "instance": { "x": "a" },
            "fieldTypes": { "x": "map" },
            "typeDeclarations": { "x": { "map": {
                "key": { "base": { "base": "boolean" } },
                "value": { "base": { "base": "string" } }
            } } }
        }),
    )
    .expect_err("不可表示为字符串的 Map 键应在输入阶段拒");
    // 定位符必须指向输入声明而不是实例字段：证明「声明错」与「内容错」分层。
    assert!(
        error
            .details()
            .iter()
            .any(|detail| detail.contains("/input/typeDeclarations/")),
        "{error:?}"
    );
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
