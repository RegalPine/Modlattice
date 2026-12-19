//! 集成测试共享语料。
//!
//! 这里只放**同一份可用 Schema** 的构造与配套实例，让每个测试文件断言自己的
//! 关注点，而不是各自手搓一份互不相同的定义——语料不一致会让「通过了」失去意义。
//!
//! 语料刻意覆盖 §5.1 十类里的六类（String / Integer / Boolean / Date / Enum /
//! Array + Object 本身），并配一份与之**独立**的 JSON Schema 载体，用于验证
//! §2.4「JSON Schema ≠ Modlattice Schema」：两者缺一边时结论必须不同。
//!
//! 放在子目录里因此不会单独成为一个测试二进制；各测试文件按需 `mod common;`。
//! 未用满全部辅助函数属正常情况，`dead_code` 与测试内的 `unwrap` 在此显式放行。

#![allow(dead_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::{ActorId, ModelId, RevisionId, SchemaId, Timestamp, WorkspaceId};
use modlattice_schema::{
    JSON_SCHEMA_DIALECT, PrimitiveType, SchemaDefinition, TypeDefinition, TypeKey, TypeRef,
};

/// 稳定的 SchemaId（按序号取，避免每个测试自己写 UUID 字面量）。
/// UUID 首段固定 8 位，且四类 newtype 用不同尾段区分，防止测试里把
/// SchemaId 的构造结果当成 ModelId 也能「碰巧通过」。
pub fn schema_id(index: u32) -> SchemaId {
    SchemaId::parse(&format!("{index:08}-0000-4000-8000-000000000000")).unwrap()
}

/// 稳定的 ModelId。
pub fn model_id(index: u32) -> ModelId {
    ModelId::parse(&format!("{index:08}-0000-4000-8000-100000000000")).unwrap()
}

/// 稳定的 RevisionId。
pub fn revision_id(index: u32) -> RevisionId {
    RevisionId::parse(&format!("{index:08}-0000-4000-8000-200000000000")).unwrap()
}

/// 稳定的 ActorId（迁移与执行留痕用）。
pub fn actor_id(index: u32) -> ActorId {
    ActorId::parse(&format!("{index:08}-0000-4000-8000-300000000000")).unwrap()
}

/// 稳定的 WorkspaceId。
pub fn workspace_id(index: u32) -> WorkspaceId {
    WorkspaceId::parse(&format!("{index:08}-0000-4000-8000-400000000000")).unwrap()
}

/// 固定时刻（测试结果里的时间戳参与摘要，用固定值保证可复现）。
pub fn stamp(offset_seconds: i64) -> Timestamp {
    Timestamp::from_unix_nanos(
        1_700_000_000_000_000_000_i128 + i128::from(offset_seconds) * 1_000_000_000,
    )
    .unwrap()
}

/// model 侧审计对（跨 crate 用例需要，如文本规则漂移比对）。
pub fn audit_stamp() -> modlattice_model::AuditStamp {
    modlattice_model::AuditStamp::new(actor_id(1), stamp(0))
}

/// 根类型键。
pub fn task_key() -> TypeKey {
    TypeKey::new("taskflow.task").unwrap()
}

/// 一份最小但完整的 `taskflow.task` 定义（状态 DRAFT）。
///
/// 字段声明与 [`carrier`] 的 JSON Schema 属性**分别**表达同一结构：前者服务
/// §5.2/§7.2 的类型解析，后者服务 §2.4 的结构约束。二者都保留才能测出
/// 「结构通过但语义不过」这类分层差异。
pub fn task_definition() -> SchemaDefinition {
    let id = schema_id(1);
    let state = TypeDefinition::new(
        "taskflow.state",
        PrimitiveType::Enum,
        "任务状态",
        "三态",
        Vec::new(),
        vec!["OPEN".into(), "IN_PROGRESS".into(), "DONE".into()],
        None,
        None,
        Vec::new(),
    )
    .unwrap();
    let labels = TypeDefinition::new(
        "taskflow.labels",
        PrimitiveType::Array,
        "标签集合",
        "",
        Vec::new(),
        Vec::new(),
        Some(TypeRef::base(PrimitiveType::String)),
        None,
        Vec::new(),
    )
    .unwrap();
    let task = TypeDefinition::new(
        "taskflow.task",
        PrimitiveType::Object,
        "任务",
        "",
        vec![
            field(&id, "title", TypeRef::base(PrimitiveType::String), true),
            field(
                &id,
                "state",
                TypeRef::named(TypeKey::new("taskflow.state").unwrap()),
                true,
            ),
            field(
                &id,
                "estimate",
                TypeRef::base(PrimitiveType::Integer),
                false,
            ),
            field(&id, "blocked", TypeRef::base(PrimitiveType::Boolean), false),
            field(&id, "dueDate", TypeRef::base(PrimitiveType::Date), false),
            field(
                &id,
                "labels",
                TypeRef::named(TypeKey::new("taskflow.labels").unwrap()),
                false,
            ),
        ],
        Vec::new(),
        None,
        None,
        Vec::new(),
    )
    .unwrap();
    let mut definition = SchemaDefinition::draft("taskflow.task", "任务结构", "1.0.0").unwrap();
    definition.type_definitions = vec![task, state, labels];
    definition.json_schema = carrier();
    definition
}

/// 定义内的某个类型。
pub fn type_of<'a>(definition: &'a SchemaDefinition, key: &str) -> &'a TypeDefinition {
    definition.type_definition(key).unwrap()
}

/// 单个字段声明的简写。
fn field(
    id: &SchemaId,
    key: &str,
    reference: TypeRef,
    required: bool,
) -> modlattice_schema::FieldDefinition {
    modlattice_schema::FieldDefinition::new(
        *id,
        "taskflow.task",
        key,
        key,
        reference,
        required,
        "",
        Vec::new(),
    )
    .unwrap()
}

/// 与 [`task_definition`] 配套的 JSON Schema 2020-12 载体。
pub fn carrier() -> serde_json::Value {
    serde_json::json!({
        "$schema": JSON_SCHEMA_DIALECT,
        "type": "object",
        "properties": {
            "title": {"type": "string"},
            "state": {"type": "string", "enum": ["OPEN", "IN_PROGRESS", "DONE"]},
            "estimate": {"type": "integer"},
            "blocked": {"type": "boolean"},
            "dueDate": {"type": "string", "format": "date"},
            "labels": {"type": "array", "items": {"type": "string"}},
        },
        "required": ["title", "state"],
        "additionalProperties": false,
    })
}

/// 一份完全有效的实例（GP 场景的正例基线）。
pub fn valid_instance() -> serde_json::Value {
    serde_json::json!({
        "title": "接线门禁",
        "state": "OPEN",
        "estimate": 3,
        "blocked": false,
        "dueDate": "2026-03-31",
        "labels": ["cli", "gate"],
    })
}

/// 结构层就会失败的实例：`estimate` 类型错、缺 `state`、多出未声明属性。
pub fn structurally_invalid_instance() -> serde_json::Value {
    serde_json::json!({
        "title": "接线门禁",
        "estimate": "三个点",
        "owner": "未声明属性",
    })
}
