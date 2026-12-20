//! 需求资产的仓储注入用例（完整 P0 收口 B04 §1/§2）。
//!
//! ## 与 [`RequirementModelingService`](crate::RequirementModelingService) 的分工
//!
//! 那里的五个用例是**纯领域**动作（结构反序列化、CAS 期望比对、元素增删改语义），
//! 不碰仓储；本模块补的是同一条用例被「仓储注入」后的完整形状：
//!
//! ```text
//! Schema 注册 / 版本固定 → Model 创建 → Revision prepare / write_content / commit → 回读
//! ```
//!
//! 这段序列此前散在 runtime 的注释里（声称「留给调用方注入的 `RequirementPersistence`
//! 端口」，但全仓找不到该端口），因此需求资产实际**从未落库**。计划 B04 §1 要求它落到
//! application，本模块就是那个缺失件：runtime 只提供端口，不再拥有业务逻辑。
//!
//! ## 独立内容类型（§2）
//!
//! 原始来源 / 解析结果 / 歧义发现 / 澄清条目 / 确认决策各占一个 `requirement.*` 内容类型，
//! 而不是被压进同一条 Spec 修订。理由：它们的生命周期与可信度不同——来源是不可变的输入事实，
//! 澄清是过程记录，决策是带主体的结论。合并存放会让「未知事项保持未确认」无法被证明。
//! 每条资产都保留 `SourceId`、定位与内容摘要（见 [`REQUIREMENT_SOURCE_MODEL_TYPE`] 载荷）。

use std::sync::Arc;

use modlattice_kernel::{
    ActorId, ContentDigest, DomainError, ErrorCategory, ModelId, RevisionId, code,
};
use modlattice_requirement::{
    ClarificationItem, ClarificationStatus, DecisionRecord, ExtractionReport, Finding,
    RawRequirement, RequirementSpec, RequirementStatus, SourceId, SourceKind,
};
use serde_json::{Value, json};

use crate::error::{ApplicationError, ApplicationResult};
use crate::model::{AppendRevision, CreateAsset, ModelAssetService};

/// `requirement.source` 内容类型键：原始需求文档源（GP-E01）。
pub const REQUIREMENT_SOURCE_MODEL_TYPE: &str = "requirement.source";
/// `requirement.extraction` 内容类型键：解析与原子化结果（GP-E02）。
pub const REQUIREMENT_EXTRACTION_MODEL_TYPE: &str = "requirement.extraction";
/// `requirement.finding` 内容类型键：歧义 / 冲突 / 完整性 / 可验证性发现（GP-E03）。
pub const REQUIREMENT_FINDING_MODEL_TYPE: &str = "requirement.finding";
/// `requirement.clarification` 内容类型键：澄清条目。
pub const REQUIREMENT_CLARIFICATION_MODEL_TYPE: &str = "requirement.clarification";
/// `requirement.decision` 内容类型键：用户确认决策。
pub const REQUIREMENT_DECISION_MODEL_TYPE: &str = "requirement.decision";
/// `requirement.spec` 内容类型键：需求规格聚合。
pub const REQUIREMENT_SPEC_MODEL_TYPE: &str = "requirement.spec";
/// 需求内容类型统一钉定的契约版本。
pub const REQUIREMENT_ASSET_SCHEMA_VERSION: &str = "1.0.0";

/// 一次需求资产写入的可核对结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementAssetWrite {
    /// 承载资产的模型身份。
    pub model_id: ModelId,
    /// 本次产生的修订身份。
    pub revision_id: RevisionId,
    /// 落库内容摘要。
    pub content_digest: ContentDigest,
    /// 内容类型键。
    pub model_type: &'static str,
}

/// 需求资产用例：把五类需求事实与规格聚合写进真实仓储并回读。
#[derive(Clone)]
pub struct RequirementStore {
    assets: Arc<ModelAssetService>,
}

