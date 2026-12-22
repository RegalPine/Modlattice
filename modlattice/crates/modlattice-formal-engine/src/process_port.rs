//! 受控进程端口（消费者拥有、runtime 实现）。
//!
//! 本 crate 是叶子、零 `std::process`、零 `command-group`（deps-check 第三方禁令机器锁死）。
//! 引擎适配需要跑真实子进程（Z3），但进程树回收 / 命令白名单 / 环境变量约束的安全纪律属于
//! runtime worker（MLT-ADR-015）。解法是把「跑一个已批准的可执行程序」抽象成端口 [`crate::process_port::EngineProcess`]
//! 由本 crate **定义**、由 runtime **实现**（内部调 `run_approved_capturing` 取回原始 stdout/stderr），
//! 再反向注入 [`crate::z3::Z3Adapter`]——零复制、零环（FV-P4 计划 D1/D2）。

use std::path::Path;

/// 一次引擎子进程的资源预算（同步 P0 子集：超时 + 输出字节上界）。
///
/// 真源的档位取值（`LIGHT=15s` / `STANDARD=120s` / 字节上界）由调用方（application 服务层
/// `budget.rs`，MLT-FV-005 §9.1）决定并**显式覆盖** `ResourceLimits::default()` 的 300s/1MiB；
/// 本结构只承载端口签名所需的量，不硬编码档位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceBudget {
    /// 墙钟超时（毫秒）；到时由实现侧 SIGKILL 整个进程组并置 [`crate::process_port::ProcessOutcome::timed_out`]。
    pub timeout_ms: u64,
    /// stdout 保留前缀的字节上界（超出仅置 `truncated`，不影响 verdict 解析所需的独占行前缀）。
    pub max_stdout_bytes: u64,
    /// stderr 保留前缀的字节上界。
    pub max_stderr_bytes: u64,
}

/// 一次进程执行的归一前事实（原始字节交回，供 [`crate::z3::classify`] 与证据落盘）。
///
/// 这是 [`crate::process_port::EngineProcess::run`] 的返回：runtime 侧把 `run_approved_capturing`
/// 的有界原始前缀 + 执行事实原样搬来，本 crate 绝不重新解释退出码语义（结论映射留
/// [`crate::adapter::VerificationEngineAdapter::normalize`] 委托 formal 单一真源）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOutcome {
    /// 子进程退出码（无法取得时约定为 `None`，例如被信号杀死）。
    pub exit_code: Option<i32>,
    /// 有界保留的 stdout 原始前缀字节（供解析 `sat/unsat/unknown` 与证据落盘）。
    pub stdout: Vec<u8>,
    /// 有界保留的 stderr 原始前缀字节（不得污染 verdict 解析，见 FV-005 §8.1）。
    pub stderr: Vec<u8>,
    /// 是否因超时被回收（`true` 时**不得**据此判 `DISPROVED`，见计划 D5）。
    pub timed_out: bool,
    /// 是否被取消。
    pub cancelled: bool,
    /// stdout 是否因超出 [`crate::process_port::ResourceBudget::max_stdout_bytes`] 被截断。
    pub stdout_truncated: bool,
    /// stderr 是否因超出 [`crate::process_port::ResourceBudget::max_stderr_bytes`] 被截断。
    pub stderr_truncated: bool,
}

/// 受控进程端口：由 runtime 实现（内部走 `run_approved` 同款纪律 + 捕获变体），
/// 由 [`crate::z3::Z3Adapter`] 通过依赖注入使用。
///
/// 约定：`program` 是被批准的可执行程序名（如 `"z3"`，非绝对路径，遵循 runtime
/// `ProgramId` 约束）；`args` 是 argv（不含 `argv[0]`）；`cwd` 必须落在实现方允许的 work_root 内；
/// 实现方负责清空环境、进程组、超时/取消回收，并在返回前对 stdout/stderr 做**有界**保留。
pub trait EngineProcess: Send + Sync {
    /// 运行一次已批准的引擎调用并交回原始输出事实。
    fn run(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        budget: &ResourceBudget,
    ) -> ProcessOutcome;
}
