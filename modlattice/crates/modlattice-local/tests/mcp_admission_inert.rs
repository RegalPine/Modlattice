//! `execution.*` 受理语义的特征化测试（characterization test）。
//!
//! 本文件**不修复**任何缺口，只把当前语义钉成可执行的既有事实，供后续接线时对照。
//! 锁定的五条事实：
//! 1. MCP 路径调用 `execution.accept` → 返回 `ACCEPTED` 回执（真实 stdio 子进程 + 真实帧）；
//! 2. 落库记录 `actor_type = System`（**非** `McpClient`），而 `actor_id` 仍是真实的稳定 MCP 身份；
//! 3. 无 handler 被调用（`executions` 表按能力计数 +1、`handler_id` 为 `None`、无输出摘要、无终态）；
//! 4. `execution.status` 回读 → `ACCEPTED`（同一 execution_id）；
//! 5. `execution.cancel` → 终止态，且终止事实同样落库（`completed_at` 非空）。
//!
//! 另附两条取证：
//! - **同主体同时刻的路径不对称**（`sync_gate_but_admission_untouched`）：同一实例、同一
//!   agent、零委托记录下，同步能力被 §8.2 拒，而受理路径照样 `ACCEPTED`；
//! - **触发条件的反事实**（同上）：一旦有人调用 `Dispatcher::dispatch_next`（即 worker 消费者
//!   接线），该行将无经任何授权事实而从 `ACCEPTED` 直达 `AUTHORIZED→RUNNING`。
//!
//! ⚠️ **RISK-LEDGER R-17 看守**：worker 消费者接线时**必须**新增 accept 期授权断言
//!    （`Dispatcher::accept` 注入 `PolicyGate` + `AdmissionCommand.actor_type` 由协议层权威注入），
//!    否则本测试锁定的 `System` 标签即为 §8.2 的绕过路径——网关把真实 `McpClient` 身份交进来，
//!    落库却改写为 `System`，任何按 `actor_type` 判定「是否受委托主体」的下游一律看不见委托约束。
//!
//! 交叉引用：`mcp_tool_surface_flow.rs::bucket3_execution_accept_inert`（进程内受理三态）、
//! `mcp_stdio_surface_flow.rs`（真实 stdio 全工具面 + 受理帧）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/mcp_stdio.rs"]
mod mcp_stdio;

use mcp_stdio::{Session, temp_dir};
use modlattice_adapter_common::execution_bridge::AdmissionCommand;
use modlattice_capability::ExecutionStatus;
use modlattice_kernel::{ActorId, ActorType, CorrelationId, ExecutionId, Timestamp, WorkspaceId};
use modlattice_local::assembly::{LocalAssemblyConfig, LocalInstance};
use modlattice_local::data_dir::DataDirectory;
use modlattice_repository::{ExecutionRecord, ExecutionRepository, Page};
use modlattice_storage_sqlite::SqliteStore;

const CAPABILITY: &str = "generation.run";
const CAPABILITY_VERSION: &str = "1.0.0";

fn page() -> Page {
    Page::new(0, 50).expect("页参数在受控范围内")
}

/// 按身份回读落库行（`SqliteStore` 同时实现多个带 `get` 的端口，故显式消歧）。
fn row_of(store: &SqliteStore, id: ExecutionId) -> ExecutionRecord {
    ExecutionRepository::get(store, id)
        .expect("读库不应失败")
        .expect("回执必须对应一条落库记录")
}

fn accept_command(key: &str, actor: ActorId) -> AdmissionCommand {
    AdmissionCommand {
        capability_id: CAPABILITY.to_string(),
        capability_version: CAPABILITY_VERSION.to_string(),
        tenant: "local".to_string(),
        actor_id: actor.to_text(),
        workspace_id: WorkspaceId::generate().to_text(),
        correlation_id: CorrelationId::generate().to_text(),
        idempotency_key: Some(key.to_string()),
        input: serde_json::json!({ "n": 1 }),
    }
}

