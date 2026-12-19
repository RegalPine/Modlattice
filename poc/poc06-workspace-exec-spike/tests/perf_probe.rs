//! 预研粗测（不进 CI 门禁）：安全边界的吞吐代价与中断响应延迟。
//!
//! 用途是给阶段 5 的「是否值得把守卫下沉到统一文件层」提供相对参考，
//! **不构成 SLA**（绝对性能基线属 CONS-012 实施承接项）。运行方式见报告 §4.6。

#![allow(clippy::unwrap_used)]

mod support;

use poc06_workspace_exec_spike::{ExecRequest, run, run_with_cancel};
use std::time::{Duration, Instant};
use support::TempWorkspace;
use tokio::sync::oneshot;

/// 路径守卫的相对开销：词法 + canonicalize 每万次耗时。
#[tokio::test]
#[ignore = "预研粗测：不进 CI 门禁，仅取相对参考"]
async fn path_resolve_throughput() {
    let ws = TempWorkspace::new("perf-resolve");
    let root = ws.open();
    for i in 0..256 {
        ws.write(&format!("src/gen/f{i}.rs"), "// x\n");
    }
    let started = Instant::now();
    let mut ok = 0usize;
    for round in 0..40 {
        for i in 0..256 {
            // 交替命中已存在路径与新建路径，覆盖两条解析分支。
            let rel = if round % 2 == 0 {
                format!("src/gen/f{i}.rs")
            } else {
                format!("src/gen/new{i}.rs")
            };
            if root.resolve(&rel).is_ok() {
                ok += 1;
            }
        }
    }
    let elapsed = started.elapsed();
    let total = 40 * 256;
    println!(
        "POC06 PERF resolve: 次数={total} 命中={ok} 总耗时={}ms 单次={:.1}µs",
        elapsed.as_millis(),
        elapsed.as_secs_f64() * 1e6 / total as f64
    );
    assert_eq!(ok, total);
}

/// 取消收尾延迟：从取消信号已就绪到确认内核层进程消失（含启动成本）。
#[tokio::test]
#[ignore = "预研粗测：不进 CI 门禁，仅取相对参考"]
async fn cancel_latency() {
    let ws = TempWorkspace::new("perf-cancel");
    let root = ws.open();
    let cwd = root.resolve(".").expect("cwd");
    let mut samples = Vec::new();
    for _ in 0..10 {
        let req = ExecRequest::new(TempWorkspace::hog(), cwd.clone())
            .arg("sleep")
            .arg("30")
            .timeout(Duration::from_secs(20));
        let (tx, rx) = oneshot::channel::<()>();
        let started = Instant::now();
        drop(tx); // 取消已就绪：测的是「启动 + 强杀 + 回收 + 确认消失」的整条收尾链路。
        let out = run_with_cancel(&req, Some(rx)).await.expect("执行应完成");
        assert_eq!(out.status, poc03_repo_port::ExecutionStatus::Cancelled);
        assert!(out.process_gone);
        samples.push(started.elapsed().as_millis());
    }
    samples.sort_unstable();
    println!(
        "POC06 PERF cancel: N={} 中位数={}ms 最大={}ms（含进程启动与输出收集成本）",
        samples.len(),
        samples[samples.len() / 2],
        samples[samples.len() - 1]
    );
}

/// 隔离层引入的额外启动成本：裸子进程 vs sandbox-exec 包裹（候选对比表的费用列）。
#[tokio::test]
#[cfg(target_os = "macos")]
#[ignore = "预研粗测：不进 CI 门禁，仅取相对参考"]
async fn sandbox_launch_overhead() {
    let sandbox = std::path::Path::new("/usr/bin/sandbox-exec");
    if !sandbox.exists() {
        println!("POC06 PERF sandbox: 不可用，跳过");
        return;
    }
    let ws = TempWorkspace::new("perf-sandbox");
    let root = ws.open();
    let profile = format!(
        "(version 1)(allow default)(deny file-write*)(allow file-write* (subpath \"{}\"))",
        ws.path().display()
    );
    let mut plain = Vec::new();
    let mut wrapped = Vec::new();
    for _ in 0..10 {
        let cwd = root.resolve(".").expect("cwd");
        let started = Instant::now();
        let _ = run(&ExecRequest::new(TempWorkspace::hog(), cwd.clone()).arg("limits"))
            .await
            .expect("裸执行");
        plain.push(started.elapsed().as_micros());

        let cwd = root.resolve(".").expect("cwd");
        let started = Instant::now();
        let out = run(&ExecRequest::new(sandbox, cwd)
            .arg("-p")
            .arg(&profile)
            .arg(TempWorkspace::hog().display().to_string())
            .arg("limits"))
        .await
        .expect("沙箱执行");
        assert_eq!(
            out.status,
            poc03_repo_port::ExecutionStatus::Succeeded,
            "{}",
            out.stderr
        );
        wrapped.push(started.elapsed().as_micros());
    }
    plain.sort_unstable();
    wrapped.sort_unstable();
    println!(
        "POC06 PERF 启动成本: 裸子进程中位数={}µs，sandbox-exec 包裹中位数={}µs，差额={}µs",
        plain[plain.len() / 2],
        wrapped[wrapped.len() / 2],
        wrapped[wrapped.len() / 2].saturating_sub(plain[plain.len() / 2])
    );
}

/// 内存看门狗的 overshoot：阈值 64MiB 时实际观测峰值。
#[tokio::test]
#[ignore = "预研粗测：不进 CI 门禁，仅取相对参考"]
async fn watchdog_overshoot() {
    let ws = TempWorkspace::new("perf-watchdog");
    let root = ws.open();
    let mut peaks = Vec::new();
    for _ in 0..5 {
        let cwd = root.resolve(".").expect("cwd");
        let req = ExecRequest::new(TempWorkspace::hog(), cwd)
            .arg("hog")
            .arg("4096")
            .timeout(Duration::from_secs(30))
            .memory_watchdog_mib(64);
        let out = run(&req).await.expect("执行应完成");
        assert!(out.watchdog_fired);
        peaks.push(out.peak_memory_bytes.unwrap_or(0));
    }
    peaks.sort_unstable();
    let mib = 1024 * 1024u64;
    println!(
        "POC06 PERF watchdog: 阈值=64MiB 采样间隔={}ms 峰值中位数={}MiB 峰值最大={}MiB overshoot={}MiB",
        poc06_workspace_exec_spike::exec::WATCHDOG_SAMPLE_MS,
        peaks[peaks.len() / 2] / mib,
        peaks[peaks.len() - 1] / mib,
        (peaks[peaks.len() - 1] / mib).saturating_sub(64)
    );
    assert!(peaks[peaks.len() - 1] < 512 * mib, "overshoot 失控");
}
