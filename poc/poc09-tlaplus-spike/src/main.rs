//! FVP1-03 TLA+/TLC 探针驱动：`java -cp tla2tools.jar tlc2.TLC` 真实运行，打印可粘贴进
//! 报告的 Markdown 取证块（含状态空间八要素可得项）。缺 jar / 缺 java → BLOCKED 正常退出。

use poc_probe_common::{RunOptions, available, run};
use poc09_tlaplus_spike::*;
use std::path::PathBuf;
use std::time::Duration;

fn main() {
    println!("# TLA+/TLC 探针实测取证块（poc09-tlaplus-spike）\n");

    let jar = match find_tlaplus_jar() {
        Some(j) => j,
        None => {
            println!(
                "> **环境缺件**：未发现 `tla2tools.jar`（本机无 brew tla-plus 公式，且按硬约束不用 \
                 wget/curl 下载）→ 本探针记为「已结论（因环境 No-Go / BLOCKED）」，不伪造 exit_code/状态数。"
            );
            return;
        }
    };
    if !available("java") {
        println!("> **环境缺件**：未发现 `java` → 记为「已结论（因环境 No-Go / BLOCKED）」。");
        return;
    }
    let jar_str = jar.to_string_lossy().into_owned();
    println!("- tla2tools jar：`{jar_str}`");

    let dir = unique_tmpdir();
    std::fs::create_dir_all(&dir).expect("create tmpdir");
    let opts = RunOptions {
        timeout: Duration::from_secs(60),
        measure_rss: true,
        cwd: Some(dir.clone()),
        ..Default::default()
    };

    println!("\n## 1. 状态空间八要素（有限检查，INCOMPLETE_TRANSLATION/BOUNDED_PASS）\n");
    println!("| N | 原生结果 | states | distinct | 深度 | 延迟(ms) | peak RSS(KiB) |");
    println!("|---|---|---|---|---|---|---|");
    for n in [3usize, 6, 10, 15] {
        let tla = write_file(&dir, "Counter.tla", &tla_simple(n)).expect("write tla");
        let cfg = write_file(&dir, "Counter.cfg", cfg_invariant()).expect("write cfg");
        let args = tlc_java_args(
            &jar_str,
            &tla.to_string_lossy(),
            Some(&cfg.to_string_lossy()),
        );
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        match run("java", &refs, &opts) {
            Ok(out) => {
                let st = parse_stats(&format!("{}\n{}", out.stdout, out.stderr));
                let rss = out.peak_rss_bytes.map(|b| (b / 1024) as f64).unwrap_or(0.0);
                println!(
                    "| {n} | {:?} | {} | {} | {} | {:.0} | {:.0} |",
                    classify(&out),
                    st.states
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "—".into()),
                    st.distinct
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "—".into()),
                    st.max_depth
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "—".into()),
                    out.wall_ms as f64,
                    rss
                );
            }
            Err(e) => println!("| {n} | spawn失败:{e} | — | — | — | — | — |"),
        }
    }

    println!(
        "\n> 红线：TLC 完成仅代表**该有限状态空间已穷举**（`-success`）；无限/一般性质未被证明，\
         超限一律 BOUNDED_PASS + 边界元数据（CORE-002 §5.4）。"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

fn unique_tmpdir() -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "poc09-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    ));
    p
}
