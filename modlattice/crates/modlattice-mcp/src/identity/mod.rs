//! MCP 请求身份上下文（ARCH-007 §10.1 / ARCH-014 §9.1）。
//!
//! 将 MCP 请求中的来源信息转换为可信的 `ExecutionContext`，确保每次 Tool 调用
//! 都具有完整的身份与追踪上下文。身份缺失时不默认获得高权限（ARCH-007 §10.1 末句）。

mod context;

pub use context::{McpIdentityContext, McpIdentityResolver};
