//! 需求抽取：识别 / 原子化 / 分类（P2-2 · MLT-05-02 §5~§7）。
//!
//! ## 权威条款
//!
//! - MLT-05-02 §5：识别（把 RawRequirement 收敛为可入库的抽取候选）
//! - MLT-05-02 §6.1：主分类九类（Business / User / Functional / Quality / Constraint /
//!   Data / Interface / Security / Operational）
//! - MLT-05-02 §6.2：辅助标签十二类（此处只做关键词粗判，LLM 语义抽取属阶段 3）
//! - MLT-05-02 §7：原子化（一条 Raw 含多动词/多主语时拆为多条 RequirementDraft）
//!
//! ## 边界
//!
//! - **不做** 自然语言语义解析（属 P2-3 模糊词检测 + 阶段 3 LLM）
//! - **不做** RequirementSpec 完整构造（Actor / AC / Preconditions 需人评审补充；
//!   本模块只给出 `RequirementDraft` = 分类建议 + 规范化 statement + 追溯锚点）
//! - **不做** Capability 装配（属 runtime）

use modlattice_kernel::{DomainResult, RequirementId};
use serde::{Deserialize, Serialize};

use crate::classification::{AssistTag, RequirementCategory};
use crate::source::RawRequirement;
use crate::status::RequirementStatus;

