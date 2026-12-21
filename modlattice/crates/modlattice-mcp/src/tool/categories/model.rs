//! Model Tools（ARCH-007 §7.2）。
//!
//! 模型域 MCP Tool，对应 6 个能力：
//!
//! | Tool Name | 说明 |
//! |---|---|
//! | `model.create` | 创建模型资产 |
//! | `model.read` | 查询模型当前修订 |
//! | `model.validate` | 执行四层验证 |
//! | `model.revision.create` | 追加修订 |
//! | `model.discover` | 按类型搜索模型 |
//! | `model.element.derive` | 派生元素 |
//!
//! Tool 由 [`crate::tool::ToolRegistry`] 从能力描述符自动构建。

/// 模型域 Tool 数量。
pub const MODEL_TOOL_COUNT: usize = 6;

/// 模型域 Tool 前缀。
pub const MODEL_TOOL_PREFIX: &str = "model.";

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn model_tool_count_is_six() {
        assert_eq!(MODEL_TOOL_COUNT, 6);
    }

    #[test]
    fn model_tool_prefix_is_correct() {
        assert_eq!(MODEL_TOOL_PREFIX, "model.");
    }

    #[test]
    fn model_prefix_does_not_collide_with_requirement() {
        assert_ne!(
            MODEL_TOOL_PREFIX,
            super::super::requirement::REQUIREMENT_TOOL_PREFIX
        );
    }
}
