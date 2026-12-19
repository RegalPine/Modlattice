//! 子进程执行控制、资源配额与中断状态识别（ARCH-015 §12.2 第 6/7/8 项，§5.5 负面场景）。
//!
//! 结论属性：预研 spike。要回答的是「Rust 侧能否用 `tokio::process` + POSIX rlimit
//! 做到可超时、可取消、可限额、且中断状态可信」，**不实现**容器/多租户隔离（阶段 5/6/7）。
//!
//! 状态口径一律使用 [`ExecutionStatus`]（转录 MLT-ARCH-014 §8.1 十一态），映射规则见
//! [`ExecOutcome::classify`]，不自造执行状态枚举。

use crate::pathguard::SafePath;
use poc01_domain_core::error::{DomainError, DomainResult, ErrorCategory};
use poc03_repo_port::ExecutionStatus;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio::sync::oneshot;

/// 子进程输出采集上限。缺省不设上限时，被控进程可用海量 stdout 拖垮父进程内存——
/// 这本身就是 §5.5「资源耗尽」的一个方向，因此在接口层强制截断并显式回报。
pub const OUTPUT_CAP_BYTES: usize = 64 * 1024;

/// 一条受控执行请求。`cwd` 只接受 [`SafePath`]，因而未通过路径守卫的目录无法作为工作目录。
#[derive(Debug, Clone)]
pub struct ExecRequest {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: SafePath,
    pub timeout: Duration,
    /// 地址空间上限（MiB）。对应 `RLIMIT_AS`。
    ///
    /// **实测限制**：macOS/Darwin 上 `setrlimit(RLIMIT_AS, …)` 返回 `EINVAL`（errno 22），
    /// 本实现按「平台不支持」跳过而非让 spawn 失败 → 该字段在本机**等价于不生效**。
    /// 内存维度请用 [`ExecRequest::memory_watchdog_mib`]；Linux 侧预期可用但未在本 spike 实测（报告 §6）。
    pub memory_limit_mib: Option<u64>,
    /// 单文件写入上限（MiB）。对应 `RLIMIT_FSIZE`。
    pub file_size_limit_mib: Option<u64>,
    /// CPU 时间上限（秒）。对应 `RLIMIT_CPU`。
    pub cpu_time_limit_secs: Option<u64>,
    /// 父进程侧驻留内存看门狗阈值（MiB）。`RLIMIT_AS` 在 Darwin 上实测不生效，
    /// 内存维度必须靠外部观测强杀，因此与配额并行提供（见 [`resident_bytes`]）。
    pub memory_watchdog_mib: Option<u64>,
}

/// 看门狗采样间隔。20ms 是「响应足够快、CPU 开销可忽略」的经实测折中（见报告 §4.4）。
pub const WATCHDOG_SAMPLE_MS: u64 = 20;

impl ExecRequest {
    pub fn new(program: impl Into<PathBuf>, cwd: SafePath) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            cwd,
            timeout: Duration::from_secs(10),
            memory_limit_mib: None,
            file_size_limit_mib: None,
            cpu_time_limit_secs: None,
            memory_watchdog_mib: None,
        }
    }
    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
    pub fn memory_limit_mib(mut self, mib: u64) -> Self {
        self.memory_limit_mib = Some(mib);
        self
    }
    pub fn file_size_limit_mib(mut self, mib: u64) -> Self {
        self.file_size_limit_mib = Some(mib);
        self
    }
    pub fn cpu_time_limit_secs(mut self, secs: u64) -> Self {
        self.cpu_time_limit_secs = Some(secs);
        self
    }
    pub fn memory_watchdog_mib(mut self, mib: u64) -> Self {
        self.memory_watchdog_mib = Some(mib);
        self
    }
}

