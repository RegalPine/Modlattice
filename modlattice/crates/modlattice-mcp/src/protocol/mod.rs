//! Protocol Handler：MCP 帧解析、握手与传输适配（ARCH-007 §6.1、§11.1）。
//!
//! 本模块承载 MCP 协议层的两个职责：
//!
//! 1. **Protocol Handler**：MCP 帧解析与握手（由 rmcp SDK 承载，本模块只做装配）；
//! 2. **Transport 适配**：stdio 传输（P0 唯一支持的传输方式）。
//!
//! ## 传输层选择
//!
//! 阶段 1 只支持 stdio 传输（ARCH-007 §11.1）。B08 新增 Remote Streamable HTTP
//! （[`http`]），复用 rmcp 传输与同一 [`crate::gateway::McpGateway`]，不手写第二套 JSON-RPC。

pub mod http;
pub mod transport;
