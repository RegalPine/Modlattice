//! FV-P1 引擎可行性探针共享 runner。
//!
//! 职责：以真实子进程方式调用外部验证引擎（z3 / alloy / tlc / lean），统一采集
//! 退出码、信号、stdout/stderr 原文（截断）、墙钟延迟、超时是否可强制、峰值 RSS，
//! 为四份探针报告提供一致、可复现的取证底座。
//!
//! 设计约束（对齐 poc06-workspace-exec-spike 的实测教训）：
//! - **不用 tokio**：探针是同步一次性调用，保持最简。
//! - **stdout/stderr 落临时文件**：避免 `try_wait` 轮询时管道缓冲写满导致子进程阻塞死锁。
//! - **输出截断** ≤ [`OUTPUT_CAP_BYTES`]，防止被控进程用海量输出拖垮父进程。
//! - **峰值 RSS 权威通道** = 用 `/usr/bin/time -l` 包裹引擎命令并解析 `maximum resident
//!   set size`（macOS 无 `/proc`，内核记账无采样误差）；被超时强杀的样本 time 无输出，
//!   该字段为 `None`（探针报告需注明此为观测缺口，非零内存）。
//! - **取消**：超时先 `SIGTERM`（宽限 500ms）再 `SIGKILL`，复核进程已消失。
//!   Darwin 上 `RLIMIT_AS` 不可内核强制内存上限（poc06 §4.4 已证），故只做「观测 + 强杀」。

use std::fs::{self, File};
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// 子进程输出采集上限。超出即截断并回报，防止资源耗尽类失效模式反噬父进程。
pub const OUTPUT_CAP_BYTES: usize = 64 * 1024;

/// macOS 内置 `/usr/bin/time`，`-l` 输出含 `maximum resident set size`（字节）。
pub const TIME_BIN: &str = "/usr/bin/time";

/// 进程内递增序号，配合 pid + 时间戳生成唯一 temp 后缀。
static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// 一次受控执行的可选参数。
#[derive(Debug, Clone)]
pub struct RunOptions {
    /// 墙钟超时；到期即 SIGTERM→宽限→SIGKILL。
    pub timeout: Duration,
    /// 工作目录（None = 继承当前）。
    pub cwd: Option<PathBuf>,
    /// 是否用 `/usr/bin/time -l` 包裹以采集峰值 RSS。
    pub measure_rss: bool,
    /// 传给引擎的额外环境变量（如覆盖 PATH 指向 jar）。
    pub envs: Vec<(String, String)>,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(120),
            cwd: None,
            measure_rss: true,
            envs: Vec::new(),
        }
    }
}

/// 一次受控执行的结果快照（对应探针报告的量化取证项）。
#[derive(Debug, Clone, Default)]
pub struct ProbeOutcome {
    /// 实际被调用的引擎程序名（不含 time 包裹）。
    pub program: String,
    /// 正常退出码；被信号终止时为 None。
    pub exit_code: Option<i32>,
    /// 终止信号编号（如 SIGKILL=9）；正常退出为 None。
    pub signal: Option<i32>,
    /// stdout 原文（可能被截断）。
    pub stdout: String,
    /// stderr 原文（可能被截断）。
    pub stderr: String,
    /// stdout 是否被截断。
    pub stdout_truncated: bool,
    /// 是否因超时被强制取消。
    pub timed_out: bool,
    /// 墙钟延迟（毫秒）。
    pub wall_ms: u128,
    /// 峰值 RSS（字节）；time 包裹缺失或被强杀时为 None。
    pub peak_rss_bytes: Option<u64>,
}

impl ProbeOutcome {
    /// 进程是否成功启动并运行到结束（区分「引擎缺件」与「引擎报错」）。
    pub fn ran(&self) -> bool {
        self.exit_code.is_some() || self.signal.is_some()
    }
}

/// 探测某程序是否可执行（`--version` / `-version` 任一能拉起即视为存在）。
pub fn available(program: &str) -> bool {
    version(program).is_some()
}

