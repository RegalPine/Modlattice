//! 受控进程执行与整棵进程树回收（完整 P0 收口 B09 §1／§4）。
//!
//! 这里是「真的把进程跑起来」的地方，纪律逐条对应计划：
//!
//! - **同步 std::process + command-group**（§316）：进程在**独立进程组**内 spawn，超时／取消
//!   时对整个进程组发 SIGKILL，故**孙进程一并终止**（不是只杀直接子进程留孤儿）。
//! - **零 unsafe**：进程组／Windows Job 的系统调用全部封装在 `command-group` 内，本模块只调用
//!   其安全 API，满足 workspace `unsafe_code = forbid`。
//! - **有界并行排空**（§1）：stdout／stderr 各由一个线程读取，超过上限后停止累积但**继续读到
//!   EOF**，避免子进程写满管道阻塞导致父进程 `wait` 死锁。
//! - **超时／取消映射**（§4）：自然退出取真实退出码；超时或取消置对应标记，`wait` 回收后由
//!   调用方推进终态；竞争由上层 CAS 决定，本模块不谎称取消已完成。

use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use command_group::{CommandGroup, GroupChild};
use modlattice_kernel::ContentDigest;

use crate::worker::{ResourceLimits, SanitizedInvocation, WorkerError};

/// 轮询步长：在取消响应实时性与 CPU 占用间折中。
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// 取消信号源：主线程持有，可从别处（如派发器取消路径）经 [`CancelHandle`] 触发。
#[derive(Debug, Clone, Default)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    /// 新建未触发令牌。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 触发取消。
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    /// 是否已请求取消。
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }

    /// 取得可跨线程传递的取消句柄（同一底层的另一视角）。
    #[must_use]
    pub fn handle(&self) -> CancelHandle {
        CancelHandle {
            flag: self.flag.clone(),
        }
    }
}

/// 取消令牌的可传递句柄：交给别的线程即可请求终止进程组。
#[derive(Debug, Clone)]
pub struct CancelHandle {
    flag: Arc<AtomicBool>,
}

impl CancelHandle {
    /// 触发取消。
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    /// 是否已请求取消。
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

/// 进程退出摘要：区分正常退出码与被信号终止。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExitSummary {
    /// 以退出码正常结束。
    Code(i32),
    /// 被信号终止（Unix；记录信号编号）。
    Signaled(i32),
    /// 无法判定（罕见 OS 错误）。
    Unknown,
}

impl ExitSummary {
    /// 退出码（被信号终止时为 None）。
    #[must_use]
    pub fn exit_code(&self) -> Option<i32> {
        match self {
            ExitSummary::Code(code) => Some(*code),
            _ => None,
        }
    }

    /// 终止信号名（仅被信号终止时有值）。
    #[must_use]
    pub fn signal_name(&self) -> Option<String> {
        match self {
            ExitSummary::Signaled(sig) => Some(format!("signal-{sig}")),
            _ => None,
        }
    }
}

/// 一段有界捕获的输出：摘要 + 实际保留字节数 + 全量字节数 + 截断标记（§6 日志摘要）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputSlice {
    /// 保留前缀的 canonical 摘要。
    pub digest: ContentDigest,
    /// 实际保留并参与摘要的字节数。
    pub captured_bytes: usize,
    /// 子进程该流输出的总字节数（可能大于保留）。
    pub total_bytes: u64,
    /// 是否因超过上限而截断。
    pub truncated: bool,
}

/// 一次受控执行的完整事实。
#[derive(Debug, Clone, PartialEq)]
pub struct ExecOutcome {
    /// 退出摘要。
    pub exit: ExitSummary,
    /// stdout 有界捕获。
    pub stdout: OutputSlice,
    /// stderr 有界捕获。
    pub stderr: OutputSlice,
    /// 是否因超时被进程组级 SIGKILL。
    pub timed_out: bool,
    /// 是否因取消请求被进程组级 SIGKILL。
    pub cancelled: bool,
    /// spawn 到回收的墙钟毫秒。
    pub elapsed_ms: u128,
    /// 进程组 id（== 直接子进程 pid，因其为组长），供上层记录以核对进程树回收。
    pub pgid: u32,
}

