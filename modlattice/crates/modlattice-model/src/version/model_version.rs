//! 正式发布版本（MLT-IMPL-04 §9）。
//!
//! ## Version 与 Revision 的区别在这里是类型区别，不是注释区别
//!
//! §9 的对照表把「一次修订」与「正式发布版本」分成两行，并给出关键约束：
//! **Version 必须引用一个确定的 Revision，不能只保存一个版本号字符串**。本类型的构造入口
//! 只有 [`ModelVersion::publish`] / [`ModelVersion::publish_with_id`]，二者都以
//! [`ModelRevision`] 为**唯一输入源**：`model_id`、`source_revision_id`、`content_digest`
//! 三个字段全部从修订取值，调用方无法凭空写一个标签加一个摘要来「造版本」。
//! [`ModelVersion::restore`]（仓储恢复）则强制复检这三个字段与给定修订一致。
//!
//! ## 发布门槛（§15 P1 的「版本发布规则」在阶段 1 的边界）
//!
//! 阶段 1 只落实两条：来源修订存在且摘要自洽（[`ModelVersion::verify_against`]）；权限判定
//! 走 F6 的授权钩子。「必须满足发布门槛」中的验证结果检查（VALID 状态方可发布）与历史状态
//! 查询属 P1，登记在 `docs/implementation/F3-evidence.md`，不假装已具备。

use modlattice_kernel::{
    ActorId, ContentDigest, DomainResult, ModelId, RevisionId, Timestamp, VersionId,
};
use serde::Serialize;

use crate::entity::AuditStamp;
use crate::error::ModelFailure;
use crate::naming::{LONG_TEXT_MAX_CHARS, validate_multiline_text};
use crate::revision::ModelRevision;
use crate::version::version_label::VersionLabel;

/// 发布说明校验（与模型说明共用长文本规则）。
fn validate_release_notes(text: &str) -> DomainResult<String> {
    validate_multiline_text("ModelVersion", "release_notes", text, LONG_TEXT_MAX_CHARS)
}

/// 模型发布版本（§9）。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelVersion {
    version_id: VersionId,
    model_id: ModelId,
    label: VersionLabel,
    source_revision_id: RevisionId,
    content_digest: ContentDigest,
    published_at: Timestamp,
    published_by: ActorId,
    release_notes: Option<String>,
}

impl ModelVersion {
    /// 由一个确定修订发布版本（自动分配 `VersionId`）。
    pub fn publish(
        revision: &ModelRevision,
        label: &str,
        release_notes: Option<&str>,
        issued: AuditStamp,
    ) -> DomainResult<Self> {
        Self::publish_with_id(
            VersionId::generate(),
            revision,
            label,
            release_notes,
            issued,
        )
    }