/// 抽取候选：从 RawRequirement 收敛出的最小结构需求条目（尚未落 Spec）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RequirementDraft {
    pub requirement_id: RequirementId,
    pub statement: String,
    pub name: String,
    pub suggested_category: RequirementCategory,
    pub assist_tags: Vec<AssistTag>,
    pub initial_status: RequirementStatus,
    pub source_locator: String,
    pub raw_statement: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtractionReport {
    pub drafts: Vec<RequirementDraft>,
    pub rejected: Vec<RejectedRaw>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RejectedRaw {
    pub provisional_id: RequirementId,
    pub reason: RejectReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RejectReason {
    TooShort,
    NoVerb,
    Ambiguous,
}

pub const ACTION_VERBS: &[&str] = &[
    "应", "须", "必须", "可以", "允许", "支持", "提供", "生成", "记录", "返回", "展示", "校验",
    "保存", "查询", "创建", "更新", "删除", "调用", "推送", "接收", "shall", "must", "should",
    "will", "may", "provide", "support", "return", "create", "update", "delete", "read", "write",
    "store", "display", "generate",
];

fn category_hint(text: &str) -> RequirementCategory {
    let hay = text.to_lowercase();
    if contains_any(
        &hay,
        &[
            "性能",
            "响应",
            "时延",
            "吞吐",
            "延迟",
            "安全",
            "认证",
            "授权",
            "加密",
            "审计",
            "可用性",
            "可靠",
            "performance",
            "latency",
            "throughput",
            "response time",
            "security",
            "auth",
            "encrypt",
            "audit",
        ],
    ) {
        // 质量/安全类标签按 §6.1 分：Security 关键词命中 → Security；否则 Quality。
        if contains_any(
            &hay,
            &[
                "安全", "认证", "授权", "加密", "审计", "security", "auth", "encrypt", "audit",
            ],
        ) {
            return RequirementCategory::Security;
        }
        return RequirementCategory::Quality;
    }
    if contains_any(
        &hay,
        &["业务规则", "政策", "限额", "business rule", "policy"],
    ) {
        return RequirementCategory::Business;
    }
    if contains_any(
        &hay,
        &["数据", "字段", "格式", "范围", "data", "field", "format"],
    ) {
        return RequirementCategory::Data;
    }
    if contains_any(
        &hay,
        &[
            "接口",
            "api",
            "协议",
            "endpoint",
            "interface",
            "integration",
        ],
    ) {
        return RequirementCategory::Interface;
    }
    if contains_any(&hay, &["约束", "constraint", "限制", "constraint"]) {
        return RequirementCategory::Constraint;
    }
    if contains_any(&hay, &["运维", "部署", "operational", "monitor", "监控"]) {
        return RequirementCategory::Operational;
    }
    if contains_any(&hay, &["用户", "客户", "user", "customer"]) {
        return RequirementCategory::User;
    }
    RequirementCategory::Functional
}

fn assist_tags_hint(text: &str) -> Vec<AssistTag> {
    let hay = text.to_lowercase();
    let mut out = Vec::new();
    if contains_any(&hay, &["性能", "latency", "throughput", "响应"]) {
        out.push(AssistTag::Performance);
    }
    if contains_any(&hay, &["可靠", "reliab"]) {
        out.push(AssistTag::Reliability);
    }
    if contains_any(&hay, &["可用性", "availab"]) {
        out.push(AssistTag::Availability);
    }
    if contains_any(&hay, &["可维护", "maintain"]) {
        out.push(AssistTag::Maintainability);
    }
    if contains_any(&hay, &["易用", "友好", "usab"]) {
        out.push(AssistTag::Usability);
    }
    if contains_any(&hay, &["隐私", "privac"]) {
        out.push(AssistTag::Privacy);
    }
    if contains_any(&hay, &["合规", "compliance", "gdpr"]) {
        out.push(AssistTag::Compliance);
    }
    if contains_any(&hay, &["可观测", "observab"]) {
        out.push(AssistTag::Observability);
    }
    out
}

fn contains_any(hay: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| hay.contains(n))
}

fn has_action_verb(text: &str) -> bool {
    let hay = text.to_lowercase();
    ACTION_VERBS.iter().any(|v| hay.contains(v))
}

fn atomize(statement: &str) -> Vec<String> {
    const SPLITTERS: &[&str] = &["并且", "同时应", "\u{ff1b}", ";", " and ", " AND "];
    let mut pieces = vec![statement.to_string()];
    for sep in SPLITTERS {
        let mut next = Vec::new();
        for p in &pieces {
            if p.contains(sep) {
                for q in p.split(sep) {
                    let trimmed = q.trim();
                    if !trimmed.is_empty() {
                        next.push(trimmed.to_string());
                    }
                }
            } else {
                next.push(p.clone());
            }
        }
        pieces = next;
    }
    pieces
}

pub fn extract_one(raw: &RawRequirement) -> (Vec<RequirementDraft>, Vec<RejectedRaw>) {
    let statement = raw.statement.trim();
    if statement.len() < 4 {
        return (
            Vec::new(),
            vec![RejectedRaw {
                provisional_id: raw.provisional_id,
                reason: RejectReason::TooShort,
            }],
        );
    }
    if !has_action_verb(statement) {
        return (
            Vec::new(),
            vec![RejectedRaw {
                provisional_id: raw.provisional_id,
                reason: RejectReason::NoVerb,
            }],
        );
    }
    let pieces = atomize(statement);
    let drafts = pieces
        .into_iter()
        .map(|piece| {
            let name: String = raw
                .heading
                .clone()
                .unwrap_or_else(|| piece.chars().take(40).collect());
            RequirementDraft {
                requirement_id: raw.provisional_id,
                statement: piece.clone(),
                name,
                suggested_category: category_hint(&piece),
                assist_tags: assist_tags_hint(&piece),
                initial_status: RequirementStatus::Imported,
                source_locator: format!(
                    "{}#{}",
                    raw.locator.source_id.as_str(),
                    raw.locator.position
                ),
                raw_statement: raw.statement.clone(),
            }
        })
        .collect();
    (drafts, Vec::new())
}

pub fn extract_all(raws: &[RawRequirement]) -> ExtractionReport {
    let mut drafts = Vec::new();
    let mut rejected = Vec::new();
    for r in raws {
        let (d, rej) = extract_one(r);
        drafts.extend(d);
        rejected.extend(rej);
    }
    ExtractionReport { drafts, rejected }
}

/// 把 draft 收敛为可入库的最小 RequirementSpec 输入 JSON（供 Capability 层直接反序列化）。
pub fn to_spec_input(draft: &RequirementDraft) -> serde_json::Value {
    serde_json::json!({
        "identity": {
            "requirementId": draft.requirement_id.to_text(),
            "status": draft.initial_status.as_str(),
            "revision": 1
        },
        "category": draft.suggested_category.as_str(),
        "assistTags": draft
            .assist_tags
            .iter()
            .map(|t| t.as_str())
            .collect::<Vec<_>>(),
        "statement": {
            "name": draft.name,
            "statement": draft.statement
        },
        "traceability": {
            "sourceReferences": [draft.source_locator]
        }
    })
}

// 保留 DomainResult 引用以兼容未来 API。
#[allow(dead_code)]
type _Unused = DomainResult<()>;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::source::{RawRequirement, SourceId, SourceKind, SourceLocator};
    use modlattice_kernel::Timestamp;

    fn raw(text: &str) -> RawRequirement {
        RawRequirement {
            provisional_id: RequirementId::generate(),
            statement: text.into(),
            locator: SourceLocator {
                source_id: SourceId::new("s"),
                source_kind: SourceKind::PlainText,
                position: "line:1".into(),
                raw_digest: "d".into(),
            },
            heading: None,
            markers: vec![],
            imported_at: Timestamp::now_utc(),
        }
    }

    #[test]
    fn rejects_short_text() {
        let (d, r) = extract_one(&raw("hi"));
        assert!(d.is_empty());
        assert_eq!(r[0].reason, RejectReason::TooShort);
    }

    #[test]
    fn rejects_no_verb_text() {
        let (d, r) = extract_one(&raw("这是一段没有动作的说明性文字内容"));
        assert!(d.is_empty());
        assert_eq!(r[0].reason, RejectReason::NoVerb);
    }

    #[test]
    fn functional_default_when_no_hint() {
        let (d, _) = extract_one(&raw("系统应允许下单"));
        assert_eq!(d[0].suggested_category, RequirementCategory::Functional);
    }

    #[test]
    fn quality_for_perf_keywords() {
        let (d, _) = extract_one(&raw("系统响应时延应在 500 毫秒内"));
        assert_eq!(d[0].suggested_category, RequirementCategory::Quality);
        assert!(d[0].assist_tags.contains(&AssistTag::Performance));
    }

    #[test]
    fn security_for_auth_keywords() {
        let (d, _) = extract_one(&raw("系统应对用户进行认证"));
        assert_eq!(d[0].suggested_category, RequirementCategory::Security);
    }

    #[test]
    fn atomize_splits_on_conjunctions() {
        let (d, _) = extract_one(&raw("系统应校验入参并且记录审计日志"));
        assert_eq!(d.len(), 2);
        assert!(d[0].statement.contains("校验"));
        assert!(d[1].statement.contains("记录"));
    }

    #[test]
    fn to_spec_input_has_four_sections() {
        let (d, _) = extract_one(&raw("系统应支持用户注册"));
        let v = to_spec_input(&d[0]);
        assert!(v.get("identity").is_some());
        assert!(v.get("category").is_some());
        assert!(v.get("statement").is_some());
        assert!(v.get("traceability").is_some());
    }
}