/// 抓取引擎版本指纹（首行非空文本）；缺件或无版本旗标返回 None。
pub fn version(program: &str) -> Option<String> {
    // java -cp jar 形式无法用 --version 探活，由调用方用 available(jar) 判定；
    // 这里覆盖直接可调的二进制（z3 / lean）。
    for flag in ["--version", "-version", "--help"] {
        let opts = RunOptions {
            timeout: Duration::from_secs(10),
            measure_rss: false,
            ..Default::default()
        };
        if let Ok(out) = run(program, &[flag], &opts) {
            if out.timed_out {
                continue;
            }
            let text = if out.stdout.trim().is_empty() {
                &out.stderr
            } else {
                &out.stdout
            };
            if let Some(line) = text.lines().map(str::trim).find(|l| !l.is_empty()) {
                return Some(line.to_string());
            }
        }
    }
    None
}

/// 以受控方式运行外部程序，返回 [`ProbeOutcome`]。spawn 失败以 `io::Result::Err` 传播
/// （调用方应先 [`available`] 探活，或据此走「环境缺件」降级）。
pub fn run(program: &str, args: &[&str], opts: &RunOptions) -> io::Result<ProbeOutcome> {
    let stamp = std::process::id();
    // 每次调用生成唯一后缀：同进程内并发探针运行/并行测试若共用 temp 路径会互相截断/删除。
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir();
    let out_path = dir.join(format!("pocprobe-{stamp}-{seq}-{nonce}-out.log"));
    let err_path = dir.join(format!("pocprobe-{stamp}-{seq}-{nonce}-err.log"));
    let meta_path = dir.join(format!("pocprobe-{stamp}-{seq}-{nonce}-time.log"));

    // 组装真实命令：measure_rss 时用 /usr/bin/time -l 包裹。
    let (real_prog, real_args): (String, Vec<String>) = if opts.measure_rss {
        let mut v = vec![
            "-l".to_string(),
            "-o".to_string(),
            meta_path.to_string_lossy().into_owned(),
            program.to_string(),
        ];
        v.extend(args.iter().map(|s| s.to_string()));
        (TIME_BIN.to_string(), v)
    } else {
        (
            program.to_string(),
            args.iter().map(|s| s.to_string()).collect(),
        )
    };

    let out_file = File::create(&out_path)?;
    let err_file = File::create(&err_path)?;
    let mut cmd = Command::new(&real_prog);
    cmd.args(&real_args)
        .stdout(Stdio::from(out_file))
        .stderr(Stdio::from(err_file));
    if let Some(cwd) = &opts.cwd {
        cmd.current_dir(cwd);
    }
    for (k, v) in &opts.envs {
        cmd.env(k, v);
    }

    let start = Instant::now();
    let mut child: Child = cmd.spawn()?;
    let pid = child.id() as i32;

    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if start.elapsed() >= opts.timeout {
                    timed_out = true;
                    force_cancel(&mut child, pid);
                    break child.wait()?;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => {
                cleanup(&[&out_path, &err_path, &meta_path]);
                return Err(e);
            }
        }
    };

    let wall_ms = start.elapsed().as_millis();
    let (stdout, stdout_truncated) = read_capped(&out_path);
    let (stderr, _) = read_capped(&err_path);
    let peak_rss_bytes = if opts.measure_rss {
        parse_time_maxrss(&meta_path)
    } else {
        None
    };

    cleanup(&[&out_path, &err_path, &meta_path]);

    Ok(ProbeOutcome {
        program: program.to_string(),
        exit_code: status.code(),
        signal: status.signal(),
        stdout,
        stderr,
        stdout_truncated,
        timed_out,
        wall_ms,
        peak_rss_bytes,
    })
}

