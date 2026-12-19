//! Schema Tools（ARCH-007 §7.3）。
//!
//! Schema 域 MCP Tool，对应 3 个能力：
//!
//! | Tool Name | 说明 |
//! |---|---|
//! | `schema.create` | 创建 Schema 定义 |
//! | `schema.read` | 查询 Schema |
//! | `schema.validate` | 验证 Schema 一致性 |

/// Schema 域 Tool 数量。
pub const SCHEMA_TOOL_COUNT: usize = 3;

/// Schema 域 Tool 前缀。
pub const SCHEMA_TOOL_PREFIX: &str = "schema.";

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn schema_tool_count_is_three() {
        assert_eq!(SCHEMA_TOOL_COUNT, 3);
    }

    #[test]
    fn schema_tool_prefix_is_correct() {
        assert_eq!(SCHEMA_TOOL_PREFIX, "schema.");
    }

    #[test]
    fn schema_prefix_is_unique_among_categories() {
        let prefixes = [
            super::super::requirement::REQUIREMENT_TOOL_PREFIX,
            super::super::model::MODEL_TOOL_PREFIX,
            SCHEMA_TOOL_PREFIX,
        ];
        for i in 0..prefixes.len() {
            for j in (i + 1)..prefixes.len() {
                assert_ne!(prefixes[i], prefixes[j], "前缀不得重复");
            }
        }
    }
}
