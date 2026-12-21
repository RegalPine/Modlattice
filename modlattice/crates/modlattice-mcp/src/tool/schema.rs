//! Input/Output Schema 派生（ARCH-007 §6.3）。
//!
//! 领域能力的 input_schema 和 output_schema 已经是 JSON Schema 兼容的
//! （由 [`modlattice_capability::CapabilityDefinition`] 构造期保证），因此本模块只做透传和轻量适配。
//!
//! 未来扩展点：
//! - 添加 MCP 特有的 `x-mcp-*` 扩展字段；
//! - 对嵌套对象做深度校验（当前只信任领域侧的 schema 定义）。

use serde_json::Value;

/// 将领域 input_schema 适配为 MCP Tool input_schema。
///
/// 当前实现：直接透传。领域侧已保证 JSON Schema 兼容性。
pub fn adapt_input_schema(schema: &Value) -> Value {
    schema.clone()
}

/// 将领域 output_schema 适配为 MCP Tool output_schema。
///
/// 当前实现：直接透传。
pub fn adapt_output_schema(schema: &Value) -> Option<Value> {
    if schema.is_null() || schema.is_object() && schema.as_object().is_some_and(|o| o.is_empty()) {
        None
    } else {
        Some(schema.clone())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn input_schema_is_preserved() {
        let schema = serde_json::json!({
            "type": "object",
            "properties": {
                "model_id": { "type": "string" }
            },
            "required": ["model_id"]
        });
        let adapted = adapt_input_schema(&schema);
        assert_eq!(adapted, schema);
    }

    #[test]
    fn output_schema_is_preserved_when_non_empty() {
        let schema = serde_json::json!({
            "type": "object",
            "properties": {
                "model": { "type": "object" }
            }
        });
        let adapted = adapt_output_schema(&schema);
        assert!(adapted.is_some());
        assert_eq!(adapted.unwrap(), schema);
    }

    #[test]
    fn output_schema_is_none_when_empty() {
        let schema = serde_json::json!({});
        let adapted = adapt_output_schema(&schema);
        assert!(adapted.is_none());
    }

    #[test]
    fn output_schema_is_none_when_null() {
        let schema = serde_json::Value::Null;
        let adapted = adapt_output_schema(&schema);
        assert!(adapted.is_none());
    }
}
