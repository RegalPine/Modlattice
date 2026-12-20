//! 需求分析检测（P2-3 · MLT-05-04 §5~§7）。
//!
//! 四类维度关键词级 + 结构级检测；语义级判定留阶段 3 Agent。
//!
//! - [`detect_ambiguity`]：模糊词表命中（MLT-05-03 §10.2 沿用 P2-1 VAGUE_TERMS）；
//! - [`detect_completeness`]：Spec 缺 Actor / AC / 缺 sourceReferences；
//! - [`detect_verifiability`]：AC 无 expectedResult / Constraint 数值字段不齐；
//! - [`detect_conflict`]：同 requirementId 多条 statement 关键词互斥（P0 简易版）。
//!
//! 输出统一 [`Finding`] 集合，交给 `requirement.analysis.detect` Capability 打包。

use modlattice_kernel::RequirementId;

use crate::clarification::{AnalysisDimension, ClarificationSeverity, Finding};
use crate::spec::RequirementSpec;

/// MLT-05-03 §10.2 模糊词表（与 runtime 侧 `VAGUE_TERMS` 保持同源；此处独立复制是为
/// 避免领域 crate 反向依赖 runtime）。
pub const VAGUE_TERMS: &[&str] = &[
    "尽量",
    "快速",
    "高效",
    "友好",
    "简单",
    "便捷",
    "良好",
    "合理",
    "足够",
    "及时",
    "适当",
    "明显",
    // MLT-05-03 §281「不存在无法判断的模糊词汇」：以下两词是不可验收口径的典型量词
    // （「清晰的界面」「常见浏览器」都无法判定达标与否），必须命中才能给出澄清项。
    "清晰",
    "常见",
    "迅速",
    "尽快",
    "很多",
    "少量",
    "easily",
    "quickly",
    "fast",
    "user-friendly",
    "robustly",
    "efficient",
    "appropriate",
    "reasonable",
    "adequate",
];

/// 检测歧义：statement 命中模糊词表。
pub fn detect_ambiguity(spec: &RequirementSpec) -> Vec<Finding> {
    let rid = spec.identity.requirement_id;
    let statement = spec.statement.statement.as_str();
    let hay = statement.to_lowercase();
    let mut out = Vec::new();
    for term in VAGUE_TERMS {
        if hay.contains(&term.to_lowercase()) {
            out.push(Finding {
                dimension: AnalysisDimension::Ambiguity,
                severity: ClarificationSeverity::Warning,
                requirement_id: rid,
                path: "$.statement.statement".into(),
                message: format!("statement 含模糊词 `{term}`（MLT-05-03 §10.2）"),
                suggestion: Some("替换为可观察、可度量的表述".into()),
            });
        }
    }
    out
}

/// 检测完整性：actors / acceptanceCriteria / traceability.sourceReferences 任一为空。
pub fn detect_completeness(spec: &RequirementSpec) -> Vec<Finding> {
    let rid = spec.identity.requirement_id;
    let mut out = Vec::new();
    if spec.actors.is_empty() {
        out.push(Finding {
            dimension: AnalysisDimension::Completeness,
            severity: ClarificationSeverity::Error,
            requirement_id: rid,
            path: "$.actors".into(),
            message: "至少需 1 个 Actor（MLT-05-03 §4.1）".into(),
            suggestion: Some("补充 Actor（Human / Role / System / Agent / Schedule）".into()),
        });
    }
    if spec.acceptance_criteria.is_empty() {
        out.push(Finding {
            dimension: AnalysisDimension::Completeness,
            severity: ClarificationSeverity::Error,
            requirement_id: rid,
            path: "$.acceptanceCriteria".into(),
            message: "至少需 1 条 AC（MLT-05-03 §8.1 / §10）".into(),
            suggestion: Some("补充可观察的验收标准".into()),
        });
    }
    if spec.traceability.source_references.is_empty() {
        out.push(Finding {
            dimension: AnalysisDimension::Completeness,
            severity: ClarificationSeverity::Error,
            requirement_id: rid,
            path: "$.traceability.sourceReferences".into(),
            message: "至少需 1 条来源引用（MLT-05-03 §3.2）".into(),
            suggestion: Some("关联到具体文档段落或以 requirement.source.import 拉入".into()),
        });
    }
    out
}

/// 检测可验证性：AC 缺 expectedResult；Constraint 数值字段不齐。
pub fn detect_verifiability(spec: &RequirementSpec) -> Vec<Finding> {
    let rid = spec.identity.requirement_id;
    let mut out = Vec::new();
    for (i, ac) in spec.acceptance_criteria.iter().enumerate() {
        if ac.expected_result.trim().is_empty() {
            out.push(Finding {
                dimension: AnalysisDimension::Verifiability,
                severity: ClarificationSeverity::Warning,
                requirement_id: rid,
                path: format!("$.acceptanceCriteria[{i}].expectedResult"),
                message: format!("AC `{}` 缺 expectedResult", ac.id),
                suggestion: Some("补一句可观察的预期结果文本".into()),
            });
        }
    }
    for (i, c) in spec.constraints.iter().enumerate() {
        if let Some(n) = &c.numeric {
            let missing = numeric_missing_fields(n);
            if !missing.is_empty() {
                out.push(Finding {
                    dimension: AnalysisDimension::Verifiability,
                    severity: ClarificationSeverity::Warning,
                    requirement_id: rid,
                    path: format!("$.constraints[{i}].numeric"),
                    message: format!("数值约束缺字段：{}", missing.join(",")),
                    suggestion: Some("补齐 value/unit/operator/applicability/testEnvironment/measurementMethod（§7.3）".into()),
                });
            }
        }
    }
    out
}

