//! B08 §7：真实 MCP 子进程经 stdio 完成 initialize／tools／call，与 REST／CLI 回读同一事实。
//!
//! 本测试以「spawn-self」方式启动自身为子进程：子进程在真实 stdin/stdout 管道上
//! 运行 [`modlattice_mcp::protocol::transport::run_stdio`]（rmcp 承载的 stdio 服务，
//! 非手写 JSON-RPC），父进程充当 MCP 客户端按行发送换行分隔的 JSON-RPC，回读并断言：
//! - initialize 完成握手；
//! - tools/list 列出宿主注入的异步受理元工具（execution.accept／status／cancel）；
//! - tools/call execution.accept 返回 202 语义的 ACCEPTED 回执；
//! - tools/call execution.status 回读同一条执行的真实状态。
//!
//! 异步受理入口是与 REST／CLI **共享的中立契约** [`ExecutionAdmission`]；此处以进程内
//! 桩实现注入（MCP 适配器不得依赖 runtime，见架构禁令），验证的是传输与协议接线本身。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use modlattice_adapter_common::execution_bridge::{
    AdmissionCommand, AdmissionError, AdmissionErrorKind, AdmissionStatus, ExecutionAdmission,
    Receipt,
};
use modlattice_capability::{
    Availability, CapabilityDescriptor, CapabilityExecutionRequest, CapabilityExecutionResult,
    CapabilityExecutor, CapabilityId, CapabilityResult, CapabilityStatus, CapabilityVersion,
    ExecutionMode, HandlerId, RiskLevel, SideEffect,
};
use modlattice_kernel::{EntityId, ExecutionContext, ExecutionId, Timestamp};
use modlattice_mcp::protocol::transport::run_stdio;
use modlattice_mcp::{McpGateway, McpIdentityResolver, ToolRegistry};

/// 子进程识别变量：置位后本测试二进制充当 stdio MCP 服务器。
const CHILD_ENV: &str = "MLT_MCP_STDIO_CHILD";
/// 子进程需被 libtest 精确选中的测试名。
const CHILD_TEST: &str = "stdio_child_server_entry";

/// 进程内桩受理入口：保存执行状态，验证 accept→ACCEPTED、status 回读、cancel 迁移。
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
        // 本替身只证 stdio 进程链路（受理→回读→取消同一内存表），
        // 作用域语义由 storage／local 侧用例证明，故这里不参与判定。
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

/// 同步回显执行器：把网关透传的幂等键写进输出，让父进程跨进程断言 §9.1 修复。
///
/// 只验“网关把键透传到执行器”这一接线事实；§9.1 本体（无键拒绝/同键复用）
/// 属 [`modlattice_capability`] 侧职责，已由该 crate 用例覆盖。
struct SyncEchoExecutor;

impl CapabilityExecutor for SyncEchoExecutor {
    fn execute(
        &self,
        _context: &ExecutionContext,
        request: &CapabilityExecutionRequest,
    ) -> CapabilityResult<CapabilityExecutionResult> {
        let output = serde_json::json!({
            "observed_key": request.idempotency_key.clone(),
        });
        Ok(CapabilityExecutionResult::succeeded(
            ExecutionId::new(EntityId::now_v7()),
            request.capability_id.clone(),
            request.capability_version,
            output,
        ))
    }
}

/// 构造一条同步能力描述符（工具名 = capability_id），供同步 call_tool 路径解析。
fn sync_descriptor(id: &str) -> CapabilityDescriptor {
    let capability_id = CapabilityId::parse(id).unwrap();
    CapabilityDescriptor {
        capability_id: capability_id.clone(),
        name: format!("Sync {id}"),
        description: "同步幂等键透传回归专用".to_string(),
        domain: capability_id.namespace().to_string(),
        version: CapabilityVersion::new(1, 0, 0),
        input_schema: serde_json::json!({ "type": "object" }),
        output_schema: serde_json::json!({ "type": "object" }),
        required_permissions: vec![],
        side_effects: vec![SideEffect::ReadOnly.as_str().to_string()],
        execution_mode: ExecutionMode::Synchronous,
        risk_level: RiskLevel::R0,
        status: CapabilityStatus::Active,
        availability: Availability {
            discoverable: true,
            executable: true,
            recommended: true,
            requires_explicit_grant: false,
            blocked_reason: None,
        },
        handler_id: HandlerId::parse("sync.echo.v1").unwrap(),
        registered_at: Some(Timestamp::now_utc()),
    }
}

