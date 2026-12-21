//! B08 §8：Remote MCP 经 Streamable HTTP 复用同一可信入口，与 stdio／REST 回读同一事实。
//!
//! 服务端用 [`modlattice_mcp::protocol::http::build_router`]（rmcp `StreamableHttpService`
//! 经 axum 挂载，**非手写 JSON-RPC**），注入与 stdio 相同的共享 [`ExecutionAdmission`] 桩；
//! 客户端用 rmcp 的 reqwest Streamable HTTP 传输连接，验证：
//! - 握手成功（serve 内部完成 initialize）；
//! - `list_tools` 列出异步受理元工具；
//! - `call_tool("execution.accept")` 返回 ACCEPTED 回执；
//! - `call_tool("execution.status")` 回读同一条执行；
//! - 非法 Origin 被拒（§9 Host／Origin 校验，不用 permissive 默认）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use modlattice_adapter_common::execution_bridge::{
    AdmissionCommand, AdmissionError, AdmissionErrorKind, AdmissionStatus, ExecutionAdmission,
    Receipt,
};
use modlattice_capability::{
    CapabilityExecutionRequest, CapabilityExecutionResult, CapabilityExecutor, CapabilityResult,
};
use modlattice_kernel::ExecutionContext;
use modlattice_mcp::protocol::http::build_router;
use modlattice_mcp::{McpGateway, McpIdentityResolver, ToolRegistry};
use rmcp::ServiceExt;
use rmcp::handler::client::ClientHandler;
use rmcp::model::{CallToolRequestParams, JsonObject};
use rmcp::transport::StreamableHttpClientTransport;

/// 进程内桩受理入口（与 stdio 测试同构：accept→ACCEPTED、status 回读、cancel 迁移）。
#[derive(Default)]
struct StubAdmission {
    store: Mutex<HashMap<String, String>>,
}

impl StubAdmission {
    fn snapshot(id: &str, status: &str, error_code: Option<&str>) -> AdmissionStatus {
        AdmissionStatus {
            execution_id: id.to_string(),
            status: status.to_string(),
            capability_id: "generation.run".to_string(),
            capability_version: "1.0.0".to_string(),
            correlation_id: "corr-test".to_string(),
            parent_execution_id: None,
            input_digest: Some("sha256:input".to_string()),
            output_digest: None,
            error_code: error_code.map(str::to_string),
        }
    }
}

impl ExecutionAdmission for StubAdmission {
    fn accept(&self, command: &AdmissionCommand) -> Result<Receipt, AdmissionError> {
        let mut store = self.store.lock().unwrap();
        let id = format!("exec-{}", store.len() + 1);
        store.insert(id.clone(), "ACCEPTED".to_string());
        Ok(Receipt {
            execution_id: id.clone(),
            status: "ACCEPTED".to_string(),
            capability_id: command.capability_id.clone(),
            tenant: command.tenant.clone(),
            input_ref: format!("mem://{id}"),
            input_digest: "sha256:input".to_string(),
        })
    }

    fn status(
        &self,
        // 本替身只证 Remote MCP 生命周期与工具回包形状，作用域语义由
        // storage／local 侧用例证明，故这里不参与判定。
        _tenant: &modlattice_kernel::TenantId,
        execution_id: &str,
    ) -> Result<AdmissionStatus, AdmissionError> {
        let store = self.store.lock().unwrap();
        let status = store
            .get(execution_id)
            .ok_or_else(|| AdmissionError::new(AdmissionErrorKind::NotFound, "absent"))?;
        Ok(Self::snapshot(execution_id, status, None))
    }

    fn cancel(
        &self,
        _tenant: &modlattice_kernel::TenantId,
        execution_id: &str,
    ) -> Result<AdmissionStatus, AdmissionError> {
        let mut store = self.store.lock().unwrap();
        let entry = store
            .get_mut(execution_id)
            .ok_or_else(|| AdmissionError::new(AdmissionErrorKind::NotFound, "absent"))?;
        *entry = "REJECTED".to_string();
        Ok(Self::snapshot(
            execution_id,
            "REJECTED",
            Some("EXECUTION_CANCELLED_BEFORE_START"),
        ))
    }
}

struct NoopExecutor;

impl CapabilityExecutor for NoopExecutor {
    fn execute(
        &self,
        _context: &ExecutionContext,
        _request: &CapabilityExecutionRequest,
    ) -> CapabilityResult<CapabilityExecutionResult> {
        panic!("Remote 测试不应触发同步业务执行")
    }
}

fn build_gateway() -> McpGateway {
    McpGateway::new(
        Arc::new(ToolRegistry::from_descriptors(vec![])),
        Arc::new(modlattice_application::CapabilityExecutionService::new(
            Arc::new(NoopExecutor),
        )),
        McpIdentityResolver::new(),
    )
    .with_admission(Arc::new(StubAdmission::default()))
}

