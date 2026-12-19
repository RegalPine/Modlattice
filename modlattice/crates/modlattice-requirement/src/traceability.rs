//! 需求追溯（MLT-05-03 §3.2 / §11.2）。
//!
//! ## sourceReferences 至少 1 条
//!
//! MLT-05-03 §3.2 明确 `sourceReferences` 是必需属性：每条 Requirement 必须能回溯
//! 到原始来源（文档段落 / 用户访谈记录 / 工单 ID 等）。本模块用文本数组承载来源引用；
//! 阶段 2 P2-2 正式接入文档解析后会补结构化来源模型（SourceDocument），此处**不建独立
//! 表**也不引入 `SourceId` 类型，避免与 P2-2 的规范决策抢跑。
//!
//! ## evidence_refs 是占位
//!
//! §11.2 与 §14 的暂缓项「AC ↔ Test Case 正式关联」属阶段 6 P6-3 Evidence Registry；
//! P2-1 只保留 `evidence_refs: [String]` 文本数组，验证规则不做存在性判定。

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::RequirementFailure;

/// 追溯段：来源引用 + 上游模型引用 + 验证证据引用。
///
/// 三段字段职责：
/// - `source_references`：原始需求材料引用（文档 / 会议 / 工单 / 用户）；至少 1 条。
/// - `upstream_model_refs`：跨层引用（`ModelReference` 序列化文本，P2-4 起正式使用）。
/// - `evidence_refs`：AC ↔ Test Case 正式关联的占位（阶段 6 P6-3 承接）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Traceability {
    /// 原始来源引用列表（≥ 1）。
    pub source_references: Vec<String>,
    /// 上游模型引用（P2-4 起使用；P2-1 只做承载）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub upstream_model_refs: Vec<String>,
    /// 验证证据引用（阶段 6 P6-3 正式接入；P2-1 只做承载）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_refs: Vec<String>,
}

impl Traceability {
    /// 构造追溯段：`source_references` 至少一条非空白项，否则 `missing_field`。
    ///
    /// 空白项（trim 后长度为 0）在构造期即被剔除；剔除后若列表为空即失败——这样
    /// 「传了 `["  ", ""]`」不会被静默通过。
    pub fn new(
        source_references: Vec<String>,
        upstream_model_refs: Vec<String>,
        evidence_refs: Vec<String>,
    ) -> DomainResult<Self> {
        let cleaned: Vec<String> = source_references
            .into_iter()
            .filter(|text| !text.trim().is_empty())
            .collect();
        if cleaned.is_empty() {
            return Err(RequirementFailure::missing_field(
                "sourceReferences",
                "每条需求必须至少一条来源引用（MLT-05-03 §3.2）",
            ));
        }
        Ok(Self {
            source_references: cleaned,
            upstream_model_refs,
            evidence_refs,
        })
    }

    /// 只带来源引用的最小构造，便于测试与快速建骨架。
    pub fn with_sources(source_references: Vec<String>) -> DomainResult<Self> {
        Self::new(source_references, Vec::new(), Vec::new())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn source_references_must_have_at_least_one_non_blank() {
        assert!(Traceability::new(Vec::new(), Vec::new(), Vec::new()).is_err());
        assert!(
            Traceability::new(vec!["   ".into(), "".into()], Vec::new(), Vec::new()).is_err(),
            "全空白项等价于无来源，必须拒绝"
        );
        let t = Traceability::with_sources(vec!["doc-001#section-2".into()]).unwrap();
        assert_eq!(t.source_references.len(), 1);
    }

    #[test]
    fn blank_entries_are_dropped_not_rejected() {
        let t = Traceability::new(
            vec!["a".into(), "  ".into(), "b".into()],
            Vec::new(),
            Vec::new(),
        )
        .unwrap();
        assert_eq!(t.source_references, vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn serde_shape_is_camel_case_deny_unknown_and_skips_empty() {
        let t = Traceability::with_sources(vec!["src-1".into()]).unwrap();
        let value = serde_json::to_value(&t).unwrap();
        assert_eq!(value["sourceReferences"], serde_json::json!(["src-1"]));
        assert!(value.get("upstreamModelRefs").is_none());
        assert!(value.get("evidenceRefs").is_none());
        assert!(
            serde_json::from_value::<Traceability>(serde_json::json!({
                "sourceReferences": ["a"],
                "unexpected": 1
            }))
            .is_err()
        );
    }
}
