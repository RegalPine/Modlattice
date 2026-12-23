//! 真实 stdio 帧级验证：spawn 本 crate 的 `modlattice-local mcp-stdio` 二进制子进程，
//! 走完整宿主装配（`LocalAssemblyConfig` + `McpGateway`）。
//!
//! 与 `modlattice-mcp/tests/stdio_process_flow.rs` 的分工：那边用最小 stub registry
//! 验证协议帧与受理分支的接线；这里验证**真实工具面**——`modlattice-mcp` 不得反向依赖
//! `modlattice-local`，故全量装配的帧级证据只能落在 local 侧。
//!
//! 覆盖计划 §1.5 的帧：
//! 1. `tools/list` → 恰好 33 个工具（30 同步 + 3 受理元工具）；
//! 2. `tools/call` → `model.adapter.catalogue`（同步路径，证明真实 stdio 可达桶 1）；
//! 3. `tools/call` → `execution.accept`（受理路径，证明两条分支同走一条 stdin/stdout）。
//!
//! 委托经 `modlattice-local delegate` 子命令签发（§8.2 可信侧通道，缺省即
//! agent=本地稳定 mcp_agent_id / scope=`*` / R1），与本测试的 stdio 子进程共享数据目录。
//!
//! execution.* 受理语义的落库取证在 `mcp_admission_inert.rs`（RISK-LEDGER R-17 看守）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/mcp_stdio.rs"]
mod mcp_stdio;

use mcp_stdio::{Session, issue_delegation, temp_dir};

#[test]
fn real_stdio_lists_full_tool_surface_and_calls_both_branches() {
    let dir = temp_dir("surface");
    issue_delegation(&dir);
    let mut session = Session::spawn(&dir);

    // 1. initialize + 2. initialized 通知
    session.handshake();

    // 3. tools/list — 真实装配的完整工具面
    let names = session.tool_names(2);
    assert_eq!(
        names.len(),
        33,
        "真实工具面应为 30 同步 + 3 受理元工具：{names:?}"
    );
    for required in [
        "model.adapter.catalogue",
        "requirement.source.import",
        "prototype.discover",
        "engineering.plan",
        "execution.accept",
        "execution.status",
        "execution.cancel",
    ] {
        assert!(
            names.iter().any(|n| n == required),
            "tools/list 缺 {required}：{names:?}"
        );
    }

    // 4. tools/call（同步分支）→ model.adapter.catalogue：证明真实 stdio 可达桶 1。
    let catalogue = session.call_tool(3, "model.adapter.catalogue", "{}");
    assert_eq!(
        catalogue["result"]["isError"].as_bool(),
        Some(false),
        "R0 同步工具在真实 stdio 上不应报错：{catalogue}"
    );
    let cat = &catalogue["result"]["structuredContent"];
    assert!(
        cat["adapterCount"].as_u64().unwrap_or(0) >= 3,
        "真实 stdio 应取到适配器目录：{catalogue}"
    );

    // 5. tools/call（受理分支）→ execution.accept：两条分支共用同一条 stdin/stdout。
    //    特征化 RISK-LEDGER R-17：受理期不做 §8.2 授权（无 Delegation 也照样 ACCEPTED），
    //    执行期当前无 worker 消费者，故风险惰性。此处刻意不带任何委托上下文参数。
    let accepted = session.call_tool(
        4,
        "execution.accept",
        r#"{"capability_id":"generation.run","capability_version":"1.0.0","input":{"n":1}}"#,
    );
    let sc = &accepted["result"]["structuredContent"];
    assert_eq!(
        sc["status"], "ACCEPTED",
        "execution.accept 应返回 ACCEPTED（受理期无授权门）：{accepted}"
    );
    let execution_id = sc["execution_id"].as_str().unwrap_or("").to_string();
    assert!(!execution_id.is_empty(), "受理回执必须带 execution_id");

    // 6. tools/call（受理分支）→ execution.cancel：终止态可回读。
    let cancelled = session.call_tool(
        5,
        "execution.cancel",
        &format!(r#"{{"execution_id":"{execution_id}"}}"#),
    );
    let cancel_sc = &cancelled["result"]["structuredContent"];
    assert!(
        matches!(
            cancel_sc["status"].as_str(),
            Some("CANCELLED") | Some("REJECTED")
        ),
        "cancel 后应为终止态：{cancelled}"
    );

    drop(session);
    let _ = std::fs::remove_dir_all(&dir);
}
