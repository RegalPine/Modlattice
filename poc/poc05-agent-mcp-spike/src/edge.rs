//! MCP 边缘适配层：**本模块是全 workspace 中唯一允许 `use rmcp::` 的地方**。
//!
//! 职责严格限定为三件事（ARCH-015 §5.3 / §11）：
//! 1. 把领域能力投影成 MCP Tool（名称/描述/输入 Schema）；
//! 2. 把线上 `tools/call` 参数反序列化为**领域定义**的参数类型后转交 [`CapabilityPort`]；
//! 3. 把领域错误映射为 JSON-RPC 错误（保留领域错误码于 `data`，不丢追溯信息）。
//!
//! SDK 的任何内部结构（`ToolRouter` 之外的 `Peer`/`Service`/请求对象）都不得进入领域层类型签名。

use crate::{CapabilityPort, ToolSpec, capability};
use poc01_domain_core::error::{DomainError, ErrorCategory};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::ErrorCode;
use rmcp::{ErrorData, ServerHandler, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `model.content_hash` 的参数类型：**由领域侧定义**，SDK 通过 schemars 反向生成线上 Schema。
///
/// 这固定了 Schema 的映射方向（领域类型 → JSON Schema），使「线上 JSON 直接当领域模型」
/// 在本设计中无法表达（ARCH-015 §5.3 约束）。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ModelRefParams {
    /// 已注册模型名称。
    pub name: String,
}

/// MCP 边缘：持有工具路由，且只通过统一入口访问领域能力。
pub struct McpEdge {
    router: ToolRouter<Self>,
    port: Box<dyn CapabilityPort>,
}

impl McpEdge {
    /// 以任意能力实现构造边缘。注意入参是**领域 trait**，不是 SDK 服务对象。
    pub fn new(port: impl CapabilityPort + 'static) -> Self {
        Self {
            router: Self::tool_router(),
            port: Box::new(port),
        }
    }

    /// SDK 元数据 → 领域只读投影（单向转换，SDK 类型不外泄）。
    pub fn exported_tools(&self) -> Vec<ToolSpec> {
        self.router
            .list_all()
            .into_iter()
            .map(|tool| ToolSpec {
                name: tool.name.to_string(),
                description: tool.description.map(|d| d.into_owned()),
                input_schema: serde_json::Value::Object(tool.input_schema.as_ref().clone()),
            })
            .collect()
    }

    /// 能力名 → 工具名（本 spike 采用 1:1 同名映射，阶段 3 若需重命名在此收口）。
    pub fn tool_name_for(capability_name: &str) -> String {
        capability_name.to_string()
    }
}

#[tool_router]
impl McpEdge {
    /// 列出本系统已注册的模型名称。
    #[tool(name = "model.list", description = "列出本系统已注册的模型名称")]
    async fn model_list(&self) -> Result<String, ErrorData> {
        self.port
            .invoke(capability::MODEL_LIST, serde_json::Value::Null)
            .map_err(|e| to_error_data(&e))
    }

    /// 返回指定模型的规范化内容摘要（SHA-256，内容寻址身份）。
    #[tool(
        name = "model.content_hash",
        description = "返回指定模型的规范化内容摘要（SHA-256）"
    )]
    async fn model_content_hash(
        &self,
        Parameters(params): Parameters<ModelRefParams>,
    ) -> Result<String, ErrorData> {
        let args = serde_json::json!({ "name": params.name });
        self.port
            .invoke(capability::MODEL_CONTENT_HASH, args)
            .map_err(|e| to_error_data(&e))
    }
}

#[tool_handler]
impl ServerHandler for McpEdge {}

/// 领域错误分类 → JSON-RPC 标准错误码（映射表唯一，禁止在工具内临时决定）。
///
/// 领域错误码/分类保留在 `ErrorData.data` 中，使客户端可追溯到 L2 错误码
/// （MLT-ARCH-014 §8.3），不因协议层而丢失语义。
pub fn to_error_data(e: &DomainError) -> ErrorData {
    let code = match e.category {
        ErrorCategory::Validation | ErrorCategory::Compatibility => ErrorCode::INVALID_PARAMS,
        ErrorCategory::NotFound => ErrorCode::RESOURCE_NOT_FOUND,
        ErrorCategory::Conflict
        | ErrorCategory::Authentication
        | ErrorCategory::Authorization
        | ErrorCategory::RateLimit
        | ErrorCategory::Protocol => ErrorCode::INVALID_REQUEST,
        ErrorCategory::Execution | ErrorCategory::Dependency | ErrorCategory::Internal => {
            ErrorCode::INTERNAL_ERROR
        }
    };
    ErrorData::new(
        code,
        e.message.clone(),
        Some(serde_json::json!({
            "category": e.category.as_str(),
            "code": e.code,
            "path": e.path,
        })),
    )
}
