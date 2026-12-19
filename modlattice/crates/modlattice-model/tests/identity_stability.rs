//! 模型身份稳定性（MLT-IMPL-01 §7.3 第 1、2 条 / MLT-IMPL-04 §4.1、§4.2、§16 第 1、2 条）。
//!
//! 覆盖计划 F3 测试项「身份稳定性（改名 / 改内容 / 升 Schema 不变）」与
//! 「名称、路径、自增主键不参与身份」。
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use modlattice_model::{ModelAssociations, ModelName, ModelStatus, Slug};

#[test]
fn renaming_a_model_never_changes_identity_or_content_digest() {
    let mut model = draft_model();
    let identity_before = model.identity();
    let digest_before = model.digest().unwrap();

    model
        .rename(ModelName::new("订单领域模型 v2").unwrap(), stamp(10))
        .unwrap();

    assert_eq!(
        model.identity(),
        identity_before,
        "§4.1：身份不随名称修改而改变"
    );
    assert_eq!(model.model_id(), identity_before.model_id());
    assert_eq!(
        model.digest().unwrap(),
        digest_before,
        "名称属管理属性，不进内容摘要"
    );
    assert_eq!(model.metadata().name().as_str(), "订单领域模型 v2");
    assert_eq!(model.status(), ModelStatus::Draft);
}

#[test]
fn content_replacement_keeps_identity_and_moves_the_digest() {
    let mut model = draft_model();
    let identity_before = model.identity();
    let digest_before = model.digest().unwrap();

    model
        .replace_content(
            content_with("1.0.0", serde_json::json!({ "note": "改写" })),
            stamp(11),
        )
        .unwrap();

    assert_eq!(
        model.identity(),
        identity_before,
        "§4.1：身份不随内容更新而改变"
    );
    assert_ne!(model.digest().unwrap(), digest_before, "内容变了摘要必须变");
}

#[test]
fn rebinding_a_schema_version_keeps_identity_and_revision_of_the_old_state() {
    let mut model = draft_model();
    let identity_before = model.identity();
    let old_revision = first_revision(&model);

    // 升级到新的 Schema 版本引用（同一 Schema 资产）。
    model
        .replace_content(content_of("2.0.0"), stamp(12))
        .unwrap();

    assert_eq!(
        model.identity(),
        identity_before,
        "§4.1：身份不随 Schema 版本变化"
    );
    assert_eq!(
        model.metadata().schema_id(),
        old_revision.schema_reference().schema_id()
    );
    // 已发生的修订不受后续换绑影响（§13.2）。
    assert_eq!(old_revision.schema_reference().version().as_str(), "1.0.0");
    assert_eq!(
        model.content().schema_reference().version().as_str(),
        "2.0.0"
    );
}

#[test]
fn readable_labels_are_carried_outside_the_identity() {
    let model = draft_model();
    // 中文名称折叠不出可用 slug → 回退为含身份前缀的可读标签；标签本身不是身份。
    assert_eq!(model.metadata().slug().as_str(), "model-00000001");
    assert_ne!(model.metadata().slug().as_str(), model.model_id().to_text());

    let mut moved = draft_model();
    moved
        .edit_documentation(None, Some(Slug::new("order-model").unwrap()), stamp(13))
        .unwrap();
    assert_eq!(moved.metadata().slug().as_str(), "order-model");
    assert_eq!(moved.identity(), model.identity(), "改 slug 不改变资产身份");
}

#[test]
fn serde_round_trip_preserves_identity_and_refuses_extra_columns() {
    let model = draft_model();
    let value = serde_json::to_value(&model).unwrap();
    assert_eq!(
        value.as_object().unwrap().keys().collect::<Vec<_>>(),
        vec!["associations", "content", "identity", "metadata"],
        "§3 四段结构，运行态字段无处安放"
    );
    let back: modlattice_model::Model = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(back.identity(), model.identity());
    assert_eq!(back.content(), model.content());
    assert_eq!(back.associations(), &ModelAssociations::empty());

    let mut tampered = value.as_object().unwrap().clone();
    tampered.insert("row_id".into(), serde_json::json!(42));
    assert!(
        serde_json::from_value::<modlattice_model::Model>(serde_json::Value::Object(tampered))
            .is_err(),
        "§4.1：数据库自增主键不得成为身份的一部分"
    );
}

#[test]
fn nil_identity_is_refused_when_loading_a_model() {
    let value = serde_json::json!({
        "identity": "00000000-0000-0000-0000-000000000000",
        "metadata": serde_json::to_value(draft_model().metadata()).unwrap(),
        "content": serde_json::to_value(draft_model().content()).unwrap(),
        "associations": serde_json::to_value(ModelAssociations::empty()).unwrap(),
    });
    assert!(serde_json::from_value::<modlattice_model::Model>(value).is_err());
}
