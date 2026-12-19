//! 版本必须引用确定修订（MLT-IMPL-04 §9、§11、§16 第 6 条）。
//!
//! 覆盖计划 F3 测试项「Version → Revision 引用完整性」。
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use modlattice_model::{
    AuditStamp, ContentDigest, Model, ModelName, ModelTypeKey, ModelVersion, RevisionId,
    RevisionNumber, VersionId, VersionLabel, VersionRestore,
};

fn nil_id() -> VersionId {
    VersionId::parse("00000000-0000-0000-0000-000000000000").unwrap()
}

fn revision_id(index: u32) -> RevisionId {
    RevisionId::parse(&format!("{index:08x}-0000-4000-8000-000000000300")).unwrap()
}

fn restore_of(version: &ModelVersion, digest: ContentDigest) -> VersionRestore {
    VersionRestore {
        version_id: version.version_id(),
        model_id: version.model_id(),
        label: version.label().as_str().to_string(),
        source_revision_id: version.source_revision_id(),
        content_digest: digest,
        release_notes: version.release_notes().map(str::to_string),
        published: AuditStamp::new(version.published_by(), version.published_at()),
    }
}

#[test]
fn a_version_always_names_the_revision_it_came_from() {
    let model = draft_model();
    let revision = first_revision(&model);
    let version = ModelVersion::publish(&revision, "1.0.0", None, stamp(10)).unwrap();

    // 三个来源字段一律取自修订，调用方无从伪造（§9「必须引用确定的 SourceRevision」）。
    assert_eq!(version.model_id(), revision.model_id());
    assert_eq!(version.source_revision_id(), revision.revision_id());
    assert_eq!(version.content_digest(), revision.content_digest());
    assert_eq!(version.published_at(), stamp(10).at());
    assert_eq!(version.published_by(), actor());
    assert_eq!(version.release_notes(), None);
    version.verify_against(&revision).unwrap();
}

#[test]
fn a_version_cannot_be_fabricated_from_a_number_or_a_label() {
    let model = draft_model();
    let revision = first_revision(&model);
    // 修订序号不是版本身份：版本号自由文本，且必须搭配确定的修订。
    assert_eq!(revision.revision_number(), RevisionNumber::initial());
    let version = ModelVersion::publish(&revision, "春季发布", None, stamp(10)).unwrap();
    assert_eq!(version.label().as_str(), "春季发布");
    assert!(
        serde_json::to_value(&revision)
            .unwrap()
            .get("versionId")
            .is_none(),
        "修订自身不携带版本字段，二者是两张表（§11）"
    );
}

#[test]
fn blank_and_oversized_labels_are_refused_at_the_type_level() {
    let model = draft_model();
    let revision = first_revision(&model);
    for bad in ["", "   ", &"v".repeat(65)] {
        let error = ModelVersion::publish(&revision, bad, None, stamp(10)).unwrap_err();
        assert_eq!(error.code, "INVALID_ARGUMENT");
    }
    // SemVer 可用但不是强制口径。
    assert!(VersionLabel::new("1.0.0").is_ok());
    assert!(VersionLabel::new("rc-3").is_ok());
    assert!(VersionLabel::new("not-a-semver").is_ok());
    assert!(VersionLabel::new("含 空 格").is_err());
}

#[test]
fn nil_version_identity_is_refused() {
    let model = draft_model();
    let revision = first_revision(&model);
    let error =
        ModelVersion::publish_with_id(nil_id(), &revision, "1.0.0", None, stamp(10)).unwrap_err();
    assert_eq!(error.code, "INVALID_ARGUMENT");
    assert_eq!(error.path.as_deref(), Some("$.version_id"));
}

#[test]
fn restore_refuses_every_way_the_pair_can_stop_holding() {
    let mut model = draft_model();
    let revision = first_revision(&model);
    let version = ModelVersion::publish(&revision, "1.0.0", Some("首个版本"), stamp(10)).unwrap();

    // 原样恢复成立。
    let restored =
        ModelVersion::restore(restore_of(&version, version.content_digest()), &revision).unwrap();
    assert_eq!(restored, version);

    // 摘要与修订脱节（内容被改过或列值写错）。
    let forked =
        ContentDigest::from_hex("0000000000000000000000000000000000000000000000000000000000000000")
            .unwrap();
    let error = ModelVersion::restore(restore_of(&version, forked), &revision).unwrap_err();
    assert_eq!(error.path.as_deref(), Some("$.content_digest"));

    // 指向另一条修订：来源身份不符。
    let other = ModelVersion::publish_with_id(
        VersionId::parse("0000000c-0000-4000-8000-000000000000").unwrap(),
        &revision,
        "1.0.0",
        None,
        stamp(10),
    )
    .unwrap();
    let mismatched = VersionRestore {
        source_revision_id: revision_id(7),
        ..restore_of(&other, other.content_digest())
    };
    let error = ModelVersion::restore(mismatched, &revision).unwrap_err();
    assert_eq!(error.path.as_deref(), Some("$.source_revision_id"));

    // 属于另一个模型的版本记录。
    let foreign = VersionRestore {
        model_id: model_id(9),
        ..restore_of(&version, version.content_digest())
    };
    let error = ModelVersion::restore(foreign, &revision).unwrap_err();
    assert_eq!(error.path.as_deref(), Some("$.model_id"));

    // 修订随后被内容演进甩开：既有版本对新修订不再成立。
    model
        .replace_content(
            content_with("1.0.0", serde_json::json!({ "elements": ["后来加的"] })),
            stamp(11),
        )
        .unwrap();
    let moved = model.revise(None, "内容前进", stamp(12)).unwrap();
    let error = version.verify_against(&moved).unwrap_err();
    assert_eq!(error.path.as_deref(), Some("$.source_revision_id"));
}

#[test]
fn release_notes_are_long_text_but_still_bounded() {
    let model = draft_model();
    let revision = first_revision(&model);
    assert!(
        ModelVersion::publish(&revision, "1.0.0", Some(&"说明".repeat(200)), stamp(10)).is_ok()
    );
    let error = ModelVersion::publish(&revision, "1.0.0", Some(&"说明".repeat(2001)), stamp(10))
        .unwrap_err();
    assert_eq!(error.code, "INVALID_ARGUMENT");
}

#[test]
fn a_version_can_be_published_for_a_model_the_registry_knows() {
    // 版本发布不需要新的模型类型知识：模型名与类型键仍由模型侧决定（§6 类型注册表）。
    let revision = {
        let other = Model::establish(
            identity_of(model_id(4)),
            ModelName::new("交付模型").unwrap(),
            ModelTypeKey::new("software.component").unwrap(),
            content_of("1.0.0"),
            stamp(8),
        )
        .unwrap();
        other.revise(None, "初始", stamp(9)).unwrap()
    };
    let version = ModelVersion::publish(&revision, "2026.12", None, stamp(10)).unwrap();
    assert_eq!(version.model_id(), model_id(4));
    assert_ne!(version.version_id(), nil_id());
}