fn build_gateway() -> McpGateway {
    McpGateway::new(
        Arc::new(ToolRegistry::from_descriptors(vec![sync_descriptor(
            "sync.echo",
        )])),
        Arc::new(modlattice_application::CapabilityExecutionService::new(
            Arc::new(SyncEchoExecutor),
        )),
        McpIdentityResolver::new(),
    )
    .with_admission(Arc::new(StubAdmission::default()))
}

/// 子进程入口：作为 libtest 选中的测试运行；仅当环境标记存在时才真正服务。
///
/// 正常测试套件运行时环境未置位，本函数直接返回（no-op），不产生副作用。
#[test]
fn stdio_child_server_entry() {
    if std::env::var(CHILD_ENV).is_err() {
        return;
    }
    let runtime = tokio::runtime::Runtime::new().unwrap();
    // 真实 stdio 服务：绑定进程 stdin/stdout，直到 EOF 关闭。
    let _ = runtime.block_on(run_stdio(build_gateway()));
}

/// 从子进程 stdout 读取下一行 JSON-RPC（跳过 libtest 横幅等非 JSON 噪声）。
fn read_json_line(reader: &mut BufReader<std::process::ChildStdout>) -> serde_json::Value {
    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line).unwrap();
        assert_ne!(read, 0, "子进程在返回预期响应前提前关闭了 stdout");
        let trimmed = line.trim();
        if trimmed.is_empty() || !trimmed.starts_with('{') {
            continue;
        }
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) {
            return value;
        }
    }
}

#[test]
fn stdio_subprocess_initialize_tools_and_call_share_admission() {
    let exe = std::env::current_exe().unwrap();
    let mut child = Command::new(&exe)
        .arg("--exact")
        .arg(CHILD_TEST)
        .env(CHILD_ENV, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("应能 spawn MCP stdio 子进程");

    let stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut writer = stdin;
    let mut reader = BufReader::new(stdout);

    let mut send = |payload: &str| {
        writer.write_all(payload.as_bytes()).unwrap();
        writer.write_all(b"\n").unwrap();
        writer.flush().unwrap();
    };

    // 1. initialize
    send(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"probe","version":"0"}}}"#,
    );
    let init = read_json_line(&mut reader);
    assert_eq!(init["id"], 1, "initialize 应回显请求 id");
    assert!(
        init["result"]["protocolVersion"].is_string(),
        "initialize 应协商协议版本: {init}"
    );

    // 2. initialized 通知
    send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);

    // 3. tools/list — 应含异步受理元工具
    send(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
    let tools = read_json_line(&mut reader);
    assert_eq!(tools["id"], 2);
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert!(
        names.contains(&"execution.accept"),
        "tools/list 缺 execution.accept: {names:?}"
    );
    assert!(
        names.contains(&"execution.status"),
        "tools/list 缺 execution.status"
    );
    assert!(
        names.contains(&"execution.cancel"),
        "tools/list 缺 execution.cancel"
    );
    // 本测试的子进程只提供最小 stub registry（sync.echo + 3 受理元工具）；
    // 全 33 工具面的帧级验证在 modlattice-local/tests/mcp_stdio_surface_flow.rs
    // 直接 spawn 真实 `modlattice-local mcp-stdio` 完成（mcp 不得反向依赖 local）。
    assert_eq!(
        names.len(),
        4,
        "stub registry 应只挂 1 同步 + 3 受理工具：{names:?}"
    );

    // 4. tools/call execution.accept → ACCEPTED 回执
    send(
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"execution.accept","arguments":{"capability_id":"generation.run","capability_version":"1.0.0","input":{"n":1}}}}"#,
    );
    let accepted = read_json_line(&mut reader);
    assert_eq!(accepted["id"], 3);
    let sc = &accepted["result"]["structuredContent"];
    assert_eq!(
        sc["status"], "ACCEPTED",
        "accept 应返回 ACCEPTED: {accepted}"
    );
    let execution_id = sc["execution_id"].as_str().unwrap().to_string();
    assert!(!execution_id.is_empty());

    // 5. tools/call execution.status → 回读同一事实
    let status_call = format!(
        r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"execution.status","arguments":{{"execution_id":"{execution_id}"}}}}}}"#
    );
    send(&status_call);
    let status = read_json_line(&mut reader);
    assert_eq!(status["id"], 4);
    let status_sc = &status["result"]["structuredContent"];
    assert_eq!(status_sc["execution_id"], execution_id.as_str());
    assert_eq!(
        status_sc["status"], "ACCEPTED",
        "status 应回读同一执行: {status}"
    );

    // 6. tools/call sync.echo → 同步分支帧同样走真实 stdin/stdout（与受理分支同一连接）
    send(
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"sync.echo","arguments":{"message":"surface"}}}"#,
    );
    let echoed = read_json_line(&mut reader);
    assert_eq!(echoed["id"], 5);
    assert_ne!(
        echoed["result"]["isError"].as_bool(),
        Some(true),
        "同步工具帧不应报错：{echoed}"
    );

    // 关闭 stdin → 子进程 EOF 正常退出。
    drop(writer);
    let _ = child.wait();
}

