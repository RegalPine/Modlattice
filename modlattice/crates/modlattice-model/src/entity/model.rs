//! Model 聚合（MLT-IMPL-04 §3、§12 末段）。
//!
//! ## §3 的四段结构在此就是四个字段
//!
//! `Model { identity, metadata, content, associations }` —— 没有第五段，也没有把 Revision /
//! Version / Baseline 折进来（§11 明令三者语义独立、不得合并为单一 `version` 字段）。
//! 修订由 [`Model::revise`] **产出**，而不是被模型持有：一个模型的全部修订属仓储职责
//! （MLT-IMPL-06 §5 的 `model_revisions` 表），在聚合里塞 `Vec<ModelRevision>` 会让
//! 「装载一个模型」等价于「装载它的所有历史」。
//!
//! ## 状态只能由领域操作改变（§12 末段）
//!
//! [`ModelMetadata::status`] 是只读的，本类型也不暴露 `&mut ModelMetadata`；唯一的改写路径是
//! [`Model::transition_to`]，它必须先过 [`ModelStatus::transition_to`] 的转换表。因此
//! 「直接改状态字段绕过规则」在本 API 表面没有可行写法。

use modlattice_kernel::{DomainResult, ModelId, RevisionId};
use serde::{Deserialize, Serialize};

use crate::content::ModelContent;
use crate::entity::audit_stamp::AuditStamp;
use crate::entity::model_metadata::{ModelMetadata, ModelName, Slug};
use crate::error::ModelFailure;
use crate::identity::ModelIdentity;
use crate::lifecycle::ModelStatus;
use crate::model_type::ModelTypeKey;
use crate::reference::ModelAssociations;
use crate::revision::ModelRevision;

/// 模型资产聚合（§3）。
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    identity: ModelIdentity,
    metadata: ModelMetadata,
    content: ModelContent,
    associations: ModelAssociations,
}

impl Model {
    /// 新建模型资产：身份已分配、状态从 DRAFT 起、关联集合为空。
    ///
    /// `content` 是 Schema 绑定的唯一来源——`metadata.schema_id` 由它取值，因此二者不可能
    /// 互相矛盾（§13.2 的一致性在构造期成立，不靠调用方自觉）。
    pub fn establish(
        identity: ModelIdentity,
        name: ModelName,
        model_type: ModelTypeKey,
        content: ModelContent,
        created: AuditStamp,
    ) -> DomainResult<Self> {
        let metadata = ModelMetadata::record(
            identity.model_id(),
            name,
            model_type,
            content.schema_reference().schema_id(),
            None,
            None,
            created,
        )?;
        Self::assemble(identity, metadata, content, ModelAssociations::empty())
    }

