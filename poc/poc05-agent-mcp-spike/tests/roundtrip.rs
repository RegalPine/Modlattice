//! 进程内 MCP 调用往返证据（ARCH-015 §11.2「最小 Tool + 输入 Schema + 调用往返」）。
//!
//! 结论属性：预研 spike。仅用 `tokio::io::duplex` 打通 client↔server，
//! **不建 MCP Server 产品件**（阶段 3），不接 HTTP/stdio 传输。
#![allow(clippy::unwrap_used)]

use poc05_agent_mcp_spike::{
    CapabilityPort, StubCapabilityPort, capability,
    edge::{McpEdge, ModelRefParams},
};
use rmcp::{
    ClientHandler, ServiceExt,
    model::{CallToolRequestParams, ClientConfig},
};
use schemars::schema_for;

/// 最小客户端：只用 SDK 默认握手配置，不引入产品件。
#[derive(Debug, Clone, Default)]
struct SpikeClient;

impl ClientHandler for SpikeClient {
    fn get_info(&self) -> ClientConfig {
        ClientConfig::default()
    }
}

/// 启动一次进程内往返，返回客户端句柄与服务端 JoinHandle。
async fn connect() -> (
    rmcp::service::RunningService<rmcp::RoleClient, SpikeClient>,
    tokio::task::JoinHandle<()>,
) {
    let (server_io, client_io) = tokio::io::duplex(64 * 1024);
    let server = tokio::spawn(async move {
        let running = McpEdge::new(StubCapabilityPort::default())
            .serve(server_io)
            .await
            .expect("server serve");
        // 客户端关闭后 waiting() 返回，任务结束。
        let _ = running.waiting().await;
    });
    let client = SpikeClient
        .serve(client_io)
        .await
        .expect("client handshake");
    (client, server)
}

fn text_of(result: &rmcp::model::CallToolResult) -> String {
    result
        .content
        .first()
        .and_then(|c| c.as_text())
        .map(|t| t.text.to_string())
        .expect("期望文本内容")
}

#[tokio::test]
async fn tools_list_roundtrip_matches_domain_projection() {
    let (client, server) = connect().await;
    let remote = client.list_all_tools().await.expect("tools/list");
    let mut remote_names: Vec<String> = remote.iter().map(|t| t.name.to_string()).collect();
    remote_names.sort();

    let edge = McpEdge::new(StubCapabilityPort::default());
    let mut local: Vec<String> = edge.exported_tools().into_iter().map(|s| s.name).collect();
    local.sort();

    assert_eq!(local, vec!["model.content_hash", "model.list"]);
    assert_eq!(
        remote_names, local,
        "SDK 线上声明与领域投影必须一致（单向映射无丢失）"
    );
    drop(client);
    server.await.expect("server task");
}

#[tokio::test]
async fn call_tool_returns_the_same_value_as_direct_domain_invocation() {
    let (client, server) = connect().await;
    let args = serde_json::json!({ "name": "taskflow-project" })
        .as_object()
        .unwrap()
        .clone();
    let result = client
        .call_tool(CallToolRequestParams::new("model.content_hash").with_arguments(args))
        .await
        .expect("tools/call 应成功");
    assert_ne!(result.is_error, Some(true), "工具调用被标记为错误");

    let via_mcp = text_of(&result);
    // 同一能力的直接领域调用，用于证明 MCP 往返不改变领域结果。
    let port = StubCapabilityPort::default();
    let direct = port
        .invoke(
            capability::MODEL_CONTENT_HASH,
            serde_json::json!({ "name": "taskflow-project" }),
        )
        .unwrap();

    assert_eq!(via_mcp, direct, "MCP 往返必须原样返回领域结果");
    assert_eq!(via_mcp.len(), 64, "内容摘要应为 SHA-256 十六进制");
    drop(client);
    server.await.expect("server task");
}

#[tokio::test]
async fn domain_not_found_surfaces_as_protocol_error_keeping_domain_code() {
    let (client, server) = connect().await;
    let args = serde_json::json!({ "name": "no-such-model" })
        .as_object()
        .unwrap()
        .clone();
    let err = client
        .call_tool(CallToolRequestParams::new("model.content_hash").with_arguments(args))
        .await
        .expect_err("未注册模型必须失败");
    let dbg = format!("{err:?}");
    // 领域错误码与分类必须可从协议错误中追溯回来（不降级为不透明 internal error）。
    assert!(
        dbg.contains("MODEL_NOT_REGISTERED"),
        "丢失领域错误码: {dbg}"
    );
    assert!(dbg.contains("NOT_FOUND"), "丢失领域分类: {dbg}");
    drop(client);
    server.await.expect("server task");
}

#[tokio::test]
async fn schema_is_generated_from_domain_param_type_in_one_direction() {
    // 映射方向证据：Schema 由领域参数类型 `ModelRefParams` 派生（schemars），
    // 且 `name` 为必填；工具声明里的 inputSchema 必须与之等价。
    let schema = serde_json::to_value(schema_for!(ModelRefParams)).unwrap();
    let edge = McpEdge::new(StubCapabilityPort::default());
    let spec = edge
        .exported_tools()
        .into_iter()
        .find(|s| s.name == "model.content_hash")
        .unwrap();

    assert_eq!(spec.input_schema["type"], "object");
    let required = spec.input_schema["required"].as_array().unwrap();
    assert_eq!(required.len(), 1, "未提供 Schema 时应仅含领域声明的必填项");
    assert_eq!(required[0], "name");
    assert_eq!(
        spec.input_schema["properties"]["name"]["type"], "string",
        "参数类型应经 schemars 落到 JSON Schema"
    );
    assert!(
        schema["properties"]["name"].is_object(),
        "领域类型本身应可独立派生 Schema"
    );
}
