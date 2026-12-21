//! Tool Registry Adapter——Capability → MCP Tool 映射（ARCH-007 §6.3）。
//!
//! 本模块是领域能力与 MCP Tool 之间的唯一转换点：
//!
//! - [`registry`]：将 [`modlattice_capability::CapabilityDescriptor`] 投影为 MCP [`rmcp::model::Tool`]；
//! - [`resolver`]：从 Tool name 反查 Capability ID + 版本；
//! - [`schema`]：领域 input/output schema → JSON Schema 适配；
//! - [`categories`]：按领域分组的 Tool 分类（Requirement/Model/Schema/Mapping/Prototype/Engineering）。
//!
//! 映射规则：
//!
//! - Tool name = capability_id 的文本形态（`model.create`），不做额外转换；
//! - Tool description = capability description；
//! - Tool input_schema = capability input_schema（直接透传，领域侧已保证 JSON Schema 兼容）；
//! - Tool output_schema = capability output_schema（可选）。

pub mod categories;
pub mod registry;
pub mod resolver;
pub mod schema;

pub use registry::ToolRegistry;
pub use resolver::ToolResolver;
