//! Prototype Tools（ARCH-007 §7.5）。
//!
//! 原型域 MCP Tool，对应 4 个能力：
//!
//! | Tool Name | 说明 |
//! |---|---|
//! | `prototype.discover` | 发现原型资产 |
//! | `prototype.inspect` | 检查原型详情 |
//! | `prototype.validate` | 验证原型约束 |
//! | `prototype.resolve` | 解析原型引用 |

/// 原型域 Tool 数量。
pub const PROTOTYPE_TOOL_COUNT: usize = 4;

/// 原型域 Tool 前缀。
pub const PROTOTYPE_TOOL_PREFIX: &str = "prototype.";

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn prototype_tool_count_is_four() {
        assert_eq!(PROTOTYPE_TOOL_COUNT, 4);
    }

    #[test]
    fn prototype_tool_prefix_is_correct() {
        assert_eq!(PROTOTYPE_TOOL_PREFIX, "prototype.");
    }

    #[test]
    fn prototype_prefix_does_not_collide_with_mapping() {
        assert_ne!(
            PROTOTYPE_TOOL_PREFIX,
            super::super::mapping::MAPPING_TOOL_PREFIX
        );
    }
}
