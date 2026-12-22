//! `EngineProcess` 端口的 runtime 实现（FVP4-04b）。
//!
//! 复用 [`crate::worker::process::run_approved_capturing`] 的**全套受控进程纪律**（独立进程组、
//! 环境清空、超时/取消 SIGKILL 回收、双线程有界排空），把 formal-engine 声明的 [`EngineProcess`]
//! 端口在 runtime 侧兑现——零复制、零环（FV-P4 计划 D1/D2）。
//!
//! **安全红线（计划 R9）**：Z3 走**独立** [`CommandPolicy`] 实例（只放裸名 `z3` 的 `-smt2`/`--version`/`-version`
//! 子命令 + 仅透传 `PATH`），**绝不**把 `z3` 塞进 [`CommandPolicy::default_for`]，以免污染 cargo/npm
//! 的工程执行白名单。SMT2 内容走文件（`fv-model.smt2`）而非 argv，规避 `<`/`>`/`$` 等 shell 元字符被
//! 策略拒绝，也避免把内容塞进命令行。

use std::path::{Path, PathBuf};
use std::time::Duration;

use modlattice_formal_engine::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};

use super::process::run_approved_capturing;
use super::{
    AllowedProgram, CancelToken, CommandPolicy, EnvPolicy, Invocation, ProgramId, ResourceLimits,
};

/// 基于 runtime worker 的受控引擎进程端口实现。
pub struct WorkerEngineProcess {
    policy: CommandPolicy,
}

impl WorkerEngineProcess {
    /// 以既有策略构造（宿主可自定义 work_root/白名单）。
    #[must_use]
    pub fn new(policy: CommandPolicy) -> Self {
        Self { policy }
    }

    /// 构造 Z3 专用**独立**策略：只允许裸名 `z3` 的三个子命令，工作目录锁在 `work_root`，
    /// 环境变量仅透传 `PATH`。绝不复用/改写 [`CommandPolicy::default_for`]（R9）。
    // "z3" 为编译期字面量裸名，必为合法 ProgramId；此处 expect 不可能是真失败（同 default_for 惯例）。
    #[allow(clippy::expect_used)]
    #[must_use]
    pub fn z3_policy(work_root: impl Into<PathBuf>) -> Self {
        let z3 = ProgramId::new("z3").expect("z3 为合法裸名");
        Self::new(CommandPolicy::new(
            work_root,
            vec![AllowedProgram::new(z3, ["-smt2", "--version", "-version"])],
            EnvPolicy::new(["PATH"]),
        ))
    }
}

impl EngineProcess for WorkerEngineProcess {
    fn run(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        budget: &ResourceBudget,
    ) -> ProcessOutcome {
        let invocation = Invocation {
            program: program.to_string(),
            args: args.to_vec(),
            cwd: cwd.to_path_buf(),
            // 仅 PATH；z3 真实目录由装配点经 PATH 回注（ProgramId 禁绝对路径）。
            env: vec![(
                "PATH".to_string(),
                std::env::var("PATH").unwrap_or_default(),
            )],
        };
        let sanitized = match self.policy.validate(&invocation) {
            Ok(sanitized) => sanitized,
            Err(violation) => {
                // 未过策略绝不 spawn；交回未跑事实（native 由适配器归为 Malformed）。
                return ProcessOutcome {
                    exit_code: None,
                    stdout: Vec::new(),
                    stderr: format!("策略拒绝: {violation}").into_bytes(),
                    timed_out: false,
                    cancelled: false,
                    stdout_truncated: false,
                    stderr_truncated: false,
                };
            }
        };
        let limits = ResourceLimits {
            timeout: Duration::from_millis(budget.timeout_ms),
            max_stdout_bytes: budget.max_stdout_bytes as usize,
            max_stderr_bytes: budget.max_stderr_bytes as usize,
        };
        match run_approved_capturing(&sanitized, &limits, &CancelToken::new()) {
            Ok(captured) => ProcessOutcome {
                exit_code: captured.outcome.exit.exit_code(),
                stdout: captured.stdout,
                stderr: captured.stderr,
                timed_out: captured.outcome.timed_out,
                cancelled: captured.outcome.cancelled,
                stdout_truncated: captured.outcome.stdout.truncated,
                stderr_truncated: captured.outcome.stderr.truncated,
            },
            Err(error) => ProcessOutcome {
                exit_code: None,
                stdout: Vec::new(),
                stderr: format!("worker 执行失败: {error}").into_bytes(),
                timed_out: false,
                cancelled: false,
                stdout_truncated: false,
                stderr_truncated: false,
            },
        }
    }
}
