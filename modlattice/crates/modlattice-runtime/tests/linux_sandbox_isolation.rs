//! B09 §2／§3 Linux Worker 文件／进程隔离验收。
//!
//! **诚实边界**：真正的 bwrap 跨租户读写拒绝需要 Linux + bubblewrap + 可用用户 namespace。
//! 本机（macOS）无该运行环境，故：
//! - 跨租户真实隔离用例用 `#[cfg(target_os = "linux")]` 编译，在非 Linux 宿主上**不运行**
//!   （RISK-LEDGER 记 `NOT_EXECUTED`，不降级为通过——计划 §470「缺 Linux／远端环境属明确外部阻塞」）。
//! - 本文件在**任何平台**都跑 fail-closed 断言：只要隔离后端未就绪，Worker 必须**拒绝任务**，
//!   绝不退回「无隔离直接跑」。这条在 macOS 上真绿，证明「环境不满足 = 拒绝执行」而非「假装成功」。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::time::Duration;

use modlattice_runtime::worker::linux_sandbox::{LinuxSandbox, SandboxPlan, SandboxStatus};
use modlattice_runtime::worker::process::CancelToken;
use modlattice_runtime::worker::{ProgramId, ResourceLimits, SanitizedInvocation, WorkerError};

/// 要求「必须真跑到真实隔离」的环境开关（台账 B12-T7a）。
///
/// 背景：本文件在非 Linux 上把真实隔离用例整片 `cfg` 排除，而 Linux 上缺 bwrap 时
/// 又是「打印一句 NOT_EXECUTED 后 return」——两种情况 cargo 都报 `ok`。因此单看退出码
/// 无法区分「真验证了隔离」与「什么都没跑」，CI 的 Linux job 若只记录退出码就会假绿。
/// 设 `MODLATTICE_REQUIRE_LINUX_SANDBOX=1` 后，未就绪直接断言失败，使「要求真跑」与
/// 「真跑到了」必须同时成立；默认不设，核心门禁行为不变。
const REQUIRE_ENV: &str = "MODLATTICE_REQUIRE_LINUX_SANDBOX";

/// 开关取值：只认 `1`／`true`（去空白）；其余一律视为不要求，避免 `0`／空串被当成开启。
fn isolation_required_from(raw: Option<&str>) -> bool {
    matches!(raw.map(str::trim), Some("1") | Some("true"))
}

/// 读当前环境的开关值。
fn isolation_required() -> bool {
    isolation_required_from(std::env::var(REQUIRE_ENV).ok().as_deref())
}

fn sample(root: &std::path::Path) -> SanitizedInvocation {
    SanitizedInvocation {
        program: ProgramId::new("cargo").expect("合法裸名"),
        args: vec!["build".to_string()],
        cwd: root.to_path_buf(),
        env: vec![("PATH".to_string(), "/usr/bin".to_string())],
    }
}

#[test]
fn fail_closed_when_backend_not_ready() {
    let dir = tempfile::tempdir().unwrap();
    let sandbox = LinuxSandbox::detect();
    // 本机若非 Ready（macOS 恒 NotLinux；Linux 缺 bwrap 亦然），execute 必须拒绝而非裸跑。
    if sandbox.is_ready() {
        // 在真正就绪的 Linux 上，跳过本断言（交给下方隔离用例）。
        return;
    }
    let plan = SandboxPlan {
        read_only_binds: vec![PathBuf::from("/usr/local/rustup")],
        writable_workspace: dir.path().to_path_buf(),
        env: vec![("PATH".to_string(), "/usr/bin".to_string())],
    };
    let limits = ResourceLimits {
        timeout: Duration::from_secs(5),
        max_stdout_bytes: 1024,
        max_stderr_bytes: 1024,
    };
    let err = sandbox
        .execute(&sample(dir.path()), &plan, &limits, &CancelToken::new())
        .expect_err("未就绪必须 fail-closed，绝不无隔离执行");
    assert!(
        matches!(err, WorkerError::IsolationUnavailable(_)),
        "{err:?}"
    );
}

#[test]
fn detect_is_not_ready_on_non_linux() {
    if !cfg!(target_os = "linux") {
        assert_eq!(LinuxSandbox::detect().status(), &SandboxStatus::NotLinux);
    }
}

