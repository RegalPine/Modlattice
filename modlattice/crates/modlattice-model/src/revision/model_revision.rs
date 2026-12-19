//! 模型修订（MLT-IMPL-04 §8、§8.1）。
//!
//! ## 结构 = §8 的九项 + `base_revision`
//!
//! §8 的结构树给出 `RevisionId / ModelId / RevisionNumber / SchemaReference / Content /
//! ContentDigest / ChangeSummary / CreatedAt / CreatedBy` 九项。第十项 `base_revision`
//! 不是自造字段：`MLT-ADR-004` 的两阶段写入把「本次修订是基于哪一条」作为 CAS 前提写进了
//! `model_revisions` 必备列（MLT-IMPL-06 §5），领域侧若没有它，`prepare` 的并发语义就只能在
//! 适配器里凭空补造。首条修订该列为 `None`。
//!
//! ## 创建后不可原地修改（§8.1、§16 第 4 条）
//!
//! 本类型**没有任何 `&mut self` 方法**，全部字段私有且只给只读访问器；换内容只能产生新修订
//! （`MLT-IMPL-06` 的两阶段写入把这条规则落到 `write_state` 列）。下方的 `compile_fail`
//! 文档测试把「原地改」写成编译失败，而不是文档里的一句劝。
//!
//! ## 序号与基线的耦合关系
//!
//! `RevisionNumber` 在同一 Model 内递增（§8.1 第 2 条），因此「序号 = 1 ⟺ 无基线」是构造期
//! 不变量：`INITIAL` 必须 `base_revision == None`，反之必须 `Some`。仓储恢复路径同样校验，
//! 于是 `base_revision` 不可能与序号互相矛盾（F5 的 `recover()` 三分支依赖这一点）。

use modlattice_kernel::{
    ActorId, ContentDigest, DomainResult, ModelId, RevisionId, RevisionNumber, Timestamp,
};
use serde::{Deserialize, Serialize};

use crate::content::{ModelContent, SchemaReference};
use crate::entity::AuditStamp;
use crate::error::ModelFailure;
use crate::naming::validate_display_text;

/// 变更说明长度上限（说明不是内容，§5 同源纪律）。
const CHANGE_SUMMARY_MAX_CHARS: usize = 500;

/// 模型的一次正式修订（§8）。
///
/// ## 反例（编译失败）
///
/// ```compile_fail
/// # use modlattice_model::ModelRevision;
/// # fn rewrite(revision: &mut ModelRevision) {
/// // §8.1「Revision 创建后不可原地修改」：字段私有且无 setter，改历史编译不过。
/// revision.change_summary = String::from("改写已发生的修订");
/// # }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ModelRevision {
    revision_id: RevisionId,
    model_id: ModelId,
    revision_number: RevisionNumber,
    base_revision: Option<RevisionId>,
    schema_reference: SchemaReference,
    content: ModelContent,
    content_digest: ContentDigest,
    change_summary: String,
    created_at: Timestamp,
    created_by: ActorId,
}

impl ModelRevision {
    /// 在既有修订之后新建一条（自动分配 `RevisionId`）。
    pub fn draft(
        model_id: ModelId,
        previous: Option<&ModelRevision>,
        content: ModelContent,
        change_summary: &str,
        created: AuditStamp,
    ) -> DomainResult<Self> {
        Self::create(
            RevisionId::generate(),
            model_id,
            previous,
            content,
            change_summary,
            created,
        )
    }

    /// 在既有修订之后新建一条，并显式指定修订身份。
    ///
    /// 显式入口是**为两阶段写入服务的**：`prepare` 需要在真正落库前先拿到一个确定的
    /// `revision_id`（`MLT-ADR-004` §3），随机分配会让 PREPARED 行无法被后续 `commit` 定位。
    pub fn assigning(
        revision_id: RevisionId,
        model_id: ModelId,
        previous: Option<&ModelRevision>,
        content: ModelContent,
        change_summary: &str,
        created: AuditStamp,
    ) -> DomainResult<Self> {
        Self::create(
            revision_id,
            model_id,
            previous,
            content,
            change_summary,
            created,
        )
    }

