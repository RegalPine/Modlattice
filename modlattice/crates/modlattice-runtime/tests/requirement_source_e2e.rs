//! P2-2 U4：`requirement.source.import` + `requirement.structure.extract` 集成测试。
//!
//! 覆盖计划文档 §172~§177 退出判据：
//! - 三类本地文档源解析（Markdown / PlainText / CSV）；
//! - 识别 / 原子化 / 九类主分类；
//! - LLM 入口显式拒绝（阶段 3 承接）；
//! - 幂等导入（`(sourceId, rawDigest)` 去重）；
//! - Handler → Capability 契约转换（无 Mock，直接调 `requirement_catalogue` 表）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_capability::{CapabilityHandler, CapabilityInput};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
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

// ──────────────────────── requirement.source.import ────────────────────────

#[test]
fn markdown_import_splits_by_heading() {
    let out = invoke(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "MARKDOWN",
            "sourceId": "doc-md-1",
            "text": "# 登录\n用户应能以邮箱登录\n\n# 密码\n密码应满足 8-64 位"
        }),
    )
    .unwrap();
    let items = out.get("items").cloned().unwrap();
    let arr = items.as_array().unwrap();
    assert_eq!(arr.len(), 2, "两个标题段落应切分为 2 条 RawRequirement");
    assert!(arr[0]["statement"].as_str().unwrap().contains("邮箱"));
}

#[test]
fn plaintext_import_splits_on_blank_line() {
    let out = invoke(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "PLAIN_TEXT",
            "sourceId": "doc-plain-1",
            "text": "系统应允许导出订单\n\n系统应记录审计日志"
        }),
    )
    .unwrap();
    let items = out
        .get("items")
        .cloned()
        .unwrap()
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(items.len(), 2);
}

#[test]
fn csv_import_requires_statement_column() {
    let err = invoke(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "CSV",
            "sourceId": "doc-csv-bad",
            "text": "id,text\n1,foo"
        }),
    )
    .expect_err("CSV 缺 statement 列必须报错");
    assert!(format!("{err}").contains("statement"));
}

#[test]
fn csv_import_parses_with_priority_and_category() {
    let out = invoke(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "CSV",
            "sourceId": "doc-csv-1",
            "text": "requirement_id,statement,priority,category\nR1,系统应响应用户请求,MEDIUM,FUNCTIONAL"
        }),
    )
    .unwrap();
    let items = out
        .get("items")
        .cloned()
        .unwrap()
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(items.len(), 1);
    let markers = items[0]["markers"].as_array().unwrap();
    let strs: Vec<&str> = markers.iter().filter_map(|v| v.as_str()).collect();
    assert!(strs.contains(&"priority:MEDIUM"));
    assert!(strs.contains(&"category:FUNCTIONAL"));
}

#[test]
fn llm_import_is_rejected_with_stage3_pointer() {
    let err = invoke(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "LLM_ASSISTED",
            "text": "anything"
        }),
    )
    .expect_err("LLM 入口在 P2-2 应显式拒绝");
    assert!(format!("{err}").contains("阶段 3"));
}

#[test]
fn import_is_idempotent_on_source_and_digest() {
    let out = invoke(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "PLAIN_TEXT",
            "sourceId": "doc-dedup",
            "text": "系统应校验入参\n\n系统应校验入参"
        }),
    )
    .unwrap();
    let items = out
        .get("items")
        .cloned()
        .unwrap()
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(
        items.len(),
        1,
        "同 (sourceId, rawDigest) 应被 dedup_by_digest 剔除"
    );
}

#[test]
fn import_extracts_square_bracket_markers() {
    let out = invoke(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "PLAIN_TEXT",
            "sourceId": "doc-marker",
            "text": "[FR-001] 系统应允许下单"
        }),
    )
    .unwrap();
    let items = out
        .get("items")
        .cloned()
        .unwrap()
        .as_array()
        .unwrap()
        .clone();
    let markers = items[0]["markers"].as_array().unwrap();
    assert_eq!(markers[0].as_str().unwrap(), "FR-001");
    assert_eq!(items[0]["statement"].as_str().unwrap(), "系统应允许下单");
}

#[test]
fn unknown_source_kind_is_rejected() {
    let err = invoke(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "PDF",
            "text": "irrelevant"
        }),
    )
    .expect_err("未知 sourceKind 应拒绝");
    assert!(format!("{err}").contains("未知文档源类别"));
}

// ──────────────────────── requirement.structure.extract ────────────────────────

