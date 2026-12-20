//! Phase 1: 需求处理（BASE-04 §9.1）。
//!
//! 流程：import → extract → create → detect → clarify/decide → confirm → freeze
//!
//! ## 本阶段的真实形状（完整 P0 收口 B04 第 2、3、6 条）
//!
//! 每一步都是一次能力调用（经 [`CoreHost`] 走 Executor），每一步的产物都是真实落库的
//! 独立内容类型资产，坐标登记进 [`RunContext`] 供下游阶段取用：
//!
//! | 步骤 | 能力 | 落库内容类型 |
//! |---|---|---|
//! | 来源导入 | `requirement.source.import` | `requirement.source` |
//! | 结构解析 | `requirement.structure.extract` | `requirement.extraction` |
//! | 建需求模型 | `taskflow.requirement.model.create`（场景→核心） | `requirement.spec` |
//! | 四维度分析 | `requirement.analysis.detect` | —（只读） |
//! | 发现登记 | `requirement.finding.record` | `requirement.finding` |
//! | 澄清与确认 | `requirement.clarification.open` / `.resolve` | `requirement.clarification` / `requirement.decision` |
//! | 确认落到需求 | `requirement.model.update` | `requirement.spec` 的新 COMMITTED 修订 |
//! | 冻结基线 | `taskflow.baseline.create`（场景→核心） | `requirement.baseline` |
//!
//! 基线只冻结「已确认」的修订，而确认必须先有可追溯的 `DecisionRecord`——顺序反过来
//! 就是拿冻结冒充确认。

use modlattice_kernel::{RequirementId, Timestamp};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementSpec, RequirementStatement, RequirementStatus, Traceability,
    VerificationMethod,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::core_host::CoreHost;
use super::run_context::{AssetRef, RunContext};

/// 来源标识：Golden Project 的需求文档就是这份被 `include_str!` 打进二进制的原文。
pub const SOURCE_ID: &str = "requirements/taskflow_requirements.md";

/// Phase 1 执行结果。
#[derive(Debug, Serialize, Deserialize)]
pub struct Phase1Result {
    pub raw_requirement: Value,
    pub extraction_report: Value,
    pub findings: Value,
    pub baseline_id: Value,
    pub requirement_count: usize,
    pub draft_count: usize,
    pub finding_count: usize,
}

/// 由解析草稿构造规格（草稿只有 statement / category / 来源定位，其余按最小可用补齐）。
fn draft_row_to_spec(row: &Value, status: RequirementStatus) -> Option<RequirementSpec> {
    let requirement_id = RequirementId::parse(row.get("requirementId")?.as_str()?).ok()?;
    let statement_text = row.get("statement")?.as_str()?;
    // 抽取草稿给的是 `suggestedCategory`（RequirementDraft 的 SCREAMING_SNAKE 分类），
    // 不自己维护映射表：直接走权威枚举解析，避免示例与领域枚举漂移。
    let category = row
        .get("suggestedCategory")
        .or_else(|| row.get("category"))
        .and_then(Value::as_str)
        .and_then(RequirementCategory::parse)
        .unwrap_or(RequirementCategory::Functional);
    let locator = row
        .get("sourceLocator")
        .and_then(Value::as_str)
        .unwrap_or(SOURCE_ID)
        .to_string();
    let actor = Actor::new(ActorKind::HumanUser, "用户", None).ok()?;
    let behavior = Behavior::new("用户", "系统", "操作", None).ok()?;
    let ac = AcceptanceCriterion::new(
        "ac-1",
        "功能可验证",
        VerificationMethod::Test,
        statement_text,
        AcceptancePriority::Major,
        AcceptanceStatus::NotEvaluated,
        None,
        Vec::new(),
        None,
    )
    .ok()?;
    RequirementSpec::builder(requirement_id)
        .category(category)
        .statement(RequirementStatement::new(category.as_str(), statement_text).ok()?)
        .actor(actor)
        .behavior(behavior)
        .acceptance_criteria(vec![ac])
        .traceability(Traceability::with_sources(vec![locator]).ok()?)
        .status(status)
        .build()
        .ok()
}

