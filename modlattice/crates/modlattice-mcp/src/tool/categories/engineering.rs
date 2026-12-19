//! Engineering Tools（ARCH-007 §7.6）。
//!
//! 工程域 MCP Tool，对应 6 个能力：
//!
//! | Tool Name | 说明 |
//! |---|---|
//! | `engineering.generate` | 生成工程产物 |
//! | `engineering.inspect` | 检查工程产物 |
//! | `engineering.compare` | 比较工程版本 |
//! | `engineering.build` | 构建工程 |
//! | `engineering.test` | 执行工程测试 |
//! | `engineering.verify` | 验证工程合规 |

/// 工程域 Tool 数量。
pub const ENGINEERING_TOOL_COUNT: usize = 6;

/// 工程域 Tool 前缀。
pub const ENGINEERING_TOOL_PREFIX: &str = "engineering.";

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn engineering_tool_count_is_six() {
        assert_eq!(ENGINEERING_TOOL_COUNT, 6);
    }

    #[test]
    fn engineering_tool_prefix_is_correct() {
        assert_eq!(ENGINEERING_TOOL_PREFIX, "engineering.");
    }

    #[test]
    fn engineering_prefix_does_not_collide_with_prototype() {
        assert_ne!(
            ENGINEERING_TOOL_PREFIX,
            super::super::prototype::PROTOTYPE_TOOL_PREFIX
        );
    }

    /// 六类 Tool 前缀全局唯一（ARCH-007 §7 领域隔离）。
    #[test]
    fn all_six_category_prefixes_are_unique() {
        use super::super::{model, requirement, schema};

        let prefixes = [
            requirement::REQUIREMENT_TOOL_PREFIX,
            model::MODEL_TOOL_PREFIX,
            schema::SCHEMA_TOOL_PREFIX,
            super::super::mapping::MAPPING_TOOL_PREFIX,
            super::super::prototype::PROTOTYPE_TOOL_PREFIX,
            ENGINEERING_TOOL_PREFIX,
        ];
        for i in 0..prefixes.len() {
            for j in (i + 1)..prefixes.len() {
                assert_ne!(prefixes[i], prefixes[j], "类别 {} 与 {} 前缀冲突", i, j);
            }
        }
    }

    /// 六类 Tool 总数合计（ARCH-007 §7 ~30 Tool）。
    #[test]
    fn total_tool_count_across_categories() {
        use super::super::{model, requirement, schema};

        let total = requirement::REQUIREMENT_TOOL_COUNT
            + model::MODEL_TOOL_COUNT
            + schema::SCHEMA_TOOL_COUNT
            + super::super::mapping::MAPPING_TOOL_COUNT
            + super::super::prototype::PROTOTYPE_TOOL_COUNT
            + ENGINEERING_TOOL_COUNT;
        // 7 + 6 + 3 + 4 + 4 + 6 = 30
        assert_eq!(total, 30, "六类 Tool 合计应为 30");
    }
}
