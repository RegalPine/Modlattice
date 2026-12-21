//! Requirement Tools（ARCH-007 §7.1）。
//!
//! 需求域 MCP Tool，对应当前已注册的 7 个能力：
//!
//! | Tool Name | Capability ID | 说明 |
//! |---|---|---|
//! | `requirement.model.create` | `requirement.model.create` | 创建需求模型 |
//! | `requirement.model.read` | `requirement.model.read` | 查询需求模型 |
//! | `requirement.model.update` | `requirement.model.update` | 更新需求模型 |
//! | `requirement.element.add` | `requirement.element.add` | 添加需求元素 |
//! | `requirement.element.update` | `requirement.element.update` | 更新需求元素 |
//! | `requirement.source.import` | `requirement.source.import` | 导入需求文档 |
//! | `requirement.structure.extract` | `requirement.structure.extract` | 需求识别与原子化 |
//!
//! 这些 Tool 由 [`crate::tool::ToolRegistry`] 从已注册的能力描述符自动构建，无需手动定义。

/// 需求域 Tool 数量。
pub const REQUIREMENT_TOOL_COUNT: usize = 7;

/// 需求域 Tool 前缀。
pub const REQUIREMENT_TOOL_PREFIX: &str = "requirement.";

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn requirement_tool_count_is_seven() {
        assert_eq!(REQUIREMENT_TOOL_COUNT, 7);
    }

    #[test]
    fn requirement_tool_prefix_is_correct() {
        assert_eq!(REQUIREMENT_TOOL_PREFIX, "requirement.");
    }
}
