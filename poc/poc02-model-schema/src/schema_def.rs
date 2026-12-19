//! TaskFlow JSON Schema 最小夹具（ARCH-015 §8 / IMPL-08 §3）。
//!
//! 刻意保持最小（仅 Project + Task 元素，R-001「模型过度复杂」规避）：
//! 一个 TaskFlow 模型实例是一个对象，含 `kind`/`name`/`elements`；`elements` 为数组，
//! 每个元素为 Project 或 Task，Task 额外要求 `status`。

use poc01_domain_core::identity::SchemaId;
use serde_json::{Value, json};

/// Schema 定义：稳定身份 + 版本 + JSON Schema 文档。
#[derive(Debug, Clone)]
pub struct SchemaDef {
    pub id: SchemaId,
    pub version: u32,
    pub schema: Value,
}

impl SchemaDef {
    pub fn new(id: SchemaId, version: u32, schema: Value) -> Self {
        Self {
            id,
            version,
            schema,
        }
    }

    /// TaskFlow v1：Task 元素必须含 `status`；`name` 为可选属性。
    pub fn taskflow_v1(id: SchemaId) -> Self {
        Self {
            id,
            version: 1,
            schema: taskflow_schema_v1(),
        }
    }

    /// TaskFlow v2：新增**必填**属性 `priority`（对 v1 实例构成破坏性变更，供 compat 测试）。
    pub fn taskflow_v2(id: SchemaId) -> Self {
        Self {
            id,
            version: 2,
            schema: taskflow_schema_v2(),
        }
    }
}

fn element_def(required: Value, props: Value) -> Value {
    json!({
        "type": "object",
        "required": required,
        "additionalProperties": false,
        "properties": props
    })
}

/// v1 元素：Project / Task 联合。Task 必须带 status。
/// 公开供大文档流式校验夹具复用（`examples/memprobe.rs`：逐元素校验 `items` 子 schema）。
pub fn elements_v1() -> Value {
    json!({
        "type": "array",
        "minItems": 1,
        "items": {
            "oneOf": [
                element_def(
                    json!(["id", "type"]),
                    json!({
                        "id": { "type": "string", "minLength": 1 },
                        "type": { "const": "Project" },
                        "name": { "type": "string" },
                        "ref": { "type": "string" }
                    })
                ),
                element_def(
                    json!(["id", "type", "status"]),
                    json!({
                        "id": { "type": "string", "minLength": 1 },
                        "type": { "const": "Task" },
                        "name": { "type": "string" },
                        "status": { "enum": ["todo", "doing", "done"] },
                        "ref": { "type": "string" }
                    })
                )
            ]
        }
    })
}

/// v2 元素：Task 额外要求 `priority`（新增必填字段 → 破坏性）。
fn elements_v2() -> Value {
    json!({
        "type": "array",
        "minItems": 1,
        "items": {
            "oneOf": [
                element_def(
                    json!(["id", "type"]),
                    json!({
                        "id": { "type": "string", "minLength": 1 },
                        "type": { "const": "Project" },
                        "name": { "type": "string" },
                        "ref": { "type": "string" }
                    })
                ),
                element_def(
                    json!(["id", "type", "status", "priority"]),
                    json!({
                        "id": { "type": "string", "minLength": 1 },
                        "type": { "const": "Task" },
                        "name": { "type": "string" },
                        "status": { "enum": ["todo", "doing", "done"] },
                        "priority": { "enum": ["low", "high"] },
                        "ref": { "type": "string" }
                    })
                )
            ]
        }
    })
}

fn top_level(elements: Value) -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "TaskFlow",
        "type": "object",
        "required": ["kind", "name", "elements"],
        "additionalProperties": false,
        "properties": {
            "kind": { "const": "TaskFlow" },
            "name": { "type": "string", "minLength": 1 },
            "elements": elements
        }
    })
}

pub fn taskflow_schema_v1() -> Value {
    top_level(elements_v1())
}

pub fn taskflow_schema_v2() -> Value {
    top_level(elements_v2())
}
