//! 资源耗尽 / 中断负面用例的子进程夹具（被 `tests/` 通过 `CARGO_BIN_EXE_poc06-hog` 启动）。
//!
//! 刻意使用**同步** std 实现（不引入 tokio），以证明夹具本身不会干扰被测的调度行为。
//! 每个模式都打印一行可断言的结构化结果，便于父进程区分「配额生效」与「平台不支持」。

use poc06_workspace_exec_spike::journal::JournalEntry;
use std::io::Write;
use std::path::Path;

fn arg(args: &[String], idx: usize) -> String {
    args.get(idx).cloned().unwrap_or_default()
}

/// 打印当前进程实际观察到的 rlimit（证明配额跨 exec 传递成功）。
fn print_limits() {
    let mut out = String::from("LIMITS");
    for (name, resource) in [
        ("RLIMIT_AS", libc::RLIMIT_AS),
        ("RLIMIT_FSIZE", libc::RLIMIT_FSIZE),
        ("RLIMIT_CPU", libc::RLIMIT_CPU),
    ] {
        let mut lim = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: lim 为合法可写指针。
        let rc = unsafe { libc::getrlimit(resource, &mut lim) };
        if rc != 0 {
            out.push_str(&format!(" {name}=unavailable"));
        } else if lim.rlim_cur == libc::RLIM_INFINITY {
            out.push_str(&format!(" {name}=infinite"));
        } else {
            out.push_str(&format!(" {name}={}", lim.rlim_cur));
        }
    }
    println!("{out}");
}

/// 尝试分配 `mib` MiB 虚拟内存。失败退出码 3（配额生效），成功退出码 0（配额未强制执行）。
fn hog(mib: u64) -> i32 {
    let mut held: Vec<Vec<u8>> = Vec::new();
    let chunk = 1024 * 1024usize;
    let mut allocated = 0u64;
    while allocated < mib {
        let mut buf: Vec<u8> = Vec::new();
        if buf.try_reserve(chunk).is_err() {
            println!("HOG_FAIL want={mib} allocated={allocated}");
            return 3;
        }
        // 触碰首尾字节，避免只保留地址区间而不落地。
        buf.resize(chunk, 7);
        allocated += 1;
        held.push(buf);
    }
    println!("HOG_OK want={mib} allocated={allocated}");
    0
}

/// 连续写入 `mib` MiB 到目标文件。若 RLIMIT_FSIZE 生效，进程会被 SIGXFSZ 终止（无退出码）。
fn write_file(path: &Path, mib: u64) -> i32 {
    let mut file = match std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
    {
        Ok(f) => f,
        Err(e) => {
            eprintln!("WRITE_OPEN_FAILED {e}");
            return 4;
        }
    };
    let chunk = vec![b'x'; 1024 * 1024];
    for i in 0..mib {
        if file.write_all(&chunk).is_err() {
            println!("WRITE_FAIL written={}", i + 1);
            return 5;
        }
        let _ = file.flush();
    }
    println!("WRITE_OK written={mib}");
    0
}

/// 向 Journal 追加**半行**后 abort，制造真实的崩溃撕裂记录（§12.3 中断识别）。
fn torn(path: &Path) -> i32 {
    let entry = JournalEntry::started(
        "op-torn-1",
        "workspace.write",
        vec!["src/generated/task.rs".to_string()],
    );
    let line = serde_json::to_string(&entry).unwrap_or_default();
    let cut = line.len() / 2;
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        // 只写前半段且不带换行，随后立即 abort —— 磁盘上留下无法解析的残行。
        let _ = file.write_all(&line.as_bytes()[..cut]);
        let _ = file.flush();
    }
    println!("TORN_AT {cut}");
    std::process::abort();
}

/// 海量 stdout：验证父进程有界读取不被拖垮（§5.5 资源耗尽的另一方向）。
fn flood(kib: u64) -> i32 {
    let payload = vec![b'A'; 1024usize];
    let mut stdout = std::io::stdout().lock();
    for _ in 0..kib {
        if stdout.write_all(&payload).is_err() {
            println!("FLOOD_STOPPED");
            return 6;
        }
    }
    let _ = stdout.flush();
    println!("FLOOD_OK kib={kib}");
    0
}

