//! 领域错误 → JSON-RPC / MCP 错误映射（MLT-14-04 §8.1 / ADR-006 §Decision 3）。
//!
//! **本模块是全 workspace 中唯一的领域错误 → 协议错误映射点**。
//! REST / CLI / MCP 三种接入方式共用同一张映射表，保证同一领域错误在不同协议面
//! 产生一致的语义分类（ARCH-014 §2.3 Shared Execution）。

mod mapping;

pub use mapping::{McpErrorMapping, to_json_rpc_error};
