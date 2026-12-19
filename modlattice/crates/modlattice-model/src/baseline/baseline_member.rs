//! 基线成员（MLT-IMPL-04 §10 `Members[]`）。
//!
//! §10 把每个成员写成四元组 `ModelId / RevisionId / VersionId / ContentDigest`，并要求
//! 「每个成员必须指向明确模型状态」。本类型的取舍：
//!
//! - `revision_id` **必填**：版本本身也来自某个确定修订（§9 末段），钉住修订就同时钉住了
//!   内容，且使「Model B / Revision 5」这类 §11 图示里的形态可表达；
//! - `version_id` 可选：`Some` 表示该状态同时是正式发布版本（§11 图示的 Model A / Version 1.0），
//!   `None` 表示冻结的是尚未发布的修订；
//! - `content_digest` 必填：§10「成员内容必须能够验证完整性」没有它就只能信任仓储。

use modlattice_kernel::{ContentDigest, DomainResult, ModelId, RevisionId, VersionId};
use serde::{Deserialize, Serialize};

use crate::error::ModelFailure;
use crate::revision::ModelRevision;
use crate::version::ModelVersion;

/// 基线冻结的一个模型状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaselineMember {
    model_id: ModelId,
    revision_id: RevisionId,
    version_id: Option<VersionId>,
    content_digest: ContentDigest,
}

impl BaselineMember {
    /// 冻结一个未发布的修订状态。
    pub fn at_revision(
        model_id: ModelId,
        revision_id: RevisionId,
        content_digest: ContentDigest,
    ) -> DomainResult<Self> {
        Self::build(model_id, revision_id, None, content_digest)
    }

    /// 冻结一个正式发布版本（版本身份与其来源修订一并记录，§9/§10 的双重可追溯）。
    pub fn published(
        model_id: ModelId,
        revision_id: RevisionId,
        version_id: VersionId,
        content_digest: ContentDigest,
    ) -> DomainResult<Self> {
        Self::build(model_id, revision_id, Some(version_id), content_digest)
    }

    /// 由修订取值（摘要与身份不可能写错）。
    pub fn from_revision(revision: &ModelRevision) -> Self {
        Self {
            model_id: revision.model_id(),
            revision_id: revision.revision_id(),
            version_id: None,
            content_digest: revision.content_digest(),
        }
    }

    /// 由发布版本取值。
    pub fn from_version(version: &ModelVersion) -> Self {
        Self {
            model_id: version.model_id(),
            revision_id: version.source_revision_id(),
            version_id: Some(version.version_id()),
            content_digest: version.content_digest(),
        }
    }