/// 非法 UTF-8 输出：验证不可信输出被 lossy 处理而非 panic/报错。
fn binary_output() -> i32 {
    let mut stdout = std::io::stdout().lock();
    // 0xC3 0x28 是无效的 UTF-8 序列。
    let _ = stdout.write_all(&[0xC3, 0x28, b'A', b'B', 0xFF, 0xFE]);
    let _ = stdout.flush();
    0
}

/// 单维度 rlimit 能力探测（每个进程只探一项，避免先前的成功下发污染后续结果）。
///
/// 输出形式：`RLPROBE <name> hard=<mode> rc=<rc> errno=<errno> cur=<v> max=<v>`。
/// 目的是把「父进程管道是否生效」与「内核是否接受该配额」两个变量彻底分开。
fn rl_probe(name: &str, hard_mode: &str, mib: u64) -> i32 {
    let (label, resource) = match name {
        "as" => ("RLIMIT_AS", libc::RLIMIT_AS),
        "data" => ("RLIMIT_DATA", libc::RLIMIT_DATA),
        "rss" => ("RLIMIT_RSS", libc::RLIMIT_RSS),
        "fsize" => ("RLIMIT_FSIZE", libc::RLIMIT_FSIZE),
        "cpu" => ("RLIMIT_CPU", libc::RLIMIT_CPU),
        other => {
            eprintln!("RLPROBE_UNKNOWN {other}");
            return 2;
        }
    };
    let want = if name == "cpu" {
        mib // CPU 限额以秒计，这里直接复用参数位
    } else {
        (mib as libc::rlim_t).saturating_mul(1024 * 1024)
    };
    let hard = match hard_mode {
        "equal" => want,
        "double" => want.saturating_mul(2),
        _ => libc::RLIM_INFINITY,
    };
    let next = libc::rlimit {
        rlim_cur: want,
        rlim_max: hard,
    };
    // SAFETY: next 为合法指针。
    let rc = unsafe { libc::setrlimit(resource, &next) };
    let errno = if rc == 0 {
        0
    } else {
        std::io::Error::last_os_error().raw_os_error().unwrap_or(-1)
    };
    let mut probe = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: probe 为合法可写指针。
    let grc = unsafe { libc::getrlimit(resource, &mut probe) };
    println!(
        "RLPROBE {label} hard={hard_mode} rc={rc} errno={errno} grc={grc} cur={} max={}",
        probe.rlim_cur, probe.rlim_max
    );
    if rc == 0 { 0 } else { 1 }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = arg(&args, 0);
    let code = match mode.as_str() {
        "limits" => {
            print_limits();
            0
        }
        "hog" => hog(arg(&args, 1).parse().unwrap_or(0)),
        "rlprobe" => rl_probe(
            &arg(&args, 1),
            &arg(&args, 2),
            arg(&args, 3).parse().unwrap_or(0),
        ),
        "write" => write_file(
            Path::new(&arg(&args, 1)),
            arg(&args, 2).parse().unwrap_or(0),
        ),
        "spin" => {
            // 忙等指定毫秒，用于墙钟超时与 RLIMIT_CPU 用例。
            let millis = arg(&args, 1).parse::<u64>().unwrap_or(0);
            let start = std::time::Instant::now();
            while start.elapsed() < std::time::Duration::from_millis(millis) {
                std::hint::black_box(1u64.wrapping_mul(3));
            }
            println!("SPIN_OK {millis}");
            0
        }
        "sleep" => {
            let secs = arg(&args, 1).parse::<u64>().unwrap_or(0);
            println!("SLEEP_START");
            let _ = std::io::stdout().flush();
            std::thread::sleep(std::time::Duration::from_secs(secs.max(30)));
            println!("SLEEP_END");
            0
        }
        "torn" => torn(Path::new(&arg(&args, 1))),
        "flood" => flood(arg(&args, 1).parse().unwrap_or(0)),
        "binary" => binary_output(),
        "fail" => {
            eprintln!("FAIL_WITH_STDERR");
            arg(&args, 1).parse().unwrap_or(1)
        }
        other => {
            eprintln!("UNKNOWN_MODE {other}");
            2
        }
    };
    std::process::exit(code);
}
