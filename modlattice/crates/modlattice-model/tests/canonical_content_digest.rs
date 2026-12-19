//! 内容可规范化序列化（MLT-IMPL-01 §7.3 第 5 条 / MLT-IMPL-04 §7.1、§16 第 9 条）。
//!
//! 覆盖计划 F3 测试项「规范化序列化确定性」。摘要口径本身由 F2 的属性测试与金标锁定，
//! 本文件只验「模型对象各层的摘要输入是同一份、且与登记顺序无关」。
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use modlattice_model::{ModelContent, ModelDocument};

#[test]
fn payload_key_order_does_not_change_the_content_digest() {
    let left = ModelContent::new(
        schema_reference("1.0.0"),
        serde_json::json!({ "b": 2, "a": 1, "c": { "z": true, "y": null } }),
    )
    .unwrap();
    let right = ModelContent::new(
        schema_reference("1.0.0"),
        serde_json::json!({ "a": 1, "c": { "y": null, "z": true }, "b": 2 }),
    )
    .unwrap();
    assert_eq!(left.digest().unwrap(), right.digest().unwrap());
    // 摘要文本是 64 位小写十六进制（SHA-256）。
    let hex = left.digest().unwrap().to_hex();
    assert_eq!(hex.len(), 64);
    assert_eq!(hex, hex.to_lowercase());
}

#[test]
fn document_digest_ignores_registration_order() {
    let model = model_id(1);
    let forward = document_of(model);
    // 同一批元素与关系，按相反顺序登记的文档必须得到同一摘要。
    let mut backward = ModelDocument::new(model);
    let parts: Vec<(String, String)> = forward
        .elements()
        .iter()
        .map(|e| (e.name().to_string(), e.properties().to_string()))
        .collect();
    let ids: Vec<modlattice_model::ElementId> =
        forward.elements().iter().map(|e| e.id()).rev().collect();
    for (id, (name, properties)) in ids.iter().zip(parts.iter().rev()) {
        let element = modlattice_model::ModelElement::new(
            *id,
            model,
            modlattice_model::ElementKind::new("entity").unwrap(),
            name,
            serde_json::from_str(properties).unwrap(),
        )
        .unwrap();
        backward.add_element(element).unwrap();
    }
    let edge = forward.relationships()[0].clone();
    backward.add_relationship(edge).unwrap();

    assert_eq!(
        backward.digest().unwrap(),
        forward.digest().unwrap(),
        "元素登记顺序不是领域事实"
    );
    assert_eq!(backward.content_payload(), forward.content_payload());
}

#[test]
fn the_model_digest_is_exactly_the_content_digest() {
    let model = draft_model();
    assert_eq!(model.digest().unwrap(), model.content().digest().unwrap());

    // 改管理属性不改变内容摘要；改内容必然改变。
    let mut renamed = draft_model();
    renamed
        .rename(
            modlattice_model::ModelName::new("另一个名字").unwrap(),
            stamp(10),
        )
        .unwrap();
    assert_eq!(renamed.digest().unwrap(), model.digest().unwrap());

    let mut edited = draft_model();
    edited
        .replace_content(
            content_with(
                "1.0.0",
                serde_json::json!({ "elements": [{ "name": "新元素" }] }),
            ),
            stamp(10),
        )
        .unwrap();
    assert_ne!(edited.digest().unwrap(), model.digest().unwrap());
}

#[test]
fn schema_reference_is_part_of_the_content_identity() {
    let payload = serde_json::json!({ "elements": [] });
    let v1 = ModelContent::new(schema_reference("1.0.0"), payload.clone()).unwrap();
    let again = ModelContent::new(schema_reference("1.0.0"), payload.clone()).unwrap();
    let v2 = ModelContent::new(schema_reference("2.0.0"), payload.clone()).unwrap();
    assert_eq!(v1.digest().unwrap(), again.digest().unwrap());
    assert_ne!(
        v1.digest().unwrap(),
        v2.digest().unwrap(),
        "§13.2：同一载荷换 Schema 版本是不同内容状态"
    );
}

#[test]
fn content_rejects_the_fields_that_belong_to_the_asset_itself() {
    // §7.2 内容边界：模型自身字段不得在载荷里重复承载（逐一对保留键清单）。
    for key in ModelContent::RESERVED_KEYS {
        let mut payload = serde_json::Map::new();
        payload.insert(key.into(), serde_json::json!("x"));
        payload.insert("elements".into(), serde_json::json!([]));
        let error = ModelContent::new(
            schema_reference("1.0.0"),
            serde_json::Value::Object(payload),
        )
        .unwrap_err();
        assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");
        assert_eq!(error.path.as_deref(), Some(&*format!("$.payload.{key}")));
    }
    // null 载荷一律拒绝。
    assert!(ModelContent::new(schema_reference("1.0.0"), serde_json::Value::Null).is_err());
}

/// 业务 `status` 与模型生命周期 `status` 是两个词表，不构成重复事实来源。
///
/// MLT-IMPL-08 §4 明文要求 Project/Task 的载荷字段就叫 `status`；若把它当作保留键，
/// Golden Project 的 §3.3-3/§3.3-5 与 GP-06 全部无法表达，因此这条断言是 F7 的
/// 前置约束（回归护栏：`status` 不得再回到 RESERVED_KEYS）。
#[test]
fn business_status_in_payload_is_not_a_reserved_key_collision() {
    assert!(
        !ModelContent::RESERVED_KEYS.contains(&"status"),
        "保留键清单不得吞掉业务状态字段（IMPL-08 §4）"
    );
    let content = ModelContent::new(
        schema_reference("1.0.0"),
        serde_json::json!({ "task_id": "t-1", "status": "TODO" }),
    )
    .expect("业务 status 是合法语义内容");
    assert_eq!(content.payload()["status"], serde_json::json!("TODO"));
    // 摘要只由内容决定，与模型自身的生命周期状态无关；同一内容两次计算必须一致。
    let first = content.digest().unwrap();
    assert_eq!(first, content.digest().unwrap());
}

#[test]
fn the_same_payload_under_two_models_is_addressed_by_two_digests() {
    // 元素身份以模型为作用域（MLT-03-02 §5），因此内容摘要天然区分归属模型；
    // 归属信息本身仍只在 Revision/Model 上承载一份（顶层不重复）。
    let payload = serde_json::json!({ "elements": [], "relationships": [] });
    let left = ModelContent::new(schema_reference("1.0.0"), payload.clone()).unwrap();
    let right = ModelContent::new(schema_reference("1.0.0"), payload).unwrap();
    assert_eq!(left.digest().unwrap(), right.digest().unwrap());
    assert_ne!(model_id(1), model_id(2), "两个模型身份本身不同");

    let mut doc_a = ModelDocument::new(model_id(1));
    doc_a
        .add_element(element_of(model_id(1), "同一名称", 1))
        .unwrap();
    let mut doc_b = ModelDocument::new(model_id(2));
    doc_b
        .add_element(element_of(model_id(2), "同一名称", 1))
        .unwrap();
    assert_ne!(doc_a.digest().unwrap(), doc_b.digest().unwrap());
}
