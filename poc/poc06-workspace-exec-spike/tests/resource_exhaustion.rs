//! 负面用例（ARCH-015 §5.5 资源耗尽 / 异常输出）：执行隔离候选的实测能力面。
//!
//! 这里刻意把「配额是否真的被内核强制执行」当成**待测事实**而不是假设——
//! 预研阶段允许得到否定结论，但必须给出可复现证据（见各断言与报告 §4.4）。

#![allow(clippy::unwrap_used)]

mod support;

use poc03_repo_port::ExecutionStatus;
use poc06_workspace_exec_spike::{ExecRequest, OUTPUT_CAP_BYTES, run};
use std::time::Duration;
use support::TempWorkspace;

fn hog_with_cwd(ws: &TempWorkspace, args: &[&str]) -> ExecRequest {
    let root = ws.open();
    let cwd = root.resolve(".").expect("cwd");
    let mut req = ExecRequest::new(TempWorkspace::hog(), cwd).timeout(Duration::from_secs(30));
    for a in args {
        req = req.arg(*a);
    }
    req
}

#[tokio::test]
async fn fsize_quota_propagates_across_exec_and_is_observed_by_the_child() {
    let ws = TempWorkspace::new("rlimit-fsize-see");
    let req = hog_with_cwd(&ws, &["limits"])
        .file_size_limit_mib(4)
        .memory_limit_mib(64);
    let out = run(&req).await.expect("执行应完成");
    assert_eq!(out.status, ExecutionStatus::Succeeded);
    assert_eq!(
        out.limits_applied,
        vec!["RLIMIT_AS", "RLIMIT_FSIZE"],
        "应记录实际下发的配额维度"
    );
    // 子进程自己 getrlimit 回读：证明配额能跨 exec 传递（而不是只在父进程里记了个数）。
    assert!(
        out.stdout.contains("RLIMIT_FSIZE=4194304"),
        "FSIZE 未传到子进程：{}",
        out.stdout
    );
    // RLIMIT_AS 在 Darwin 上实测为 no-op（getrlimit 仍报 infinite），
    // 因此不断言「已下发」，只断言两种可能之一并输出实际值供报告引用。
    let as_propagated = out.stdout.contains("RLIMIT_AS=67108864");
    println!(
        "POC06 RLIMIT_AS 跨 exec 传递：{as_propagated}（{}）",
        out.stdout.trim()
    );
    assert!(
        as_propagated || out.stdout.contains("RLIMIT_AS=infinite"),
        "子进程未给出可判定的 AS 观测值：{}",
        out.stdout
    );
}

#[tokio::test]
async fn unbounded_writer_is_stopped_by_the_kernel_not_by_trust() {
    // 核心负面用例：子进程要写 40 MiB，配额 2 MiB → 必须被 SIGXFSZ 终止，且磁盘上留不下 40 MiB。
    let ws = TempWorkspace::new("rlimit-fsize-kill");
    let target = ws.open().resolve("big.bin").expect("解析目标");
    let req = hog_with_cwd(
        &ws,
        &["write", &target.as_path().display().to_string(), "40"],
    )
    .file_size_limit_mib(2)
    .timeout(Duration::from_secs(20));
    let out = run(&req).await.expect("执行应完成");

    assert_eq!(
        out.signal_name(),
        Some("SIGXFSZ"),
        "stderr = {}",
        out.stderr
    );
    assert!(out.killed_by_resource_limit(), "应按资源超限归因");
    assert_eq!(out.status, ExecutionStatus::Failed);
    let written = std::fs::metadata(target.as_path())
        .map(|m| m.len())
        .unwrap_or(0);
    assert!(
        written <= 3 * 1024 * 1024,
        "配额未生效：磁盘上留下了 {written} 字节"
    );
}

