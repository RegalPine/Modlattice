//! Tool 分类（ARCH-007 §7）。
//!
//! 按领域将 ~30 个 MCP Tool 分为 6 大类：
//!
//! | 类别 | Tool 数量 | 说明 |
//! |---|---|---|
//! | Requirement | 7 | 需求建模、元素操作、导入、提取 |
//! | Model | 6 | 模型创建、查询、验证、修订、发现、派生 |
//! | Schema | 3 | Schema 创建、查询、验证 |
//! | Mapping | 4 | 映射发现、检查、转换、验证 |
//! | Prototype | 4 | 原型发现、检查、验证、解析 |
//! | Engineering | 6 | 生成、检查、比较、构建、测试、验证 |
//!
//! Tool 由 [`crate::tool::ToolRegistry`] 从已注册的能力描述符自动构建。
//! 每个类别模块声明常量供架构测试与分类统计使用。

pub mod engineering;
pub mod mapping;
pub mod model;
pub mod prototype;
pub mod requirement;
pub mod schema;