/// 真实 MCP stdio 路径受理的执行行，必须被独立数据库连接读成 `System` 标签的惰性记录。
#[test]
fn mcp_stdio_accept_row_is_tagged_system_and_never_executes() {
    let dir = temp_dir("inert-stdio");
    // 先落定跨进程稳定的 MCP agent 身份文件：子进程将复用同一身份（无委托签发）。
    let agent = DataDirectory::new(&dir).mcp_agent_id();
    // 独立连接：取证对象是**落库事实**，不是进程内句柄的内存视图。
    let store = SqliteStore::open(&dir).expect("读侧应能打开同一 SQLite 文件");

    assert_eq!(
        store
            .list_by_capability(CAPABILITY, page())
            .expect("受理前应可计数")
            .items
            .len(),
        0,
        "干净数据目录下不应已有该能力的执行行"
    );

    let mut session = Session::spawn(&dir);
    session.handshake();

    // 1. MCP 路径 accept → ACCEPTED（不带任何委托，受理期也不做 §8.2 判定）。
    let accepted = session.call_tool(
        3,
        "execution.accept",
        r#"{"capability_id":"generation.run","capability_version":"1.0.0","input":{"n":1}}"#,
    );
    let sc = &accepted["result"]["structuredContent"];
    assert_eq!(
        sc["status"], "ACCEPTED",
        "受理期无授权门，应直接 ACCEPTED：{accepted}"
    );
    let execution_id = sc["execution_id"].as_str().unwrap_or("").to_string();
    let id = ExecutionId::parse(&execution_id).expect("回执身份应可解析");

    // 2. 落库主体类型被改写为 System，而身份仍是真实 MCP 客户端。
    let record = row_of(&store, id);
    assert_eq!(
        record.actor_type,
        ActorType::System,
        "§8.2 缺口现状：受理路径硬编码 ActorType::System"
    );
    assert_ne!(
        record.actor_type,
        ActorType::McpClient,
        "落库类型不得是发起方真实类型（McpClient），否则 §8.2 已生效——该断言用于捕捉修复后的语义反转"
    );
    assert_eq!(
        record.actor_id, agent,
        "身份侧确实携带了 MCP 客户端，被改写的只有主体类型"
    );

    // 3. 无 handler 被调用：能力计数 +1、handler 空、无输出、无终态。
    let after = store
        .list_by_capability(CAPABILITY, page())
        .expect("受理后可计数");
    assert_eq!(after.items.len(), 1, "受理应且只应新增一行");
    assert_eq!(record.handler_id, None, "受理期不得绑定任何 handler");
    assert_eq!(record.output_digest, None, "受理期没有产出任何输出摘要");
    assert_eq!(record.completed_at, None, "受理记录未结束");
    assert_eq!(record.status, ExecutionStatus::Accepted);
    assert!(!record.status.is_terminal(), "受理即终态将是行为反转");
    assert!(
        store
            .list_unfinished(page())
            .expect("未完成清单应可回读")
            .items
            .iter()
            .any(|row| row.execution_id == id),
        "该行必须停在未完成队列里（无消费者推进）"
    );
    assert!(
        record.tenant_id.is_some(),
        "受理入口的租户归属必须权威落库（§十一 A3）"
    );

    // 4. status 回读同一事实。
    let status = session.call_tool(
        4,
        "execution.status",
        &format!(r#"{{"execution_id":"{execution_id}"}}"#),
    );
    let status_sc = &status["result"]["structuredContent"];
    assert_eq!(status_sc["execution_id"], execution_id.as_str());
    assert_eq!(
        status_sc["status"], "ACCEPTED",
        "status 应回读同一执行：{status}"
    );

    // 5. cancel → 终止态，且终止事实同样落库。
    let cancelled = session.call_tool(
        5,
        "execution.cancel",
        &format!(r#"{{"execution_id":"{execution_id}"}}"#),
    );
    let cancel_status = cancelled["result"]["structuredContent"]["status"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(
        matches!(cancel_status.as_str(), "CANCELLED" | "REJECTED"),
        "cancel 后应为终止态：{cancelled}"
    );
    let terminal = row_of(&store, id);
    assert!(
        terminal.status.is_terminal(),
        "协议层报终止而库里不是终止：{:?}",
        terminal.status
    );
    assert_eq!(
        terminal.status.as_str(),
        cancel_status.as_str(),
        "回执与落库必须是同一事实"
    );
    assert!(terminal.completed_at.is_some(), "终态必须带 completed_at");
    assert_eq!(
        terminal.actor_type,
        ActorType::System,
        "终止也不改变被改写的主体类型"
    );

    drop(session);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 同一宿主实例、同一 agent、零委托：同步路径受 §8.2 约束，受理路径不受；
/// 且受理行的惰性只取决于「有没有人消费队列」。
#[test]
fn sync_gate_is_enforced_while_admission_is_untouched_until_a_consumer_arrives() {
    let dir = temp_dir("inert-inproc");
    let instance = LocalInstance::assemble(&LocalAssemblyConfig {
        data_dir: dir.clone(),
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    })
    .expect("本地装配应成功");
    let agent = instance.mcp_agent_id();
    let store = SqliteStore::open(&dir).expect("读侧应能打开同一 SQLite 文件");

    // 前置：该 agent 名下确实零委托记录（否则下面的对照不成立）。
    let delegations = instance
        .delegations()
        .list_for_agent(&agent.to_text(), page())
        .expect("委托清单应可回读");
    assert!(
        delegations.items.is_empty(),
        "本测试的前提是无委托签发，实得 {} 条",
        delegations.items.len()
    );

    // A. 同步路径：受委托主体（McpClient）缺委托 → §8.2 拒。
    let context = modlattice_kernel::ExecutionContext::builder()
        .execution_id(ExecutionId::generate())
        .actor_id(agent)
        .actor_type(ActorType::McpClient)
        .workspace_id(WorkspaceId::generate())
        .correlation_id(CorrelationId::generate())
        .trace_context(modlattice_kernel::TraceContext::random())
        .timestamp(Timestamp::now_utc())
        .build()
        .expect("MCP 上下文必填字段齐备");
    let sync = instance
        .mcp_execution_service()
        .execute(
            &context,
            "requirement.source.import",
            "1.0.0",
            serde_json::json!({ "sourceKind": "PLAIN_TEXT", "text": "系统应当支持用户登录" }),
            Some("inert-sync-gate".to_string()),
        )
        .expect("服务层不应吞掉授权结论");
    let denied = sync
        .error
        .as_ref()
        .expect("无委托的 McpClient 走同步路径必须被 §8.2 拒（error 非空）");
    let diagnostic = format!("{denied}");
    assert!(
        diagnostic.contains("§8.2") || diagnostic.contains("Delegation"),
        "同步路径的拒绝应命中 §8.2 委托缺失，实得: {diagnostic}"
    );

    // B. 受理路径：同一主体、同一时刻、同一零委托库 → 照样 ACCEPTED。
    let receipt = instance
        .admission()
        .accept(&accept_command("inert-accept", agent))
        .expect("受理期不做 §8.2，故无委托也应受理");
    assert_eq!(receipt.status, "ACCEPTED");
    let id = ExecutionId::parse(&receipt.execution_id).expect("回执身份应可解析");

    // C. 现状惰性：任务只是躺在持久队列里，没有任何消费者。
    let row = row_of(&store, id);
    assert_eq!(row.actor_type, ActorType::System);
    assert_eq!(row.handler_id, None, "受理期未绑定 handler");
    assert_eq!(row.status, ExecutionStatus::Accepted);
    let queued = instance.dispatcher().pending().expect("队列应可回读");
    assert_eq!(
        queued.iter().filter(|task| task.execution_id == id).count(),
        1,
        "受理后应恰有一条排队任务（无人消费即不推进）"
    );

    // D. 反事实（R-17 的触发条件）：一旦 worker 消费者接线，同一行将不经任何授权事实
    //    推进到 AUTHORIZED→RUNNING。此处显式扮演那个消费者，证明「授权」步骤与 §8.2 无关。
    let dispatched = instance
        .dispatcher()
        .dispatch_next()
        .expect("派发一步不应失败")
        .expect("队列里有任务就必须领到");
    assert_eq!(dispatched.execution_id, id);
    assert_eq!(
        dispatched.reached,
        ExecutionStatus::Running,
        "派发链的终点状态由 Dispatcher 自定，与委托无关"
    );
    let advanced = row_of(&store, id);
    assert_eq!(
        advanced.status,
        ExecutionStatus::Running,
        "反事实成立：零委托也照样进入 RUNNING"
    );
    assert_eq!(
        advanced.actor_type,
        ActorType::System,
        "推进过程不会补写真实主体类型（这正是 §8.2 无法按类型介入的原因）"
    );
    assert!(
        instance
            .delegations()
            .list_for_agent(&agent.to_text(), page())
            .expect("委托清单应可回读")
            .items
            .is_empty(),
        "推进到 RUNNING 时委托表仍为空——授权步骤没有任何 §8.2 依据"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