#[tokio::test]
async fn cpu_burner_hits_rlimit_cpu_and_is_classified_as_timed_out() {
    // RLIMIT_CPU 是跨平台最可靠的一类配额：软限触发 SIGXCPU（硬限留 2 倍缓冲避免直接 SIGKILL）。
    let ws = TempWorkspace::new("rlimit-cpu");
    let req = hog_with_cwd(&ws, &["spin", "8000"]).cpu_time_limit_secs(1);
    let out = run(&req).await.expect("执行应完成");
    assert_eq!(
        out.signal_name(),
        Some("SIGXCPU"),
        "实际信号 = {:?}，退出码 = {:?}",
        out.signal,
        out.exit_code
    );
    assert_eq!(
        out.status,
        ExecutionStatus::TimedOut,
        "CPU 超限应归为超时类"
    );
    assert!(out.process_gone);
}

#[tokio::test]
async fn address_space_quota_effect_is_measured_not_assumed() {
    // 由 `ExecRequest::memory_limit_mib` 下发的 RLIMIT_AS 到底能不能拦下分配？
    // 本测试不预设答案，但必须得到**可判定**结果（HOG_OK 或 HOG_FAIL）。
    // 实测：Darwin 上 pre_exec 内的 EINVAL 被跳过 → 分配照常成功（enforced=false）。
    let ws = TempWorkspace::new("rlimit-as");
    let req = hog_with_cwd(&ws, &["hog", "1024"]).memory_limit_mib(64);
    let out = run(&req).await.expect("执行应完成");
    let enforced = out.exit_code == Some(3) || out.stdout.contains("HOG_FAIL");
    println!(
        "POC06 外部 RLIMIT_AS 实测：exit={:?} signal={:?} stdout={} => enforced={enforced}",
        out.exit_code,
        out.signal,
        out.stdout.trim()
    );
    assert!(
        out.stdout.contains("HOG_OK") || enforced,
        "夹具未产生可判定输出：{}",
        out.stdout
    );
}

#[tokio::test]
#[cfg(target_os = "macos")]
async fn darwin_rlimit_support_matrix_is_measured_not_assumed() {
    // 本组关键负面结论（自包证明，排除父进程 pre_exec 管道变量）：
    // 每个维度在独立子进程里自己调 setrlimit 并回读，得到一张能力矩阵。实测结果（macOS 25.6.0/aarch64）：
    //   RLIMIT_FSIZE / RLIMIT_CPU → rc=0（可行）；RLIMIT_AS → rc=-1 errno=22 EINVAL（内核不接受）。
    // 意义：「子进程 + setrlimit」不能单独作为内存隔离手段（ADR-011/ADR-015 阶段 1 必验）。
    let ws = TempWorkspace::new("rlimit-matrix");
    let mut table = String::new();
    for (name, hard) in [
        ("as", "equal"),
        ("as", "double"),
        ("as", "inf"),
        ("data", "equal"),
        ("rss", "equal"),
        ("fsize", "equal"),
        ("cpu", "equal"),
    ] {
        let req = hog_with_cwd(&ws, &["rlprobe", name, hard, "64"]);
        let out = run(&req).await.expect("探测应完成");
        table.push_str(out.stdout.trim());
        table.push('\n');
        let accepted = out.exit_code == Some(0);
        match name {
            // 写入量与 CPU 时间两项必须可用（后续强杀用例的前提）。
            "fsize" | "cpu" => assert!(accepted, "{name}/{hard} 应可用：{}", out.stdout),
            // 地址空间上限在本平台必须报 EINVAL；若某天变成可用，说明平台变了，必须重跑本组。
            "as" => assert!(
                !accepted,
                "{hard} 硬限模式下 RLIMIT_AS 竟然可用：{}",
                out.stdout
            ),
            _ => {}
        }
    }
    println!("POC06 rlimit 能力矩阵（本机实测）:\n{table}");
    assert!(
        table.contains("RLIMIT_AS hard=equal rc=-1 errno=22"),
        "预期 RLIMIT_AS 被 EINVAL 拒绝，实际矩阵：{table}"
    );
}