    fn create(
        revision_id: RevisionId,
        model_id: ModelId,
        previous: Option<&ModelRevision>,
        content: ModelContent,
        change_summary: &str,
        created: AuditStamp,
    ) -> DomainResult<Self> {
        if revision_id.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelRevision",
                "修订身份不得为 nil",
                "$.revision_id",
            ));
        }
        if model_id.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelRevision",
                "模型身份不得为 nil",
                "$.model_id",
            ));
        }
        if content.schema_reference().schema_id().is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelRevision",
                "Schema 身份不得为 nil（§13.2 每份修订必须明确关联 Schema）",
                "$.schema_reference",
            ));
        }
        let summary = validate_display_text(
            "ModelRevision",
            "change_summary",
            change_summary,
            CHANGE_SUMMARY_MAX_CHARS,
        )?;
        let (revision_number, base_revision) = match previous {
            None => (RevisionNumber::initial(), None),
            Some(base) => {
                if base.model_id != model_id {
                    return Err(ModelFailure::InvariantViolation.error_at(
                        "ModelRevision",
                        "基线修订属于另一个模型，不构成同一修订序列（§8.1 第 1 条）",
                        "$.base_revision",
                    ));
                }
                (base.revision_number.next()?, Some(base.revision_id))
            }
        };
        let content_digest = content.digest()?;
        let revision = Self {
            revision_id,
            model_id,
            revision_number,
            base_revision,
            schema_reference: content.schema_reference().clone(),
            content,
            content_digest,
            change_summary: summary,
            created_at: created.at(),
            created_by: created.actor(),
        };
        Ok(revision)
    }

    /// 从仓储既有列值恢复修订（只校验，不产生新序号）。
    pub fn restore(input: RevisionRestore) -> DomainResult<Self> {
        let revision = Self {
            revision_id: input.revision_id,
            model_id: input.model_id,
            revision_number: input.revision_number,
            base_revision: input.base_revision,
            schema_reference: input.content.schema_reference().clone(),
            content: input.content,
            content_digest: input.content_digest,
            change_summary: validate_display_text(
                "ModelRevision",
                "change_summary",
                &input.change_summary,
                CHANGE_SUMMARY_MAX_CHARS,
            )?,
            created_at: input.created.at(),
            created_by: input.created.actor(),
        };
        if revision.revision_id.is_nil() || revision.model_id.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelRevision",
                "恢复出的修订含 nil 身份",
                "$.revision_id",
            ));
        }
        // 序号与基线的一致性（构造期不变量，恢复路径必须复检，否则 `recover()` 判定失真）。
        if revision.revision_number.is_initial() != revision.base_revision.is_none() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelRevision",
                "首条修订不得有基线，非首条必须有基线",
                "$.base_revision",
            ));
        }
        revision.verify_digest()?;
        Ok(revision)
    }

    /// 修订身份（§8.1「每个 Model 拥有独立修订序列」的节点标识）。
    pub fn revision_id(&self) -> RevisionId {
        self.revision_id
    }

    /// 所属模型。
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// 模型内递增序号。
    pub fn revision_number(&self) -> RevisionNumber {
        self.revision_number
    }

    /// 基线修订（首条为 `None`）。
    pub fn base_revision(&self) -> Option<RevisionId> {
        self.base_revision
    }

    /// 所依据的 Schema 身份与版本（§8.1 末条、§13.2）。
    pub fn schema_reference(&self) -> &SchemaReference {
        &self.schema_reference
    }

    /// 内容只读视图。
    pub fn content(&self) -> &ModelContent {
        &self.content
    }

    /// 内容摘要（§4.2 表：随内容变化、内容级别、完整性校验）。
    pub fn content_digest(&self) -> ContentDigest {
        self.content_digest
    }

    /// 变更说明。
    pub fn change_summary(&self) -> &str {
        &self.change_summary
    }

    /// 创建时间。
    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }

    /// 创建主体（§8.1「必须能够追溯到创建主体」）。
    pub fn created_by(&self) -> ActorId {
        self.created_by
    }

    /// 复检内容与摘要是否一致（`MLT-IMPL-06` 的 `detect_inconsistency()` 领域侧原语）。
    pub fn verify_digest(&self) -> DomainResult<()> {
        let current = self.content.digest()?;
        if current != self.content_digest {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelRevision",
                format!(
                    "内容与摘要不符：期望 {}，实得 {}",
                    self.content_digest.to_hex(),
                    current.to_hex()
                ),
                "$.content_digest",
            ));
        }
        Ok(())
    }

    /// 判断 `next` 是否是本修订的直接后继（CAS 提交前置检查）。
    pub fn is_base_of(&self, next: &ModelRevision) -> bool {
        if next.base_revision != Some(self.revision_id) || next.model_id != self.model_id {
            return false;
        }
        match self.revision_number.next() {
            Ok(expected) => expected == next.revision_number,
            // 序号已达上限：不可能再有直接后继。
            Err(_) => false,
        }
    }

    /// 结构表示：十字段固定键（供 Evidence 摘要与审计输出，不进内容摘要）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "baseRevision": self.base_revision.map(|id| id.to_text()),
            "changeSummary": self.change_summary,
            "contentDigest": self.content_digest.to_hex(),
            "createdBy": self.created_by.to_text(),
            "createdAt": self.created_at.to_canonical_text(),
            "modelId": self.model_id.to_text(),
            "revisionId": self.revision_id.to_text(),
            "revisionNumber": self.revision_number.get(),
            "schemaReference": self.schema_reference.to_value(),
        })
    }
}

