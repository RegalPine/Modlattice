//! 受控执行 Worker（完整 P0 收口 B09 §1／§4／§5／§6，MLT-ARCH-015 §ADR-015）。
//!
//! ## 职责边界
//!
//! 本模块把「在受控条件下拉起一个外部进程（cargo／npm／测试工具）并安全回收其**整棵进程树**」
//! 收成单一入口，供 Local／Server 的真实 Build／Test 调用。它刻意只做工程执行底座，不承载业务
//! 语义（对齐 ADR-005 能力边界）：
//!
//! 1. [`command_policy`]：**先校验后执行**的命令白名单。未通过 [`command_policy::CommandPolicy`]
//!    的调用一律拒绝，绝不进入 spawn。计划 §1 的四条硬约束在此落地——命令参数结构化（不接受
//!    拼接后的 shell 串）、固定工具与允许参数白名单、禁止任意 cwd 与绝对可执行路径、环境变量
//!    白名单且清除 Token／云凭据。
//! 2. [`process`]：真正用同步 [`std::process`] 经 `command-group` 在**独立进程组**内 spawn，
//!    stdout／stderr 由两个线程并行有界排空（截断但继续读到 EOF，避免管道写满死锁），超时／取消
//!    时对**进程组**发 SIGKILL 并 `wait` 回收，返回 [`ExecOutcome`]。计划 §316 明令「禁止在项目
//!    代码中新增 unsafe 系统调用绕过 lint」——进程组／Windows Job 的 unsafe 全部封装在
//!    `command-group` 内部，本模块零 unsafe。
//! 3. [`local_process`]：Local 三平台的受控进程执行器。有白名单、根目录约束、日志上限、超时与
//!    进程树回收，但**不冒充** Linux 的敌对多租户 OS 沙箱（计划 §5）。Darwin 不依赖已失败的
//!    `RLIMIT_AS`；内存硬限不在本批宣称范围。
//! 4. [`linux_sandbox`]：Linux 侧 bubblewrap 探测与**fail-closed**。缺 bwrap／namespace 被禁／
//!    挂载失败即拒绝任务，绝不退回「无隔离直接跑」。
//!
//! ## 诚实边界（不得据此模块宣称已交付）
//!
//! - 细粒度网络策略、内存硬限、容器（docker／podman）仍**不作为已交付能力**（计划 §3／§5、
//!   RISK-LEDGER R-008／R-11）。本模块证明的是**文件／进程边界**（进程树真实回收、路径约束、
//!   环境过滤），不是完整沙箱强度。
//! - Linux 隔离维度在非 Linux 宿主上无运行证据，由 [`linux_sandbox`] 的探测显式判不可用，
//!   测试对应套件在无 bwrap／非 Linux 环境诚实 `NOT_EXECUTED`，不降级为通过。

pub mod command_policy;
pub mod engine_process;
pub mod linux_sandbox;
pub mod local_process;
pub mod process;

use std::fmt;

use modlattice_kernel::ContentDigest;

pub use command_policy::{
    AllowedProgram, CommandPolicy, EnvPolicy, Invocation, PolicyViolation, ProgramId,
    ResourceLimits, SanitizedInvocation,
};
pub use engine_process::WorkerEngineProcess;
pub use process::{
    CancelHandle, CancelToken, CapturedOutcome, ExecOutcome, ExitSummary, OutputSlice,
    run_approved_capturing,
};

/// 在飞进程登记表：把「派发器的取消链路」与「真正跑着的进程组」按 `execution_id` 关联。
///
/// B08 遗留的 `RUNNING → CANCEL_REQUESTED → CANCELLED` 需要**真的能中断正在执行的进程**：
/// [`Dispatcher::cancel`](crate::dispatch::Dispatcher::cancel) 把执行推进到 `CANCEL_REQUESTED`
/// 后，由本登记表 `signal` 对应 `execution_id` 的 [`CancelToken`]，`run_approved` 的轮询随即
/// 对进程组发 SIGKILL 并 `wait` 回收；回收完成后上层再调 `confirm_cancelled` 落 `CANCELLED`。
/// 这样取消不再只是一个状态标记，而是真能把进程树打掉。
#[derive(Debug, Default)]
pub struct RunningProcesses {
    inner: std::sync::Mutex<std::collections::HashMap<String, CancelToken>>,
}

impl RunningProcesses {
    /// 新建空登记表。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 为一次执行登记令牌并返回它（运行线程持有返回值作为 `run_approved` 的取消入参）。
    pub fn register(&self, execution_id: &str) -> CancelToken {
        let token = CancelToken::new();
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.insert(execution_id.to_string(), token.clone());
        token
    }

    /// 按执行身份请求取消：命中返回可跨线程使用的 [`CancelHandle`]，未命中返回 `None`。
    #[must_use]
    pub fn signal(&self, execution_id: &str) -> Option<CancelHandle> {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.get(execution_id).map(CancelToken::handle)
    }

    /// 执行结束后注销（无论成功／失败／取消），避免令牌泄漏。
    pub fn complete(&self, execution_id: &str) {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.remove(execution_id);
    }

    /// 当前在飞进程数（观测与测试）。
    #[must_use]
    pub fn len(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len()
    }

