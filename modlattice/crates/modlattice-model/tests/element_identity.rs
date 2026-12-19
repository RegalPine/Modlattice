//! 元素稳定身份（MLT-IMPL-01 §7.3 第 3 条 / MLT-IMPL-04 §7、MLT-03-02 §5.4）。
//!
//! 覆盖计划 F3 测试项「元素身份稳定」。
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use modlattice_model::{ELEMENT_NAMESPACE, ElementId, ElementKind, ModelElement};

#[test]
fn element_identity_survives_rename_and_property_edit() {
    let model = model_id(1);
    let mut document = document_of(model);
    let ids: Vec<ElementId> = document.elements().iter().map(|e| e.id()).collect();
    let digest_before = document.digest().unwrap();

    document.rename_element(&ids[0], "订单主体").unwrap();
    document
        .update_element_properties(&ids[0], serde_json::json!({ "code": 99 }))
        .unwrap();

    assert_eq!(
        document
            .elements()
            .iter()
            .map(|e| e.id())
            .collect::<Vec<_>>(),
        ids,
        "改名与改属性都不得产生新元素身份"
    );
    assert_ne!(document.digest().unwrap(), digest_before, "内容确实变了");
}

#[test]
fn semantic_key_identity_is_deterministic_and_model_scoped() {
    let left = model_id(1);
    let right = model_id(2);
    let a = ModelElement::from_semantic_key(
        left,
        ElementKind::new("entity").unwrap(),
        "order.total",
        "订单总额",
        serde_json::json!({}),
    )
    .unwrap();
    let b = ModelElement::from_semantic_key(
        left,
        ElementKind::new("entity").unwrap(),
        "order.total",
        "另一个名字",
        serde_json::json!({ "code": 7 }),
    )
    .unwrap();
    let foreign = ModelElement::from_semantic_key(
        right,
        ElementKind::new("entity").unwrap(),
        "order.total",
        "订单总额",
        serde_json::json!({}),
    )
    .unwrap();

    assert_eq!(
        a.id(),
        b.id(),
        "同一 (model, kind, 语义键) 必须收敛到同一身份"
    );
    assert_ne!(a.id(), foreign.id(), "模型是元素身份的作用域");
    // 命名空间是显式常量，导入/复制场景靠它做域分隔。
    assert_eq!(ELEMENT_NAMESPACE, "modlattice:element:v1");
}

#[test]
fn element_identity_text_is_the_canonical_uuid_form() {
    let id = ElementId::assign();
    let text = id.to_text();
    assert_eq!(text.len(), 36);
    assert_eq!(text, text.to_lowercase());
    assert_eq!(ElementId::parse(&text).unwrap(), id);
    assert!(
        ElementId::parse(&text.to_uppercase()).is_err(),
        "口径继承 kernel"
    );
    assert!(ElementId::parse("order.total").is_err());
}

#[test]
fn element_and_relationship_ids_share_one_scope() {
    let model = model_id(1);
    let mut document = document_of(model);
    let taken = document.elements()[0].id();

    // 同一身份不能被第二个元素复用。
    let clone = ModelElement::new(
        taken,
        model,
        ElementKind::new("entity").unwrap(),
        "重复身份",
        serde_json::json!({}),
    )
    .unwrap();
    assert!(document.add_element(clone).is_err());

    // 关系也不能占用已有元素身份。
    let ids: Vec<ElementId> = document.elements().iter().map(|e| e.id()).collect();
    let hijack = modlattice_model::ModelRelationship::new(
        taken,
        model,
        modlattice_model::RelationshipKind::new("contains").unwrap(),
        ids[0],
        ids[1],
        serde_json::json!({}),
    )
    .unwrap();
    assert!(document.add_relationship(hijack).is_err());
}

#[test]
fn elements_of_another_model_cannot_be_registered() {
    let mut document = document_of(model_id(1));
    let foreign = ModelElement::new(
        ElementId::assign(),
        model_id(9),
        ElementKind::new("entity").unwrap(),
        "外来元素",
        serde_json::json!({}),
    )
    .unwrap();
    let error = document.add_element(foreign).unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");
    assert_eq!(error.path.as_deref(), Some("$.elements"));
}

#[test]
fn element_ids_survive_the_document_round_trip() {
    let model = model_id(1);
    let document = document_of(model);
    let before: Vec<String> = document
        .elements()
        .iter()
        .map(|e| e.id().to_text())
        .collect();
    let value = document.content_payload();
    let text = serde_json::to_string(&value).unwrap();
    let after: serde_json::Value = serde_json::from_str(&text).unwrap();
    let restored: Vec<String> = after["elements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(restored, before, "元素身份必须可持久化，不依赖数组下标");
    assert_eq!(document.model_id(), model);
}
