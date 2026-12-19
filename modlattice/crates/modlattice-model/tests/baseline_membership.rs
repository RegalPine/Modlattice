//! 基线成员固定且不可静默改集（MLT-IMPL-04 §10、§11、§16 第 7、8 条）。
//!
//! 覆盖计划 F3 测试项「Baseline 成员固定与不可静默改集」。
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use modlattice_model::{
    BaselineId, BaselineMember, ContentDigest, Model, ModelBaseline, ModelName, ModelTypeKey,
    RevisionId,
};

fn revision_id(index: u32) -> RevisionId {
    RevisionId::parse(&format!("{index:08x}-0000-4000-8000-000000000300")).unwrap()
}

/// 另一模型上的一条修订。
fn revision_of(index: u32) -> modlattice_model::ModelRevision {
    let model = Model::establish(
        identity_of(model_id(index)),
        ModelName::new(&format!("模型 {index}")).unwrap(),
        ModelTypeKey::new("domain.entity").unwrap(),
        content_of("1.0.0"),
        stamp(8),
    )
    .unwrap();
    model.revise(None, "初始内容", stamp(9)).unwrap()
}

#[test]
fn members_carry_the_four_frozen_coordinates() {
    let revision = revision_of(1);
    let by_revision = BaselineMember::from_revision(&revision);
    assert_eq!(by_revision.model_id(), revision.model_id());
    assert_eq!(by_revision.revision_id(), revision.revision_id());
    assert_eq!(by_revision.version_id(), None, "只钉修订时不得凭空造出版本");
    assert_eq!(by_revision.content_digest(), revision.content_digest());
    by_revision.verify_against(&revision).unwrap();

    let published =
        modlattice_model::ModelVersion::publish(&revision, "1.0.0", None, stamp(10)).unwrap();
    let by_version = BaselineMember::from_version(&published);
    assert_eq!(by_version.version_id(), Some(published.version_id()));
    assert_eq!(by_version.revision_id(), revision.revision_id());
    assert_eq!(by_version.content_digest(), revision.content_digest());
}

#[test]
fn an_empty_membership_is_not_a_baseline() {
    let error = ModelBaseline::create(ModelName::new("空基线").unwrap(), None, vec![], stamp(9))
        .unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");
    assert_eq!(error.path.as_deref(), Some("$.members"));
}

#[test]
fn one_model_contributes_at_most_one_member() {
    let first = revision_of(1);
    let error = ModelBaseline::create(
        ModelName::new("重复成员").unwrap(),
        None,
        vec![
            BaselineMember::from_revision(&first),
            BaselineMember::at_revision(first.model_id(), revision_id(2), first.content_digest())
                .unwrap(),
        ],
        stamp(9),
    )
    .unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");
    assert_eq!(error.path.as_deref(), Some("$.members[].modelId"));
}

#[test]
fn nil_identity_and_nil_membership_are_refused() {
    let nil = BaselineId::parse("00000000-0000-0000-0000-000000000000").unwrap();
    let revision = revision_of(1);
    let error = ModelBaseline::assign(
        nil,
        ModelName::new("无效基线").unwrap(),
        None,
        vec![BaselineMember::from_revision(&revision)],
        stamp(9),
    )
    .unwrap_err();
    assert_eq!(error.code, "INVALID_ARGUMENT");

    let digest = revision.content_digest();
    assert!(
        BaselineMember::at_revision(model_id(1), RevisionId::parse(NIL).unwrap(), digest).is_err(),
        "成员必须钉定到具体修订"
    );
}

const NIL: &str = "00000000-0000-0000-0000-000000000000";