/// 一次受控执行连同**有界原始字节**：供 FV-P4 引擎适配器解析 `sat/unsat/unknown`
/// 与证据链取 stdout 原文（FVP4-07）。仅比 [`ExecOutcome`] 多保留原始前缀字节，
/// 摘要口径与 [`run_approved`] 完全一致。
#[derive(Debug, Clone)]
pub struct CapturedOutcome {
    /// 执行事实（含双流摘要）。
    pub outcome: ExecOutcome,
    /// stdout 原始前缀字节（受 `max_stdout_bytes` 上界）。
    pub stdout: Vec<u8>,
    /// stderr 原始前缀字节（受 `max_stderr_bytes` 上界）。
    pub stderr: Vec<u8>,
}

/// 执行一个已过策略的调用：在独立进程组内 spawn，有界排双流，超时／取消对整组 SIGKILL 并回收。
///
/// # Errors
///
/// - spawn 失败 → [`WorkerError::Spawn`]。
/// - `try_wait`／管道句柄出现 OS 错误 → [`WorkerError::Io`]。
pub fn run_approved(
    invocation: &SanitizedInvocation,
    limits: &ResourceLimits,
    cancel: &CancelToken,
) -> Result<ExecOutcome, WorkerError> {
    run_impl(invocation, limits, cancel).map(|(outcome, _, _)| outcome)
}

/// 与 [`run_approved`] **完全同纪律**（同 spawn/env_clear/进程组 SIGKILL/双线程有界排空），
/// 仅额外返回有界原始 stdout/stderr 前缀字节，供 FV-P4 引擎解析 `sat/unsat/unknown`
/// 与证据链取 stdout 原文。追加式 API：不改 [`run_approved`] 签名、不复制进程树回收逻辑
/// （二者共用私有 [`run_impl`]），回滚只需删本函数（无既有调用方）。
///
/// # Errors
///
/// 同 [`run_approved`]。
pub fn run_approved_capturing(
    invocation: &SanitizedInvocation,
    limits: &ResourceLimits,
    cancel: &CancelToken,
) -> Result<CapturedOutcome, WorkerError> {
    let (outcome, stdout, stderr) = run_impl(invocation, limits, cancel)?;
    Ok(CapturedOutcome {
        outcome,
        stdout,
        stderr,
    })
}

/// 受控执行的唯一内部实现：[`run_approved`] 与 [`run_approved_capturing`] 共用，保证行为零漂移。
fn run_impl(
    invocation: &SanitizedInvocation,
    limits: &ResourceLimits,
    cancel: &CancelToken,
) -> Result<(ExecOutcome, Vec<u8>, Vec<u8>), WorkerError> {
    let started = Instant::now();
    let mut command = Command::new(invocation.program.as_str());
    command
        .args(&invocation.args)
        .current_dir(&invocation.cwd)
        // §1：环境全清后只回注已过白名单的变量，杜绝继承宿主秘密。
        .env_clear()
        .envs(invocation.env.iter().map(|(k, v)| (k, v)))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child: GroupChild = command
        .group_spawn()
        .map_err(|error| WorkerError::Spawn(format!("{}: {error}", invocation.program.as_str())))?;
    let pgid = child.id();

    // 先取双流句柄并交给读线程，主线程轮询 try_wait；否则子进程写满管道会阻塞、wait 死锁。
    let stdout_handle = child
        .inner()
        .stdout
        .take()
        .ok_or_else(|| WorkerError::Io("stdout 管道不可用".to_string()))?;
    let stderr_handle = child
        .inner()
        .stderr
        .take()
        .ok_or_else(|| WorkerError::Io("stderr 管道不可用".to_string()))?;

    // 把上限取成 Copy 局部量再 move 进线程：闭包需 'static，不能借用 `limits`。
    let max_stdout = limits.max_stdout_bytes;
    let max_stderr = limits.max_stderr_bytes;
    let stdout_join = std::thread::spawn(move || drain(stdout_handle, max_stdout));
    let stderr_join = std::thread::spawn(move || drain(stderr_handle, max_stderr));

    let mut timed_out = false;
    let mut cancelled = false;
    let mut status: Option<std::process::ExitStatus> = None;

    loop {
        if cancel.is_cancelled() {
            // 对进程组发 SIGKILL：整棵树（含孙进程）终止。
            let _ = child.kill();
            cancelled = true;
            break;
        }
        match child.try_wait() {
            Ok(Some(exit)) => {
                status = Some(exit);
                break;
            }
            Ok(None) => {}
            Err(error) => return Err(WorkerError::Io(format!("try_wait 失败：{error}"))),
        }
        if started.elapsed() >= limits.timeout {
            let _ = child.kill();
            timed_out = true;
            break;
        }
        std::thread::sleep(POLL_INTERVAL);
    }

    // 若我们主动 kill（超时／取消），需 wait 回收僵尸并把真实终止状态取回。
    if status.is_none() {
        match child.wait() {
            Ok(exit) => status = Some(exit),
            Err(error) => return Err(WorkerError::Io(format!("wait 失败：{error}"))),
        }
    }

    // kill 后管道随进程终止关闭，读线程会读到 EOF 自然收敛，join 不会悬挂。
    let (stdout_kept, stdout_total) = stdout_join
        .join()
        .map_err(|_| WorkerError::Io("stdout 读线程崩溃".to_string()))?;
    let (stderr_kept, stderr_total) = stderr_join
        .join()
        .map_err(|_| WorkerError::Io("stderr 读线程崩溃".to_string()))?;

    let exit = summarize(status);
    Ok((
        ExecOutcome {
            exit,
            stdout: slice(&stdout_kept, stdout_total),
            stderr: slice(&stderr_kept, stderr_total),
            timed_out,
            cancelled,
            elapsed_ms: started.elapsed().as_millis(),
            pgid,
        },
        stdout_kept,
        stderr_kept,
    ))
}

