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

use rmcp::{ServerHandler, ServiceExt};
use tokio::io::{AsyncRead, AsyncWrite};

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

/// 启动 stdio 传输，运行 MCP Gateway 直到连接关闭（B08 §7）。
///
/// 使用 [`rmcp::transport::stdio_pipes`]：在管道两端均为 FIFO 时走非阻塞 IO
/// 反应器（Linux），其余平台回退到标准阻塞句柄。服务真正提供
/// initialize／tools／call，stdout 仅承载 JSON-RPC，诊断经 stderr 输出。
///
/// 生命周期终点：
/// - Client 主动关闭连接或标准输入 EOF（[`rmcp::service::QuitReason::Closed`]）；
/// - 取消令牌触发（[`rmcp::service::QuitReason::Cancelled`]）；
/// - 后台服务任务异常（映射为 [`StdioTransportError::ServerError`]）。
///
/// # Errors
///
/// 返回 [`StdioTransportError`] 表示传输层失败（I/O 错误或 rmcp 内部错误）。
pub async fn run_stdio(gateway: McpGateway) -> Result<(), StdioTransportError> {
    let (reader, writer) = rmcp::transport::stdio_pipes();
    serve_transport(gateway, reader, writer).await
}

/// 在任意 `(reader, writer)` 传输上驱动 [`McpGateway`]，直到 EOF／关闭／取消。
///
/// 这是 [`run_stdio`] 的可测接缝：集成测试用 [`tokio::io::duplex`] 在进程内
/// 完成真实握手，验证 stdio 路径确实经 rmcp 提供 initialize／tools／call，
/// 而不是手写第二套 JSON-RPC。
pub async fn serve_transport<R, W>(
    gateway: McpGateway,
    reader: R,
    writer: W,
) -> Result<(), StdioTransportError>
where
    R: AsyncRead + Send + 'static + Unpin,
    W: AsyncWrite + Send + 'static + Unpin,
{
    let service = gateway
        .serve((reader, writer))
        .await
        .map_err(|err| StdioTransportError::ServerError(format!("stdio 服务启动失败: {err}")))?;
    match service.waiting().await {
        Ok(reason) => {
            // 诊断只走 stderr，避免污染 stdout 上的 JSON-RPC 帧（§7）。
            eprintln!("stdio 传输生命周期结束: {reason:?}");
            Ok(())
        }
        Err(join_err) => Err(StdioTransportError::ServerError(format!(
            "stdio 服务任务异常终止: {join_err}"
        ))),
    }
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
    async fn stdio_transport_serves_initialize_and_tools_list() {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, duplex};

        let gateway = McpGateway::new(
            std::sync::Arc::new(crate::tool::ToolRegistry::from_descriptors(vec![])),
            std::sync::Arc::new(modlattice_application::CapabilityExecutionService::new(
                std::sync::Arc::new(NoExecution),
            )),
            crate::identity::McpIdentityResolver::new(),
        );

        let (client_io, server_io) = duplex(64 * 1024);
        let (server_read, server_write) = tokio::io::split(server_io);
        let serve = tokio::spawn(serve_transport(gateway, server_read, server_write));

        let (client_read, mut client_write) = tokio::io::split(client_io);
        let mut reader = BufReader::new(client_read);
        let mut line = String::new();

        // 1. initialize — 真实握手，不是谎称启动的 stub。
        client_write
            .write_all(
                b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-03-26\",\"capabilities\":{},\"clientInfo\":{\"name\":\"probe\",\"version\":\"0\"}}}\n",
            )
            .await
            .unwrap();
        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let resp: serde_json::Value = serde_json::from_str(line.trim()).unwrap();
        assert_eq!(resp["id"], 1);
        assert!(resp["result"]["protocolVersion"].is_string());

        // 2. initialized 通知。
        client_write
            .write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n")
            .await
            .unwrap();

        // 3. tools/list — 返回工具数组（空注册表为 []）。
        client_write
            .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n")
            .await
            .unwrap();
        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let resp: serde_json::Value = serde_json::from_str(line.trim()).unwrap();
        assert_eq!(resp["id"], 2);
        assert!(resp["result"]["tools"].is_array());

        // 关闭写端 → EOF → 服务经生命周期正常结束。
        drop(client_write);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(5), serve).await;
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
