//! stdio 传输适配（ARCH-007 §11.1）。
//!
//! stdio 是阶段 1 唯一支持的传输方式。本模块提供启动 stdio 传输的入口函数，
//! 将 [`McpGateway`] 连接到标准输入/输出流。
//!
//! ## 使用方式
//!
//! ```ignore
//! use modlattice_mcp::gateway::McpGateway;
//! use modlattice_mcp::protocol::transport;
//!
//! let gateway = McpGateway::new(tool_registry, execution_service, identity_resolver);
//! transport::run_stdio(gateway).await?;
//! ```
//!
//! ## 为什么是 stdio
//!
//! - 本地单用户场景够用（P0 范围）；
//! - 无需网络栈，安全面最小；
//! - 与 Claude Desktop、Cursor 等 MCP Client 的 stdio 模式直接兼容。

use rmcp::ServerHandler;

use crate::gateway::McpGateway;

/// stdio 传输错误。
#[derive(Debug)]
pub enum StdioTransportError {
    /// rmcp 服务启动失败。
    ServerError(String),
    /// I/O 错误。
    IoError(std::io::Error),
}

impl std::fmt::Display for StdioTransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StdioTransportError::ServerError(msg) => write!(f, "MCP server error: {msg}"),
            StdioTransportError::IoError(err) => write!(f, "I/O error: {err}"),
        }
    }
}

impl std::error::Error for StdioTransportError {}

impl From<std::io::Error> for StdioTransportError {
    fn from(err: std::io::Error) -> Self {
        StdioTransportError::IoError(err)
    }
}

/// 启动 stdio 传输，运行 MCP Gateway 直到连接关闭。
///
/// 当前未接线时明确失败；完成传输装配后才允许运行到以下生命周期终点：
/// - Client 主动关闭连接；
/// - 标准输入 EOF；
/// - 发生不可恢复的错误。
///
/// # Errors
///
/// 返回 [`StdioTransportError`] 表示传输层失败（I/O 错误或 rmcp 内部错误）。
pub async fn run_stdio(_gateway: McpGateway) -> Result<(), StdioTransportError> {
    Err(StdioTransportError::ServerError(format!(
        "{}：stdio 尚未接入 rmcp 传输，服务未启动",
        modlattice_kernel::error::code::RESOURCE_UNAVAILABLE,
    )))
}

/// 检查 Gateway 是否可以正常初始化（冒烟测试用）。
pub fn smoke_test(gateway: &McpGateway) -> bool {
    let info = gateway.get_info();
    info.capabilities.tools.is_some()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    struct NoExecution;

    impl modlattice_capability::CapabilityExecutor for NoExecution {
        fn execute(
            &self,
            _context: &modlattice_kernel::ExecutionContext,
            _request: &modlattice_capability::CapabilityExecutionRequest,
        ) -> modlattice_capability::CapabilityResult<modlattice_capability::CapabilityExecutionResult>
        {
            panic!("未启动的传输不能执行业务")
        }
    }

    #[tokio::test]
    async fn unwired_stdio_is_a_failure_not_a_started_server() {
        let gateway = McpGateway::new(
            std::sync::Arc::new(crate::tool::ToolRegistry::from_descriptors(vec![])),
            std::sync::Arc::new(modlattice_application::CapabilityExecutionService::new(
                std::sync::Arc::new(NoExecution),
            )),
            crate::identity::McpIdentityResolver::new(),
        );
        let error = run_stdio(gateway).await.unwrap_err();
        assert!(error.to_string().contains("RESOURCE_UNAVAILABLE"));
    }

    #[test]
    fn stdio_transport_error_display() {
        let err = StdioTransportError::ServerError("test error".to_string());
        assert!(err.to_string().contains("test error"));

        let io_err = std::io::Error::other("io test");
        let err = StdioTransportError::IoError(io_err);
        assert!(err.to_string().contains("io test"));
    }

    #[test]
    fn stdio_transport_error_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "not found");
        let err: StdioTransportError = io_err.into();
        assert!(matches!(err, StdioTransportError::IoError(_)));
    }
}