/// 把一段纯文本走 `requirement.source.import` 拿到 `items` 数组，供 `requirement.structure.extract` 复用。
fn import_plaintext(source_id: &str, text: &str) -> Vec<serde_json::Value> {
    let out = invoke(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "PLAIN_TEXT",
            "sourceId": source_id,
            "text": text
        }),
    )
    .unwrap_or_else(|e| panic!("import 失败：{e}"));
    out["items"].as_array().cloned().unwrap_or_default()
}

#[test]
fn extract_classifies_quality_for_perf_keywords() {
    let items = import_plaintext("e1", "系统响应时延应在 500 毫秒内");
    let out = invoke(
        "requirement.structure.extract",
        serde_json::json!({ "items": items }),
    )
    .unwrap();
    let drafts = out["drafts"].as_array().unwrap();
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0]["suggestedCategory"].as_str().unwrap(), "QUALITY");
    let tags = drafts[0]["assistTags"].as_array().unwrap();
    let tag_strs: Vec<&str> = tags.iter().filter_map(|v| v.as_str()).collect();
    assert!(tag_strs.contains(&"PERFORMANCE"));
}

#[test]
fn extract_atomizes_on_conjunctions() {
    let items = import_plaintext("e2", "系统应校验入参并且记录审计日志");
    let out = invoke(
        "requirement.structure.extract",
        serde_json::json!({ "items": items }),
    )
    .unwrap();
    let drafts = out["drafts"].as_array().unwrap();
    assert_eq!(drafts.len(), 2, "并且 应拆为两条 draft");
    assert!(drafts[0]["statement"].as_str().unwrap().contains("校验"));
    assert!(drafts[1]["statement"].as_str().unwrap().contains("记录"));
}

#[test]
fn extract_rejects_short_and_verbless_inputs() {
    let mut items = import_plaintext("e3", "hi");
    items.extend(import_plaintext("e4", "这是一段没有动作的说明性文字内容"));
    let out = invoke(
        "requirement.structure.extract",
        serde_json::json!({ "items": items }),
    )
    .unwrap();
    let drafts = out["drafts"].as_array().unwrap();
    let rejected = out["rejected"].as_array().unwrap();
    assert!(drafts.is_empty(), "过短与无动词应全部落到 rejected");
    assert_eq!(rejected.len(), 2);
    let reasons: Vec<&str> = rejected
        .iter()
        .map(|r| r["reason"].as_str().unwrap_or(""))
        .collect();
    assert!(reasons.contains(&"TOO_SHORT"));
    assert!(reasons.contains(&"NO_VERB"));
}

#[test]
fn extract_emits_spec_input_four_sections() {
    let items = import_plaintext("e5", "系统应支持用户注册");
    let out = invoke(
        "requirement.structure.extract",
        serde_json::json!({ "items": items }),
    )
    .unwrap();
    let inputs = out["specInputs"].as_array().unwrap();
    assert_eq!(inputs.len(), 1);
    for key in ["identity", "category", "statement", "traceability"] {
        assert!(inputs[0].get(key).is_some(), "specInput 缺 {key} 段");
    }
}

#[test]
fn extract_preserves_source_locator() {
    let items = import_plaintext("e6", "系统应允许导出");
    let out = invoke(
        "requirement.structure.extract",
        serde_json::json!({ "items": items }),
    )
    .unwrap();
    let drafts = out["drafts"].as_array().unwrap();
    let locator = drafts[0]["sourceLocator"].as_str().unwrap();
    assert!(
        locator.starts_with("e6#"),
        "sourceLocator 应形如 `sourceId#position`：{locator}"
    );
}

// ───────────────────────────── 装配契约 ─────────────────────────────

#[test]
fn two_new_lines_carry_correct_metadata() {
    let cat = requirement::requirement_catalogue();
    let source = cat
        .iter()
        .find(|s| s.id == "requirement.source.import")
        .unwrap();
    let extract = cat
        .iter()
        .find(|s| s.id == "requirement.structure.extract")
        .unwrap();
    assert_eq!(source.permission, "requirement:source-import");
    assert_eq!(extract.permission, "requirement:structure-extract");
    for spec in [source, extract] {
        assert_eq!(spec.risk, modlattice_capability::RiskLevel::R1);
        assert_eq!(
            spec.side_effect,
            modlattice_capability::SideEffect::ModelMutation
        );
        assert_eq!(
            spec.idempotency,
            modlattice_capability::IdempotencyPolicy::RequestKey
        );
        let _ = spec
            .definition()
            .unwrap_or_else(|e| panic!("{} 定义应可构造：{e}", spec.id));
    }
}