#[test]
fn membership_can_never_be_edited_in_place() {
    let left = revision_of(1);
    let right = revision_of(2);
    let baseline = ModelBaseline::create(
        ModelName::new("阶段基线").unwrap(),
        Some("两个模型的同时点状态"),
        vec![
            BaselineMember::from_revision(&left),
            BaselineMember::from_revision(&right),
        ],
        stamp(9),
    )
    .unwrap();

    // 反序列化会重算集合摘要并与列值比对：改成员不改摘要的行一律装载失败。
    let mut value = serde_json::to_value(&baseline).unwrap();
    let members = value["members"].as_array_mut().unwrap();
    members.pop();
    assert!(
        serde_json::from_value::<ModelBaseline>(value.clone()).is_err(),
        "§10：基线成员集合不可静默改动"
    );

    // 原样往返成立，成员顺序与摘要都稳定。
    let back: ModelBaseline =
        serde_json::from_value(serde_json::to_value(&baseline).unwrap()).unwrap();
    assert_eq!(back.members(), baseline.members());
    assert_eq!(back.digest(), baseline.digest());
    assert_eq!(back.baseline_id(), baseline.baseline_id());

    // 要换集合只能新建基线（§10「后续变化新建基线」）。
    let replaced = ModelBaseline::create(
        ModelName::new("阶段基线").unwrap(),
        None,
        vec![BaselineMember::from_revision(&left)],
        stamp(10),
    )
    .unwrap();
    assert_ne!(replaced.digest(), baseline.digest());
    assert_ne!(replaced.baseline_id(), baseline.baseline_id());
}

#[test]
fn a_baseline_verifies_against_the_revisions_it_pins() {
    let left = revision_of(1);
    let right = revision_of(2);
    let baseline = ModelBaseline::create(
        ModelName::new("双人基线").unwrap(),
        None,
        vec![
            BaselineMember::from_revision(&right),
            BaselineMember::from_revision(&left),
        ],
        stamp(9),
    )
    .unwrap();

    assert_eq!(baseline.len(), 2);
    assert_eq!(
        baseline.model_ids(),
        vec![model_id(1), model_id(2)],
        "成员按模型身份升序冻结"
    );
    assert!(baseline.find(model_id(1)).is_some());
    assert!(baseline.find(model_id(3)).is_none());
    baseline
        .verify_against(&[left.clone(), right.clone()])
        .unwrap();

    // 缺失成员：明确报出是哪一个，而不是笼统失败。
    let error = baseline
        .verify_against(std::slice::from_ref(&left))
        .unwrap_err();
    assert_eq!(error.code, "RESOURCE_NOT_FOUND");
    assert_eq!(error.path.as_deref(), Some("$.members[].revisionId"));

    // 成员记录的摘要与修订实际内容不符（内容寻址存储里的 blob 漂移）。
    let forked =
        ContentDigest::from_hex("0000000000000000000000000000000000000000000000000000000000000000")
            .unwrap();
    let drifted_member =
        BaselineMember::at_revision(left.model_id(), left.revision_id(), forked).unwrap();
    let drifted = ModelBaseline::assign(
        baseline.baseline_id(),
        ModelName::new("双人基线").unwrap(),
        None,
        vec![drifted_member, BaselineMember::from_revision(&right)],
        stamp(9),
    )
    .unwrap();
    let error = drifted.verify_against(&[left, right]).unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");
    assert_eq!(error.path.as_deref(), Some("$.content_digest"));
}

#[test]
fn baseline_membership_does_not_reach_into_the_models() {
    // 基线只保存身份与摘要，不复制模型内容（§10 与 §5「不复制整个模型内容」同源）。
    let revision = revision_of(1);
    let baseline = ModelBaseline::create(
        ModelName::new("单成员基线").unwrap(),
        None,
        vec![BaselineMember::from_revision(&revision)],
        stamp(9),
    )
    .unwrap();
    let value = baseline.to_value();
    let members = value["members"].as_array().unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(
        members[0].as_object().unwrap().keys().collect::<Vec<_>>(),
        vec!["contentDigest", "modelId", "revisionId", "versionId"],
        "成员是四元组引用，没有内容字段"
    );
}