/// [`ModelRevision::restore`] 的入参（列值形态，字段与 §8 一一对应）。
#[derive(Debug, Clone)]
pub struct RevisionRestore {
    /// 修订身份。
    pub revision_id: RevisionId,
    /// 所属模型。
    pub model_id: ModelId,
    /// 模型内序号。
    pub revision_number: RevisionNumber,
    /// 基线修订（首条为 `None`）。
    pub base_revision: Option<RevisionId>,
    /// 内容。
    pub content: ModelContent,
    /// 落库摘要（与内容一起接受复检）。
    pub content_digest: ContentDigest,
    /// 变更说明。
    pub change_summary: String,
    /// 创建审计。
    pub created: AuditStamp,
}

// 序列化形态与 `to_value` 同构；反序列化走 `restore` 以复用同一套校验。
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RevisionWire {
    revision_id: RevisionId,
    model_id: ModelId,
    revision_number: u64,
    base_revision: Option<RevisionId>,
    content: ModelContent,
    content_digest: ContentDigest,
    change_summary: String,
    created_at: Timestamp,
    created_by: ActorId,
}

impl Serialize for ModelRevision {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        RevisionWire {
            revision_id: self.revision_id,
            model_id: self.model_id,
            revision_number: self.revision_number.get(),
            base_revision: self.base_revision,
            content: self.content.clone(),
            content_digest: self.content_digest,
            change_summary: self.change_summary.clone(),
            created_at: self.created_at,
            created_by: self.created_by,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ModelRevision {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = RevisionWire::deserialize(deserializer)?;
        Self::restore(RevisionRestore {
            revision_id: wire.revision_id,
            model_id: wire.model_id,
            revision_number: RevisionNumber::new(wire.revision_number)
                .map_err(serde::de::Error::custom)?,
            base_revision: wire.base_revision,
            content: wire.content,
            content_digest: wire.content_digest,
            change_summary: wire.change_summary,
            created: AuditStamp::new(wire.created_by, wire.created_at),
        })
        .map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::content::SchemaVersion;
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

    fn content(seed: u32) -> ModelContent {
        ModelContent::new(
            reference(),
            serde_json::json!({"seq": seed, "elements": []}),
        )
        .unwrap()
    }

    fn stamp(hour: &str) -> AuditStamp {
        AuditStamp::new(
            ActorId::parse("00000003-0000-4000-8000-000000000000").unwrap(),
            Timestamp::parse_canonical(&format!("2026-12-19T{hour}:00:00.000000Z")).unwrap(),
        )
    }

    fn revision(seed: u32, hour: &str) -> ModelRevision {
        ModelRevision::draft(model(), None, content(seed), "初始修订", stamp(hour)).unwrap()
    }

    #[test]
    fn first_revision_has_no_base_and_number_one() {
        let first = revision(1, "08");
        assert_eq!(first.revision_number().get(), RevisionNumber::INITIAL);
        assert!(first.revision_number().is_initial());
        assert_eq!(first.base_revision(), None);
        assert_eq!(first.model_id(), model());
        assert_eq!(first.created_at(), stamp("08").at());
        assert_eq!(first.created_by(), stamp("08").actor());
        assert_eq!(first.schema_reference(), &reference());
        assert_eq!(first.change_summary(), "初始修订");
        assert_eq!(first.content_digest(), first.content().digest().unwrap());
        assert!(first.verify_digest().is_ok());
    }

    #[test]
    fn successors_number_up_and_point_at_their_base() {
        let first = revision(1, "08");
        let second =
            ModelRevision::draft(model(), Some(&first), content(2), "第二次", stamp("09")).unwrap();
        assert_eq!(second.revision_number().get(), 2);
        assert_eq!(second.base_revision(), Some(first.revision_id()));
        assert!(first.is_base_of(&second));
        assert!(!second.is_base_of(&first), "后继关系不得反向成立");

        let third = ModelRevision::draft(model(), Some(&second), content(3), "第三次", stamp("10"))
            .unwrap();
        assert_eq!(third.revision_number().get(), 3);
        assert_eq!(third.base_revision(), Some(second.revision_id()));
        assert!(!first.is_base_of(&third), "只承认直接后继");
    }

    #[test]
    fn cross_model_base_and_empty_summary_are_refused() {
        let first = revision(1, "08");
        let foreign = ModelId::parse("00000009-0000-4000-8000-000000000000").unwrap();
        let error =
            ModelRevision::draft(foreign, Some(&first), content(2), "跨模型基线", stamp("09"))
                .unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.base_revision"));

        for bad in ["", "   ", &"说".repeat(501)] {
            let error =
                ModelRevision::draft(model(), None, content(1), bad, stamp("08")).unwrap_err();
            assert_eq!(error.code, code::INVALID_ARGUMENT, "{bad:?} 必须被拒");
            assert_eq!(error.path.as_deref(), Some("$.change_summary"));
        }
        // nil 身份。
        let error = ModelRevision::assigning(
            RevisionId::parse("00000000-0000-0000-0000-000000000000").unwrap(),
            model(),
            None,
            content(1),
            "nil 身份",
            stamp("08"),
        )
        .unwrap_err();
        assert_eq!(error.path.as_deref(), Some("$.revision_id"));
    }

    #[test]
    fn restore_rechecks_digest_and_number_base_pairing() {
        let original = revision(1, "08");
        let restored = ModelRevision::restore(RevisionRestore {
            revision_id: original.revision_id(),
            model_id: original.model_id(),
            revision_number: original.revision_number(),
            base_revision: original.base_revision(),
            content: original.content().clone(),
            content_digest: original.content_digest(),
            change_summary: original.change_summary().to_string(),
            created: AuditStamp::new(original.created_by(), original.created_at()),
        })
        .unwrap();
        assert_eq!(restored, original);

        // 摘要与内容不符 → 拒绝（损坏内容在这里被识别，F5 的 detect_inconsistency 复用）。
        let error = ModelRevision::restore(RevisionRestore {
            revision_id: original.revision_id(),
            model_id: original.model_id(),
            revision_number: original.revision_number(),
            base_revision: original.base_revision(),
            content: original.content().clone(),
            content_digest: content(999).digest().unwrap(),
            change_summary: original.change_summary().to_string(),
            created: AuditStamp::new(original.created_by(), original.created_at()),
        })
        .unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.content_digest"));

        // 序号说「首条」、基线说「不是」→ 拒绝。
        let error = ModelRevision::restore(RevisionRestore {
            revision_id: original.revision_id(),
            model_id: original.model_id(),
            revision_number: RevisionNumber::new(2).unwrap(),
            base_revision: None,
            content: original.content().clone(),
            content_digest: original.content_digest(),
            change_summary: original.change_summary().to_string(),
            created: AuditStamp::new(original.created_by(), original.created_at()),
        })
        .unwrap_err();
        assert_eq!(error.path.as_deref(), Some("$.base_revision"));
    }

    #[test]
    fn serde_round_trip_and_unknown_field_rejection() {
        let original = revision(7, "08");
        let value = serde_json::to_value(&original).unwrap();
        let back: ModelRevision = serde_json::from_value(value).unwrap();
        assert_eq!(back, original);
        assert!(
            serde_json::from_value::<ModelRevision>(serde_json::json!({
                "revisionId": original.revision_id().to_text(),
                "modelId": original.model_id().to_text(),
                "revisionNumber": 1,
                "baseRevision": null,
                "content": original.content(),
                "contentDigest": original.content_digest().to_hex(),
                "changeSummary": "缺字段之外多一个",
                "createdAt": original.created_at(),
                "createdBy": original.created_by(),
                "db_write_state": "PREPARED"
            }))
            .is_err(),
            "写入状态属仓储列，不得从序列化通道进入领域对象"
        );
    }
}