impl RequirementStore {
    /// 以模型资产用例装配（端口注入点，runtime 只负责提供 adapter）。
    #[must_use]
    pub fn new(assets: Arc<ModelAssetService>) -> Self {
        Self { assets }
    }

    /// 共享的模型资产用例（Baseline 冻结走同一实例，保证 Schema 固定口径一致）。
    #[must_use]
    pub fn assets(&self) -> &Arc<ModelAssetService> {
        &self.assets
    }

    // ────────────────────────────── 需求规格（§1） ──────────────────────────────

    /// 完整创建用例：Schema 固定 → Model + 首条 COMMITTED 修订 → 回读。
    pub fn create_requirement(
        &self,
        actor: ActorId,
        name: &str,
        spec: &RequirementSpec,
    ) -> ApplicationResult<RequirementAssetWrite> {
        let write = self.assets.create(CreateAsset {
            actor,
            model_type: REQUIREMENT_SPEC_MODEL_TYPE,
            name,
            schema_version: REQUIREMENT_ASSET_SCHEMA_VERSION,
            change_summary: "需求规格创建",
            payload: spec.to_value(),
        })?;
        Ok(asset_write(write, REQUIREMENT_SPEC_MODEL_TYPE))
    }

    /// 完整更新用例：CAS → 两阶段追加修订 → 回读。
    pub fn update_requirement(
        &self,
        actor: ActorId,
        model_id: ModelId,
        expected_revision: RevisionId,
        spec: &RequirementSpec,
    ) -> ApplicationResult<RequirementAssetWrite> {
        let write = self.assets.append_revision(AppendRevision {
            actor,
            model_id,
            expected_revision,
            change_summary: "需求规格修订",
            payload: spec.to_value(),
        })?;
        Ok(asset_write(write, REQUIREMENT_SPEC_MODEL_TYPE))
    }

    /// 回读当前已提交修订并还原为领域聚合。
    ///
    /// 读不回或读回的不是合法 Spec 都算完整性错误——不允许「库里写着什么都不认」。
    pub fn read_requirement(
        &self,
        model_id: ModelId,
    ) -> ApplicationResult<Option<(RevisionId, RequirementSpec)>> {
        let Some((revision_id, payload)) = self.assets.read_payload(model_id)? else {
            return Ok(None);
        };
        let spec = RequirementSpec::from_value(&payload).map_err(|err| {
            ApplicationError::new(
                DomainError::new(
                    err.category,
                    err.code,
                    format!("回读的需求资产无法还原为 RequirementSpec：{err}"),
                ),
                "read_requirement",
            )
        })?;
        Ok(Some((revision_id, spec)))
    }

    // ────────────────────────────── 五类独立内容类型（§2） ──────────────────────────────

    /// 记录原始文档源：保留 `SourceId`、逐条定位与内容摘要；条目一律标 `CONFIRMED = false`。
    ///
    /// 「未知事项保持未确认」在这里落地：来源侧只知道原文说了什么，不能替用户宣布已确认。
    pub fn record_source(
        &self,
        actor: ActorId,
        source_id: &SourceId,
        source_kind: SourceKind,
        raw_text: &str,
        items: &[RawRequirement],
    ) -> ApplicationResult<RequirementAssetWrite> {
        let rows: Vec<Value> = items
            .iter()
            .map(|item| {
                json!({
                    "provisionalId": item.provisional_id.to_text(),
                    "statement": item.statement,
                    "sourceId": item.locator.source_id.as_str(),
                    "locator": item.locator.position,
                    "rawDigest": item.locator.raw_digest,
                    "confirmed": false,
                })
            })
            .collect();
        let payload = json!({
            "kind": REQUIREMENT_SOURCE_MODEL_TYPE,
            "sourceId": source_id.as_str(),
            "sourceKind": source_kind.as_str(),
            "sourceDigest": ContentDigest::of_bytes(raw_text.as_bytes()).to_string(),
            "byteLength": raw_text.len(),
            "itemCount": rows.len(),
            "items": rows,
        });
        self.create_asset(
            actor,
            REQUIREMENT_SOURCE_MODEL_TYPE,
            source_id.as_str(),
            payload,
            "导入需求文档源",
        )
    }

