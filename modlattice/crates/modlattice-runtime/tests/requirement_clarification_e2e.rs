//! P2-3 U4：`requirement.analysis.detect` / `requirement.clarification.open` /
//! `requirement.clarification.resolve` 三能力集成测试。
//!
//! 覆盖计划文档 §182~§184 退出判据：
//! - 澄清闭环状态机可运行；
//! - 每条决策有证据留痕；
//! - 与 Requirement 状态词表对齐（architecture 门禁 `clarification_items_do_not_leak_into_model_lifecycle`）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_capability::{CapabilityHandler, CapabilityInput};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, RequirementId, Timestamp,
    WorkspaceId,
};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementSpec, RequirementStatement, Traceability, VerificationMethod,
};
use modlattice_runtime::capability::requirement;

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

fn invoke(
    capability_id: &'static str,
    body: serde_json::Value,
) -> Result<serde_json::Value, modlattice_capability::CapabilityError> {
    let spec = requirement::requirement_catalogue()
        .iter()
        .find(|s| s.id == capability_id)
        .unwrap_or_else(|| panic!("未登记能力：{capability_id}"));
    let handler = requirement::RequirementModelingHandler::new(spec);
    handler
        .execute(&ctx(), CapabilityInput::new(body))
        .map(|o| o.into_value())
}

/// 构造一份完整 Spec（可覆盖 statement / sources）。
fn spec_with(statement: &str, sources: Vec<String>) -> RequirementSpec {
    let actor = Actor::new(ActorKind::HumanUser, "客户", None).unwrap();
    let behavior = Behavior::new("客户", "订单", "查询", None).unwrap();
    let ac = AcceptanceCriterion::new(
        "ac-1",
        "响应可观察",
        VerificationMethod::Test,
        "P95 ≤ 500ms",
        AcceptancePriority::Major,
        AcceptanceStatus::NotEvaluated,
        None,
        Vec::new(),
        None,
    )
    .unwrap();
    let trace = if sources.is_empty() {
        // 空集不合法，塞一个占位再由被测函数清空。
        Traceability::with_sources(vec!["placeholder".into()]).unwrap()
    } else {
        Traceability::with_sources(sources).unwrap()
    };
    RequirementSpec::builder(RequirementId::generate())
        .category(RequirementCategory::Functional)
        .statement(RequirementStatement::new("查询", statement).unwrap())
        .actor(actor)
        .behavior(behavior)
        .acceptance_criteria(vec![ac])
        .traceability(trace)
        .build()
        .unwrap()
}

// ──────────────────────── requirement.analysis.detect ────────────────────────

#[test]
fn detect_flags_ambiguity() {
    let s = spec_with("系统应快速响应", vec!["doc#s1".into()]);
    let out = invoke(
        "requirement.analysis.detect",
        serde_json::json!({ "specs": [s.to_value()] }),
    )
    .unwrap();
    let findings = out["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|f| f["dimension"].as_str() == Some("AMBIGUITY")),
        "应命中 AMBIGUITY：{findings:?}"
    );
}

#[test]
fn detect_flags_completeness_when_no_sources() {
    let mut s = spec_with("系统应校验入参", vec!["placeholder".into()]);
    s.traceability.source_references.clear();
    let out = invoke(
        "requirement.analysis.detect",
        serde_json::json!({ "specs": [s.to_value()] }),
    )
    .unwrap();
    let findings = out["findings"].as_array().unwrap();
    assert!(findings.iter().any(|f| {
        f["dimension"].as_str() == Some("COMPLETENESS")
            && f["path"].as_str() == Some("$.traceability.sourceReferences")
    }));
}

#[test]
fn detect_flags_verifiability_when_ac_lacks_expected_result() {
    let mut s = spec_with("系统应导出订单", vec!["doc#s2".into()]);
    s.acceptance_criteria[0].expected_result = String::new();
    let out = invoke(
        "requirement.analysis.detect",
        serde_json::json!({ "specs": [s.to_value()] }),
    )
    .unwrap();
    let findings = out["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|f| f["dimension"].as_str() == Some("VERIFIABILITY"))
    );
}

#[test]
fn detect_flags_conflict_when_same_id_diverges() {
    let a = spec_with("系统应校验入参", vec!["doc#s3".into()]);
    let mut b = spec_with("系统应记录日志", vec!["doc#s3".into()]);
    // 强行让二者共享同一 requirementId，触发 detect_conflict。
    let shared = a.identity.requirement_id;
    b.identity.requirement_id = shared;
    let out = invoke(
        "requirement.analysis.detect",
        serde_json::json!({ "specs": [a.to_value(), b.to_value()] }),
    )
    .unwrap();
    let findings = out["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|f| f["dimension"].as_str() == Some("CONFLICT"))
    );
}

// ──────────────────────── requirement.clarification.open ────────────────────────

fn sample_finding_json(rid: RequirementId) -> serde_json::Value {
    serde_json::json!({
        "dimension": "AMBIGUITY",
        "severity": "WARNING",
        "requirementId": rid.to_text(),
        "path": "$.statement.statement",
        "message": "含模糊词『快速』（MLT-05-03 §10.2）",
        "suggestion": "替换为可观察、可度量的表述"
    })
}

