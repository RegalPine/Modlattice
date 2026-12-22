//! `EngineProcess` 端口的 runtime 实现（FVP4-04b）。
//!
//! 复用 [`crate::worker::process::run_approved_capturing`] 的**全套受控进程纪律**（独立进程组、
//! 环境清空、超时/取消 SIGKILL 回收、双线程有界排空），把 formal-engine 声明的 [`EngineProcess`]
//! 端口在 runtime 侧兑现——零复制、零环（FV-P4 计划 D1/D2）。
//!
//! **安全红线（计划 R9 / D2）**：每引擎走**独立** [`CommandPolicy`] 实例（z3 只放裸名 `z3` 的
//! `-smt2`/`--version`/`-version` 子命令 + 仅透传 `PATH`；alloy 放 `exec`/`--version` 子命令 +
//! 透传 `PATH`+`JAVA_HOME`（Homebrew `alloy` 是 `java -jar` 包装，实测仅 PATH 不足）；lean 放
//! 固定模型文件名 + `--version`），**绝不**把它们塞进 [`CommandPolicy::default_for`]，以免污染
//! cargo/npm 的工程执行白名单。引擎内容走文件（`fv-model.*`）而非 argv，规避 shell 元字符被
//! 策略拒绝，也避免把内容塞进命令行。

use std::path::{Path, PathBuf};
use std::time::Duration;

use modlattice_formal_engine::alloy::ALLOY_PROGRAM;
use modlattice_formal_engine::lean::{LEAN_MODEL_FILE, LEAN_PROGRAM};
use modlattice_formal_engine::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};

use super::process::run_approved_capturing;
use super::{
    AllowedProgram, CancelToken, CommandPolicy, EnvPolicy, Invocation, ProgramId, ResourceLimits,
};

/// 基于 runtime worker 的受控引擎进程端口实现。
pub struct WorkerEngineProcess {
    policy: CommandPolicy,
    /// 需从父环境透传的变量名（由各 `*_policy` 决定；z3/lean 仅 PATH，alloy 加 JAVA_HOME）。
    env_keys: Vec<&'static str>,
}

impl WorkerEngineProcess {
    /// 以既有策略构造（宿主可自定义 work_root/白名单；默认仅透传 PATH）。
    #[must_use]
    pub fn new(policy: CommandPolicy) -> Self {
        Self {
            policy,
            env_keys: vec!["PATH"],
        }
    }

    /// 内部：绑定策略 + 环境透传白名单（两者必须与 EnvPolicy 允许集一致）。
    fn with_env(policy: CommandPolicy, env_keys: Vec<&'static str>) -> Self {
        Self { policy, env_keys }
    }

    /// 构造 Z3 专用**独立**策略：只允许裸名 `z3` 的三个子命令，工作目录锁在 `work_root`，
    /// 环境变量仅透传 `PATH`。绝不复用/改写 [`CommandPolicy::default_for`]（R9）。
    // 引擎名为编译期字面量裸名，必为合法 ProgramId；此处 expect 不可能是真失败（同 default_for 惯例）。
    #[allow(clippy::expect_used)]
    #[must_use]
    pub fn z3_policy(work_root: impl Into<PathBuf>) -> Self {
        let z3 = ProgramId::new("z3").expect("z3 为合法裸名");
        Self::with_env(
            CommandPolicy::new(
                work_root,
                vec![AllowedProgram::new(z3, ["-smt2", "--version", "-version"])],
                EnvPolicy::new(["PATH"]),
            ),
            vec!["PATH"],
        )
    }

    /// 构造 Alloy 专用**独立**策略：只允许裸名 `alloy` 的 `exec` 子命令与裸 `version`
    /// 探测子命令（实测本 Alloy CLI 的版本只落在裸 `version`，`--version` 为非法选项），
    /// 环境透传 `PATH` + `JAVA_HOME`（Homebrew `alloy` 是 `java -jar` 包装，实测仅 PATH 不足，
    /// 计划 D2）。绝不复用/改写 [`CommandPolicy::default_for`]（R9）。
    #[allow(clippy::expect_used)]
    #[must_use]
    pub fn alloy_policy(work_root: impl Into<PathBuf>) -> Self {
        let alloy = ProgramId::new(ALLOY_PROGRAM).expect("alloy 为合法裸名");
        Self::with_env(
            CommandPolicy::new(
                work_root,
                vec![AllowedProgram::new(alloy, ["exec", "version"])],
                EnvPolicy::new(["PATH", "JAVA_HOME"]),
            ),
            vec!["PATH", "JAVA_HOME"],
        )
    }

    /// 构造 Lean 专用**独立**策略：只允许裸名 `lean` 跑固定模型文件 + `--version`，
    /// 环境仅透传 `PATH`（Lean 无需 JAVA_HOME）。绝不复用/改写 [`CommandPolicy::default_for`]（R9）。
    #[allow(clippy::expect_used)]
    #[must_use]
    pub fn lean_policy(work_root: impl Into<PathBuf>) -> Self {
        let lean = ProgramId::new(LEAN_PROGRAM).expect("lean 为合法裸名");
        Self::with_env(
            CommandPolicy::new(
                work_root,
                vec![AllowedProgram::new(lean, ["--version", LEAN_MODEL_FILE])],
                EnvPolicy::new(["PATH"]),
            ),
            vec!["PATH"],
        )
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
            // 按本引擎策略的环境透传白名单回注（z3/lean 仅 PATH；alloy 加 JAVA_HOME）。
            // ProgramId 禁绝对路径，真实目录由 PATH 解析。
            env: self
                .env_keys
                .iter()
                .map(|key| (key.to_string(), std::env::var(key).unwrap_or_default()))
                .collect(),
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