/// 读取子进程内存占用（字节）。Darwin 用 `proc_pid_rusage`（取 resident 与 phys footprint 较大值）；
/// 其他平台本 spike 未实测，统一返回 `None` 并由调用方降级为「无看门狗」。
///
/// 返回 `None` 也表示进程已消失（`ESRCH`），看门狗据此自然退出。
#[cfg(target_os = "macos")]
fn resident_bytes(pid: u32) -> Option<(u64, u64)> {
    let mut info = std::mem::MaybeUninit::<libc::rusage_info_v0>::zeroed();
    // SAFETY: info 为合法可写缓冲；flavour 与结构体版本匹配。
    let rc = unsafe {
        libc::proc_pid_rusage(
            pid as libc::c_int,
            libc::RUSAGE_INFO_V0,
            info.as_mut_ptr() as *mut libc::rusage_info_t,
        )
    };
    if rc != 0 {
        return None;
    }
    // SAFETY: rc == 0 表示内核已填满结构体。
    let info = unsafe { info.assume_init() };
    Some((
        info.ri_resident_size.max(info.ri_phys_footprint),
        info.ri_proc_start_abstime,
    ))
}

#[cfg(not(target_os = "macos"))]
fn resident_bytes(_pid: u32) -> Option<(u64, u64)> {
    None
}

/// 执行结果。`states` 记录状态轨迹，供 Journal/审计回放（§12.3「过程可审计」）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecOutcome {
    pub status: ExecutionStatus,
    pub exit_code: Option<i32>,
    /// 被信号终止时的信号号（正常退出为 `None`）。
    pub signal: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub stdout_truncated: bool,
    pub stderr_truncated: bool,
    pub elapsed_ms: u128,
    pub pid: Option<u32>,
    /// 终止后是否已确认内核层进程消失（用于证明「取消确实生效」而非仅标记取消）。
    pub process_gone: bool,
    /// 已**尝试**下发的 rlimit 维度（不代表已生效：Darwin 上 RLIMIT_AS 会静默失败，见报告 §4.4）。
    pub limits_applied: Vec<&'static str>,
    /// 看门狗观测到的峰值内存占用（字节）；未启用或平台不支持时为 `None`。
    pub peak_memory_bytes: Option<u64>,
    /// 是否由内存看门狗强杀（内存维度被拦下的直接证据）。
    pub watchdog_fired: bool,
    /// 状态轨迹（`ExecutionStatus::as_str()`）。
    pub states: Vec<&'static str>,
}

impl ExecOutcome {
    /// 是否因资源配额被内核强杀。SIGXFSZ=文件超限，SIGXCPU=CPU 超限。
    pub fn killed_by_resource_limit(&self) -> bool {
        matches!(self.signal, Some(SIG_XFSZ) | Some(SIG_XCPU))
    }
    pub fn signal_name(&self) -> Option<&'static str> {
        match self.signal {
            Some(SIG_XFSZ) => Some("SIGXFSZ"),
            Some(SIG_XCPU) => Some("SIGXCPU"),
            Some(SIG_KILL) => Some("SIGKILL"),
            Some(SIG_TERM) => Some("SIGTERM"),
            Some(_) => Some("OTHER"),
            None => None,
        }
    }
}

// Linux/macOS 上这两个信号值一致（x86_64/aarch64）。
const SIG_KILL: i32 = 9;
const SIG_XCPU: i32 = 24;
const SIG_XFSZ: i32 = 25;
const SIG_TERM: i32 = 15;

fn exec_err(code: &'static str, detail: impl Into<String>) -> DomainError {
    DomainError::new(ErrorCategory::Execution, code, detail)
}

/// 纯函数：把「超时/取消/退出码/信号」归一到 ARCH-014 §8.1 的执行状态。
///
/// 映射依据（写死以便阶段 3/5 契约测试直接引用）：
/// - 墙钟超时 → `TIMED_OUT`；CPU 时间超限（SIGXCPU）同样视为超时类；
/// - 主动取消 → `CANCELLED`；
/// - 收到信号终止（含 SIGXFSZ 资源超限）或非零退出 → `FAILED`；
/// - `exit == 0` → `SUCCEEDED`。
#[must_use]
pub fn classify(
    timed_out: bool,
    cancelled: bool,
    exit_code: Option<i32>,
    signal: Option<i32>,
) -> ExecutionStatus {
    if timed_out || signal == Some(SIG_XCPU) {
        return ExecutionStatus::TimedOut;
    }
    if cancelled {
        return ExecutionStatus::Cancelled;
    }
    if signal.is_some() {
        return ExecutionStatus::Failed;
    }
    match exit_code {
        Some(0) => ExecutionStatus::Succeeded,
        Some(_) => ExecutionStatus::Failed,
        None => ExecutionStatus::Failed,
    }
}