/// §9.1 回归：同步 `call_tool` 必须透传幂等键（而非恒 `None`）。
///
/// 覆盖三条取键通道，断言网关把非空键递到执行器：
/// 1. `params._meta.idempotency_key` → 原样透传；
/// 2. 顶层保留参数 `idempotency_key` → 读取并透传；
/// 3. 二者皆无 → 一次性 `mcp-` 兜底键（不再被 §9.1 拒）。
#[test]
fn stdio_subprocess_sync_call_propagates_idempotency_key() {
    let exe = std::env::current_exe().unwrap();
    let mut child = Command::new(&exe)
        .arg("--exact")
        .arg(CHILD_TEST)
        .env(CHILD_ENV, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("应能 spawn MCP stdio 子进程");

    let stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut writer = stdin;
    let mut reader = BufReader::new(stdout);

    let mut send = |payload: &str| {
        writer.write_all(payload.as_bytes()).unwrap();
        writer.write_all(b"\n").unwrap();
        writer.flush().unwrap();
    };

    // initialize 握手 + initialized 通知。
    send(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"probe","version":"0"}}}"#,
    );
    let init = read_json_line(&mut reader);
    assert_eq!(init["id"], 1);
    send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);

    // 1. `_meta.idempotency_key` 原样透传。
    send(
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"sync.echo","_meta":{"idempotency_key":"K-meta"},"arguments":{"x":1}}}"#,
    );
    let with_meta = read_json_line(&mut reader);
    assert_eq!(with_meta["id"], 5);
    assert!(
        with_meta["result"]["isError"].as_bool() != Some(true),
        "带键调用不应报错: {with_meta}"
    );
    assert_eq!(
        with_meta["result"]["structuredContent"]["observed_key"], "K-meta",
        "_meta 键应原样透传到执行器: {with_meta}"
    );

    // 2. 顶层保留参数 `idempotency_key` 读取并透传。
    send(
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"sync.echo","arguments":{"x":1,"idempotency_key":"K-arg"}}}"#,
    );
    let with_arg = read_json_line(&mut reader);
    assert_eq!(with_arg["id"], 6);
    assert_eq!(
        with_arg["result"]["structuredContent"]["observed_key"], "K-arg",
        "保留参数键应被读取并透传: {with_arg}"
    );

    // 3. 无键 → 一次性 `mcp-` 兜底键，不再触发 §9.1 INVALID_ARGUMENT。
    send(
        r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"sync.echo","arguments":{"x":1}}}"#,
    );
    let fallback = read_json_line(&mut reader);
    assert_eq!(fallback["id"], 7);
    assert!(
        fallback["result"]["isError"].as_bool() != Some(true),
        "缺省键调用不应被 §9.1 拒: {fallback}"
    );
    let observed = fallback["result"]["structuredContent"]["observed_key"]
        .as_str()
        .unwrap_or_default();
    assert!(
        observed.starts_with("mcp-"),
        "无键应落一次性兜底键: {observed}"
    );

    drop(writer);
    let _ = child.wait();
}