    /// 从既有四段装配（仓储读取路径），逐条复检不变量。
    pub fn assemble(
        identity: ModelIdentity,
        metadata: ModelMetadata,
        content: ModelContent,
        associations: ModelAssociations,
    ) -> DomainResult<Self> {
        if identity.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "Model",
                "模型身份不得为 nil",
                "$.identity",
            ));
        }
        if metadata.id() != identity.model_id() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "Model",
                format!(
                    "Metadata 声明的模型 {} 与身份 {} 不符（§5 第一行：id 就是稳定身份）",
                    metadata.id().to_text(),
                    identity.to_text()
                ),
                "$.metadata.id",
            ));
        }
        if metadata.schema_id() != content.schema_reference().schema_id() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "Model",
                "Metadata 关联的 Schema 与 Content 的 Schema 引用不是同一个（§13.2）",
                "$.content.schema_reference",
            ));
        }
        associations.validate_not_self_referencing(identity.model_id())?;
        // 内容摘要自洽：读取到的内容若与摘要脱节，问题必须在装载期暴露。
        content.digest()?;
        Ok(Self {
            identity,
            metadata,
            content,
            associations,
        })
    }

    /// 身份段（只读，永不改变）。
    pub fn identity(&self) -> ModelIdentity {
        self.identity
    }

    /// 管理属性段。
    pub fn metadata(&self) -> &ModelMetadata {
        &self.metadata
    }

    /// 内容段。
    pub fn content(&self) -> &ModelContent {
        &self.content
    }

    /// 关联段。
    pub fn associations(&self) -> &ModelAssociations {
        &self.associations
    }

    /// 稳定身份快捷入口（§4.1）。
    pub fn model_id(&self) -> ModelId {
        self.identity.model_id()
    }

    /// 当前生命周期状态。
    pub fn status(&self) -> ModelStatus {
        self.metadata.status()
    }

    /// 是否处于可编辑状态。
    pub fn is_editable(&self) -> bool {
        self.metadata.status().is_editable()
    }

    /// 内容摘要（§4.2 表 ContentDigest 行）。
    pub fn digest(&self) -> DomainResult<modlattice_kernel::ContentDigest> {
        self.content.digest()
    }

    /// 改名（§4.1「不随名称修改而改变」的正向操作入口）。
    pub fn rename(&mut self, name: ModelName, stamp: AuditStamp) -> DomainResult<()> {
        self.require_editable("改名")?;
        self.metadata.rename(name, stamp)
    }

    /// 改说明与可读引用。
    pub fn edit_documentation(
        &mut self,
        description: Option<String>,
        slug: Option<Slug>,
        stamp: AuditStamp,
    ) -> DomainResult<()> {
        self.require_editable("改说明或 slug")?;
        self.metadata.edit_description(description, slug, stamp)
    }

    /// 生命周期转换（§12 唯一入口）。
    ///
    /// 非法转换返回 `Conflict / INVALID_STATE`，且**不留下任何部分修改**：状态表判定发生在
    /// 写入之前。
    pub fn transition_to(
        &mut self,
        target: ModelStatus,
        stamp: AuditStamp,
    ) -> DomainResult<ModelStatus> {
        let next = self
            .metadata
            .status()
            .transition_to(target)
            .map_err(|error| error.with_path("$.metadata.status"))?;
        self.metadata.move_status(next, stamp)?;
        Ok(next)
    }

    /// 替换内容（含换 Schema 的情形：Metadata 的 Schema 绑定一并跟随）。
    pub fn replace_content(
        &mut self,
        content: ModelContent,
        stamp: AuditStamp,
    ) -> DomainResult<()> {
        self.require_editable("改内容")?;
        self.metadata.advance(stamp, "$.content")?;
        // 换 Schema 版本引用是允许的，但 Schema 身份变了就必须同步 Metadata，否则两段各说各话。
        if content.schema_reference().schema_id() != self.metadata.schema_id() {
            self.metadata
                .rebind_schema(content.schema_reference().schema_id(), stamp)?;
        }
        self.content = content;
        Ok(())
    }

    /// 替换关联集合（§16「追踪来源和工程使用关系」）。
    pub fn replace_associations(
        &mut self,
        associations: ModelAssociations,
        stamp: AuditStamp,
    ) -> DomainResult<()> {
        associations.validate_not_self_referencing(self.identity.model_id())?;
        self.require_editable("改关联集合")?;
        self.metadata.advance(stamp, "$.associations")?;
        self.associations = associations;
        Ok(())
    }

    /// 由当前内容产生一次修订（§8 的创建入口，模型侧唯一路径）。
    ///
    /// `previous` 是该模型当前最新修订；缺省表示首条。序号与 `base_revision` 由
    /// [`ModelRevision::draft`] 推得，模型侧不重复那套规则。
    pub fn revise(
        &self,
        previous: Option<&ModelRevision>,
        change_summary: &str,
        created: AuditStamp,
    ) -> DomainResult<ModelRevision> {
        if let Some(base) = previous
            && base.model_id() != self.model_id()
        {
            return Err(ModelFailure::InvariantViolation.error_at(
                "Model",
                "给出的前驱修订不属于本模型",
                "$.base_revision",
            ));
        }
        self.require_editable("创建新修订")?;
        ModelRevision::draft(
            self.model_id(),
            previous,
            self.content.clone(),
            change_summary,
            created,
        )
    }

    /// 修订编号的入口校验：确认 `revision_id` 声称属于本模型。
    pub fn owns_revision(&self, revision: &ModelRevision) -> bool {
        revision.model_id() == self.model_id()
    }

    /// 修订身份是否可用于本模型的后续引用（F5 的 CAS 前置校验复用）。
    pub fn accepts_revision(&self, revision_id: RevisionId) -> bool {
        !revision_id.is_nil()
    }

    fn require_editable(&self, action: &str) -> DomainResult<()> {
        if self.is_editable() {
            return Ok(());
        }
        Err(ModelFailure::InvalidState.error_at(
            "Model",
            format!(
                "状态 {} 下不允许{action}；已发布资产的变更须走新修订与新版本（§12）",
                self.status().as_str()
            ),
            "$.metadata.status",
        ))
    }
}

