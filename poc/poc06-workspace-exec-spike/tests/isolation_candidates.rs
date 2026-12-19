//! 执行隔离候选对比（ARCH-015 §5.5 候选方向 + §12.2 第 9 项）。
//!
//! 本文件的定位是**候选能力面实测**，不是选型结论：
//! - 候选 A「子进程 + setrlimit」：见 `resource_exhaustion.rs`（FSIZE/CPU 生效、AS 不生效、看门狗补齐）；
//! - 候选 B「容器」：本机探测后**不可实测**（见下），登记为阶段 1 待验；
//! - 候选 C「平台沙箱策略（macOS sandbox-exec）」：本机可实测，且证明「必须用规范化真实路径」。

#![allow(clippy::unwrap_used)]

mod support;

use poc03_repo_port::ExecutionStatus;
use poc06_workspace_exec_spike::{ExecRequest, run};
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use support::TempWorkspace;

fn tool_available(program: &str, version_arg: &str) -> bool {
    Command::new(program)
        .arg(version_arg)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[test]
fn container_candidate_is_unavailable_on_this_fingerprint() {
    // 结论属性：环境指纹断言。本机（macOS 25.6.0 / aarch64 / 无 Docker Desktop）两个运行时都不存在，
    // 因此「容器隔离」在本阶段**只能登记为候选，没有实测证据**（报告 §4.5/§6/§9）。
    // 阶段 1 若在有容器的 CI 上复跑，本断言应被替换为容器能力的正例。
    let docker = tool_available("docker", "--version");
    let podman = tool_available("podman", "--version");
    println!("POC06 容器候选探测：docker={docker} podman={podman}");
    assert!(
        !docker && !podman,
        "本机容器运行时可用性已变化（docker={docker} podman={podman}），需重跑 POC-06 并更新报告 §4.5"
    );
}

#[test]
fn the_spike_needs_no_privilege_to_enforce_controls() {
    // 隔离候选的部署前提：普通用户态即可完成（不需要 root / setuid），
    // 否则「本地桌面端内建执行器」这条产品路径直接不成立。
    // SAFETY: geteuid 无参数、无副作用。
    let euid = unsafe { libc::geteuid() };
    println!("POC06 当前 euid={euid}");
    assert_ne!(euid, 0, "本组结论是在非特权用户下取得的");
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn platform_sandbox_can_deny_writes_outside_the_profile() {
    let sandbox = Path::new("/usr/bin/sandbox-exec");
    if !sandbox.exists() {
        // macOS 已将 sandbox-exec 标记为 deprecated：它可能在未来版本消失，这本身是候选风险。
        println!("POC06 sandbox-exec 不存在，跳过候选 C 实测");
        return;
    }
    let ws = TempWorkspace::new("sandbox");
    let root = ws.open();
    let cwd = root.resolve(".").expect("cwd");
    let allowed = ws.path().join("allowed.txt");
    let denied = TempWorkspace::outside_dir("sandbox-denied").join("denied.txt");
    let profile = format!(
        "(version 1)(allow default)(deny file-write*)(allow file-write* (subpath \"{}\"))",
        // 必须传 canonicalize 后的真实路径：`/var` → `/private/var`，
        // 用符号链接别名写 profile 会把合法路径也一起挡掉（实测踩到，见报告 §4.5）。
        ws.path().display()
    );

    // 1) 允许范围内：写入成功。
    let ok = run(&ExecRequest::new(sandbox, cwd.clone())
        .timeout(Duration::from_secs(20))
        .arg("-p")
        .arg(&profile)
        .arg("/bin/sh")
        .arg("-c")
        .arg(format!("echo sanctioned > '{}'", allowed.display())))
    .await
    .expect("执行应完成");
    assert_eq!(
        ok.status,
        ExecutionStatus::Succeeded,
        "stderr = {}",
        ok.stderr
    );
    assert_eq!(ws.read("allowed.txt"), "sanctioned\n");

    // 2) 允许范围外：被内核沙箱拒绝，且失败可归因（不是静默成功）。
    let bad = run(&ExecRequest::new(sandbox, cwd)
        .timeout(Duration::from_secs(20))
        .arg("-p")
        .arg(&profile)
        .arg("/bin/sh")
        .arg("-c")
        .arg(format!("echo escape > '{}'", denied.display())))
    .await
    .expect("执行应完成");
    println!(
        "POC06 沙箱越界写入：status={:?} exit={:?}",
        bad.status, bad.exit_code
    );
    assert_eq!(bad.status, ExecutionStatus::Failed);
    assert!(
        bad.stderr.contains("Operation not permitted"),
        "失败原因应可归因到沙箱策略：{}",
        bad.stderr
    );
    assert!(
        !denied.exists(),
        "沙箱外文件不应被写出（R-008 执行环境不安全）"
    );
}
