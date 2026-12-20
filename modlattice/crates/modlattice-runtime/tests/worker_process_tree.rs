//! B09 §4 进程树回收验收：超时／取消时对整个进程组发 SIGKILL，**孙进程一并消失**。
//!
//! 这是 RISK-LEDGER R-008「Local 受控进程不冒充 Server 沙箱，但进程树必须真回收」的正向证据。
//! 测试用 `sh -c 'sleep …  & echo $! > pidfile; wait'` 造一棵两层树：组长 `sh` 派生后台 `sleep`
//! 孙进程并把其 pid 落盘；触发超时／取消后断言**组长与孙进程都不再存在**（`ps -p` 查不到）。
//!
//! 说明：`run_approved` 是进程执行底座，直接接受结构化 [`SanitizedInvocation`]；命令白名单是
//! **上层 [`CommandPolicy`] 的独立职责**（见 worker_command_policy.rs），故此处用 `sh` 构造测试
//! 树不违反「生产白名单不含 shell」——生产路径的 shell 拒绝由策略层锁定。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use modlattice_runtime::worker::process::{CancelToken, run_approved};
use modlattice_runtime::worker::{ExitSummary, ProgramId, ResourceLimits, SanitizedInvocation};

/// 判断某 pid 当前是否存活（`ps -p` 精确匹配，无表头）。
fn pid_alive(pid: u32) -> bool {
    let Ok(out) = Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "pid="])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
    else {
        return false;
    };
    out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == pid.to_string()
}

/// 轮询等待某 pid 消失（内核回收僵尸需要时间），超时即判失败。
fn await_gone(pid: u32, budget: Duration) -> bool {
    let deadline = Instant::now() + budget;
    while Instant::now() < deadline {
        if !pid_alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    !pid_alive(pid)
}

/// 造一棵两层进程树：组长 sh 后台起 `sleep 300` 孙进程，pid 写入 `pidfile` 后 `wait` 阻塞。
fn spawn_tree(dir: &Path, pidfile: &Path) -> SanitizedInvocation {
    let script = format!("sleep 300 & echo $! > '{}'; wait", pidfile.display());
    SanitizedInvocation {
        program: ProgramId::new("sh").expect("sh 为合法裸名"),
        args: vec!["-c".to_string(), script],
        cwd: dir.to_path_buf(),
        env: vec![(
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        )],
    }
}

/// 轮询读取孙进程 pid（脚本落盘需要毫秒级时间）。
fn read_pidfile(pidfile: &Path, budget: Duration) -> u32 {
    let deadline = Instant::now() + budget;
    loop {
        if let Ok(text) = std::fs::read_to_string(pidfile)
            && let Ok(pid) = text.trim().parse::<u32>()
        {
            return pid;
        }
        assert!(Instant::now() < deadline, "孙进程 pid 迟迟未落盘");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn timeout_terminates_grandchildren_not_just_direct_child() {
    let dir = tempfile::tempdir().unwrap();
    let pidfile = dir.path().join("grandchild.pid");
    let invocation = spawn_tree(dir.path(), &pidfile);

    // 2 秒超时；`sleep 300` 绝不自然退出，只能靠进程组级 SIGKILL 终止。
    let limits = ResourceLimits {
        timeout: Duration::from_secs(2),
        max_stdout_bytes: 4096,
        max_stderr_bytes: 4096,
    };
    let outcome = run_approved(&invocation, &limits, &CancelToken::new()).unwrap();
    assert!(outcome.timed_out, "应因超时被终止");
    assert!(
        matches!(outcome.exit, ExitSummary::Signaled(_)),
        "被信号终止：{:?}",
        outcome.exit
    );

    let grandchild = read_pidfile(&pidfile, Duration::from_secs(3));

    // 组长（== 进程组 id）与孙进程都必须在合理时间内真正消失。
    assert!(
        await_gone(outcome.pgid, Duration::from_secs(3)),
        "组长进程组未被回收：pgid={}",
        outcome.pgid
    );
    assert!(
        await_gone(grandchild, Duration::from_secs(3)),
        "孙进程逃逸了进程组回收：gc={grandchild}"
    );
}

#[test]
fn cancel_from_another_thread_terminates_the_whole_group() {
    let dir = tempfile::tempdir().unwrap();
    let pidfile = dir.path().join("gc.pid");
    let invocation = spawn_tree(dir.path(), &pidfile);

    let token = CancelToken::new();
    let handle = token.handle();
    // 另一线程 300ms 后请求取消，模拟派发器的取消链路。
    let canceller = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        handle.cancel();
    });

    let limits = ResourceLimits {
        timeout: Duration::from_secs(30),
        max_stdout_bytes: 4096,
        max_stderr_bytes: 4096,
    };
    let outcome = run_approved(&invocation, &limits, &token).unwrap();
    canceller.join().unwrap();

    assert!(outcome.cancelled, "应因取消被终止");
    assert!(!outcome.timed_out);
    let grandchild = read_pidfile(&pidfile, Duration::from_secs(3));
    assert!(await_gone(outcome.pgid, Duration::from_secs(3)));
    assert!(
        await_gone(grandchild, Duration::from_secs(3)),
        "取消未能回收孙进程：gc={grandchild}"
    );
}

#[test]
fn natural_exit_reports_zero_without_killing() {
    let dir = tempfile::tempdir().unwrap();
    let invocation = SanitizedInvocation {
        program: ProgramId::new("sh").expect("合法裸名"),
        args: vec!["-c".to_string(), "exit 7".to_string()],
        cwd: dir.path().to_path_buf(),
        env: vec![(
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        )],
    };
    let outcome =
        run_approved(&invocation, &ResourceLimits::default(), &CancelToken::new()).unwrap();
    assert_eq!(outcome.exit, ExitSummary::Code(7));
    assert!(!outcome.timed_out && !outcome.cancelled);
}