/// 超时强制取消：先 SIGTERM，宽限 500ms 内若未退出则 SIGKILL，最后由调用方 reap。
fn force_cancel(child: &mut Child, pid: i32) {
    // SAFETY: 仅向已知的子进程 pid 发送 SIGTERM；pid 来自刚 spawn 的 Child::id()。
    let signaled = unsafe { libc::kill(pid, libc::SIGTERM) };
    if signaled != 0 {
        // SIGTERM 失败（进程可能已退）——直接走 SIGKILL。
        let _ = child.kill();
        return;
    }
    let grace = Instant::now();
    while grace.elapsed() < Duration::from_millis(500) {
        if let Ok(Some(_)) = child.try_wait() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
}

/// 读取文件前 OUTPUT_CAP_BYTES 字节为字符串，返回内容与是否被截断。
fn read_capped(path: &Path) -> (String, bool) {
    match fs::read(path) {
        Ok(bytes) => {
            let truncated = bytes.len() > OUTPUT_CAP_BYTES;
            let take = bytes.len().min(OUTPUT_CAP_BYTES);
            (
                String::from_utf8_lossy(&bytes[..take]).into_owned(),
                truncated,
            )
        }
        Err(_) => (String::new(), false),
    }
}

/// 解析 `/usr/bin/time -l` 输出里的 `maximum resident set size  <bytes>`。
fn parse_time_maxrss(meta: &Path) -> Option<u64> {
    let text = fs::read_to_string(meta).ok()?;
    for line in text.lines() {
        if line.contains("maximum resident set size") {
            if let Some(tok) = line
                .split_whitespace()
                .rev()
                .find_map(|w| w.parse::<u64>().ok())
            {
                return Some(tok);
            }
        }
    }
    None
}

fn cleanup(paths: &[&PathBuf]) {
    for p in paths {
        let _ = fs::remove_file(p);
    }
}

/// 最近秩法分位数（q ∈ (0,1]）；空样本返回 0.0。
pub fn quantile(samples: &[f64], q: f64) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut s = samples.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = ((q * s.len() as f64).ceil() as usize).clamp(1, s.len()) - 1;
    s[idx]
}

/// 延迟样本汇总：(min, p50, p95, max) 毫秒。
pub fn latency_summary_ms(samples_ms: &[f64]) -> (f64, f64, f64, f64) {
    if samples_ms.is_empty() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let mut s = samples_ms.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    (
        s[0],
        quantile(&s, 0.50),
        quantile(&s, 0.95),
        *s.last().unwrap_or(&0.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantile_matches_order_statistics() {
        let s: Vec<f64> = (1..=21).map(|i| i as f64).collect();
        assert_eq!(quantile(&s, 0.50), 11.0);
        assert_eq!(quantile(&s, 0.95), 20.0);
        assert_eq!(quantile(&[], 0.5), 0.0);
    }

    #[test]
    fn runs_echo_and_captures_output() {
        let out = run(
            "/bin/echo",
            &["hi"],
            &RunOptions {
                measure_rss: false,
                ..Default::default()
            },
        )
        .expect("spawn /bin/echo");
        assert_eq!(out.exit_code, Some(0));
        assert!(
            out.stdout.contains("hi"),
            "stdout 应捕获 echo 输出: {:?}",
            out.stdout
        );
        assert!(!out.timed_out);
    }

    #[test]
    fn timeout_is_enforced_on_sleep() {
        let out = run(
            "/bin/sleep",
            &["30"],
            &RunOptions {
                timeout: Duration::from_millis(200),
                measure_rss: false,
                ..Default::default()
            },
        )
        .expect("spawn /bin/sleep");
        assert!(out.timed_out, "sleep 30 应在 200ms 内被强制取消");
    }

    #[test]
    fn missing_program_propagates_spawn_error() {
        let res = run(
            "definitely-not-a-real-engine-xyz",
            &[],
            &RunOptions {
                measure_rss: false,
                ..Default::default()
            },
        );
        assert!(res.is_err(), "缺件程序应 spawn 失败而非 panic");
    }
}
