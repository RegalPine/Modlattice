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
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, JsonObject,
    ListToolsResult, ServerCapabilities, ServerConfig, Tool, ToolAnnotations,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData as McpError, RoleServer, ServerHandler};

use modlattice_adapter_common::execution_bridge::{
    AdmissionCommand, AdmissionError, AdmissionErrorKind, AdmissionStatus, ExecutionAdmission,
};
use modlattice_application::CapabilityExecutionService;
use modlattice_capability::CapabilityQuery;
use modlattice_kernel::{EntityId, ExecutionContext};

use crate::bridge;
use crate::error::to_json_rpc_error;
use crate::identity::{McpIdentityContext, McpIdentityResolver};
use crate::tool::ToolRegistry;

/// 异步受理工具名（复用三协议共享的 [`ExecutionAdmission`]，B08 §6／§8）。
pub const TOOL_EXECUTION_ACCEPT: &str = "execution.accept";
/// 执行状态回读工具名（B08 §5 三协议一致投影）。
pub const TOOL_EXECUTION_STATUS: &str = "execution.status";
/// 执行取消工具名（B08 §4）。
pub const TOOL_EXECUTION_CANCEL: &str = "execution.cancel";

/// MCP Gateway：MCP 协议与领域能力的桥梁。
///
/// 持有：
/// - Tool 注册表（从能力发现服务构建）；
/// - 能力执行服务（应用层唯一入口）；
/// - 身份解析器；
/// - 可选的共享可信受理入口（异步 `execution.accept/status/cancel` 复用同一实例，B08 §6）。
pub struct McpGateway {
    /// Tool 注册表。
    tool_registry: Arc<ToolRegistry>,
    /// 能力执行服务。
    execution_service: Arc<CapabilityExecutionService>,
    /// 身份解析器。
    identity_resolver: McpIdentityResolver,
    /// 三协议共享的可信有界受理入口（None 表示宿主未装配异步能力）。
    admission: Option<Arc<dyn ExecutionAdmission>>,
}

impl Clone for McpGateway {
    fn clone(&self) -> Self {
        Self {
            tool_registry: Arc::clone(&self.tool_registry),
            execution_service: Arc::clone(&self.execution_service),
            identity_resolver: self.identity_resolver.clone(),
            admission: self.admission.clone(),
        }
    }
}

impl McpGateway {
    /// 构造 Gateway（未注入异步受理入口）。
    pub fn new(
        tool_registry: Arc<ToolRegistry>,
        execution_service: Arc<CapabilityExecutionService>,
        identity_resolver: McpIdentityResolver,
    ) -> Self {
        Self {
            tool_registry,
            execution_service,
            identity_resolver,
            admission: None,
        }
    }