/// 有界排空一个流：最多保留 `cap` 字节用于摘要，但**继续读到 EOF** 防死锁；返回 (保留, 总量)。
fn drain<R: Read>(mut reader: R, cap: usize) -> (Vec<u8>, u64) {
    let mut kept = Vec::new();
    let mut total: u64 = 0;
    let mut buf = [0u8; 8192];
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                total += n as u64;
                if kept.len() < cap {
                    let room = cap - kept.len();
                    kept.extend_from_slice(&buf[..n.min(room)]);
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    (kept, total)
}

/// 把退出状态归一为 [`ExitSummary`]。
#[cfg(unix)]
fn summarize(status: Option<std::process::ExitStatus>) -> ExitSummary {
    use std::os::unix::process::ExitStatusExt;
    match status {
        Some(st) => match st.code() {
            Some(code) => ExitSummary::Code(code),
            None => match st.signal() {
                Some(sig) => ExitSummary::Signaled(sig),
                None => ExitSummary::Unknown,
            },
        },
        None => ExitSummary::Unknown,
    }
}

/// 把退出状态归一为 [`ExitSummary`]（非 Unix：只有退出码）。
#[cfg(not(unix))]
fn summarize(status: Option<std::process::ExitStatus>) -> ExitSummary {
    match status {
        Some(st) => match st.code() {
            Some(code) => ExitSummary::Code(code),
            None => ExitSummary::Unknown,
        },
        None => ExitSummary::Unknown,
    }
}

/// 由保留字节与总量组装 [`OutputSlice`]。
fn slice(kept: &[u8], total: u64) -> OutputSlice {
    let captured_bytes = kept.len();
    let truncated = total > captured_bytes as u64;
    OutputSlice {
        digest: ContentDigest::of_bytes(kept),
        captured_bytes,
        total_bytes: total,
        truncated,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::worker::command_policy::ProgramId;

    fn echo_invocation(text: &str) -> SanitizedInvocation {
        SanitizedInvocation {
            program: ProgramId::new("echo").unwrap(),
            args: vec![text.to_string()],
            cwd: std::env::current_dir().unwrap(),
            env: vec![(
                "PATH".to_string(),
                std::env::var("PATH").unwrap_or_default(),
            )],
        }
    }

    #[test]
    fn runs_and_captures_exit_code() {
        let outcome = run_approved(
            &echo_invocation("hello-worker"),
            &ResourceLimits::default(),
            &CancelToken::new(),
        )
        .unwrap();
        assert_eq!(outcome.exit, ExitSummary::Code(0));
        assert!(!outcome.timed_out);
        assert!(!outcome.cancelled);
        assert!(outcome.stdout.total_bytes >= "hello-worker".len() as u64);
    }

    #[test]
    fn output_slice_marks_truncation_and_digests_prefix() {
        let kept = vec![b'a'; 10];
        let s = slice(&kept, 4096);
        assert!(s.truncated);
        assert_eq!(s.captured_bytes, 10);
        assert_eq!(s.total_bytes, 4096);
    }
}