/// 在 `pre_exec` 闭包内使用的配额快照（`Send + Sync + 'static`，只做 libc FFI 调用）。
#[derive(Debug, Clone, Copy)]
struct LimitSpec {
    as_bytes: Option<libc::rlim_t>,
    fsize_bytes: Option<libc::rlim_t>,
    cpu_secs: Option<libc::rlim_t>,
}

/// 下发 rlimit。返回实际生效的种类列表。
fn plan_limits(req: &ExecRequest) -> (LimitSpec, Vec<&'static str>) {
    let mib = |v: Option<u64>| v.map(|m| (m as libc::rlim_t).saturating_mul(1024 * 1024));
    let spec = LimitSpec {
        as_bytes: mib(req.memory_limit_mib),
        fsize_bytes: mib(req.file_size_limit_mib),
        cpu_secs: req.cpu_time_limit_secs.map(|s| s as libc::rlim_t),
    };
    let mut applied = Vec::new();
    if spec.as_bytes.is_some() {
        applied.push("RLIMIT_AS");
    }
    if spec.fsize_bytes.is_some() {
        applied.push("RLIMIT_FSIZE");
    }
    if spec.cpu_secs.is_some() {
        applied.push("RLIMIT_CPU");
    }
    (spec, applied)
}

/// 在已 fork 的子进程中设置资源上限。
///
/// 只允许 async-signal-safe 调用：`getrlimit`/`setrlimit` 均为 libc 直调，
/// 不分配内存、不加锁、不写日志（违反此约束会在 fork 后死锁）。
/// 降低硬上限无需特权；`EINVAL`/`ENOSYS`/`EOPNOTSUPP` 视为「该平台不支持此维度」而跳过，
/// 避免把平台差异误判为执行失败。**代价**：调用方无法从此列表区分「生效」与「被跳过」
/// ——正式实现（阶段 5）应把子进程内的 setrlimit 失败通过 pipe 回传父进程（已登记报告 §6）。
unsafe fn apply_limits_unsafe(spec: LimitSpec) -> std::io::Result<()> {
    let pairs = [
        (libc::RLIMIT_AS, spec.as_bytes),
        (libc::RLIMIT_FSIZE, spec.fsize_bytes),
        (libc::RLIMIT_CPU, spec.cpu_secs),
    ];
    for (resource, wanted) in pairs {
        let Some(wanted) = wanted else {
            continue;
        };
        let mut current = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: current 为合法的可写指针。失败时按「无既有硬上限」处理。
        if unsafe { libc::getrlimit(resource, &mut current) } != 0 {
            current.rlim_max = libc::RLIM_INFINITY;
        }
        // 硬上限取「既有硬上限」与「2×期望值」的较小值：留出一段缓冲，
        // 使内核先投递 SIGXCPU/SIGXFSZ（可识别、可归因）而非直接 SIGKILL（丢失现场）。
        let cap = if current.rlim_max == libc::RLIM_INFINITY {
            libc::RLIM_INFINITY
        } else {
            current.rlim_max
        };
        let soft = if cap == libc::RLIM_INFINITY {
            wanted
        } else {
            wanted.min(cap)
        };
        let hard = if cap == libc::RLIM_INFINITY {
            soft.saturating_mul(2)
        } else {
            soft.saturating_mul(2).min(cap).max(soft)
        };
        let next = libc::rlimit {
            rlim_cur: soft,
            rlim_max: hard,
        };
        // SAFETY: next 为合法指针。
        let rc = unsafe { libc::setrlimit(resource, &next) };
        if rc != 0 {
            let err = std::io::Error::last_os_error();
            let unsupported = matches!(
                err.raw_os_error(),
                Some(libc::EINVAL) | Some(libc::ENOSYS) | Some(libc::EOPNOTSUPP)
            );
            if !unsupported {
                return Err(err);
            }
        }
    }
    Ok(())
}