    /// 记录解析结果：草稿保留来源定位与初始状态（未确认）。
    pub fn record_extraction(
        &self,
        actor: ActorId,
        source: &RequirementAssetWrite,
        report: &ExtractionReport,
    ) -> ApplicationResult<RequirementAssetWrite> {
        let drafts: Vec<Value> = report
            .drafts
            .iter()
            .map(|draft| {
                json!({
                    "requirementId": draft.requirement_id.to_text(),
                    "statement": draft.statement,
                    "category": draft.suggested_category.as_str(),
                    "initialStatus": draft.initial_status.as_str(),
                    "sourceLocator": draft.source_locator,
                    "confirmed": draft.initial_status == RequirementStatus::Confirmed,
                })
            })
            .collect();
        let rejected: Vec<Value> = report
            .rejected
            .iter()
            .map(|item| {
                json!({
                    "provisionalId": item.provisional_id.to_text(),
                    "reason": format!("{:?}", item.reason),
                })
            })
            .collect();
        let payload = json!({
            "kind": REQUIREMENT_EXTRACTION_MODEL_TYPE,
            "sourceModelId": source.model_id.to_text(),
            "sourceRevisionId": source.revision_id.to_text(),
            "sourceDigest": source.content_digest.to_string(),
            "draftCount": drafts.len(),
            "rejectedCount": rejected.len(),
            "drafts": drafts,
            "rejected": rejected,
        });
        let name = format!("extraction:{}", source.model_id.to_text());
        self.create_asset(
            actor,
            REQUIREMENT_EXTRACTION_MODEL_TYPE,
            &name,
            payload,
            "登记需求解析结果",
        )
    }

    /// 记录歧义 / 冲突 / 完整性 / 可验证性发现（GP-E03）。
    pub fn record_findings(
        &self,
        actor: ActorId,
        extraction: &RequirementAssetWrite,
        findings: &[Finding],
    ) -> ApplicationResult<RequirementAssetWrite> {
        let rows: Vec<Value> = findings
            .iter()
            .map(|finding| {
                json!({
                    "dimension": finding.dimension.as_str(),
                    "severity": format!("{:?}", finding.severity),
                    "requirementId": finding.requirement_id.to_text(),
                    "path": finding.path,
                    "message": finding.message,
                    "suggestion": finding.suggestion.clone(),
                })
            })
            .collect();
        let payload = json!({
            "kind": REQUIREMENT_FINDING_MODEL_TYPE,
            "extractionModelId": extraction.model_id.to_text(),
            "extractionRevisionId": extraction.revision_id.to_text(),
            "extractionDigest": extraction.content_digest.to_string(),
            "findingCount": rows.len(),
            "findings": rows,
        });
        let name = format!("findings:{}", extraction.model_id.to_text());
        self.create_asset(
            actor,
            REQUIREMENT_FINDING_MODEL_TYPE,
            &name,
            payload,
            "登记需求分析发现",
        )
    }