    /// 注入共享可信受理入口，启用异步 `execution.accept/status/cancel`（B08 §6／§8）。
    #[must_use]
    pub fn with_admission(mut self, admission: Arc<dyn ExecutionAdmission>) -> Self {
        self.admission = Some(admission);
        self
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

    /// 解析受理元工具的租户作用域（§十一 A3）。
    ///
    /// 残余与边界（如实记录，不自称已解决）：`status`／`cancel` 现在必须携带租户
    /// 作用域，但 MCP 侧的租户值仍来自工具参数而非已验证会话，因此它只构成
    /// 「同一入口不可无作用域读库」的形状约束，不构成可信隔离；与 REST
    /// （会话优先、否则宿主权威）不同构。收敛需先给 MCP 绑定可信会话，属后续批次。
    fn admission_tenant(
        str_field: &dyn Fn(&str) -> Option<String>,
    ) -> Result<modlattice_kernel::TenantId, String> {
        let raw = str_field("tenant").unwrap_or_else(|| "local".to_string());
        modlattice_kernel::TenantId::parse(&raw).ok_or(raw)
    }

    /// 调度一个异步受理元工具（accept／status／cancel），复用共享 [`ExecutionAdmission`]。
    ///
    /// 身份取自已解析的可信 [`ExecutionContext`]（会话绑定主体，不由客户端自报）；
    /// 租户从参数取，缺省 "local"。返回与 REST 同构的回执／快照 JSON。
    fn call_admission_tool(
        &self,
        name: &str,
        arguments: &serde_json::Map<String, serde_json::Value>,
        ctx: &ExecutionContext,
    ) -> CallToolResponse {
        let admission = match self.admission.as_ref() {
            Some(a) => a,
            None => return admission_tool_unavailable(),
        };
        let str_field = |key: &str| -> Option<String> {
            arguments
                .get(key)
                .and_then(|v| v.as_str())
                .map(str::to_string)
        };
        match name {
            TOOL_EXECUTION_ACCEPT => {
                let (Some(capability_id), Some(capability_version)) =
                    (str_field("capability_id"), str_field("capability_version"))
                else {
                    return admission_tool_error(
                        "INVALID_ARGUMENT",
                        "execution.accept 需要 capability_id 与 capability_version",
                    );
                };
                let command = AdmissionCommand {
                    capability_id,
                    capability_version,
                    tenant: str_field("tenant").unwrap_or_else(|| "local".to_string()),
                    actor_id: ctx.actor_id().to_text(),
                    workspace_id: ctx.workspace_id().to_text(),
                    correlation_id: ctx.correlation_id().to_text(),
                    idempotency_key: str_field("idempotency_key"),
                    input: arguments
                        .get("input")
                        .cloned()
                        .unwrap_or_else(|| serde_json::json!({})),
                };
                match admission.accept(&command) {
                    Ok(receipt) => CallToolResult::structured(serde_json::json!({
                        "status": receipt.status,
                        "execution_id": receipt.execution_id,
                        "capability_id": receipt.capability_id,
                        "input_digest": receipt.input_digest,
                    }))
                    .into(),
                    Err(err) => admission_tool_mapping_error(&err),
                }
            }
            TOOL_EXECUTION_STATUS => {
                let Some(execution_id) = str_field("execution_id") else {
                    return admission_tool_error(
                        "INVALID_ARGUMENT",
                        "execution.status 需要 execution_id",
                    );
                };
                let tenant = match Self::admission_tenant(&str_field) {
                    Ok(tenant) => tenant,
                    Err(raw) => {
                        return admission_tool_error(
                            "INVALID_ARGUMENT",
                            &format!("租户标识非法：{raw}"),
                        );
                    }
                };
                match admission.status(&tenant, &execution_id) {
                    Ok(snapshot) => {
                        CallToolResult::structured(admission_status_json(&snapshot)).into()
                    }
                    Err(err) => admission_tool_mapping_error(&err),
                }
            }
            TOOL_EXECUTION_CANCEL => {
                let Some(execution_id) = str_field("execution_id") else {
                    return admission_tool_error(
                        "INVALID_ARGUMENT",
                        "execution.cancel 需要 execution_id",
                    );
                };
                let tenant = match Self::admission_tenant(&str_field) {
                    Ok(tenant) => tenant,
                    Err(raw) => {
                        return admission_tool_error(
                            "INVALID_ARGUMENT",
                            &format!("租户标识非法：{raw}"),
                        );
                    }
                };
                match admission.cancel(&tenant, &execution_id) {
                    Ok(snapshot) => {
                        CallToolResult::structured(admission_status_json(&snapshot)).into()
                    }
                    Err(err) => admission_tool_mapping_error(&err),
                }
            }
            _ => {
                let msg = format!("unknown admission tool: {name}");
                CallToolResult::error(vec![ContentBlock::text(msg)]).into()
            }
        }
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
        let mut tools = self.tool_registry.list_tools();
        // 宿主装配了共享受理入口时，额外暴露异步受理元工具（与 REST／CLI 同一事实）。
        if self.admission.is_some() {
            tools.extend(admission_tools());
        }
        Ok(ListToolsResult::with_all_items(tools))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        if self.admission.is_some() && is_admission_tool(name) {
            return admission_tools()
                .into_iter()
                .find(|t| t.name.as_ref() == name);
        }
        self.tool_registry.get_tool(name)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let tool_name = request.name.as_ref();

        // 异步受理元工具：复用三协议共享的 [`ExecutionAdmission`]（B08 §6／§8）。
        if self.admission.is_some() && is_admission_tool(tool_name) {
            let identity_context = extract_identity_context(&context);
            let execution_context = self.identity_resolver.resolve(&identity_context);
            let arguments = request.arguments.unwrap_or_default();
            return Ok(self.call_admission_tool(tool_name, &arguments, &execution_context));
        }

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
        // §9.1：同步能力申报 REQUEST_KEY/NATURAL_KEY 时必须携带幂等键，否则执行器受理前拒绝。
        // 取键优先级：`_meta`（协议位点，不进输入体、不改输入摘要）→ 顶层保留参数（剥离后
        // 不污染 ADR-017 摘要）→ 一次性兜底键（与 REST `rest-<uuidv7>` 同构，保证链路不被误拒）。
        // rmcp 会把 `params._meta` 提取到 `RequestContext.meta`（handler 侧 `request.meta` 已为 None），
        // 故幂等键优先从 `context.meta` 读，`request.meta` 仅作个别传输路径的兼容次选。
        let meta_key = context
            .meta
            .get("idempotency_key")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .or_else(|| {
                request
                    .meta
                    .as_ref()
                    .and_then(|m| m.get("idempotency_key"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
            });
        let mut arguments = request.arguments.unwrap_or_default();
        let idempotency_key = resolve_sync_idempotency_key(meta_key.as_deref(), &mut arguments);
        let input_value = serde_json::Value::Object(arguments);

        let execution_service = Arc::clone(&self.execution_service);
        let exec_ctx = execution_context.clone();

        let result = bridge::run_sync_fallible(move || {
            execution_service.execute(
                &exec_ctx,
                &capability_id,
                &capability_version,
                input_value,
                Some(idempotency_key),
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

/// 判断给定名称是否为异步受理元工具（共享受理入口专用）。
fn is_admission_tool(name: &str) -> bool {
    matches!(
        name,
        TOOL_EXECUTION_ACCEPT | TOOL_EXECUTION_STATUS | TOOL_EXECUTION_CANCEL
    )
}

/// §9.1：为同步能力解析幂等键。优先级 `_meta` → 顶层保留参数（剥离）→ 一次性兜底。
///
/// 返回保证非空白：客户端给的空白键视作缺键落兜底，避免下游键归一
/// （`CapabilityExecutionRequest::normalized_key`）把空白归为 `None` 后再触发 §9.1 拒绝。
/// 保留参数命中时用 `remove` 剥离，避免污染 ADR-017 输入摘要与能力输入契约
/// （`additionalProperties:false` 收紧后不致报错）。
fn resolve_sync_idempotency_key(
    meta_value: Option<&str>,
    arguments: &mut serde_json::Map<String, serde_json::Value>,
) -> String {
    if let Some(key) = meta_value.map(str::trim).filter(|s| !s.is_empty()) {
        return key.to_string();
    }
    if let Some(key) = arguments
        .remove("idempotency_key")
        .and_then(|value| value.as_str().map(str::to_string))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        return key;
    }
    format!("mcp-{}", EntityId::now_v7().to_text())
}

/// 异步受理元工具的 MCP 描述（仅当宿主注入了共享入口时暴露）。
fn admission_tools() -> Vec<Tool> {
    let accept_schema: JsonObject = serde_json::json!({
        "type": "object",
        "properties": {
            "capability_id": { "type": "string" },
            "capability_version": { "type": "string" },
            "tenant": { "type": "string" },
            "idempotency_key": { "type": "string" },
            "input": { "type": "object" }
        },
        "required": ["capability_id", "capability_version"]
    })
    .as_object()
    .cloned()
    .unwrap_or_default();
    let id_schema: JsonObject = serde_json::json!({
        "type": "object",
        "properties": {
            "execution_id": { "type": "string" },
            "tenant": {
                "type": "string",
                "description": "读作用域租户，缺省 local；跨租户命中与不存在同为 NotFound"
            }
        },
        "required": ["execution_id"]
    })
    .as_object()
    .cloned()
    .unwrap_or_default();
    vec![
        Tool::new(
            TOOL_EXECUTION_ACCEPT,
            "有界受理一条异步执行，返回 202 语义的回执（与 REST／CLI 同一事实）。",
            accept_schema,
        )
        .with_title("Accept execution".to_string()),
        Tool::new(
            TOOL_EXECUTION_STATUS,
            "回读一条执行的真实状态投影（只读，限定在租户作用域内）。",
            id_schema.clone(),
        )
        .with_title("Execution status".to_string())
        .with_annotations(ToolAnnotations::from_raw(
            Some("Execution status".to_string()),
            Some(true),
            Some(false),
            Some(true),
            Some(false),
        )),
        Tool::new(
            TOOL_EXECUTION_CANCEL,
            "在租户作用域内取消一条执行并回读取消后的状态。",
            id_schema,
        )
        .with_title("Cancel execution".to_string()),
    ]
}

/// 中立状态快照 → 与 REST 同构的 JSON 投影（B08 §5）。
fn admission_status_json(snapshot: &AdmissionStatus) -> serde_json::Value {
    serde_json::json!({
        "execution_id": snapshot.execution_id,
        "status": snapshot.status,
        "capability_id": snapshot.capability_id,
        "capability_version": snapshot.capability_version,
        "correlation_id": snapshot.correlation_id,
        "parent_execution_id": snapshot.parent_execution_id,
        "input_digest": snapshot.input_digest,
        "output_digest": snapshot.output_digest,
        "error_code": snapshot.error_code,
    })
}

/// 受理元工具的参数／装配错误响应（不伪成功）。
fn admission_tool_error(code: &str, message: &str) -> CallToolResponse {
    let body = serde_json::json!({ "error_code": code, "message": message });
    CallToolResult::error(vec![ContentBlock::text(body.to_string())]).into()
}

/// 宿主未装配共享入口时的明确不可用（与 REST 503 同义）。
fn admission_tool_unavailable() -> CallToolResponse {
    admission_tool_error("RESOURCE_UNAVAILABLE", "异步受理入口未装配")
}

/// [`AdmissionError`] → 稳定错误码（与 REST 错误映射口径一致）。
fn admission_tool_mapping_error(error: &AdmissionError) -> CallToolResponse {
    let code = match error.kind {
        AdmissionErrorKind::Overloaded => "RESOURCE_UNAVAILABLE",
        AdmissionErrorKind::NotFound => "RESOURCE_NOT_FOUND",
        AdmissionErrorKind::InvalidIdentity | AdmissionErrorKind::InvalidInput => {
            "INVALID_ARGUMENT"
        }
        AdmissionErrorKind::RejectedState => "REVISION_CONFLICT",
        AdmissionErrorKind::Storage => "INTERNAL_ERROR",
    };
    admission_tool_error(code, &error.message)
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

    #[test]
    fn sync_idempotency_key_prefers_meta() {
        let mut args = serde_json::Map::new();
        args.insert("payload".into(), serde_json::json!(1));
        let key = resolve_sync_idempotency_key(Some("K"), &mut args);
        assert_eq!(key, "K");
        assert!(args.contains_key("payload"), "_meta 不应触碰输入体");
    }

    #[test]
    fn sync_idempotency_key_reads_and_strips_reserved_arg() {
        let mut args = serde_json::Map::new();
        args.insert("idempotency_key".into(), serde_json::json!("K"));
        args.insert("payload".into(), serde_json::json!(1));
        let key = resolve_sync_idempotency_key(None, &mut args);
        assert_eq!(key, "K");
        assert!(!args.contains_key("idempotency_key"), "保留参数须被剥离");
    }

    #[test]
    fn sync_idempotency_key_meta_wins_over_arg() {
        let mut args = serde_json::Map::new();
        args.insert("idempotency_key".into(), serde_json::json!("FROM_ARG"));
        let key = resolve_sync_idempotency_key(Some("FROM_META"), &mut args);
        assert_eq!(key, "FROM_META");
    }

    #[test]
    fn sync_idempotency_key_falls_back_to_one_time() {
        let mut args = serde_json::Map::new();
        let first = resolve_sync_idempotency_key(None, &mut args);
        let second = resolve_sync_idempotency_key(None, &mut args);
        assert!(first.starts_with("mcp-"));
        assert_ne!(first, second, "兜底键须一次性");
    }

    #[test]
    fn sync_idempotency_key_blank_treated_as_absent() {
        let mut args = serde_json::Map::new();
        args.insert("idempotency_key".into(), serde_json::json!("   "));
        let key = resolve_sync_idempotency_key(Some("  "), &mut args);
        assert!(key.starts_with("mcp-"), "空白键须落兜底");
    }

    #[test]
    fn sync_idempotency_key_trims_client_key() {
        let mut args = serde_json::Map::new();
        let key = resolve_sync_idempotency_key(Some("  K  "), &mut args);
        assert_eq!(key, "K");
    }
}
