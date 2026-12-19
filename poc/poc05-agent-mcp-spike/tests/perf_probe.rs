//! 进程内 MCP 往返粗测（预研 spike，**默认忽略**）。
//!
//! 运行：`cargo test -p poc05-agent-mcp-spike --release -- --ignored --nocapture`
//! 数值只用于「相对参考」，不构成 SLA（阶段 0 纪律，见报告 §6 已知限制）。
#![allow(clippy::unwrap_used)]

use poc05_agent_mcp_spike::{
    CapabilityPort, StubCapabilityPort,
    edge::{McpEdge, ModelRefParams},
};
use rmcp::{
    ClientHandler, ServiceExt,
    model::{CallToolRequestParams, ClientConfig},
};

#[derive(Debug, Clone, Default)]
struct SpikeClient;

impl ClientHandler for SpikeClient {
    fn get_info(&self) -> ClientConfig {
        ClientConfig::default()
    }
}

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
        let _ = running.waiting().await;
    });
    let client = SpikeClient
        .serve(client_io)
        .await
        .expect("client handshake");
    (client, server)
}

/// 粗测 1：`tools/call` 进程内往返均值延迟（含 JSON 帧编解码 + 领域调用）。
#[tokio::test]
#[ignore = "预研粗测：不进 CI 门禁，仅取候选间相对参考"]
async fn in_process_call_roundtrip_probe() {
    const N: u128 = 500;
    let (client, server) = connect().await;
    let args = serde_json::json!({ "name": "taskflow-project" })
        .as_object()
        .unwrap()
        .clone();

    // 预热一次，排除首次握路与惰性初始化的影响。
    client
        .call_tool(CallToolRequestParams::new("model.content_hash").with_arguments(args.clone()))
        .await
        .unwrap();

    let started = std::time::Instant::now();
    let mut hits = 0usize;
    for _ in 0..N {
        let result = client
            .call_tool(
                CallToolRequestParams::new("model.content_hash").with_arguments(args.clone()),
            )
            .await
            .unwrap();
        if result.content.len() == 1 {
            hits += 1;
        }
    }
    let micros = started.elapsed().as_micros();
    println!(
        "tools/call 往返：N={N} 总={}µs 均值={}µs 成功响应={hits}",
        micros,
        micros / N
    );
    assert_eq!(hits, N as usize);

    drop(client);
    server.await.unwrap();
}

/// 粗测 2：`tools/list` 与静态 `exported_tools()` 投影的成本差（SDK 元数据导出开销参考）。
#[tokio::test]
#[ignore = "预研粗测：不进 CI 门禁，仅取候选间相对参考"]
async fn list_tools_probe() {
    const N: u128 = 200;
    let (client, server) = connect().await;

    let started = std::time::Instant::now();
    let mut names = 0usize;
    for _ in 0..N {
        names += client.list_all_tools().await.unwrap().len();
    }
    let via_protocol = started.elapsed().as_micros();

    let started = std::time::Instant::now();
    let port = StubCapabilityPort::default();
    let mut local = 0usize;
    for _ in 0..N {
        let edge = McpEdge::new(StubCapabilityPort::default());
        local += edge
            .exported_tools()
            .iter()
            .filter(|spec| port.capabilities().iter().any(|c| *c == spec.name))
            .count();
    }
    let in_process = started.elapsed().as_micros();

    println!(
        "tools/list：协议往返 N={N} 总={}µs 均值={}µs；本地投影 总={}µs 均值={}µs",
        via_protocol,
        via_protocol / N,
        in_process,
        in_process / N
    );
    assert_eq!(names, (2 * N) as usize);
    assert_eq!(local, (2 * N) as usize);
    // Schema 派生自领域类型的方向证据（非性能断言）。
    let _ = schemars::schema_for!(ModelRefParams);

    drop(client);
    server.await.unwrap();
}
