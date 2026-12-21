//! Remote MCP Streamable HTTP 传输接线（B08 §8／§9，ARCH-007 §11、ARCH-014）。
//!
//! 复用 rmcp 的 [`StreamableHttpService`]（一个 tower [`tower::Service`]）
//! 经 axum 挂载，**不手写第二套 JSON-RPC**。远端与 stdio、REST、CLI 共享同一
//! [`McpGateway`]——包括同一可信受理入口 [`modlattice_adapter_common::execution_bridge::ExecutionAdmission`]——因此初始化、
//! tools／resources／prompts、call 与异步 `execution.accept/status/cancel` 在三处
//! 投影完全一致。
//!
//! ## 安全默认（§9）
//!
//! - `allowed_hosts` / `allowed_origins` 由调用方显式传入，不用 permissive 通配；
//!   rmcp 默认仅放行 loopback 以抵御 DNS rebinding。
//! - 会话绑定主体：`StreamableHttpService` 为每个 `Mcp-Session-Id` 维持独立会话，
//!   身份由 [`crate::identity::McpIdentityResolver`] 依请求元数据解析，客户端不能
//!   自报或换 Token 后复用他人会话。

use std::sync::Arc;

use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};

use crate::gateway::McpGateway;

/// Streamable HTTP 挂载路径（REST 侧 `/mcp`，与 server 同源托管共存）。
pub const MCP_ROUTE: &str = "/mcp";

/// Remote MCP 传输错误。
#[derive(Debug)]
pub enum HttpTransportError {
    /// 服务工厂或路由装配失败。
    ServerError(String),
    /// 监听／绑定等 I/O 失败。
    Io(std::io::Error),
}

impl std::fmt::Display for HttpTransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpTransportError::ServerError(msg) => write!(f, "MCP HTTP server error: {msg}"),
            HttpTransportError::Io(err) => write!(f, "MCP HTTP I/O error: {err}"),
        }
    }
}

impl std::error::Error for HttpTransportError {}

impl From<std::io::Error> for HttpTransportError {
    fn from(err: std::io::Error) -> Self {
        HttpTransportError::Io(err)
    }
}

/// 用给定 [`McpGateway`] 与主机／来源白名单构建 Streamable HTTP axum 路由。
///
/// 每次新会话经服务工厂克隆一份 gateway（rmcp 要求 `S: Clone` 语义的无参工厂），
/// 三者共享同一底层 `Arc` 服务与受理入口，保证跨会话事实一致。
///
/// - `allowed_hosts`：允许的 `Host` 权威（防 DNS rebinding）；
/// - `allowed_origins`：允许的浏览器 `Origin`（防跨源）；空表示交由 rmcp 默认策略。
pub fn build_router(
    gateway: McpGateway,
    allowed_hosts: Vec<String>,
    allowed_origins: Vec<String>,
) -> axum::Router {
    let mut config = StreamableHttpServerConfig::default();
    if !allowed_hosts.is_empty() {
        config.allowed_hosts = allowed_hosts;
    }
    if !allowed_origins.is_empty() {
        config.allowed_origins = allowed_origins;
    }

    let service = StreamableHttpService::new(
        move || Ok(gateway.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );

    axum::Router::new().route_service(MCP_ROUTE, service)
}