// 四段聚合的序列化形态：与 §3 结构树同形，未知字段拒绝。
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelWire {
    identity: ModelIdentity,
    metadata: ModelMetadata,
    content: ModelContent,
    associations: ModelAssociations,
}

impl Serialize for Model {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        ModelWire {
            identity: self.identity,
            metadata: self.metadata.clone(),
            content: self.content.clone(),
            associations: self.associations.clone(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Model {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = ModelWire::deserialize(deserializer)?;
        Self::assemble(
            wire.identity,
            wire.metadata,
            wire.content,
            wire.associations,
        )
        .map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::content::SchemaVersion;
    use modlattice_kernel::error::{ErrorCategory, code};
    use modlattice_kernel::{ActorId, ModelId as KernelModelId, RevisionId, SchemaId};

    fn model_id() -> ModelId {
        ModelId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    fn schema() -> SchemaId {
        SchemaId::parse("00000002-0000-4000-8000-000000000000").unwrap()
    }

    fn reference() -> crate::content::SchemaReference {
        crate::content::SchemaReference::new(schema(), SchemaVersion::new("1.0.0").unwrap())
    }

    fn content(payload: u32) -> ModelContent {
        ModelContent::new(reference(), serde_json::json!({"seq": payload})).unwrap()
    }

    fn stamp(hour: &str) -> AuditStamp {
        AuditStamp::new(
            ActorId::parse("00000003-0000-4000-8000-000000000000").unwrap(),
            modlattice_kernel::Timestamp::parse_canonical(&format!(
                "2026-12-19T{hour}:00:00.000000Z"
            ))
            .unwrap(),
        )
    }

    fn model() -> Model {
        Model::establish(
            ModelIdentity::from_model_id(model_id()),
            ModelName::new("订单模型").unwrap(),
            ModelTypeKey::new("domain.entity").unwrap(),
            content(1),
            stamp("08"),
        )
        .unwrap()
    }

    #[test]
    fn establishing_binds_schema_and_starts_from_draft() {
        let subject = model();
        assert_eq!(subject.model_id(), model_id());
        assert_eq!(subject.status(), ModelStatus::Draft);
        assert!(subject.is_editable());
        assert!(subject.associations().is_empty());
        assert_eq!(subject.metadata().schema_id(), schema());
        assert_eq!(
            subject.content().schema_reference().version().as_str(),
            "1.0.0"
        );
        assert_eq!(subject.digest().unwrap(), content(1).digest().unwrap());
    }

    #[test]
    fn assemble_rejects_the_three_cross_section_contradictions() {
        // 身份与 Metadata 不一致。
        let foreign = ModelIdentity::from_model_id(
            KernelModelId::parse("00000009-0000-4000-8000-000000000000").unwrap(),
        );
        let error = Model::assemble(
            foreign,
            subject_metadata(),
            content(1),
            ModelAssociations::empty(),
        )
        .unwrap_err();
        assert_eq!(
            (error.category, error.code),
            (ErrorCategory::Validation, code::BUSINESS_RULE_VIOLATION)
        );
        assert_eq!(error.path.as_deref(), Some("$.metadata.id"));

        // Metadata 与 Content 的 Schema 不一致。
        let other_schema = SchemaId::parse("00000007-0000-4000-8000-000000000000").unwrap();
        let mismatched = ModelMetadata::builder(
            model_id(),
            ModelName::new("订单模型").unwrap(),
            ModelTypeKey::new("domain.entity").unwrap(),
            other_schema,
        )
        .created(stamp("08"))
        .build()
        .unwrap();
        let error = Model::assemble(
            ModelIdentity::from_model_id(model_id()),
            mismatched,
            content(1),
            ModelAssociations::empty(),
        )
        .unwrap_err();
        assert_eq!(error.path.as_deref(), Some("$.content.schema_reference"));

        // nil 身份。
        assert!(
            Model::assemble(
                ModelIdentity::from_model_id(
                    KernelModelId::parse("00000000-0000-0000-0000-000000000000").unwrap()
                ),
                subject_metadata(),
                content(1),
                ModelAssociations::empty(),
            )
            .is_err()
        );
    }

    fn subject_metadata() -> ModelMetadata {
        ModelMetadata::record(
            model_id(),
            ModelName::new("订单模型").unwrap(),
            ModelTypeKey::new("domain.entity").unwrap(),
            schema(),
            None,
            None,
            stamp("08"),
        )
        .unwrap()
    }

    #[test]
    fn renaming_keeps_identity_and_digest_of_assets_untouched() {
        let mut subject = model();
        let before = subject.model_id();
        let revision_target = subject.content().clone();
        subject
            .rename(ModelName::new("订单域模型").unwrap(), stamp("09"))
            .unwrap();
        assert_eq!(subject.model_id(), before, "§4.1：身份不随名称变化");
        assert_eq!(subject.metadata().name().as_str(), "订单域模型");
        assert_eq!(subject.content(), &revision_target);
        assert_eq!(subject.metadata().updated_at(), stamp("09").at());
        assert_eq!(subject.metadata().created_at(), stamp("08").at());
    }

    #[test]
    fn published_assets_refuse_in_place_edits() {
        let mut subject = model();
        subject
            .transition_to(ModelStatus::Validating, stamp("09"))
            .unwrap();
        subject
            .transition_to(ModelStatus::Valid, stamp("10"))
            .unwrap();
        subject
            .transition_to(ModelStatus::Published, stamp("11"))
            .unwrap();
        assert!(!subject.is_editable());

        for error in [
            subject
                .rename(ModelName::new("改名").unwrap(), stamp("12"))
                .unwrap_err(),
            {
                let mut again = model();
                again
                    .transition_to(ModelStatus::Validating, stamp("09"))
                    .unwrap();
                again
                    .transition_to(ModelStatus::Valid, stamp("10"))
                    .unwrap();
                again
                    .transition_to(ModelStatus::Published, stamp("11"))
                    .unwrap();
                again.replace_content(content(2), stamp("12")).unwrap_err()
            },
        ] {
            assert_eq!(error.category, ErrorCategory::Conflict);
            assert_eq!(error.code, code::INVALID_STATE);
            assert_eq!(error.path.as_deref(), Some("$.metadata.status"));
        }
    }

    #[test]
    fn illegal_transition_leaves_the_asset_untouched() {
        let mut subject = model();
        let error = subject
            .transition_to(ModelStatus::Published, stamp("09"))
            .unwrap_err();
        assert_eq!(
            (error.category, error.code),
            (ErrorCategory::Conflict, code::INVALID_STATE)
        );
        assert_eq!(subject.status(), ModelStatus::Draft, "被拒转换不得留下痕迹");

        // 全链走通：DRAFT → VALIDATING → VALID → PUBLISHED → DEPRECATED → ARCHIVED。
        for (target, hour) in [
            (ModelStatus::Validating, "09"),
            (ModelStatus::Valid, "10"),
            (ModelStatus::Published, "11"),
            (ModelStatus::Deprecated, "12"),
            (ModelStatus::Archived, "13"),
        ] {
            assert_eq!(subject.transition_to(target, stamp(hour)).unwrap(), target);
        }
        assert_eq!(subject.model_id(), model_id(), "生命周期推进不改身份");
        // 终态不可再走。
        assert!(
            subject
                .transition_to(ModelStatus::Draft, stamp("14"))
                .is_err()
        );
    }

    #[test]
    fn content_upgrade_follows_the_schema_binding() {
        let mut subject = model();
        let upgraded =
            crate::content::SchemaReference::new(schema(), SchemaVersion::new("2.0.0").unwrap());
        let new_content = ModelContent::new(upgraded, serde_json::json!({"seq": 2})).unwrap();
        subject
            .replace_content(new_content.clone(), stamp("09"))
            .unwrap();
        assert_eq!(subject.content(), &new_content);
        assert_eq!(
            subject.metadata().schema_id(),
            schema(),
            "同一 Schema 换版本不改绑定关系"
        );
        assert_eq!(
            subject.content().schema_reference().version().as_str(),
            "2.0.0"
        );
        assert_eq!(subject.model_id(), model_id());
    }

    #[test]
    fn revise_uses_current_content_and_rejects_foreign_base() {
        let subject = model();
        let first = subject.revise(None, "建立订单模型", stamp("09")).unwrap();
        assert_eq!(first.model_id(), subject.model_id());
        assert!(subject.owns_revision(&first));
        assert_eq!(first.content_digest(), subject.digest().unwrap());
        assert!(first.revision_number().is_initial());

        let foreign = Model::establish(
            ModelIdentity::from_model_id(
                KernelModelId::parse("00000009-0000-4000-8000-000000000000").unwrap(),
            ),
            ModelName::new("另一个模型").unwrap(),
            ModelTypeKey::new("domain.entity").unwrap(),
            content(5),
            stamp("08"),
        )
        .unwrap();
        assert!(!foreign.owns_revision(&first), "修订只属于它的模型");
        let error = subject
            .revise(Some(&foreign_rev()), "基线属于另一模型", stamp("10"))
            .unwrap_err();
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.base_revision"));
        assert!(!subject.owns_revision(&foreign_rev()));
        assert!(
            !subject.accepts_revision(
                RevisionId::parse("00000000-0000-0000-0000-000000000000").unwrap()
            )
        );
        assert!(subject.accepts_revision(first.revision_id()));
    }

    fn foreign_rev() -> ModelRevision {
        ModelRevision::draft(
            KernelModelId::parse("0000000b-0000-4000-8000-000000000000").unwrap(),
            None,
            content(9),
            "别的模型",
            stamp("08"),
        )
        .unwrap()
    }

    #[test]
    fn associations_may_not_point_at_the_model_itself() {
        use crate::reference::{AssociationKind, ModelReference, RequirementAssociation};
        let mut subject = model();
        let reference = ModelReference::to_revision(
            model_id(),
            RevisionId::parse("0000000c-0000-4000-8000-000000000000").unwrap(),
        );
        let error = subject
            .replace_associations(
                ModelAssociations::new(vec![], vec![reference], vec![]).unwrap(),
                stamp("09"),
            )
            .unwrap_err();
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);

        let ok = ModelAssociations::new(
            vec![RequirementAssociation::new(
                modlattice_kernel::RequirementId::parse("0000000d-0000-4000-8000-000000000000")
                    .unwrap(),
                AssociationKind::DerivedFrom,
            )],
            vec![ModelReference::to_revision(
                KernelModelId::parse("0000000e-0000-4000-8000-000000000000").unwrap(),
                RevisionId::parse("0000000f-0000-4000-8000-000000000000").unwrap(),
            )],
            vec![],
        )
        .unwrap();
        subject
            .replace_associations(ok.clone(), stamp("09"))
            .unwrap();
        assert_eq!(subject.associations(), &ok);
        assert_eq!(subject.model_id(), model_id());
    }

    #[test]
    fn serde_round_trip_revalidates_the_four_sections() {
        let subject = model();
        let value = serde_json::to_value(&subject).unwrap();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(|key| key.as_str())
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            vec!["associations", "content", "identity", "metadata"]
        );
        let back: Model = serde_json::from_value(value).unwrap();
        assert_eq!(back, subject);
        // 第五段（例如 run-time 字段）进不来。
        assert!(
            serde_json::from_value::<Model>(serde_json::json!({
                "identity": subject.identity(),
                "metadata": subject.metadata(),
                "content": subject.content(),
                "associations": subject.associations(),
                "version": "1.0.0"
            }))
            .is_err()
        );
        assert!(Slug::new("order-model").is_ok());
    }
}
