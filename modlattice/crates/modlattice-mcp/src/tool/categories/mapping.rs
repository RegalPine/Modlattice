//! Mapping Tools（ARCH-007 §7.4）。
//!
//! 映射域 MCP Tool，对应 4 个能力：
//!
//! | Tool Name | 说明 |
//! |---|---|
//! | `mapping.discover` | 发现映射规则 |
//! | `mapping.inspect` | 检查映射详情 |
//! | `mapping.transform` | 执行映射转换 |
//! | `mapping.validate` | 验证映射一致性 |

/// 映射域 Tool 数量。
pub const MAPPING_TOOL_COUNT: usize = 4;

/// 映射域 Tool 前缀。
pub const MAPPING_TOOL_PREFIX: &str = "mapping.";

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn mapping_tool_count_is_four() {
        assert_eq!(MAPPING_TOOL_COUNT, 4);
    }

    #[test]
    fn mapping_tool_prefix_is_correct() {
        assert_eq!(MAPPING_TOOL_PREFIX, "mapping.");
    }

    #[test]
    fn mapping_prefix_does_not_collide_with_model() {
        assert_ne!(MAPPING_TOOL_PREFIX, super::super::model::MODEL_TOOL_PREFIX);
    }
}
