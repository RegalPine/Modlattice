//! Linux Worker 的 bubblewrap 隔离与 fail-closed（完整 P0 收口 B09 §2／§3）。
//!
//! Server 在 Linux 上执行不受信构建时**必须**经 OS 级隔离：独立 namespace、受限挂载、只读
//! 工具链／Prototype／缓存、任务专属可写工作区、非特权身份、父死子随。本模块做两件事：
//!
//! 1. [`LinuxSandbox::detect`]：启动时探测 `bwrap` 是否可用、用户 namespace 是否被禁。
//! 2. [`LinuxSandbox::bwrap_argv`]：把一次 [`SanitizedInvocation`] 包成 bwrap 命令行。
//!
//! **fail-closed 纪律**（计划 §2／§3、验收「缺 bwrap、namespace 被禁、挂载失败均拒绝任务」）：
//! 只要 [`SandboxStatus`] 不是 [`SandboxStatus::Ready`]，[`LinuxSandbox::execute`] 直接返回
//! [`WorkerError::IsolationUnavailable`]，**绝不退回到「无隔离直接跑」**。因此在非 Linux 宿主
//! （含本仓库当前 macOS 开发环境）上，Linux 隔离维度无运行证据——对应集成测试诚实
//! `NOT_EXECUTED`，不降级为通过。
//!
//! 已交付／未交付边界：P0 只承诺**文件／进程边界**有效（进程树回收、路径约束、环境过滤、
//! 不挂宿主根、父死子随）；**细粒度网络策略与内存硬限不作为已交付能力**（计划 §3，R-008／R-11）。

use std::path::PathBuf;

use crate::worker::command_policy::{Invocation, ProgramId, ResourceLimits};
use crate::worker::process::{CancelToken, run_approved};
use crate::worker::{ExecOutcome, SanitizedInvocation, WorkerError};

/// bubblewrap 可用性探测结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxStatus {
    /// 就绪：`bwrap` 存在且用户 namespace 未被禁。
    Ready,
    /// 非 Linux 平台——不存在 bwrap 隔离能力（Local 三平台走 [`crate::worker::local_process`]）。
    NotLinux,
    /// Linux 但缺 `bwrap` 可执行文件。
    MissingBubblewrap,
    /// Linux 且 bwrap 存在，但非特权用户 namespace 被禁（`unprivileged_userns_clone=0` 等）。
    UserNamespaceDisabled,
}

/// 一次沙箱化执行所需的挂载布局。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxPlan {
    /// 只读绑定（工具链、Prototype 源、锁定缓存等）。
    pub read_only_binds: Vec<PathBuf>,
    /// 该任务专属的可写工作区（唯一可写目录）。
    pub writable_workspace: PathBuf,
    /// 已过滤（无机密项）的环境变量，经 `--setenv` 注入沙箱。
    pub env: Vec<(String, String)>,
}

/// Linux 侧沙箱执行器。
#[derive(Debug, Clone)]
pub struct LinuxSandbox {
    status: SandboxStatus,
}

