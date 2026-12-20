//! B09 §1 输出预算验收：stdout／stderr **并行有界排空**——超过上限即截断，但继续读到 EOF，
//! 既封住内存／日志占用，又**不会因管道写满而父子互锁死锁**。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use modlattice_runtime::worker::process::{CancelToken, run_approved};
use modlattice_runtime::worker::{ProgramId, ResourceLimits, SanitizedInvocation};

fn sh(dir: PathBuf, script: &str) -> SanitizedInvocation {
    SanitizedInvocation {
        program: ProgramId::new("sh").expect("合法裸名"),
        args: vec!["-c".to_string(), script.to_string()],
        cwd: dir,
        env: vec![(
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        )],
    }
}

#[test]
fn large_stdout_is_bounded_but_fully_drained() {
    let dir = tempfile::tempdir().unwrap();
    // 约 588KB（1..=100000 每行带换行）→ 远超 1KB 上限。
    let invocation = sh(dir.path().to_path_buf(), "seq 1 100000");
    let limits = ResourceLimits {
        timeout: Duration::from_secs(20),
        max_stdout_bytes: 1024,
        max_stderr_bytes: 1024,
    };
    let started = Instant::now();
    let outcome = run_approved(&invocation, &limits, &CancelToken::new()).unwrap();

    assert_eq!(
        outcome.exit,
        modlattice_runtime::worker::ExitSummary::Code(0)
    );
    assert!(outcome.stdout.truncated, "1KB 上限下必须标截断");
    assert!(
        outcome.stdout.captured_bytes <= 1024,
        "保留字节不得超过上限：{}",
        outcome.stdout.captured_bytes
    );
    assert!(
        outcome.stdout.total_bytes > 100_000,
        "总量应真实统计：{}",
        outcome.stdout.total_bytes
    );
    // 关键：继续排空到 EOF 才能自然退出码 0；若早停不读会卡死到超时。
    assert!(
        started.elapsed() < Duration::from_secs(15),
        "不应因管道阻塞而死锁"
    );
}

#[test]
fn concurrent_stdout_and_stderr_flood_does_not_deadlock() {
    let dir = tempfile::tempdir().unwrap();
    // 双流同时各写 >256KB，超过典型 64KB 管道缓冲。若父进程不同时读两管，子进程会写满阻塞。
    let script = "seq 1 60000; seq 1 60000 1>&2";
    let invocation = sh(dir.path().to_path_buf(), script);
    let limits = ResourceLimits {
        timeout: Duration::from_secs(20),
        max_stdout_bytes: 2048,
        max_stderr_bytes: 2048,
    };
    let outcome =
        run_approved(&invocation, &limits, &CancelToken::new()).expect("双流洪水不应死锁到超时");

    assert!(!outcome.timed_out, "不应触发超时（说明发生死锁）");
    assert_eq!(
        outcome.exit,
        modlattice_runtime::worker::ExitSummary::Code(0)
    );
    assert!(outcome.stdout.truncated && outcome.stderr.truncated);
    assert!(outcome.stderr.total_bytes > 100_000);
}

#[test]
fn digest_is_over_the_captured_prefix_only() {
    use modlattice_kernel::ContentDigest;
    let dir = tempfile::tempdir().unwrap();
    let invocation = sh(dir.path().to_path_buf(), "printf abcdefghij");
    let limits = ResourceLimits {
        timeout: Duration::from_secs(10),
        max_stdout_bytes: 4,
        max_stderr_bytes: 1024,
    };
    let outcome = run_approved(&invocation, &limits, &CancelToken::new()).unwrap();
    assert_eq!(outcome.stdout.captured_bytes, 4);
    assert!(outcome.stdout.truncated);
    assert_eq!(
        outcome.stdout.digest,
        ContentDigest::of_bytes(b"abcd"),
        "摘要应覆盖被保留的前缀，而非全量"
    );
}
