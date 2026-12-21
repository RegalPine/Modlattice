//! MCP Resource 暴露——只读领域资产（ARCH-007 §8.1）。
//!
//! 本模块提供 MCP Resource 接口，将领域资产以只读方式暴露给 MCP Client。
//!
//! ## Resource URI 命名空间
//!
//! | URI 前缀 | 说明 | 示例 |
//! |---|---|---|
//! | `modlattice://capability/` | 能力契约 | `modlattice://capability/model.read` |
//! | `modlattice://schema/` | Schema 定义 | `modlattice://schema/model-schema-1` |
//! | `modlattice://model/` | 模型实例 | `modlattice://model/m-123` |
//!
//! ## 只读断言
//!
//! Resource 接口**不得**产生任何副作用（ARCH-007 §8.1 末句）。所有 Resource 读取
//! 操作都通过 [`modlattice_application::capability::CapabilityDiscoveryService`] 或直接查询端口完成，不经过执行链。
//!
//! ## 当前状态
//!
//! M3 实现 Resource URI 注册与解析框架。具体 Resource 内容提供待领域能力完善后补充。

pub mod catalog;

pub use catalog::ResourceCatalog;