#[test]
fn open_creates_item_in_open_state() {
    let rid = RequirementId::generate();
    let out = invoke(
        "requirement.clarification.open",
        serde_json::json!({
            "finding": sample_finding_json(rid),
            "question": "如何界定『快速』？"
        }),
    )
    .unwrap();
    let item = &out["item"];
    assert_eq!(item["status"].as_str(), Some("OPEN"));
    assert_eq!(item["dimension"].as_str(), Some("AMBIGUITY"));
    assert_eq!(item["question"].as_str(), Some("如何界定『快速』？"));
    assert!(item["id"].as_str().unwrap().len() >= 8);
}

#[test]
fn open_rejects_missing_question() {
    let rid = RequirementId::generate();
    let err = invoke(
        "requirement.clarification.open",
        serde_json::json!({ "finding": sample_finding_json(rid) }),
    )
    .expect_err("question 必填");
    assert!(format!("{err}").contains("question"));
}

// ──────────────────────── requirement.clarification.resolve ────────────────────────

fn opened_item() -> serde_json::Value {
    let rid = RequirementId::generate();
    let out = invoke(
        "requirement.clarification.open",
        serde_json::json!({
            "finding": sample_finding_json(rid),
            "question": "如何量化？"
        }),
    )
    .unwrap();
    out["item"].clone()
}

fn decision_json(evidence: Vec<&str>) -> serde_json::Value {
    serde_json::json!({
        "option": "ACCEPT_SUGGESTION",
        "rationale": "同意量化为 P95 ≤ 500ms",
        "decidedBy": "actor-review-1",
        "decidedAt": Timestamp::now_utc(),
        "evidenceRefs": evidence
    })
}

#[test]
fn resolve_moves_item_to_resolved() {
    let item = opened_item();
    let out = invoke(
        "requirement.clarification.resolve",
        serde_json::json!({
            "item": item,
            "decision": decision_json(vec!["chat-thread-1"])
        }),
    )
    .unwrap();
    assert_eq!(out["status"].as_str(), Some("RESOLVED"));
    assert_eq!(out["terminal"].as_bool(), Some(false));
    let decision = &out["item"]["decision"];
    assert_eq!(decision["option"].as_str(), Some("ACCEPT_SUGGESTION"));
    assert_eq!(
        decision["evidenceRefs"].as_array().unwrap().len(),
        1,
        "决策必须携带证据链（MLT-05-05 §4.3）"
    );
}

#[test]
fn resolve_rejects_empty_evidence() {
    let item = opened_item();
    let err = invoke(
        "requirement.clarification.resolve",
        serde_json::json!({
            "item": item,
            "decision": decision_json(vec![])
        }),
    )
    .expect_err("证据链为空应拒绝");
    let msg = format!("{err}");
    assert!(
        msg.contains("证据") || msg.contains("evidence"),
        "拒绝理由：{msg}"
    );
}

#[test]
fn resolve_with_close_advances_to_terminal() {
    let item = opened_item();
    let out = invoke(
        "requirement.clarification.resolve",
        serde_json::json!({
            "item": item,
            "decision": decision_json(vec!["chat-thread-2"]),
            "close": true
        }),
    )
    .unwrap();
    assert_eq!(out["status"].as_str(), Some("CLOSED"));
    assert_eq!(out["terminal"].as_bool(), Some(true));
}

#[test]
fn closed_item_cannot_be_resolved_again() {
    let item = opened_item();
    let out = invoke(
        "requirement.clarification.resolve",
        serde_json::json!({
            "item": item,
            "decision": decision_json(vec!["chat-thread-3"]),
            "close": true
        }),
    )
    .unwrap();
    let closed = out["item"].clone();
    let err = invoke(
        "requirement.clarification.resolve",
        serde_json::json!({
            "item": closed,
            "decision": decision_json(vec!["chat-thread-4"])
        }),
    )
    .expect_err("CLOSED 是终态");
    let msg = format!("{err}");
    assert!(
        msg.contains("非法迁移") || msg.contains("INVALID_STATE"),
        "拒绝理由：{msg}"
    );
}

// ───────────────────────── 装配契约 ─────────────────────────

#[test]
fn three_new_lines_carry_correct_metadata() {
    let cat = requirement::requirement_catalogue();
    let detect = cat
        .iter()
        .find(|s| s.id == "requirement.analysis.detect")
        .unwrap();
    let open = cat
        .iter()
        .find(|s| s.id == "requirement.clarification.open")
        .unwrap();
    let resolve = cat
        .iter()
        .find(|s| s.id == "requirement.clarification.resolve")
        .unwrap();
    assert_eq!(detect.risk, modlattice_capability::RiskLevel::R0);
    assert_eq!(
        detect.side_effect,
        modlattice_capability::SideEffect::ReadOnly
    );
    for spec in [open, resolve] {
        assert_eq!(spec.risk, modlattice_capability::RiskLevel::R1);
        assert_eq!(
            spec.side_effect,
            modlattice_capability::SideEffect::ModelMutation
        );
        assert_eq!(
            spec.idempotency,
            modlattice_capability::IdempotencyPolicy::RequestKey
        );
    }
    for spec in [detect, open, resolve] {
        let _ = spec
            .definition()
            .unwrap_or_else(|e| panic!("{} definition 失败：{e}", spec.id));
    }
}