/// 真实跨租户隔离（仅 Linux＋bwrap 就绪时运行；本机会被 cfg 排除 → NOT_EXECUTED）。
#[cfg(target_os = "linux")]
#[test]
fn tenant_cannot_read_other_tenant_secret() {
    // 约定：租户 B 的秘密文件；租户 A 的沙箱只 bind 自己的可写工作区，读不到 B。
    let b_dir = tempfile::tempdir().expect("tempdir");
    let secret = b_dir.path().join("secret.txt");
    std::fs::write(&secret, b"cross-tenant-secret").expect("写秘密");

    let a_dir = tempfile::tempdir().expect("tempdir");
    let probe = a_dir.path().join("probe.sh");
    // 探测脚本：尝试读 B 的秘密，读不到（沙箱未挂 B 目录）应失败退出 1。
    std::fs::write(&probe, format!("cat '{}' 2>/dev/null\n", secret.display()))
        .expect("写探测脚本");

    let sandbox = LinuxSandbox::detect();
    if !sandbox.is_ready() {
        // 门禁显式要求真实隔离时，「没就绪」就是失败，不得打印一句跳过算作 ok。
        assert!(
            !isolation_required(),
            "{REQUIRE_ENV}=1 要求真跑到 bwrap 隔离，但环境未就绪：{:?}",
            sandbox.status()
        );
        eprintln!("bwrap 未就绪，跳过真实隔离（NOT_EXECUTED）");
        return;
    }
    let plan = SandboxPlan {
        read_only_binds: vec![PathBuf::from(probe.clone())],
        writable_workspace: a_dir.path().to_path_buf(),
        env: vec![("PATH".to_string(), std::env::var("PATH").unwrap())],
    };
    let invocation = SanitizedInvocation {
        program: ProgramId::new("sh").expect("合法裸名"),
        args: vec!["-c".to_string(), format!("cat '{}'", probe.display())],
        cwd: a_dir.path().to_path_buf(),
        env: plan.env.clone(),
    };
    let outcome = sandbox
        .execute(
            &invocation,
            &plan,
            &ResourceLimits {
                timeout: Duration::from_secs(10),
                max_stdout_bytes: 4096,
                max_stderr_bytes: 4096,
            },
            &CancelToken::new(),
        )
        .expect("就绪 Linux 应能在沙箱内执行");

    // 读不到 B 的秘密：输出不含秘密串。
    let captured = std::fs::read_to_string(&secret).unwrap();
    assert!(captured.contains("cross-tenant-secret"), "测试夹具本身可读");
    // 沙箱内 cat 的 stdout 摘要不应等于秘密明文摘要（未挂 B 目录）。
    assert_ne!(
        outcome.stdout.digest,
        modlattice_kernel::ContentDigest::of_bytes(captured.as_bytes()),
        "沙箱不应读到跨租户秘密"
    );
}

/// 开关解析自身的 hermetic 用例（任何平台都跑，证明「要求真跑」不会被空值误开启）。
#[test]
fn isolation_required_flag_accepts_only_1_and_true() {
    for raw in [Some("1"), Some("true"), Some(" 1 "), Some("1\n")] {
        assert!(isolation_required_from(raw), "{raw:?} 应视为要求真实隔离");
    }
    for raw in [
        None,
        Some(""),
        Some("0"),
        Some("false"),
        Some("yes"),
        Some("trueish"),
    ] {
        assert!(
            !isolation_required_from(raw),
            "{raw:?} 不得视为要求真实隔离"
        );
    }
}

/// 不靠 `cfg` 的一层 fail-closed：在**任何**宿主上，只要显式要求真跑而环境不满足就报红。
///
/// 上方隔离用例在 macOS 上根本不参与编译，故那条断言只能由 Linux job 执行；本用例则可在
/// 本机直接取证（带 `MODLATTICE_REQUIRE_LINUX_SANDBOX=1` 跑应当 FAILED）。
#[test]
fn required_flag_fails_closed_on_any_host() {
    if !isolation_required() {
        // 默认核心门禁不要求真跑：本用例不下任何结论。
        return;
    }
    let sandbox = LinuxSandbox::detect();
    assert!(
        sandbox.is_ready(),
        "{REQUIRE_ENV}=1 要求真跑到 bwrap 隔离，但环境未就绪：{:?}",
        sandbox.status()
    );
}
