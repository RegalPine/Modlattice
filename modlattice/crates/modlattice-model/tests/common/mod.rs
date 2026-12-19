//! 模型集成测试共用的构造脚手架。
//!
//! 放在子目录里因此不会单独成为一个测试二进制；各测试文件按需 `mod common;`。
//! 未用满八个文件的全部辅助函数属正常情况，`dead_code` 在此显式放行。
#![allow(dead_code)]

use modlattice_model::{
    ActorId, AuditStamp, ElementId, ElementKind, Model, ModelContent, ModelDocument, ModelElement,
    ModelId, ModelIdentity, ModelName, ModelRelationship, ModelRevision, ModelTypeKey,
    RelationshipKind, SchemaId, SchemaReference, Timestamp,
};

/// 稳定的模型身份（序号形式，便于断言里直接对照文本）。
pub fn model_id(index: u32) -> ModelId {
    ModelId::parse(&format!("{index:08x}-0000-4000-8000-000000000000")).unwrap()
}

/// 稳定的 Schema 身份。
pub fn schema_id(index: u32) -> SchemaId {
    SchemaId::parse(&format!("{index:08x}-0000-4000-8000-000000000100")).unwrap()
}

/// 稳定的操作主体。
pub fn actor() -> ActorId {
    ActorId::parse("00000003-0000-4000-8000-000000000000").unwrap()
}

/// 定点审计戳：小时可给定，用于制造时间线先后关系。
pub fn stamp(hour: u8) -> AuditStamp {
    AuditStamp::new(
        actor(),
        Timestamp::parse_canonical(&format!("2026-12-19T{hour:02}:00:00.000000Z")).unwrap(),
    )
}

/// 钉定到具体版本的 Schema 引用（无「最新」语义）。
pub fn schema_reference(version: &str) -> SchemaReference {
    SchemaReference::parse(schema_id(2), version).unwrap()
}

/// 一份最小可用内容载荷。
pub fn content_of(version: &str) -> ModelContent {
    content_with(
        version,
        serde_json::json!({ "elements": [], "relationships": [] }),
    )
}

/// 给定载荷构造内容（保留键与类型规则仍由 `ModelContent` 负责）。
pub fn content_with(version: &str, payload: serde_json::Value) -> ModelContent {
    ModelContent::new(schema_reference(version), payload).unwrap()
}

/// 把已有 `ModelId` 包装成资产身份（不产生新身份）。
pub fn identity_of(id: ModelId) -> ModelIdentity {
    ModelIdentity::from_model_id(id)
}

/// 处于 DRAFT 的完整模型。
pub fn draft_model() -> Model {
    Model::establish(
        identity_of(model_id(1)),
        ModelName::new("订单模型").unwrap(),
        ModelTypeKey::new("domain.entity").unwrap(),
        content_of("1.0.0"),
        stamp(8),
    )
    .unwrap()
}

/// 带两个元素与一条关系的文档。
pub fn document_of(id: ModelId) -> ModelDocument {
    let mut document = ModelDocument::new(id);
    for (index, name) in [(1u32, "订单"), (2, "订单项")] {
        document.add_element(element_of(id, name, index)).unwrap();
    }
    let ids: Vec<ElementId> = document.elements().iter().map(|e| e.id()).collect();
    document.add_element(element_of(id, "收货地址", 3)).unwrap();
    document
        .add_relationship(relationship_of(id, ids[0], ids[1]))
        .unwrap();
    document
}

/// 一个正式元素。
pub fn element_of(id: ModelId, name: &str, code: u32) -> ModelElement {
    ModelElement::new(
        ElementId::assign(),
        id,
        ElementKind::new("entity").unwrap(),
        name,
        serde_json::json!({ "code": code }),
    )
    .unwrap()
}

/// 一条连接两个正式元素的关系。
pub fn relationship_of(id: ModelId, from: ElementId, to: ElementId) -> ModelRelationship {
    ModelRelationship::new(
        ElementId::assign(),
        id,
        RelationshipKind::new("contains").unwrap(),
        from,
        to,
        serde_json::json!({}),
    )
    .unwrap()
}

/// 首条修订。
pub fn first_revision(model: &Model) -> ModelRevision {
    model.revise(None, "建立初始内容", stamp(9)).unwrap()
}