/// 读取管道到 EOF，lossy 转码并截断——被控进程的输出属**不可信输入**（§5.5 恶意输入）。
async fn read_capped(mut stream: impl tokio::io::AsyncRead + Unpin) -> (Vec<u8>, bool) {
    use tokio::io::AsyncReadExt;
    let mut buf = Vec::new();
    let mut chunk = vec![0u8; 8 * 1024];
    let mut truncated = false;
    loop {
        match stream.read(&mut chunk).await {
            Ok(0) => break,
            Ok(n) => {
                let room = OUTPUT_CAP_BYTES.saturating_sub(buf.len());
                let take = n.min(room);
                buf.extend_from_slice(&chunk[..take]);
                if take < n {
                    truncated = true;
                }
                if truncated {
                    // 已截断：继续读到 EOF 以免子进程因管道满而阻塞，但丢弃内容。
                    continue;
                }
            }
            Err(_) => break,
        }
    }
    (buf, truncated)
}

async fn cancel_gate(mut cancel: Option<oneshot::Receiver<()>>) {
    match cancel.as_mut() {
        Some(rx) => {
            // 发送端被 drop 也视为取消请求（尽力而为）。
            let _ = rx.await;
        }
        None => std::future::pending::<()>().await,
    }
}

/// 读取输出任务结果；调度超时或任务 panic 时降级为「无输出」而非让整次执行失败——
/// 被控进程异常不应把宿主线程带崩（§5.5 异常输入）。
async fn collect<F>(joined: F) -> (Vec<u8>, bool)
where
    F: std::future::Future<
            Output = Result<
                Result<(Vec<u8>, bool), tokio::task::JoinError>,
                tokio::time::error::Elapsed,
            >,
        >,
{
    match joined.await {
        Ok(Ok(pair)) => pair,
        _ => (Vec::new(), true),
    }
}