    /// 由一个确定修订发布版本，并显式指定版本身份（两阶段写入需要先拿到确定 id）。
    pub fn publish_with_id(
        version_id: VersionId,
        revision: &ModelRevision,
        label: &str,
        release_notes: Option<&str>,
        issued: AuditStamp,
    ) -> DomainResult<Self> {
        if version_id.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelVersion",
                "版本身份不得为 nil",
                "$.version_id",
            ));
        }
        let notes = match release_notes {
            Some(text) => Some(validate_release_notes(text)?),
            None => None,
        };
        Ok(Self {
            version_id,
            model_id: revision.model_id(),
            label: VersionLabel::new(label)?,
            source_revision_id: revision.revision_id(),
            content_digest: revision.content_digest(),
            published_at: issued.at(),
            published_by: issued.actor(),
            release_notes: notes,
        })
    }

    /// 从仓储既有列值恢复版本记录（三个派生字段必须与给定修订一致，否则拒绝）。
    pub fn restore(input: VersionRestore, source: &ModelRevision) -> DomainResult<Self> {
        let version = Self {
            version_id: input.version_id,
            model_id: input.model_id,
            label: VersionLabel::new(&input.label)?,
            source_revision_id: input.source_revision_id,
            content_digest: input.content_digest,
            published_at: input.published.at(),
            published_by: input.published.actor(),
            release_notes: match input.release_notes.as_deref() {
                Some(text) => Some(validate_release_notes(text)?),
                None => None,
            },
        };
        version.verify_against(source)?;
        Ok(version)
    }

    /// 校验本版本确实指向给定修订，且摘要仍与修订内容自洽。
    pub fn verify_against(&self, revision: &ModelRevision) -> DomainResult<()> {
        if self.source_revision_id != revision.revision_id() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelVersion",
                format!(
                    "版本引用的修订 {} 不是给定的 {}",
                    self.source_revision_id.to_text(),
                    revision.revision_id().to_text()
                ),
                "$.source_revision_id",
            ));
        }
        if self.model_id != revision.model_id() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelVersion",
                "版本与修订不属于同一模型",
                "$.model_id",
            ));
        }
        if self.content_digest != revision.content_digest() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelVersion",
                "版本记录的摘要与来源修订内容不符（§9「Version 不可变」已被破坏）",
                "$.content_digest",
            ));
        }
        revision.verify_digest()
    }

    /// 版本身份。
    pub fn version_id(&self) -> VersionId {
        self.version_id
    }

    /// 所属模型。
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// 版本标签。
    pub fn label(&self) -> &VersionLabel {
        &self.label
    }

    /// 来源修订身份（§9 末段的核心字段）。
    pub fn source_revision_id(&self) -> RevisionId {
        self.source_revision_id
    }

    /// 发布时锁定的内容摘要。
    pub fn content_digest(&self) -> ContentDigest {
        self.content_digest
    }

    /// 发布时间。
    pub fn published_at(&self) -> Timestamp {
        self.published_at
    }

    /// 发布主体。
    pub fn published_by(&self) -> ActorId {
        self.published_by
    }

    /// 发布说明。
    pub fn release_notes(&self) -> Option<&str> {
        self.release_notes.as_deref()
    }

    /// 结构表示：八字段固定键（§9 结构树）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "contentDigest": self.content_digest.to_hex(),
            "label": self.label.as_str(),
            "modelId": self.model_id.to_text(),
            "publishedBy": self.published_by.to_text(),
            "publishedAt": self.published_at.to_canonical_text(),
            "releaseNotes": self.release_notes,
            "sourceRevisionId": self.source_revision_id.to_text(),
            "versionId": self.version_id.to_text(),
        })
    }
}

/// [`ModelVersion::restore`] 的入参（列值形态）。
#[derive(Debug, Clone)]
pub struct VersionRestore {
    /// 版本身份。
    pub version_id: VersionId,
    /// 所属模型。
    pub model_id: ModelId,
    /// 版本标签文本（重新校验）。
    pub label: String,
    /// 来源修订身份。
    pub source_revision_id: RevisionId,
    /// 发布时锁定的摘要。
    pub content_digest: ContentDigest,
    /// 发布说明。
    pub release_notes: Option<String>,
    /// 发布审计。
    pub published: AuditStamp,
}

// 序列化形态与 `to_value` 同构（camelCase 是对外契约文本）。
//
// **故意不实现 `Deserialize`**：§9 要求 Version 必须引用一个确定的 Revision，而反序列化
// 一份版本 JSON 并不能同时拿到那条 Revision——要么跳过引用完整性复检，要么在内部偷偷
// 造一个假修订，两者都把领域不变量变成可绕过的约定。仓储恢复路径必须显式走
// [`ModelVersion::restore`]，由调用方一并交出来源修订（F5 的读取流程即是如此）。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VersionWire {
    version_id: VersionId,
    model_id: ModelId,
    label: String,
    source_revision_id: RevisionId,
    content_digest: ContentDigest,
    published_at: Timestamp,
    published_by: ActorId,
    release_notes: Option<String>,
}