/// 最小 MCP 客户端处理器（所有 trait 方法有默认实现）。
#[derive(Clone)]
struct TestClient;

impl ClientHandler for TestClient {}

fn arguments(pairs: &[(&str, serde_json::Value)]) -> JsonObject {
    let mut map = JsonObject::new();
    for (k, v) in pairs {
        map.insert((*k).to_string(), v.clone());
    }
    map
}

#[tokio::test]
async fn remote_mcp_streamable_http_shares_admission_entry() {
    let router = build_router(
        build_gateway(),
        vec!["127.0.0.1".to_string(), "localhost".to_string()],
        vec![],
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    let uri = format!("http://{addr}/mcp");
    let client = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        TestClient.serve(StreamableHttpClientTransport::from_uri(uri)),
    )
    .await
    .expect("Remote MCP 握手（initialize）不应挂起")
    .expect("Streamable HTTP 会话建立失败");

    // tools/list 应含异步受理元工具。
    let tools = client.list_tools(None).await.unwrap();
    let names: Vec<&str> = tools.tools.iter().map(|t| t.name.as_ref()).collect();
    assert!(
        names.contains(&"execution.accept"),
        "远端 tools/list 缺 accept: {names:?}"
    );
    assert!(
        names.contains(&"execution.status"),
        "远端 tools/list 缺 status"
    );
    assert!(
        names.contains(&"execution.cancel"),
        "远端 tools/list 缺 cancel"
    );

    // execution.accept → ACCEPTED 回执。
    let accepted = client
        .call_tool(
            CallToolRequestParams::new("execution.accept").with_arguments(arguments(&[
                ("capability_id", serde_json::json!("generation.run")),
                ("capability_version", serde_json::json!("1.0.0")),
                ("input", serde_json::json!({"n": 1})),
            ])),
        )
        .await
        .unwrap();
    assert_eq!(
        accepted.is_error,
        Some(false),
        "accept 不应报错: {accepted:?}"
    );
    let sc = accepted
        .structured_content
        .expect("accept 应返回结构化回执");
    assert_eq!(sc["status"], "ACCEPTED", "accept 回执应为 ACCEPTED: {sc}");
    let execution_id = sc["execution_id"].as_str().unwrap().to_string();

    // execution.status → 回读同一事实。
    let status = client
        .call_tool(
            CallToolRequestParams::new("execution.status").with_arguments(arguments(&[(
                "execution_id",
                serde_json::json!(execution_id.clone()),
            )])),
        )
        .await
        .unwrap();
    let ssc = status.structured_content.expect("status 应返回结构化快照");
    assert_eq!(ssc["execution_id"], execution_id.as_str());
    assert_eq!(ssc["status"], "ACCEPTED", "status 应回读同一执行: {ssc}");

    // execution.cancel → 执行前取消进入 REJECTED。
    let cancelled = client
        .call_tool(
            CallToolRequestParams::new("execution.cancel").with_arguments(arguments(&[(
                "execution_id",
                serde_json::json!(execution_id.clone()),
            )])),
        )
        .await
        .unwrap();
    let csc = cancelled
        .structured_content
        .expect("cancel 应返回结构化快照");
    assert_eq!(csc["status"], "REJECTED", "cancel 应落 REJECTED: {csc}");
    assert_eq!(
        csc["error_code"], "EXECUTION_CANCELLED_BEFORE_START",
        "cancel 错误码应与 REST 一致"
    );

    client.cancel().await.unwrap();
    server.abort();
}

#[tokio::test]
async fn remote_mcp_rejects_disallowed_origin() {
    // 明确配置 allowed_origins（非空即启用 Origin 校验），跨源请求应被拒（§9）。
    let router = build_router(
        build_gateway(),
        vec!["127.0.0.1".to_string()],
        vec!["http://127.0.0.1:9".to_string()],
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    let uri = format!("http://{addr}/mcp");
    let init_body = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": {"name": "probe", "version": "0"}
        }
    });

    // 非法 Origin → 403。
    let forbidden = reqwest::Client::new()
        .post(&uri)
        .header("origin", "http://evil.example")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .json(&init_body)
        .send()
        .await
        .unwrap();
    assert_eq!(
        forbidden.status(),
        reqwest::StatusCode::FORBIDDEN,
        "非法 Origin 必须被拒"
    );

    // 合法 Origin → 非 403（放行进入协议处理）。
    let allowed = reqwest::Client::new()
        .post(&uri)
        .header("origin", "http://127.0.0.1:9")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .json(&init_body)
        .send()
        .await
        .unwrap();
    assert_ne!(
        allowed.status(),
        reqwest::StatusCode::FORBIDDEN,
        "白名单内 Origin 不应被 Origin 校验拒绝"
    );

    server.abort();
}