    /// 记录澄清条目（生命周期与状态原样留存，未终结的条目保持未确认）。
    pub fn record_clarification(
        &self,
        actor: ActorId,
        item: &ClarificationItem,
    ) -> ApplicationResult<RequirementAssetWrite> {
        let mut payload = item.to_value();
        let Some(object) = payload.as_object_mut() else {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Internal,
                    code::INTERNAL_ERROR,
                    "澄清条目无法投影为 JSON 对象",
                ),
                "record_clarification",
            ));
        };
        object.insert(
            "kind".to_string(),
            json!(REQUIREMENT_CLARIFICATION_MODEL_TYPE),
        );
        // 条目身份不能让内容直接承载：顶层 `id` 属 ModelContent 保留键（模型/修订
        // 自身字段，MLT-03-02 单一来源纪律），改挂 `clarificationId` 保留可追溯身份。
        if let Some(item_id) = object.remove("id") {
            object.insert("clarificationId".to_string(), item_id);
        }
        object.insert("terminal".to_string(), json!(item.status.is_terminal()));
        object.insert(
            "confirmed".to_string(),
            json!(matches!(item.status, ClarificationStatus::Closed)),
        );
        let name = format!("clarification:{}", item.id.as_str());
        self.create_asset(
            actor,
            REQUIREMENT_CLARIFICATION_MODEL_TYPE,
            &name,
            payload,
            "登记澄清条目",
        )
    }

    /// 记录用户确认决策：只有**已落地决策**的条目才生成可追溯的 `DecisionRecord` 资产。
    ///
    /// 未决策的条目不得被登记为决策资产——否则「用户已确认」就成了无凭据的声明。
    pub fn record_decision(
        &self,
        actor: ActorId,
        item: &ClarificationItem,
        decision: &DecisionRecord,
    ) -> ApplicationResult<RequirementAssetWrite> {
        if item.decision.is_none() {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Validation,
                    code::BUSINESS_RULE_VIOLATION,
                    format!(
                        "澄清条目 {} 尚未落地决策，不得登记确认记录",
                        item.id.as_str()
                    ),
                ),
                "record_decision",
            ));
        }
        let payload = json!({
            "kind": REQUIREMENT_DECISION_MODEL_TYPE,
            "clarificationId": item.id.as_str(),
            "requirementId": item.requirement_id.to_text(),
            "dimension": item.dimension.as_str(),
            "itemStatus": item.status.as_str(),
            "option": decision.option.as_str(),
            "rationale": decision.rationale,
            "decidedBy": decision.decided_by,
            "decidedAt": decision.decided_at.to_string(),
            "evidenceRefs": decision.evidence_refs.clone(),
            "confirmed": true,
        });
        let name = format!("decision:{}", item.id.as_str());
        self.create_asset(
            actor,
            REQUIREMENT_DECISION_MODEL_TYPE,
            &name,
            payload,
            "登记确认决策",
        )
    }

    /// 读取任意需求资产的载荷（按模型身份回读，供 E2E 与上层用例核对）。
    pub fn read_asset(&self, model_id: ModelId) -> ApplicationResult<Option<(RevisionId, Value)>> {
        self.assets.read_payload(model_id)
    }

    fn create_asset(
        &self,
        actor: ActorId,
        model_type: &'static str,
        name: &str,
        payload: Value,
        change_summary: &str,
    ) -> ApplicationResult<RequirementAssetWrite> {
        let write = self.assets.create(CreateAsset {
            actor,
            model_type,
            name,
            schema_version: REQUIREMENT_ASSET_SCHEMA_VERSION,
            change_summary,
            payload,
        })?;
        Ok(asset_write(write, model_type))
    }
}

fn asset_write(write: crate::model::AssetWrite, model_type: &'static str) -> RequirementAssetWrite {
    RequirementAssetWrite {
        model_id: write.model_id,
        revision_id: write.revision_id,
        content_digest: write.content_digest,
        model_type,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn content_type_keys_are_distinct_and_valid() {
        let keys = [
            REQUIREMENT_SPEC_MODEL_TYPE,
            REQUIREMENT_SOURCE_MODEL_TYPE,
            REQUIREMENT_EXTRACTION_MODEL_TYPE,
            REQUIREMENT_FINDING_MODEL_TYPE,
            REQUIREMENT_CLARIFICATION_MODEL_TYPE,
            REQUIREMENT_DECISION_MODEL_TYPE,
        ];
        assert_eq!(
            keys.len(),
            keys.iter().collect::<std::collections::HashSet<_>>().len()
        );
        for key in keys {
            assert!(
                modlattice_model::ModelTypeKey::new(key).is_ok(),
                "内容类型键必须合法：{key}"
            );
        }
    }
}