/// 简易冲突检测：两条 Spec 若 requirementId 相同但 statement 完全不同，报一条冲突。
///
/// 完整冲突规则（术语 / 数值 / 时序互斥）留 P2-7 语义验证体系 + 阶段 3 Agent。
pub fn detect_conflict(specs: &[RequirementSpec]) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut by_id: std::collections::BTreeMap<String, Vec<&RequirementSpec>> =
        std::collections::BTreeMap::new();
    for s in specs {
        by_id
            .entry(s.identity.requirement_id.to_text())
            .or_default()
            .push(s);
    }
    for (_id, group) in by_id {
        if group.len() < 2 {
            continue;
        }
        let first = &group[0].statement.statement;
        if group.iter().any(|s| &s.statement.statement != first) {
            out.push(Finding {
                dimension: AnalysisDimension::Conflict,
                severity: ClarificationSeverity::Error,
                requirement_id: group[0].identity.requirement_id,
                path: "$.statement.statement".into(),
                message: format!(
                    "同一 requirementId 有 {} 份不同 statement，需人工裁决",
                    group.len()
                ),
                suggestion: Some("走 Clarification 决策合并或改派新 ID".into()),
            });
        }
    }
    out
}

/// 汇总四类维度的所有 findings。
pub fn detect_all(specs: &[RequirementSpec]) -> Vec<Finding> {
    let mut out = Vec::new();
    for s in specs {
        out.extend(detect_ambiguity(s));
        out.extend(detect_completeness(s));
        out.extend(detect_verifiability(s));
    }
    out.extend(detect_conflict(specs));
    out
}

/// 保留 RequirementId 引用以支持未来直接以 ID 分派。
#[allow(dead_code)]
fn _requirement_id_marker(_id: RequirementId) {}

fn numeric_missing_fields(n: &crate::constraint::NumericConstraint) -> Vec<&'static str> {
    let mut miss = Vec::new();
    if n.applicability.trim().is_empty() {
        miss.push("applicability");
    }
    if n.test_environment.trim().is_empty() {
        miss.push("testEnvironment");
    }
    if n.measurement_method.trim().is_empty() {
        miss.push("measurementMethod");
    }
    miss
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::acceptance::{
        AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, VerificationMethod,
    };
    use crate::actor::{Actor, ActorKind};
    use crate::classification::RequirementCategory;
    use crate::spec::RequirementSpec as Spec;
    use crate::statement::RequirementStatement;
    use crate::traceability::Traceability;

    fn spec_with(statement: &str, sources: Vec<String>) -> Spec {
        let actor = Actor::new(ActorKind::HumanUser, "客户", None).unwrap();
        let behavior = crate::behavior::Behavior::new("客户", "订单", "查询", None).unwrap();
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
        Spec::builder(RequirementId::generate())
            .category(RequirementCategory::Functional)
            .statement(RequirementStatement::new("查询", statement).unwrap())
            .actor(actor)
            .behavior(behavior)
            .acceptance_criteria(vec![ac])
            .traceability(
                Traceability::with_sources(sources)
                    .unwrap_or_else(|_| Traceability::with_sources(vec!["x".into()]).unwrap()),
            )
            .build()
            .unwrap()
    }

    #[test]
    fn ambiguity_hits_vague_term() {
        let hits = detect_ambiguity(&spec_with("系统应快速响应", vec!["doc#s1".into()]));
        assert!(
            hits.iter()
                .any(|f| f.dimension == AnalysisDimension::Ambiguity)
        );
    }

    #[test]
    fn completeness_flags_empty_sources() {
        // Traceability::with_sources(vec![]) 会被拒；这里绕过用占位。
        let s = spec_with("系统应校验", vec!["placeholder".into()]);
        let mut broken = s.clone();
        broken.traceability.source_references.clear();
        let hits = detect_completeness(&broken);
        assert!(
            hits.iter()
                .any(|f| f.path == "$.traceability.sourceReferences")
        );
    }

    #[test]
    fn verifiability_flags_empty_expected_result() {
        let mut s = spec_with("系统应导出", vec!["doc#s2".into()]);
        s.acceptance_criteria[0].expected_result = "".into();
        let hits = detect_verifiability(&s);
        assert!(
            hits.iter()
                .any(|f| f.path.starts_with("$.acceptanceCriteria"))
        );
    }

    #[test]
    fn conflict_same_id_different_statement() {
        let mut a = spec_with("系统应校验入参", vec!["doc#s3".into()]);
        let mut b = spec_with("系统应记录审计日志", vec!["doc#s3".into()]);
        b.identity.requirement_id = a.identity.requirement_id;
        let hits = detect_conflict(&[a.clone(), b.clone()]);
        a.identity.requirement_id = RequirementId::generate();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].dimension, AnalysisDimension::Conflict);
    }

    #[test]
    fn detect_all_aggregates_four_dimensions() {
        let s = spec_with("系统应友好显示", vec!["doc#s4".into()]);
        let hits = detect_all(&[s]);
        assert!(
            hits.iter()
                .any(|f| f.dimension == AnalysisDimension::Ambiguity)
        );
    }
}
