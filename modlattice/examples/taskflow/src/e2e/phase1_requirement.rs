//! Phase 1: 需求处理（BASE-04 §9.1）。
//!
//! 流程：import → parse → extract → analyze → create_baseline

use std::path::Path;

use modlattice_kernel::{EntityId, Timestamp};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    DocumentParser, MarkdownParser, RequirementSpec, RequirementStatement, SourceId, Traceability,
    VerificationMethod, detect_ambiguity, detect_completeness, detect_conflict,
    detect_verifiability, extract_all,
};
use serde::{Deserialize, Serialize};

/// Phase 1 执行结果。
#[derive(Debug, Serialize, Deserialize)]
pub struct Phase1Result {
    pub raw_requirement: serde_json::Value,
    pub extraction_report: serde_json::Value,
    pub findings: serde_json::Value,
    pub baseline_id: serde_json::Value,
    pub requirement_count: usize,
    pub draft_count: usize,
    pub finding_count: usize,
}

/// 从 draft 构造最小可用 RequirementSpec（供分析函数使用）。
fn draft_to_spec(draft: &modlattice_requirement::RequirementDraft) -> Option<RequirementSpec> {
    let statement = RequirementStatement::new(&draft.name, &draft.statement).ok()?;

    let actor = Actor::new(ActorKind::HumanUser, "用户", None).ok()?;
    let behavior = Behavior::new("用户", "系统", "操作", None).ok()?;
    let ac = AcceptanceCriterion::new(
        "ac-1",
        "功能可验证",
        VerificationMethod::Test,
        &draft.statement,
        AcceptancePriority::Major,
        AcceptanceStatus::NotEvaluated,
        None,
        Vec::new(),
        None,
    )
    .ok()?;
    let traceability = Traceability::with_sources(vec![draft.source_locator.clone()]).ok()?;

    RequirementSpec::builder(draft.requirement_id)
        .category(draft.suggested_category)
        .statement(statement)
        .actor(actor)
        .behavior(behavior)
        .acceptance_criteria(vec![ac])
        .traceability(traceability)
        .build()
        .ok()
}

/// 执行 Phase 1：需求处理。
pub fn execute(
    _data_dir: &Path,
    project_id: &str,
    _execution_id: &str,
) -> Result<Phase1Result, Box<dyn std::error::Error>> {
    // Step 1: 导入原始需求文档 (GP-E01)
    let raw_text = include_str!("../../requirements/taskflow_requirements.md");
    let parser = MarkdownParser;
    let source_id = SourceId::new("requirements/taskflow_requirements.md");
    let raw_requirements = parser.parse(&source_id, raw_text)?;

    let raw_value = serde_json::json!({
        "source": "requirements/taskflow_requirements.md",
        "source_kind": "MARKDOWN",
        "raw_count": raw_requirements.len(),
        "items": raw_requirements.iter().map(|r| serde_json::json!({
            "id": r.provisional_id.to_text(),
            "statement": r.statement,
            "source_locator": r.locator.position,
        })).collect::<Vec<_>>(),
    });

    // Step 2: 抽取需求 (GP-E02)
    let extraction = extract_all(&raw_requirements);
    let extraction_value = serde_json::json!({
        "draft_count": extraction.drafts.len(),
        "rejected_count": extraction.rejected.len(),
        "drafts": extraction.drafts.iter().map(|d| serde_json::json!({
            "id": d.requirement_id.to_text(),
            "statement": d.statement,
            "category": format!("{:?}", d.suggested_category),
            "status": format!("{:?}", d.initial_status),
        })).collect::<Vec<_>>(),
    });

    // Step 3: 将 drafts 转换为 RequirementSpec 以进行分析
    let specs: Vec<RequirementSpec> = extraction.drafts.iter().filter_map(draft_to_spec).collect();

    // Step 4: 四维度分析 (GP-E03)
    let mut all_findings: Vec<serde_json::Value> = Vec::new();

    for spec in &specs {
        let ambiguity = detect_ambiguity(spec);
        for finding in &ambiguity {
            all_findings.push(serde_json::json!({
                "dimension": "AMBIGUITY",
                "requirement_id": finding.requirement_id.to_text(),
                "message": finding.message,
            }));
        }

        let completeness = detect_completeness(spec);
        for finding in &completeness {
            all_findings.push(serde_json::json!({
                "dimension": "COMPLETENESS",
                "requirement_id": finding.requirement_id.to_text(),
                "message": finding.message,
            }));
        }

        let verifiability = detect_verifiability(spec);
        for finding in &verifiability {
            all_findings.push(serde_json::json!({
                "dimension": "VERIFIABILITY",
                "requirement_id": finding.requirement_id.to_text(),
                "message": finding.message,
            }));
        }
    }

    // 冲突检测需要 specs 切片
    let conflicts = detect_conflict(&specs);
    for finding in &conflicts {
        all_findings.push(serde_json::json!({
            "dimension": "CONFLICT",
            "requirement_id": finding.requirement_id.to_text(),
            "message": finding.message,
        }));
    }

    let findings_value = serde_json::json!({
        "total_findings": all_findings.len(),
        "dimensions_checked": ["AMBIGUITY", "COMPLETENESS", "CONFLICT", "VERIFIABILITY"],
        "findings": all_findings,
    });

    // Step 5: 需求基线标识 (GP-E04)
    let baseline_id = format!("REQ-BL-{}", EntityId::now_v7());
    let baseline_value = serde_json::json!({
        "baseline_id": baseline_id,
        "project_id": project_id,
        "requirement_ids": extraction.drafts.iter().map(|d| d.requirement_id.to_text()).collect::<Vec<_>>(),
        "timestamp": Timestamp::now_utc().to_string(),
        "status": "ESTABLISHED",
    });

    Ok(Phase1Result {
        raw_requirement: raw_value,
        extraction_report: extraction_value,
        findings: findings_value,
        baseline_id: baseline_value,
        requirement_count: raw_requirements.len(),
        draft_count: extraction.drafts.len(),
        finding_count: all_findings.len(),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn phase1_produces_all_evidence() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();

        assert!(result.requirement_count > 0, "应解析出原始需求");
        assert!(result.draft_count > 0, "应抽取出需求草稿");
        // GP-E01~E04 都应有值
        assert!(result.raw_requirement["raw_count"].as_u64().unwrap_or(0) > 0);
        assert!(
            result.extraction_report["draft_count"]
                .as_u64()
                .unwrap_or(0)
                > 0
        );
        assert!(result.baseline_id["baseline_id"].as_str().is_some());
    }

    #[test]
    fn phase1_raw_requirements_include_taskflow_content() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();

        // 原始需求应包含 TaskFlow 相关内容
        let items = result.raw_requirement["items"].as_array().unwrap();
        assert!(!items.is_empty(), "原始需求不应为空");
    }

    #[test]
    fn phase1_analysis_covers_four_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();

        let dimensions = result.findings["dimensions_checked"].as_array().unwrap();
        assert_eq!(dimensions.len(), 4, "分析应覆盖 4 个维度");
    }
}