    fn build(
        model_id: ModelId,
        revision_id: RevisionId,
        version_id: Option<VersionId>,
        content_digest: ContentDigest,
    ) -> DomainResult<Self> {
        if model_id.is_nil() || revision_id.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "BaselineMember",
                "成员必须指向正式的模型与修订身份",
                "$.revision_id",
            ));
        }
        if version_id.is_some_and(|id| id.is_nil()) {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "BaselineMember",
                "版本身份不得为 nil（未发布请留空）",
                "$.version_id",
            ));
        }
        Ok(Self {
            model_id,
            revision_id,
            version_id,
            content_digest,
        })
    }

    /// 被冻结的模型。
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// 被冻结的修订。
    pub fn revision_id(&self) -> RevisionId {
        self.revision_id
    }

    /// 对应的发布版本（未发布为 `None`）。
    pub fn version_id(&self) -> Option<VersionId> {
        self.version_id
    }

    /// 冻结时的内容摘要。
    pub fn content_digest(&self) -> ContentDigest {
        self.content_digest
    }

    /// 与该修订复检：身份对得上、摘要仍自洽（§10「可复现输入」的验证入口）。
    pub fn verify_against(&self, revision: &ModelRevision) -> DomainResult<()> {
        if self.model_id != revision.model_id() || self.revision_id != revision.revision_id() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "BaselineMember",
                "基线成员与给定修订不是同一个模型状态",
                "$.revision_id",
            ));
        }
        if self.content_digest != revision.content_digest() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "BaselineMember",
                "基线成员记录的摘要与修订内容不符",
                "$.content_digest",
            ));
        }
        revision.verify_digest()
    }

    /// 结构表示（键名固定，供基线摘要使用）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "contentDigest": self.content_digest.to_hex(),
            "modelId": self.model_id.to_text(),
            "revisionId": self.revision_id.to_text(),
            "versionId": self.version_id.map(|id| id.to_text()),
        })
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::content::{ModelContent, SchemaReference, SchemaVersion};
    use crate::entity::AuditStamp;
    use modlattice_kernel::error::{ErrorCategory, code};
    use modlattice_kernel::{ActorId, SchemaId, Timestamp};

    fn model() -> ModelId {
        ModelId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    fn revision(hour: &str) -> ModelRevision {
        ModelRevision::draft(
            model(),
            None,
            ModelContent::new(
                SchemaReference::new(
                    SchemaId::parse("00000002-0000-4000-8000-000000000000").unwrap(),
                    SchemaVersion::new("1.0.0").unwrap(),
                ),
                serde_json::json!({"a": 1}),
            )
            .unwrap(),
            "初始修订",
            AuditStamp::new(
                ActorId::parse("00000003-0000-4000-8000-000000000000").unwrap(),
                Timestamp::parse_canonical(&format!("2026-12-19T{hour}:00:00.000000Z")).unwrap(),
            ),
        )
        .unwrap()
    }

    #[test]
    fn both_freeze_forms_are_constructible_and_verifiable() {
        let source = revision("08");
        let frozen = BaselineMember::from_revision(&source);
        assert_eq!(frozen.model_id(), model());
        assert_eq!(frozen.revision_id(), source.revision_id());
        assert_eq!(frozen.version_id(), None);
        assert_eq!(frozen.content_digest(), source.content_digest());
        assert!(frozen.verify_against(&source).is_ok());

        let version = ModelVersion::publish(
            &source,
            "1.0.0",
            None,
            AuditStamp::new(
                ActorId::parse("00000003-0000-4000-8000-000000000000").unwrap(),
                Timestamp::parse_canonical("2026-12-19T09:00:00.000000Z").unwrap(),
            ),
        )
        .unwrap();
        let released = BaselineMember::from_version(&version);
        assert_eq!(released.version_id(), Some(version.version_id()));
        assert_eq!(released.revision_id(), source.revision_id());
        assert_eq!(released.content_digest(), source.content_digest());
    }

    #[test]
    fn nil_and_mismatched_states_are_refused() {
        let nil = ModelId::parse("00000000-0000-0000-0000-000000000000").unwrap();
        let source = revision("08");
        let error = BaselineMember::at_revision(nil, source.revision_id(), source.content_digest())
            .unwrap_err();
        assert_eq!(
            (error.category, error.code),
            (ErrorCategory::Validation, code::INVALID_ARGUMENT)
        );
        assert_eq!(error.path.as_deref(), Some("$.revision_id"));

        let foreign = ModelRevision::draft(
            ModelId::parse("00000009-0000-4000-8000-000000000000").unwrap(),
            None,
            source.content().clone(),
            "另一个模型",
            AuditStamp::new(
                ActorId::parse("00000003-0000-4000-8000-000000000000").unwrap(),
                Timestamp::parse_canonical("2026-12-19T08:00:00.000000Z").unwrap(),
            ),
        )
        .unwrap();
        let error = BaselineMember::from_revision(&source)
            .verify_against(&foreign)
            .unwrap_err();
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.revision_id"));
    }

    #[test]
    fn member_serde_is_a_closed_four_field_object() {
        let member = BaselineMember::from_revision(&revision("08"));
        let value = serde_json::to_value(member).unwrap();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(|key| key.as_str())
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            vec!["content_digest", "model_id", "revision_id", "version_id"]
        );
        let back: BaselineMember = serde_json::from_value(value).unwrap();
        assert_eq!(back, member);
    }
}