#[tokio::test]
async fn memory_watchdog_contains_a_runaway_allocator() {
    // 内存维度的可用替代机制：父进程轮询 `proc_pid_rusage` + 越限 SIGKILL。
    let ws = TempWorkspace::new("rlimit-watchdog");
    let req = hog_with_cwd(&ws, &["hog", "4096"]).memory_watchdog_mib(64);
    let out = run(&req).await.expect("执行应完成");
    println!(
        "POC06 看门狗实测：fired={} peak={:?}B signal={:?} elapsed={}ms",
        out.watchdog_fired, out.peak_memory_bytes, out.signal, out.elapsed_ms
    );
    assert!(out.watchdog_fired, "看门狗必须拦住失控分配");
    assert_eq!(out.signal_name(), Some("SIGKILL"));
    assert_eq!(out.status, ExecutionStatus::Failed);
    assert!(out.process_gone);
    let peak = out.peak_memory_bytes.expect("应有峰值观测");
    assert!(
        peak < 1024 * 1024 * 1024,
        "峰值 {peak} 字节远超阈值，看门狗响应不够快"
    );
}

#[tokio::test]
async fn watchdog_does_not_fire_for_a_bounded_process() {
    // 对照面：未越阈的正常进程不得被误杀（否则阶段 5 用它会阻断合法生成）。
    let ws = TempWorkspace::new("rlimit-watchdog-quiet");
    let req = hog_with_cwd(&ws, &["hog", "8"]).memory_watchdog_mib(256);
    let out = run(&req).await.expect("执行应完成");
    assert!(!out.watchdog_fired, "不该误杀：{:?}", out);
    assert_eq!(out.status, ExecutionStatus::Succeeded);
    assert!(out.stdout.contains("HOG_OK want=8"));
    assert!(out.peak_memory_bytes.is_some(), "峰值应被观测");
}

#[tokio::test]
async fn stdout_flood_is_capped_and_does_not_deadlock_the_parent() {
    // 资源耗尽的反方向：被控进程用海量输出压父进程。有界读取必须既不 OOM 也不卡死。
    let ws = TempWorkspace::new("flood");
    let req = hog_with_cwd(&ws, &["flood", "4096"]); // 4 MiB
    let out = run(&req).await.expect("执行应完成");
    assert_eq!(out.stdout.len(), OUTPUT_CAP_BYTES, "输出未被截断到上限");
    assert!(out.stdout_truncated, "必须显式回报截断，不能静默丢弃");
    assert!(out.stdout.bytes().all(|b| b == b'A'));
    assert_eq!(out.status, ExecutionStatus::Succeeded);
}

#[tokio::test]
async fn invalid_utf8_output_is_lossy_not_fatal() {
    // §5.5 异常输入：子进程输出不是文本时不得 panic、不得整次执行判错。
    let ws = TempWorkspace::new("binary-output");
    let req = hog_with_cwd(&ws, &["binary"]);
    let out = run(&req).await.expect("执行应完成");
    assert_eq!(out.status, ExecutionStatus::Succeeded);
    assert!(
        out.stdout.contains("AB"),
        "可读部分应保留：{:?}",
        out.stdout
    );
    assert!(!out.stdout_truncated);
}

#[tokio::test]
async fn unknown_fixture_mode_is_a_plain_failure() {
    // 异常参数（等价于不可信调用方输入）应表现为普通失败，而不是启动失败或挂死。
    let ws = TempWorkspace::new("bad-mode");
    let req = hog_with_cwd(&ws, &["--rm", "-rf", "🗑"]);
    let out = run(&req).await.expect("执行应完成");
    assert_eq!(out.status, ExecutionStatus::Failed);
    assert_eq!(out.exit_code, Some(2));
    assert!(out.stderr.contains("UNKNOWN_MODE"));
}