/// 执行 Phase 1：需求处理。全部产物来自真实能力调用。
pub fn execute(
    host: &CoreHost,
    run: &mut RunContext,
) -> Result<Phase1Result, Box<dyn std::error::Error>> {
    let raw_text = include_str!("../../requirements/taskflow_requirements.md");

    // Step 1: 导入原始需求文档 (GP-E01) —— 真的写出 `requirement.source` 资产。
    let imported = host.call(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "MARKDOWN",
            "sourceId": SOURCE_ID,
            "text": raw_text,
        }),
        &run.key("gp-e01-source"),
    )?;
    let source = AssetRef::from_output(&imported, "source")
        .ok_or("requirement.source.import 未返回资产坐标")?;
    let items = imported["items"].as_array().cloned().unwrap_or_default();
    run.source = Some(source.clone());

    // Step 2: 抽取需求 (GP-E02) —— 解析结果带来源坐标入库。
    let extracted = host.call(
        "requirement.structure.extract",
        serde_json::json!({
            "items": items,
            "sourceModelId": source.model_id,
            "sourceRevisionId": source.revision_id,
        }),
        &run.key("gp-e02-extract"),
    )?;
    let extraction = AssetRef::from_output(&extracted, "extraction")
        .ok_or("requirement.structure.extract 未返回资产坐标")?;
    let drafts = extracted["drafts"].as_array().cloned().unwrap_or_default();
    if drafts.is_empty() {
        return Err(std::io::Error::other("解析未产出任何需求草稿，GP-E02 不成立").into());
    }
    run.extraction = Some(extraction.clone());

    // Step 3: 建 Requirement Model（场景能力，必须经核心一层）—— 草稿保持未确认。
    let mut created_rows = Vec::new();
    for (index, draft) in drafts.iter().enumerate() {
        let Some(spec) = draft_row_to_spec(draft, RequirementStatus::Imported) else {
            continue;
        };
        let created = host.call(
            "taskflow.requirement.model.create",
            spec.to_value(),
            &run.key(&format!("gp-e02-model-{index}")),
        )?;
        let asset = AssetRef::from_output(&created, "").ok_or("建需求未返回资产坐标")?;
        let requirement_id = created["spec"]["identity"]["requirementId"]
            .as_str()
            .ok_or("建需求输出缺少 spec.identity.requirementId")?
            .to_string();
        // 确认后的规格与入库时的规格同源于同一草稿，只差生命周期状态，不另外造内容。
        let Some(confirmed) = draft_row_to_spec(draft, RequirementStatus::Confirmed) else {
            continue;
        };
        created_rows.push((requirement_id, asset, spec, confirmed));
    }
    if created_rows.is_empty() {
        return Err(std::io::Error::other("没有任何需求模型入库，GP-E02 不成立").into());
    }

    // Step 4: 四维度分析 (GP-E03) —— 只算不改，输出真实 Finding 集合。
    let spec_values: Vec<Value> = created_rows
        .iter()
        .map(|(_, _, spec, _)| spec.to_value())
        .collect();
    let detected = host.call(
        "requirement.analysis.detect",
        serde_json::json!({ "specs": spec_values }),
        &run.key("gp-e03-detect"),
    )?;
    let finding_rows: Vec<Value> = detected["findings"].as_array().cloned().unwrap_or_default();
    let findings_count = finding_rows.len();

    // 发现以独立内容类型保存（B04 第 2 条）；解析结果就是它的上游。
    let recorded = host.call(
        "requirement.finding.record",
        serde_json::json!({
            "findings": finding_rows,
            "extractionModelId": extraction.model_id,
            "extractionRevisionId": extraction.revision_id,
        }),
        &run.key("gp-e03-record"),
    )?;
    let finding = AssetRef::from_output(&recorded, "finding").ok_or("发现登记未返回资产坐标")?;
    run.finding = Some(finding);

    // Step 5: 澄清 → 决策 → 确认落到需求修订（每条澄清必须指回它自己的发现）。
    let mut decision_members = Vec::new();
    let mut decision_trace = Vec::new();
    for (index, (requirement_id, _, spec, _)) in created_rows.iter().enumerate() {
        // 发现自带 `requirementId`（MLT-03-02 单一来源）；按身份匹配而不是按下标
        // 兑子——下标对齐会把 A 需求的歧义当成 B 需求的决策依据。
        let Some(finding_row) = finding_rows.iter().find(|row| {
            row.get("requirementId").and_then(Value::as_str) == Some(requirement_id.as_str())
        }) else {
            continue;
        };
        let opened = host.call(
            "requirement.clarification.open",
            serde_json::json!({
                "finding": finding_row,
                "question": format!("请确认「{}」的验收口径", spec.statement.statement),
            }),
            &run.key(&format!("gp-e04-open-{index}")),
        )?;
        let resolved = host.call(
            "requirement.clarification.resolve",
            serde_json::json!({
                "item": opened["item"],
                "close": true,
                "decision": {
                    "option": "ACCEPT_SUGGESTION",
                    "rationale": "Golden Project 采纳系统建议，按可观察阈值确认",
                    "decidedBy": run.actor.to_text(),
                    "decidedAt": Timestamp::now_utc().to_string(),
                    "evidenceRefs": [format!("{SOURCE_ID}#{index}")],
                },
            }),
            &run.key(&format!("gp-e04-resolve-{index}")),
        )?;
        if let Some(decision) = AssetRef::from_output(&resolved, "decision") {
            decision_trace.push(serde_json::json!({
                "requirementId": requirement_id,
                "clarificationModelId": opened
                    .get("clarificationModelId")
                    .and_then(Value::as_str),
                "decisionModelId": decision.model_id,
                "decisionRevisionId": decision.revision_id,
                "decisionContentDigest": decision.content_digest,
            }));
            decision_members.push(serde_json::json!({
                "requirementId": requirement_id,
                "modelId": decision.model_id,
                "revisionId": decision.revision_id,
                "entryKind": "DECISION",
            }));
        }
    }

    // Step 6: 确认写回需求修订（未确认的需求不得进入基线）。
    let mut members = Vec::new();
    let mut requirement_assets = Vec::new();
    for (index, (requirement_id, created, _imported_spec, confirmed)) in
        created_rows.iter().enumerate()
    {
        let updated = host.call(
            "requirement.model.update",
            serde_json::json!({
                "modelId": created.model_id,
                "expectedRevision": created.revision_id,
                "currentRevision": created.revision_id,
                "spec": confirmed.to_value(),
            }),
            &run.key(&format!("gp-e04-confirm-{index}")),
        )?;
        let asset = AssetRef::from_output(&updated, "").ok_or("确认修订未返回资产坐标")?;
        members.push(serde_json::json!({
            "requirementId": requirement_id,
            "modelId": asset.model_id,
            "revisionId": asset.revision_id,
        }));
        requirement_assets.push((requirement_id.clone(), asset));
    }
    members.extend(decision_members);
    run.requirements = requirement_assets;

    // Step 7: 冻结需求基线 (GP-E04) —— 场景能力，成员是刚写回的确定修订。
    let frozen = host.call(
        "taskflow.baseline.create",
        serde_json::json!({
            "name": format!("TaskFlow 需求基线 {}", run.project_id),
            "confirmingPrincipal": run.principal.to_text(),
            "members": members,
        }),
        &run.key("gp-e04-freeze"),
    )?;
    let baseline = AssetRef::from_output(&frozen, "baseline").ok_or("冻结基线未返回资产坐标")?;
    let member_count = frozen["memberCount"].as_u64().unwrap_or(0) as usize;
    run.requirement_baseline = Some(baseline.clone());

    let raw_value = serde_json::json!({
        "source": SOURCE_ID,
        "source_kind": "MARKDOWN",
        "raw_count": items.len(),
        "source_model_id": source.model_id,
        "source_revision_id": source.revision_id,
        "source_content_digest": source.content_digest,
        "items": items,
    });
    let extraction_value = serde_json::json!({
        "draft_count": drafts.len(),
        "rejected_count": extracted["rejected"].as_array().map(Vec::len).unwrap_or_default(),
        "extraction_model_id": extraction.model_id,
        "extraction_revision_id": extraction.revision_id,
        "requirement_models": run
            .requirements
            .iter()
            .map(|(id, asset)| serde_json::json!({"requirement_id": id, "asset": asset}))
            .collect::<Vec<_>>(),
        "drafts": drafts,
    });
    let findings_evidence = serde_json::json!({
        "total_findings": findings_count,
        "dimensions_checked": ["AMBIGUITY", "COMPLETENESS", "CONFLICT", "VERIFIABILITY"],
        "finding_model_id": run.finding.as_ref().map(|a| a.model_id.clone()),
        "finding_revision_id": run.finding.as_ref().map(|a| a.revision_id.clone()),
        // 澄清与决策同样是从能力回执里拿到的真实资产，不是手写计数。
        "decision_count": decision_trace.len(),
        "decisions": decision_trace,
        "findings": finding_rows,
    });
    let baseline_value = serde_json::json!({
        "baseline_model_id": baseline.model_id,
        "baseline_revision_id": baseline.revision_id,
        "content_digest": baseline.content_digest,
        "member_count": member_count,
        "project_id": run.project_id,
        "confirming_principal": run.principal.to_text(),
        "timestamp": Timestamp::now_utc().to_string(),
        "status": "FROZEN",
    });

    Ok(Phase1Result {
        raw_requirement: raw_value,
        extraction_report: extraction_value,
        findings: findings_evidence,
        baseline_id: baseline_value,
        requirement_count: items.len(),
        draft_count: drafts.len(),
        finding_count: findings_count,
    })
}