/// 确认 pid 已从内核消失（`kill(pid, 0)` 返回 `ESRCH`）。
fn pid_is_gone(pid: Option<u32>) -> bool {
    let Some(pid) = pid else {
        return false;
    };
    // SAFETY: signal 0 只做存在性探测，不发送任何信号。
    let rc = unsafe { libc::kill(pid as libc::pid_t, 0) };
    if rc == 0 {
        return false;
    }
    std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

/// 受控执行入口（无外部取消源）。
pub async fn run(req: &ExecRequest) -> DomainResult<ExecOutcome> {
    run_with_cancel(req, None).await
}

/// 受控执行 + 外部取消信号。
///
/// 三条终止路径共用同一收尾逻辑：`kill_on_drop(true)` + 显式 `start_kill()` + 回收 +
/// `pid` 消失校验，因此超时/取消返回的状态反映的是**真实进程状态**（§12.3 第 5 条）。
pub async fn run_with_cancel(
    req: &ExecRequest,
    cancel: Option<oneshot::Receiver<()>>,
) -> DomainResult<ExecOutcome> {
    let started = Instant::now();
    let (spec, limits_applied) = plan_limits(req);

    let mut cmd = Command::new(&req.program);
    cmd.args(&req.args)
        .current_dir(req.cwd.as_path())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);

    if !limits_applied.is_empty() {
        // SAFETY: 外层 unsafe 块已覆盖，闭包在 fork/exec 之间运行，
        // 仅调用 async-signal-safe 的 get/setrlimit。
        unsafe { cmd.pre_exec(move || apply_limits_unsafe(spec)) };
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| exec_err("WORKSPACE_SPAWN_FAILED", format!("进程启动失败：{e}")))?;
    let pid = child.id();

    // 内存看门狗：Darwin 上 RLIMIT_AS 实测不生效（见报告 §4.4），内存维度改由父进程轮询强杀。
    // 首次采样取得 `start_abstime` 作为进程身份凭据，杀前复核，避免误杀已被复用的 PID。
    let watchdog = match (req.memory_watchdog_mib, pid) {
        (Some(mib), Some(pid)) => match resident_bytes(pid) {
            Some((_baseline, birth)) => {
                let limit = mib.saturating_mul(1024 * 1024);
                Some(tokio::spawn(async move {
                    let mut peak = 0u64;
                    let mut fired = false;
                    loop {
                        tokio::time::sleep(Duration::from_millis(WATCHDOG_SAMPLE_MS)).await;
                        match resident_bytes(pid) {
                            Some((bytes, same_birth)) if same_birth == birth => {
                                peak = peak.max(bytes);
                                if bytes > limit {
                                    // SAFETY: 仅对本子进程发 SIGKILL，且已复核进程身份。
                                    unsafe { libc::kill(pid as libc::c_int, SIG_KILL) };
                                    fired = true;
                                    break;
                                }
                            }
                            _ => break,
                        }
                    }
                    (peak, fired)
                }))
            }
            None => None,
        },
        _ => None,
    };

    let stdout_handle = child.stdout.take();
    let stderr_handle = child.stderr.take();
    let stdout_task = tokio::spawn(async move {
        match stdout_handle {
            Some(s) => read_capped(s).await,
            None => (Vec::new(), false),
        }
    });
    let stderr_task = tokio::spawn(async move {
        match stderr_handle {
            Some(s) => read_capped(s).await,
            None => (Vec::new(), false),
        }
    });

    let mut timed_out = false;
    let mut cancelled = false;
    let mut exit_status = None;

    tokio::select! {
        res = child.wait() => {
            exit_status = Some(res.map_err(|e| exec_err("WORKSPACE_WAIT_FAILED", e.to_string()))?);
        }
        _ = tokio::time::sleep(req.timeout) => {
            timed_out = true;
        }
        _ = cancel_gate(cancel) => {
            cancelled = true;
        }
    }

    let mut states: Vec<&'static str> = vec![ExecutionStatus::Running.as_str()];
    if timed_out || cancelled {
        states.push(if cancelled {
            ExecutionStatus::CancelRequested.as_str()
        } else {
            ExecutionStatus::TimedOut.as_str()
        });
        // 强杀并回收，避免遗留孤儿进程占用工作区资源。
        let _ = child.start_kill();
        let _ = tokio::time::timeout(Duration::from_secs(5), child.wait()).await;
    }

    // 收集输出时不再持有 `child` 的可变借用（reader 已被 spawn 成独立任务）。
    let (stdout_bytes, stdout_truncated) =
        collect(tokio::time::timeout(Duration::from_secs(5), stdout_task)).await;
    let (stderr_bytes, stderr_truncated) =
        collect(tokio::time::timeout(Duration::from_secs(5), stderr_task)).await;

    let process_gone = pid_is_gone(pid);
    let (peak_memory_bytes, watchdog_fired) = match watchdog {
        Some(handle) => {
            let joined = tokio::time::timeout(Duration::from_secs(5), handle).await;
            match joined {
                Ok(Ok((peak, fired))) => (Some(peak), fired),
                // 看门狗本身出错不能让执行结果看起来正常。
                _ => (None, false),
            }
        }
        None => (None, false),
    };
    let (exit_code, signal) = match exit_status {
        Some(st) => (st.code(), st.signal()),
        None => (None, None),
    };
    let status = classify(timed_out, cancelled, exit_code, signal);
    // 轨迹去重：超时后强杀并回收仍然是同一个状态，不重复记；取消则必须保留
    // CANCEL_REQUESTED → CANCELLED 两跳（ARCH-014 §8.1 定义的中间态）。
    if states.last() != Some(&status.as_str()) {
        states.push(status.as_str());
    }

    Ok(ExecOutcome {
        status,
        exit_code,
        signal,
        stdout: String::from_utf8_lossy(&stdout_bytes).into_owned(),
        stderr: String::from_utf8_lossy(&stderr_bytes).into_owned(),
        stdout_truncated,
        stderr_truncated,
        elapsed_ms: started.elapsed().as_millis(),
        pid,
        process_gone,
        limits_applied,
        peak_memory_bytes,
        watchdog_fired,
        states,
    })
}
