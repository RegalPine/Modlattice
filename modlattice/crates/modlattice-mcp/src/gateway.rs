//! MCP Gateway 主入口——七步组件链装配点（ARCH-007 §6.1）。
//!
//! [`McpGateway`] 实现 rmcp [`ServerHandler`]，是 MCP 协议与领域能力之间的唯一桥梁。
//!
//! ## 七步组件链
//!
//! 1. **Protocol Handler**：MCP 帧解析、握手（由 rmcp SDK 承载）；
//! 2. **Identity Resolver**：从 MCP 请求元数据构建可信身份（[`McpIdentityResolver`]）；
//! 3. **Capability Resolve**：Tool name → Capability ID + 版本（[`ToolRegistry`]）；
//! 4. **Authorization Adapter**：执行前权限检查（M4 实现，当前为 pass-through）；
//! 5. **Input Validator**：Tool 参数 JSON Schema 校验（M4 实现，当前信任领域侧）；
//! 6. **Capability Executor**：调用 [`CapabilityExecutionService`] 执行能力；
//! 7. **Result Mapper**：领域结果 → MCP Tool 响应（[`to_json_rpc_error`]）。
//!
//! ## 同步执行模型
//!
//! 阶段 1 全同步（ADR-016），本 Gateway 通过 [`bridge::run_sync_fallible`] 将
//! 同步执行包装为 async，满足 rmcp 的 async trait 要求。

use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ListToolsResult,
    ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData as McpError, RoleServer, ServerHandler};

use modlattice_application::CapabilityExecutionService;
use modlattice_capability::CapabilityQuery;
use modlattice_kernel::ExecutionContext;

use crate::bridge;
use crate::error::to_json_rpc_error;
use crate::identity::{McpIdentityContext, McpIdentityResolver};
use crate::tool::ToolRegistry;

/// MCP Gateway：MCP 协议与领域能力的桥梁。
///
/// 持有：
/// - Tool 注册表（从能力发现服务构建）；
/// - 能力执行服务（应用层唯一入口）；
/// - 身份解析器。
pub struct McpGateway {
    /// Tool 注册表。
    tool_registry: Arc<ToolRegistry>,
    /// 能力执行服务。
    execution_service: Arc<CapabilityExecutionService>,
    /// 身份解析器。
    identity_resolver: McpIdentityResolver,
}

impl McpGateway {
    /// 构造 Gateway。
    pub fn new(
        tool_registry: Arc<ToolRegistry>,
        execution_service: Arc<CapabilityExecutionService>,
        identity_resolver: McpIdentityResolver,
    ) -> Self {
        Self {
            tool_registry,
            execution_service,
            identity_resolver,
        }
    }

    /// 从能力发现服务构建 Tool 注册表。
    ///
    /// 这是启动时的装配点：查询所有可发现能力，构建 Tool 注册表。
    pub fn build_tool_registry(
        discovery_service: &modlattice_application::CapabilityDiscoveryService,
    ) -> Result<ToolRegistry, modlattice_application::ApplicationError> {
        let descriptors = discovery_service.discover(&CapabilityQuery::all())?;
        Ok(ToolRegistry::from_descriptors(descriptors))
    }

    /// 构建 MCP Server 配置。
    pub fn server_config() -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_instructions(
            "Modlattice MCP Gateway：通过标准化 MCP 协议访问 Modlattice 领域能力。",
        )
    }
}

impl ServerHandler for McpGateway {
    fn get_info(&self) -> ServerConfig {
        Self::server_config()
    }

    async fn list_tools(
        &self,
        _request: Option<rmcp::model::PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let tools = self.tool_registry.list_tools();
        Ok(ListToolsResult::with_all_items(tools))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.tool_registry.get_tool(name)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let tool_name = request.name.as_ref();

        // Step 3: Capability Resolve
        let descriptor =
            self.tool_registry
                .resolve(tool_name)
                .ok_or(McpError::method_not_found::<
                    rmcp::model::CallToolRequestMethod,
                >())?;

        // Step 2: Identity Resolver
        let identity_context = extract_identity_context(&context);
        let execution_context = self.identity_resolver.resolve(&identity_context);

        // Step 6: Capability Executor (sync -> async bridge)
        let capability_id = descriptor.capability_id.as_str().to_string();
        let capability_version = descriptor.version.to_text();
        let input = request.arguments.unwrap_or_default();
        let input_value = serde_json::Value::Object(input);

        let execution_service = Arc::clone(&self.execution_service);
        let exec_ctx = execution_context.clone();

        let result = bridge::run_sync_fallible(move || {
            execution_service.execute(
                &exec_ctx,
                &capability_id,
                &capability_version,
                input_value,
                None,
            )
        })
        .await;

        // Step 7: Result Mapper
        match result {
            Ok(cap_result) => {
                // 执行成功，映射为 MCP Tool 响应
                Ok(capability_result_to_mcp_response(
                    &cap_result,
                    &execution_context,
                ))
            }
            Err(bridge::BridgeError::Domain(app_error)) => {
                // 应用层错误，映射为 MCP Tool 错误响应
                let mapping = to_json_rpc_error(
                    app_error.category(),
                    app_error.code(),
                    &app_error.source.message,
                    None,
                );
                Ok(CallToolResult::error(vec![ContentBlock::text(
                    serde_json::to_string_pretty(&mapping).unwrap_or(mapping.message),
                )])
                .into())
            }
            Err(bridge::BridgeError::Join(join_error)) => {
                // 桥接错误（join error），映射为协议级内部错误
                Err(McpError::internal_error(
                    format!("Execution bridge error: {join_error}"),
                    None,
                ))
            }
        }
    }
}

/// 从 MCP 请求上下文提取身份信息。
///
/// 当前实现：从请求元数据构建空身份上下文（匿名主体）。
/// 未来扩展：从 `_meta` 字段提取 actor_id、workspace_id 等。
fn extract_identity_context(_context: &RequestContext<RoleServer>) -> McpIdentityContext {
    // 阶段 1：所有 MCP 请求视为匿名主体
    // 未来可从 context.meta 提取身份字段
    McpIdentityContext::empty()
}

/// 将领域执行结果转换为 MCP Tool 响应。
fn capability_result_to_mcp_response(
    result: &modlattice_capability::CapabilityExecutionResult,
    _context: &ExecutionContext,
) -> CallToolResponse {
    use modlattice_capability::ExecutionStatus;

    match result.status {
        ExecutionStatus::Succeeded => {
            // 成功：返回结构化输出
            let output = result
                .output
                .clone()
                .unwrap_or_else(|| serde_json::json!({}));
            CallToolResult::structured(output).into()
        }
        ExecutionStatus::Failed | ExecutionStatus::Rejected | ExecutionStatus::TimedOut => {
            // 失败：返回错误信息
            let error_msg = result
                .error
                .as_ref()
                .map(|e| e.message().to_string())
                .unwrap_or_else(|| {
                    format!("Execution failed with status: {}", result.status.as_str())
                });

            CallToolResult::error(vec![ContentBlock::text(error_msg)]).into()
        }
        _ => {
            // 其他状态（PENDING/RUNNING 等）不应出现在同步执行结果中
            CallToolResult::error(vec![ContentBlock::text(format!(
                "Unexpected execution status: {}",
                result.status.as_str()
            ))])
            .into()
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn server_config_has_tools_capability() {
        let config = McpGateway::server_config();
        assert!(config.capabilities.tools.is_some());
    }

    #[test]
    fn server_config_has_instructions() {
        let config = McpGateway::server_config();
        assert!(config.instructions.is_some());
    }
}
