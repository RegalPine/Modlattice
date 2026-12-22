//! 规范来源：MLT-PLAN-FV-001 §7 FVP4-04/07 前置（C2「追加不漂移」的机器证明）。
//!
//! 同一夹具分别走既有 `run_approved` 与新增 `run_approved_capturing`，断言执行事实
//! （exit / timed_out / cancelled / 双流摘要）**逐字段相等**，且捕获路径额外交出与摘要
//! 同源的 stdout 原文。证明 `run_approved_capturing` 未复制、未改写进程执行纪律。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_runtime::worker::process::{run_approved, run_approved_capturing};
use modlattice_runtime::worker::{CancelToken, ProgramId, ResourceLimits, SanitizedInvocation};

fn echo_invocation(text: &str) -> SanitizedInvocation {
    SanitizedInvocation {
        program: ProgramId::new("echo").unwrap(),
        args: vec![text.to_string()],
        cwd: std::env::current_dir().unwrap(),
        env: vec![(
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        )],
    }
}

/// 追加式捕获与既有路径行为零漂移，并交出与摘要同源的 stdout 原文。
#[test]
fn capturing_matches_run_approved_and_yields_raw_stdout() {
    let marker = "fv-p4-parity-marker";

    let approved = run_approved(
        &echo_invocation(marker),
        &ResourceLimits::default(),
        &CancelToken::new(),
    )
    .unwrap();

    let captured = run_approved_capturing(
        &echo_invocation(marker),
        &ResourceLimits::default(),
        &CancelToken::new(),
    )
    .unwrap();

    // 执行事实逐字段一致（不含 elapsed_ms/pgid 等非确定量）。
    assert_eq!(captured.outcome.exit, approved.exit);
    assert_eq!(captured.outcome.timed_out, approved.timed_out);
    assert_eq!(captured.outcome.cancelled, approved.cancelled);
    // 摘要口径完全相同（OutputSlice 派生 PartialEq，含 ContentDigest）。
    assert_eq!(captured.outcome.stdout, approved.stdout);
    assert_eq!(captured.outcome.stderr, approved.stderr);

    // 捕获路径交出原始 stdout 原文，且其长度与摘要保留前缀一致（小输出未截断）。
    assert_eq!(captured.stdout.len(), approved.stdout.captured_bytes);
    assert!(!approved.stdout.truncated);
    let raw = String::from_utf8_lossy(&captured.stdout);
    assert!(
        raw.contains(marker),
        "stdout 原文应含被 echo 输出的标记，供 sat/unsat/unknown 解析与证据落盘"
    );
}
