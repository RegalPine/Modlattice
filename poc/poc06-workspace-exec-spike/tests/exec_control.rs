//! 执行控制与中断状态识别（ARCH-015 §12.2 第 6/7 项，§12.3 第 4/5 条，§5.5 任务中断）。

#![allow(clippy::unwrap_used)]

mod support;

use poc01_domain_core::error::ErrorCategory;
use poc03_repo_port::ExecutionStatus;
use poc06_workspace_exec_spike::exec::{ExecRequest, classify};
use poc06_workspace_exec_spike::run_with_cancel;
use std::time::Duration;
use support::TempWorkspace;
use tokio::sync::oneshot;

fn hog_request(ws: &TempWorkspace, args: &[&str], timeout_ms: u64) -> ExecRequest {
    let root = ws.open();
    let cwd = root.resolve(".").expect("工作区根自身必须可作为 cwd");
    assert_eq!(cwd.as_path(), root.as_path(), "cwd 必须是规范化后的根");
    let mut req =
        ExecRequest::new(TempWorkspace::hog(), cwd).timeout(Duration::from_millis(timeout_ms));
    for a in args {
        req = req.arg(*a);
    }
    req
}

#[tokio::test]
async fn successful_run_reports_exit_zero_and_captures_stdout() {
    let ws = TempWorkspace::new("exec-ok");
    let req = hog_request(&ws, &["limits"], 5_000);
    let out = run_with_cancel(&req, None).await.expect("执行应完成");
    assert_eq!(out.status, ExecutionStatus::Succeeded);
    assert_eq!(out.exit_code, Some(0));
    assert_eq!(out.signal, None);
    assert!(out.stdout.contains("LIMITS"), "stdout = {}", out.stdout);
    assert!(out.stderr.is_empty());
    assert!(out.pid.is_some());
    assert_eq!(out.states, vec!["RUNNING", "SUCCEEDED"]);
}

#[tokio::test]
async fn nonzero_exit_is_failed_and_keeps_stderr_for_diagnostics() {
    let ws = TempWorkspace::new("exec-fail");
    let req = hog_request(&ws, &["fail", "7"], 5_000);
    let out = run_with_cancel(&req, None).await.expect("执行应完成");
    assert_eq!(out.status, ExecutionStatus::Failed);
    assert_eq!(out.exit_code, Some(7));
    assert_eq!(out.stderr.trim(), "FAIL_WITH_STDERR");
}

#[tokio::test]
async fn wall_clock_timeout_is_reported_as_timed_out_and_process_dies() {
    let ws = TempWorkspace::new("exec-timeout");
    // 子进程要忙等 5s，超时设 300ms：必须返回 TIMED_OUT 而不是被拖到 5s。
    let req = hog_request(&ws, &["spin", "5000"], 300);
    let out = run_with_cancel(&req, None).await.expect("执行应完成");
    assert_eq!(out.status, ExecutionStatus::TimedOut);
    assert!(
        out.elapsed_ms < 2_000,
        "实际耗时 {}ms 远超超时",
        out.elapsed_ms
    );
    assert!(
        out.process_gone,
        "超时后必须确认内核层进程已消失，否则状态是假的"
    );
    assert_eq!(
        out.states,
        vec!["RUNNING", "TIMED_OUT"],
        "状态轨迹应可审计且不得重复"
    );
}

#[tokio::test]
async fn external_cancel_goes_through_cancel_requested_to_cancelled() {
    let ws = TempWorkspace::new("exec-cancel");
    // 子进程睡 30s（远超测试时长）；200ms 后外部发起取消。
    let req = hog_request(&ws, &["sleep", "30"], 20_000);
    let (tx, rx) = oneshot::channel();
    let waiter = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(200)).await;
        let _ = tx.send(());
    });
    let out = run_with_cancel(&req, Some(rx)).await.expect("执行应完成");
    waiter.await.expect("取消任务应完成");

    assert_eq!(out.status, ExecutionStatus::Cancelled);
    assert!(out.process_gone, "取消后进程必须真实消失");
    assert_eq!(
        out.states,
        vec!["RUNNING", "CANCEL_REQUESTED", "CANCELLED"],
        "取消必须经过 CANCEL_REQUESTED（ARCH-014 §8.1）"
    );
    assert!(out.elapsed_ms < 5_000, "取消响应过慢：{}ms", out.elapsed_ms);
}

#[tokio::test]
async fn dropping_the_cancel_sender_counts_as_cancel() {
    let ws = TempWorkspace::new("exec-cancel-drop");
    let req = hog_request(&ws, &["sleep", "30"], 20_000);
    let (tx, rx) = oneshot::channel::<()>();
    drop(tx); // 上层被取消/任务被撤，发送端随作用域消失。
    let out = run_with_cancel(&req, Some(rx)).await.expect("执行应完成");
    assert_eq!(out.status, ExecutionStatus::Cancelled);
    assert!(out.process_gone);
}

#[tokio::test]
async fn missing_program_is_an_execution_error_not_a_panic() {
    let ws = TempWorkspace::new("exec-nosuch");
    let root = ws.open();
    let cwd = root.resolve(".").expect("cwd");
    let req =
        ExecRequest::new("/nonexistent/poc06-hog-not-here", cwd).timeout(Duration::from_secs(1));
    let err = run_with_cancel(&req, None)
        .await
        .expect_err("不存在的程序必须报错");
    assert_eq!(err.category, ErrorCategory::Execution);
    assert_eq!(err.code, "WORKSPACE_SPAWN_FAILED");
}

#[test]
fn status_vocabulary_is_reused_not_invented() {
    // R-1 纪律：spike 只能产出 ARCH-014 §8.1 的 11 态字符串，不得出现自造状态。
    let legal: Vec<&str> = [
        ExecutionStatus::Accepted,
        ExecutionStatus::Pending,
        ExecutionStatus::Authorized,
        ExecutionStatus::Rejected,
        ExecutionStatus::Running,
        ExecutionStatus::CancelRequested,
        ExecutionStatus::Cancelled,
        ExecutionStatus::TimedOut,
        ExecutionStatus::NeedsRecovery,
        ExecutionStatus::Succeeded,
        ExecutionStatus::Failed,
    ]
    .iter()
    .map(|s| s.as_str())
    .collect();
    assert_eq!(legal.len(), 11, "执行状态必须恰为 11 态");

    for case in [
        (true, false, None, None),
        (false, true, None, None),
        (false, false, Some(0), None),
        (false, false, Some(2), None),
        (false, false, None, Some(25)),
        (false, false, None, Some(24)),
    ] {
        let got = classify(case.0, case.1, case.2, case.3);
        assert!(
            legal.contains(&got.as_str()),
            "非法状态 {} 出现在映射中",
            got.as_str()
        );
    }
    // 映射表本身可被阶段 3/5 契约测试直接引用。
    assert_eq!(classify(true, false, None, None), ExecutionStatus::TimedOut);
    assert_eq!(
        classify(false, true, None, None),
        ExecutionStatus::Cancelled
    );
    // SIGXCPU 属 CPU 配额耗尽，按超时类；SIGXFSZ 按失败但可被识别为资源超限。
    assert_eq!(
        classify(false, false, None, Some(24)),
        ExecutionStatus::TimedOut
    );
    assert_eq!(
        classify(false, false, None, Some(25)),
        ExecutionStatus::Failed
    );
    assert_eq!(
        classify(false, false, Some(0), None),
        ExecutionStatus::Succeeded
    );
}