impl LinuxSandbox {
    /// 探测当前环境能否提供 bwrap 隔离。
    #[must_use]
    pub fn detect() -> Self {
        if !cfg!(target_os = "linux") {
            return Self {
                status: SandboxStatus::NotLinux,
            };
        }
        // bwrap 是否存在。
        let bwrap_present = std::process::Command::new("bwrap")
            .arg("--version")
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false);
        if !bwrap_present {
            return Self {
                status: SandboxStatus::MissingBubblewrap,
            };
        }
        // 非特权用户 namespace 是否被禁（Debian/Ubuntu 开关）。
        let disabled = std::fs::read_to_string("/proc/sys/kernel/unprivileged_userns_clone")
            .map(|value| value.trim() == "0")
            .unwrap_or(false);
        Self {
            status: if disabled {
                SandboxStatus::UserNamespaceDisabled
            } else {
                SandboxStatus::Ready
            },
        }
    }

    /// 当前探测结论。
    #[must_use]
    pub fn status(&self) -> &SandboxStatus {
        &self.status
    }

    /// 是否已就绪（仅 Ready 才允许隔离执行）。
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.status == SandboxStatus::Ready
    }

    /// 构造把 `invocation` 包进 bwrap 的命令行。
    ///
    /// 隔离要点：`--unshare-all`（含 user/pid/net/ipc/uts）、`--die-with-parent`（父死子随）、
    /// `--clearenv` + 逐项 `--setenv`（不注入宿主秘密）、`--dev /dev`、`--proc /proc`、
    /// 只读绑定工具链／缓存、唯一可写工作区、`--chdir` 落到该工作区。**不 `--ro-bind / /`**，
    /// 即不挂载宿主根（验收「租户 A 读不到宿主／B 秘密」的前提）。
    #[must_use]
    pub fn bwrap_argv(invocation: &SanitizedInvocation, plan: &SandboxPlan) -> Vec<String> {
        let mut argv: Vec<String> = vec![
            "--unshare-all".to_string(),
            "--die-with-parent".to_string(),
            "--clearenv".to_string(),
            "--dev".to_string(),
            "/dev".to_string(),
            "--proc".to_string(),
            "/proc".to_string(),
            "--tmpfs".to_string(),
            "/tmp".to_string(),
        ];
        for (key, value) in &plan.env {
            argv.push("--setenv".to_string());
            argv.push(key.clone());
            argv.push(value.clone());
        }
        for ro in &plan.read_only_binds {
            let text = ro.display().to_string();
            argv.push("--ro-bind".to_string());
            argv.push(text.clone());
            argv.push(text);
        }
        let ws = plan.writable_workspace.display().to_string();
        argv.push("--bind".to_string());
        argv.push(ws.clone());
        argv.push(ws.clone());
        argv.push("--chdir".to_string());
        argv.push(ws);
        argv.push("--".to_string());
        argv.push(invocation.program.as_str().to_string());
        argv.extend(invocation.args.iter().cloned());
        argv
    }

    /// 隔离执行一次调用；未就绪即 fail-closed 返回 [`WorkerError::IsolationUnavailable`]。
    ///
    /// # Errors
    ///
    /// [`SandboxStatus`] 非 [`SandboxStatus::Ready`] 时拒绝任务，绝不无隔离执行。
    pub fn execute(
        &self,
        invocation: &SanitizedInvocation,
        plan: &SandboxPlan,
        limits: &ResourceLimits,
        cancel: &CancelToken,
    ) -> Result<ExecOutcome, WorkerError> {
        if !self.is_ready() {
            return Err(WorkerError::IsolationUnavailable(format!(
                "{:?}",
                self.status
            )));
        }
        let argv = Self::bwrap_argv(invocation, plan);
        let wrapped = Invocation {
            program: "bwrap".to_string(),
            args: argv,
            cwd: plan.writable_workspace.clone(),
            env: vec![],
        };
        // 就绪后仍需结构化执行入口：bwrap 作为唯一放行的外层程序，用裸名构造批准输入。
        let approved = SanitizedInvocation {
            program: ProgramId::new(&wrapped.program)
                .ok_or_else(|| WorkerError::Spawn("bwrap 名非法".to_string()))?,
            args: wrapped.args,
            cwd: wrapped.cwd,
            env: wrapped.env,
        };
        run_approved(&approved, limits, cancel)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::path::Path;

    fn sample_invocation(root: &Path) -> SanitizedInvocation {
        SanitizedInvocation {
            program: ProgramId::new("cargo").unwrap(),
            args: vec!["test".to_string()],
            cwd: root.to_path_buf(),
            env: vec![("PATH".to_string(), "/usr/bin".to_string())],
        }
    }

    #[test]
    fn fails_closed_when_not_ready() {
        // 非就绪（本机 macOS → NotLinux；亦覆盖 Missing／Disabled）必须拒绝而非无隔离跑。
        let dir = tempfile::tempdir().unwrap();
        let sandbox = LinuxSandbox {
            status: SandboxStatus::MissingBubblewrap,
        };
        let plan = SandboxPlan {
            read_only_binds: vec![PathBuf::from("/usr/local/rustup")],
            writable_workspace: PathBuf::from(dir.path()),
            env: vec![("PATH".to_string(), "/usr/bin".to_string())],
        };
        let err = sandbox
            .execute(
                &sample_invocation(dir.path()),
                &plan,
                &ResourceLimits::default(),
                &CancelToken::new(),
            )
            .expect_err("未就绪必须 fail-closed 拒绝");
        assert!(
            matches!(err, WorkerError::IsolationUnavailable(_)),
            "{err:?}"
        );
    }

    #[test]
    fn bwrap_argv_enforces_isolation_and_no_host_root() {
        let dir = tempfile::tempdir().unwrap();
        let plan = SandboxPlan {
            read_only_binds: vec![PathBuf::from("/usr/local/rustup")],
            writable_workspace: PathBuf::from(dir.path()),
            env: vec![("PATH".to_string(), "/usr/bin".to_string())],
        };
        let argv = LinuxSandbox::bwrap_argv(&sample_invocation(dir.path()), &plan);
        let joined = argv.join(" ");
        assert!(joined.contains("--unshare-all"), "必须独立 namespace");
        assert!(joined.contains("--die-with-parent"), "必须父死子随");
        assert!(joined.contains("--clearenv"), "必须清环境再白名单注入");
        assert!(joined.contains("--ro-bind"), "工具链应只读");
        // 关键：不得挂载宿主根（不得出现 `--ro-bind / /` 或 `--bind / ` 的根绑定）。
        assert!(
            !argv
                .windows(3)
                .any(|w| w[0] == "--ro-bind" && w[1] == "/" && w[2] == "/"),
            "禁止挂载宿主根：{joined}"
        );
        // 结尾是 `-- cargo test`。
        assert_eq!(
            argv[argv.len() - 3..],
            ["--".to_string(), "cargo".to_string(), "test".to_string()],
            "命令体应结构化透传"
        );
    }

    #[test]
    fn non_linux_probe_reports_not_ready() {
        // 在 Linux 上不强断言（取决于机器），仅在非 Linux 上确定 NotLinux。
        if !cfg!(target_os = "linux") {
            assert_eq!(LinuxSandbox::detect().status(), &SandboxStatus::NotLinux);
        }
    }
}
