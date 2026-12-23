//! §8.2 委托签发通道端到端：MCP（受委托主体）经宿主可信委托贯通 `requirement.source.import`。
//!
//! 复刻 `modlattice-mcp` 网关同步分支实际驱动的执行链（同一 `CapabilityExecutionService`
//! 注入 `StoreDelegationResolver`，同一稳定 agent 身份），验证三态：
//!
//! 1. **无委托**：以 `ActorType::McpClient` 调用 → 被 §8.2 拒（缺 Delegation）。
//! 2. **签发委托**（宿主可信侧写 `delegations` 表，scope=`*`、ceiling=R1）→ 同一调用
//!    **不再报 §8.2**、成功落库（`sourceModelId` 回读）。
//! 3. **撤销委托**后 → 恢复被 §8.2 拒。
//!
//! 关键不变量：委托只来自可信存储按 `context.actor_id` 解析，客户端无任何参数路径注入。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_kernel::{ActorId, ActorType, CorrelationId, Timestamp, WorkspaceId};
use modlattice_local::assembly::{LocalAssemblyConfig, LocalInstance};
use modlattice_repository::DelegationRecord;

/// 唯一临时数据目录（序号 + PID，避免并行互踩 WAL）。
fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!(
        "modlattice-mcp-delegation-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

/// 以本地稳定 agent 身份构造一条 ACTIVE 委托记录（scope=`*`、R1、远未来过期）。
fn delegation_for(agent: &ActorId, id: &str) -> DelegationRecord {
    DelegationRecord {
        delegation_id: id.to_string(),
        principal_id: agent.to_text(),
        agent_id: agent.to_text(),
        project_scope: None,
        capability_scope: "[\"*\"]".to_string(),
        resource_scope: "[\"*\"]".to_string(),
        risk_limit: "R1".to_string(),
        expires_at: "2100-01-01T00:00:00.000000Z".to_string(),
        revocation_status: "ACTIVE".to_string(),
        created_at: Timestamp::now_utc().to_canonical_text(),
    }
}

/// 一次 `requirement.source.import` 调用（MCP 受委托主体身份 + 合法输入 + 稳定幂等键）。
///
/// 返回：`Ok(输出 JSON 文本)` 表示执行抵达 handler 并成功；`Err(诊断文本)` 表示被拒
/// 或失败（§8.2 拒绝以 `result.error` 回传，非 `service.execute` 的 Err）。
fn call_import(
    service: &modlattice_application::CapabilityExecutionService,
    agent: ActorId,
    key: &str,
) -> Result<String, String> {
    let context = ExecutionContextLike::build(agent);
    let result = service
        .execute(
            &context,
            "requirement.source.import",
            "1.0.0",
            serde_json::json!({ "sourceKind": "PLAIN_TEXT", "text": "系统应当支持用户登录" }),
            Some(key.to_string()),
        )
        .map_err(|err| format!("{err}"))?;
    // 授权/执行失败统一落在 result.error（status=Rejected/Failed），而非 service 的 Err。
    if let Some(error) = result.error.as_ref() {
        return Err(format!("{error}"));
    }
    Ok(serde_json::to_string(&result.output).unwrap_or_default())
}

/// 组装 MCP 执行上下文（`actor_type` 钉死 `McpClient`，与网关 [`McpIdentityResolver`] 同构）。
struct ExecutionContextLike;

impl ExecutionContextLike {
    fn build(agent: ActorId) -> modlattice_kernel::ExecutionContext {
        modlattice_kernel::ExecutionContext::builder()
            .execution_id(modlattice_kernel::ExecutionId::generate())
            .actor_id(agent)
            .actor_type(ActorType::McpClient)
            .workspace_id(WorkspaceId::generate())
            .correlation_id(CorrelationId::generate())
            .trace_context(modlattice_kernel::TraceContext::random())
            .timestamp(Timestamp::now_utc())
            .build()
            .expect("MCP 上下文必填字段齐备")
    }
}

#[test]
fn mcp_delegation_channel_gates_requirement_source_import() {
    let dir = temp_dir("flow");
    let config = LocalAssemblyConfig {
        data_dir: dir.clone(),
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    };
    let instance = LocalInstance::assemble(&config).expect("本地装配应成功");
    let agent = instance.mcp_agent_id();
    let service = instance.mcp_execution_service();

    // 1. 无委托 → §8.2 拒。
    let before = call_import(&service, agent, "k-before").expect_err("无委托必被拒");
    assert!(
        before.contains("§8.2") || before.contains("Delegation"),
        "无委托应命中 §8.2，实得: {before}"
    );

    // 2. 宿主可信侧签发委托 → 同一调用不再报 §8.2，成功落库。
    let repo = instance.delegations();
    repo.create(&delegation_for(&agent, "dlg-e2e-1"))
        .expect("委托签发应落库");
    let output = call_import(&service, agent, "k-after")
        .unwrap_or_else(|err| panic!("携有效委托应通过 §8.2，实得: {err}"));
    assert!(
        output.contains("sourceModelId"),
        "import 应真实落库并回读 sourceModelId: {output}"
    );

    // 3. 撤销 → 恢复被 §8.2 拒。
    let revoked = repo.revoke("dlg-e2e-1").expect("撤销应命中");
    assert_eq!(revoked, 1, "应恰好撤销一条活动委托");
    let after = call_import(&service, agent, "k-revoked")
        .expect_err("撤销后应重新被拒（换新幂等键避开去重）");
    assert!(
        after.contains("§8.2") || after.contains("Delegation"),
        "撤销后应回到 §8.2，实得: {after}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// REST/CLI 未注入委托解析器时，受委托主体同样被拒（回归护栏：注入方才生效）。
#[test]
fn non_delegated_services_reject_mcp_client_too() {
    let dir = temp_dir("no-resolver");
    let config = LocalAssemblyConfig {
        data_dir: dir.clone(),
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    };
    let instance = LocalInstance::assemble(&config).expect("本地装配应成功");
    let agent = instance.mcp_agent_id();

    // 即便已签发委托，REST 形态的执行服务（未注入 resolver）也不会替 McpClient 贴委托。
    let repo = instance.delegations();
    repo.create(&delegation_for(&agent, "dlg-e2e-2")).unwrap();
    let rest_service =
        std::sync::Arc::new(modlattice_application::CapabilityExecutionService::new(
            std::sync::Arc::clone(instance.runtime_executor()),
        ));
    let text = call_import(&rest_service, agent, "k-rest")
        .expect_err("未注入 resolver 时 McpClient 仍应被 §8.2 拒");
    assert!(
        text.contains("§8.2") || text.contains("Delegation"),
        "未注入 resolver 应命中 §8.2，实得: {text}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