impl Serialize for ModelVersion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        VersionWire {
            version_id: self.version_id,
            model_id: self.model_id,
            label: self.label.as_str().to_string(),
            source_revision_id: self.source_revision_id,
            content_digest: self.content_digest,
            published_at: self.published_at,
            published_by: self.published_by,
            release_notes: self.release_notes.clone(),
        }
        .serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::content::{ModelContent, SchemaReference, SchemaVersion};
    use modlattice_kernel::SchemaId;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn model() -> ModelId {
        ModelId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    fn reference() -> SchemaReference {
        SchemaReference::new(
            SchemaId::parse("00000002-0000-4000-8000-000000000000").unwrap(),
            SchemaVersion::new("1.0.0").unwrap(),
        )
    }

    fn stamp(hour: &str) -> AuditStamp {
        AuditStamp::new(
            ActorId::parse("00000004-0000-4000-8000-000000000000").unwrap(),
            Timestamp::parse_canonical(&format!("2026-12-19T{hour}:00:00.000000Z")).unwrap(),
        )
    }

    fn revision(seed: u32, hour: &str) -> ModelRevision {
        ModelRevision::draft(
            model(),
            None,
            ModelContent::new(reference(), serde_json::json!({"seq": seed})).unwrap(),
            "初始修订",
            stamp(hour),
        )
        .unwrap()
    }

    #[test]
    fn a_version_cannot_be_authored_without_a_revision() {
        let source = revision(1, "08");
        let version =
            ModelVersion::publish(&source, "1.0.0", Some("首个正式版本"), stamp("09")).unwrap();
        assert_eq!(version.model_id(), model());
        assert_eq!(version.source_revision_id(), source.revision_id());
        assert_eq!(version.content_digest(), source.content_digest());
        assert_eq!(version.label().as_str(), "1.0.0");
        assert_eq!(version.release_notes(), Some("首个正式版本"));
        assert_eq!(version.published_at(), stamp("09").at());
        assert_eq!(version.published_by(), stamp("09").actor());
        assert!(version.verify_against(&source).is_ok());
    }

    #[test]
    fn restore_rejects_a_forked_digest_or_wrong_revision() {
        let source = revision(1, "08");
        let other = revision(2, "09");
        let version = ModelVersion::publish(&source, "1.0.0", None, stamp("10")).unwrap();

        // 摘要被篡改 → 引用完整性不成立。
        let error = ModelVersion::restore(
            VersionRestore {
                version_id: version.version_id(),
                model_id: version.model_id(),
                label: "1.0.0".into(),
                source_revision_id: version.source_revision_id(),
                content_digest: other.content_digest(),
                release_notes: None,
                published: stamp("10"),
            },
            &source,
        )
        .unwrap_err();
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.content_digest"));

        // 修订换了对象 → 拒绝。
        assert!(version.verify_against(&other).is_err());
    }

    #[test]
    fn label_and_notes_rules_match_the_documented_bounds() {
        let source = revision(1, "08");
        let error = ModelVersion::publish(&source, "", None, stamp("09")).unwrap_err();
        assert_eq!(
            (error.category, error.code),
            (ErrorCategory::Validation, code::INVALID_ARGUMENT)
        );
        assert_eq!(error.path.as_deref(), Some("$.label"));

        let error = ModelVersion::publish(
            &source,
            "1.0.0",
            Some(&"长".repeat(LONG_TEXT_MAX_CHARS + 1)),
            stamp("09"),
        )
        .unwrap_err();
        assert_eq!(error.path.as_deref(), Some("$.release_notes"));

        let error = ModelVersion::publish_with_id(
            VersionId::parse("00000000-0000-0000-0000-000000000000").unwrap(),
            &source,
            "1.0.0",
            None,
            stamp("09"),
        )
        .unwrap_err();
        assert_eq!(error.path.as_deref(), Some("$.version_id"));
    }

    #[test]
    fn value_shape_is_the_eight_documented_fields() {
        let source = revision(1, "08");
        let version = ModelVersion::publish(&source, "1.0.0", None, stamp("09")).unwrap();
        let value = version.to_value();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(|key| key.as_str())
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            vec![
                "contentDigest",
                "label",
                "modelId",
                "publishedAt",
                "publishedBy",
                "releaseNotes",
                "sourceRevisionId",
                "versionId"
            ]
        );
        // 只写不读：序列化为审计输出服务，反序列化故意不提供入口（见上方注释）。
        let text = serde_json::to_string(&version).unwrap();
        assert!(text.contains("\"sourceRevisionId\""));
        assert!(!text.contains("revisionNumber"), "不得伪造修订序号");
    }
}