    /// 是否无在飞进程。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Worker 层的错误词表。全部映射到既有 kernel 错误码，不新增领域错误分类（ADR-002）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerError {
    /// 调用未通过命令策略（白名单／参数／cwd／env 越界）。对应 `POLICY_VIOLATION` 语义。
    Policy(PolicyViolation),
    /// 进程无法启动（可执行文件缺失、fork 失败等 OS 错误）。
    Spawn(String),
    /// 与子进程管道交互失败（stdout／stderr 句柄异常）。
    Io(String),
    /// 隔离后端不可用（Linux 缺 bwrap／namespace 被禁／挂载失败）——**fail-closed**，
    /// 调用方必须据此拒绝任务而非退回无隔离执行。
    IsolationUnavailable(String),
}

impl fmt::Display for WorkerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkerError::Policy(violation) => write!(f, "命令策略拒绝：{violation}"),
            WorkerError::Spawn(reason) => write!(f, "受控进程启动失败：{reason}"),
            WorkerError::Io(reason) => write!(f, "进程管道交互失败：{reason}"),
            WorkerError::IsolationUnavailable(reason) => {
                write!(f, "隔离后端不可用（fail-closed）：{reason}")
            }
        }
    }
}

impl std::error::Error for WorkerError {}

/// 一次真实工程执行的持久化事实（计划 §6：保存命令、工具版本、退出码、时间、截断标记、
/// 日志摘要和 execution_id）。文件存在检查不能代替它。
#[derive(Debug, Clone, PartialEq)]
pub struct BuildTestEvidence {
    /// 关联的执行身份（由派发器复用，Worker 不自造）。
    pub execution_id: String,
    /// 实际执行的程序（已过策略）。
    pub program: String,
    /// 传给进程的参数（结构化，非 shell 串）。
    pub args: Vec<String>,
    /// 工具版本探针输出摘要（如 `cargo --version` 首行），供复现。
    pub tool_version_digest: Option<ContentDigest>,
    /// 进程退出码；被信号终止时为 None（配合 [`ExitSummary::signal_name`]）。
    pub exit_code: Option<i32>,
    /// 终止信号名（若因信号／超时／取消被杀）。
    pub terminated_by: Option<String>,
    /// 从 spawn 到回收的墙钟毫秒。
    pub elapsed_ms: u128,
    /// stdout 摘要与截断标记。
    pub stdout: OutputSlice,
    /// stderr 摘要与截断标记。
    pub stderr: OutputSlice,
    /// 是否因超时被终止。
    pub timed_out: bool,
    /// 是否因取消请求被终止。
    pub cancelled: bool,
}

impl BuildTestEvidence {
    /// 由一次 [`ExecOutcome`] 与执行身份组装证据记录。
    #[must_use]
    pub fn from_outcome(
        execution_id: impl Into<String>,
        program: impl Into<String>,
        args: Vec<String>,
        outcome: &ExecOutcome,
    ) -> Self {
        Self {
            execution_id: execution_id.into(),
            program: program.into(),
            args,
            tool_version_digest: None,
            exit_code: outcome.exit.exit_code(),
            terminated_by: outcome.exit.signal_name(),
            elapsed_ms: outcome.elapsed_ms,
            stdout: outcome.stdout.clone(),
            stderr: outcome.stderr.clone(),
            timed_out: outcome.timed_out,
            cancelled: outcome.cancelled,
        }
    }

    /// 构建是否真正成功退出（退出码 0 且未超时／未取消）。
    ///
    /// 计划 §6 与验收「真实 cargo／npm 失败不能产生 VERIFIED／Project Baseline」的判定入口：
    /// 调用方**必须**以此为准，不得用产物文件是否存在来替代构建成功判定。
    #[must_use]
    pub fn succeeded(&self) -> bool {
        self.exit_code == Some(0) && !self.timed_out && !self.cancelled
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::process::run_approved;
    use super::*;
    use std::time::Duration;

    fn sleep_run(dir: &std::path::Path, token: &CancelToken) -> Result<ExecOutcome, WorkerError> {
        let invocation = SanitizedInvocation {
            program: ProgramId::new("sleep").expect("合法裸名"),
            args: vec!["30".to_string()],
            cwd: dir.to_path_buf(),
            env: vec![(
                "PATH".to_string(),
                std::env::var("PATH").unwrap_or_default(),
            )],
        };
        let limits = ResourceLimits {
            timeout: Duration::from_secs(30),
            max_stdout_bytes: 1024,
            max_stderr_bytes: 1024,
        };
        run_approved(&invocation, &limits, token)
    }

    #[test]
    fn registry_signal_cancels_a_live_run() {
        let dir = tempfile::tempdir().unwrap();
        let registry = RunningProcesses::new();
        let token = registry.register("exec-1");
        assert_eq!(registry.len(), 1);

        let handle = registry.signal("exec-1").expect("已登记的执行应命中");
        let dir_path = dir.path().to_path_buf();
        let runner = std::thread::spawn(move || sleep_run(&dir_path, &token));
        // 让进程真正跑起来后再从登记表取消。
        std::thread::sleep(Duration::from_millis(150));
        handle.cancel();

        let outcome = runner.join().unwrap().unwrap();
        assert!(outcome.cancelled, "登记表发起的取消应终止进程组");
        registry.complete("exec-1");
        assert!(registry.is_empty(), "注销后登记应为空");
    }

    #[test]
    fn unknown_execution_has_no_handle() {
        let registry = RunningProcesses::new();
        assert!(registry.signal("nope").is_none());
    }
}
