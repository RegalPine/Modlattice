//! 关系必须引用正式元素（MLT-IMPL-01 §7.3 第 4 条 / MLT-IMPL-04 §13）。
//!
//! 覆盖计划 F3 测试项「关系引用正式元素」。
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use modlattice_model::{
    AssociationKind, ElementId, Model, ModelAssociation, ModelAssociations, ModelReference,
    ModelRelationship, ModelStatus, RelationshipKind, RequirementAssociation, RequirementId,
    RevisionId, VersionId,
};

fn requirement(index: u32) -> RequirementId {
    RequirementId::parse(&format!("{index:08x}-0000-4000-8000-000000000200")).unwrap()
}

fn revision_id(index: u32) -> RevisionId {
    RevisionId::parse(&format!("{index:08x}-0000-4000-8000-000000000300")).unwrap()
}

fn version_id(index: u32) -> VersionId {
    VersionId::parse(&format!("{index:08x}-0000-4000-8000-000000000400")).unwrap()
}

fn kind(text: &str) -> RelationshipKind {
    RelationshipKind::new(text).unwrap()
}

#[test]
fn relationship_endpoints_must_be_formal_elements() {
    let model = model_id(1);
    let mut document = document_of(model);
    let known = document.elements()[0].id();
    let ghost = ElementId::assign();

    let dangling = ModelRelationship::new(
        ElementId::assign(),
        model,
        kind("depends_on"),
        known,
        ghost,
        serde_json::json!({}),
    )
    .unwrap();

    let error = document.add_relationship(dangling).unwrap_err();
    assert_eq!(error.code, "RESOURCE_NOT_FOUND");
    assert_eq!(error.path.as_deref(), Some("$.relationships[].to"));
    assert_eq!(
        document.relationship_count(),
        1,
        "被拒的关系不得留下半条记录"
    );
}

#[test]
fn a_referenced_element_cannot_disappear_before_its_edges() {
    let model = model_id(1);
    let mut document = document_of(model);
    let target = document.elements()[0].id();

    assert!(
        document.remove_element(&target).is_err(),
        "仍有关系指向该元素，删除必须被拒"
    );

    let edge = document.relationships()[0].id();
    document.remove_relationship(&edge).unwrap();
    document.remove_element(&target).unwrap();
    assert!(
        document.dangling_relationships().is_empty(),
        "清理后不得出现悬空关系"
    );
}

#[test]
fn relationship_endpoints_are_never_equal() {
    let model = model_id(1);
    let single = element_of(model, "自环", 1);
    let error = ModelRelationship::new(
        ElementId::assign(),
        model,
        kind("relates_to"),
        single.id(),
        single.id(),
        serde_json::json!({}),
    )
    .unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");
    assert_eq!(error.path.as_deref(), Some("$.from"));
}

#[test]
fn cross_model_edge_is_reported_before_existence() {
    let mut document = document_of(model_id(1));
    let ids: Vec<ElementId> = document.elements().iter().map(|e| e.id()).collect();

    // 端点是正式元素，但关系本身属于另一个模型：归属问题先于存在性问题。
    let wrong_owner = ModelRelationship::new(
        ElementId::assign(),
        model_id(7),
        kind("contains"),
        ids[0],
        ids[1],
        serde_json::json!({}),
    )
    .unwrap();
    let error = document.add_relationship(wrong_owner).unwrap_err();
    assert_eq!(error.path.as_deref(), Some("$.relationships[].modelId"));

    // 换回正确归属后即可登记。
    let fine = ModelRelationship::new(
        ElementId::assign(),
        document.model_id(),
        kind("contains"),
        ids[1],
        ids[2],
        serde_json::json!({}),
    )
    .unwrap();
    document.add_relationship(fine).unwrap();
    assert_eq!(document.relationship_count(), 2);
    assert_eq!(document.relationships_touching(&ids[1]).len(), 2);
}

#[test]
fn associations_only_point_at_pinned_states() {
    let set = ModelAssociations::new(
        vec![RequirementAssociation::new(
            requirement(4),
            AssociationKind::Satisfies,
        )],
        vec![
            ModelReference::to_revision(model_id(2), revision_id(1)),
            ModelReference::to_version(model_id(3), version_id(2)),
        ],
        vec![ModelAssociation::new(
            ModelReference::to_revision(model_id(5), revision_id(1)),
            AssociationKind::DependsOn,
        )],
    )
    .unwrap();

    assert_eq!(set.parents().len(), 2);
    for parent in set.parents() {
        // 每个引用都落到一个确定的修订或版本，不存在「最新」这种不确定目标。
        let pinned = match parent.target() {
            modlattice_model::PinnedTarget::Revision(id) => !id.is_nil(),
            modlattice_model::PinnedTarget::Version(id) => !id.is_nil(),
        };
        assert!(pinned, "§13：引用必须钉定到具体状态");
    }
    assert_eq!(set.requirement_ids(), vec![requirement(4)]);
    assert_eq!(set.len(), 4);
}

#[test]
fn unpinned_and_nil_targets_cannot_be_expressed() {
    // 类型层没有 latest 入口：修订与版本两个构造器都要求给出确定身份。
    let as_revision = ModelReference::to_revision(model_id(2), revision_id(6));
    assert!(as_revision.is_revision_pin());
    assert_eq!(as_revision.target().as_revision().unwrap(), revision_id(6));
    // 取错种类的目标得到的是明确错误，不是 nil 兜底。
    let error = as_revision.target().as_version().unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");

    let nil_parent = ModelReference::to_revision(model_id(3), RevisionId::parse(NIL).unwrap());
    let error = ModelAssociations::new(vec![], vec![nil_parent], vec![]).unwrap_err();
    assert_eq!(error.code, "INVALID_ARGUMENT");
}

const NIL: &str = "00000000-0000-0000-0000-000000000000";

#[test]
fn self_referencing_association_is_refused_by_the_owner_model() {
    let own = model_id(1);
    let set = ModelAssociations::new(
        vec![],
        vec![ModelReference::to_revision(own, revision_id(3))],
        vec![],
    )
    .unwrap();
    let error = set.validate_not_self_referencing(own).unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");
    assert_eq!(error.path.as_deref(), Some("$.parents[]"));
}

#[test]
fn a_model_carries_its_traceability_edges_through_the_lifecycle() {
    let base = draft_model();
    let set = ModelAssociations::new(
        vec![RequirementAssociation::new(
            requirement(4),
            AssociationKind::DerivedFrom,
        )],
        vec![ModelReference::to_revision(model_id(2), revision_id(5))],
        vec![],
    )
    .unwrap();
    let mut model = Model::assemble(
        base.identity(),
        base.metadata().clone(),
        base.content().clone(),
        set,
    )
    .unwrap();
    assert_eq!(model.associations().len(), 2);

    // 状态推进后关联集合仍可显式替换；身份与内容不变。
    model
        .transition_to(ModelStatus::Validating, stamp(10))
        .unwrap();
    model.transition_to(ModelStatus::Valid, stamp(11)).unwrap();
    model
        .replace_associations(ModelAssociations::empty(), stamp(12))
        .unwrap();
    assert!(model.associations().is_empty());
    assert_eq!(model.identity(), base.identity());
}
