//! FVP1-02 Alloy 探针驱动：以 `java -jar <jar> exec -f <file>` 真实运行，打印可粘贴进
//! 报告的 Markdown 取证块。缺 jar / 缺 java 时打印 BLOCKED 行并正常退出（不 panic、不伪造）。

use poc_probe_common::{RunOptions, available, latency_summary_ms, run};
use poc08_alloy_spike::*;
use std::path::PathBuf;
use std::time::Duration;

fn main() {
    println!("# Alloy 探针实测取证块（poc08-alloy-spike）\n");

    let jar = match find_alloy_jar() {
        Some(j) => j,
        None => {
            println!(
                "> **环境缺件**：未发现 Alloy 发行 jar（`alloy*.jar`）→ 记为「已结论（因环境 No-Go / BLOCKED）」，不伪造数据。"
            );
            return;
        }
    };
    if !available("java") {
        println!(
            "> **环境缺件**：未发现 `java` 可执行文件 → 记为「已结论（因环境 No-Go / BLOCKED）」。"
        );
        return;
    }
    let jar_str = jar.to_string_lossy().into_owned();
    println!("- Alloy jar：`{jar_str}`");

    let dir = unique_tmpdir();
    std::fs::create_dir_all(&dir).expect("create tmpdir");
    if let Some(v) = java_version() {
        println!("- java 版本指纹：`{v}`");
    }

    let opts = RunOptions {
        timeout: Duration::from_secs(60),
        measure_rss: true,
        cwd: Some(dir.clone()),
        ..Default::default()
    };
    let exec = |name: &str, body: &str| -> Option<poc_probe_common::ProbeOutcome> {
        let path = write_als(&dir, name, body).ok()?;
        let args = alloy_exec_args(&jar_str, &path.to_string_lossy());
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        run("java", &refs, &opts).ok()
    };

    // --- 1. 三类判定夹具 ---
    println!("\n## 1. 夹具判定（Alloy 原生结果，SAT/UNSAT 语义反直觉见 §6）\n");
    println!("| 夹具 | scope | 预期 | 原生结果 | exit | peak RSS(KiB) |");
    println!("|---|---|---|---|---|---|");
    let cases = [
        ("sat", 3, "Satisfied", als_sat(3)),
        ("proven", 4, "NoCounterexample", als_proven(4)),
        ("counter", 3, "Counterexample", als_counter(3)),
    ];
    for (name, scope, expect, body) in &cases {
        match exec(name, body) {
            Some(out) => {
                let rss = out.peak_rss_bytes.map(|b| b / 1024);
                println!(
                    "| {name} | {scope} | {expect} | {:?} | {:?} | {} |",
                    classify(&out),
                    out.exit_code,
                    rss.map(|v| v.to_string()).unwrap_or_else(|| "—".into())
                );
            }
            None => println!("| {name} | {scope} | {expect} | spawn失败 | — | — |"),
        }
    }

    // --- 2. scope 递增成本曲线（重档 n=5，min/median/max）---
    println!("\n## 2. scope 递增墙钟延迟（`check Single for N` × 5 档，含 JVM 冷启动）\n");
    println!("| scope N | 原生结果 | 延迟(ms) | peak RSS(KiB) |");
    println!("|---|---|---|---|");
    let mut samples: Vec<f64> = Vec::new();
    for n in [2usize, 4, 6, 8, 10] {
        if let Some(out) = exec(&format!("cost{n}"), &als_scope_cost(n)) {
            let rss = out.peak_rss_bytes.map(|b| (b / 1024) as f64).unwrap_or(0.0);
            samples.push(out.wall_ms as f64);
            println!(
                "| {n} | {:?} | {:.0} | {:.0} |",
                classify(&out),
                out.wall_ms as f64,
                rss
            );
        }
    }
    let (mn, p50, p95, mx) = latency_summary_ms(&samples);
    println!(
        "\n- 5 档延迟汇总(ms)：min={mn:.0} median(P50)={p50:.0} P95={p95:.0} max={mx:.0}（**n=5 小样本，禁 SLA 措辞**）"
    );

    // --- 3. 越界行为验证（BOUNDED_PASS 语义损失）---
    println!("\n## 3. scope 决定结论（有界语义红线）\n");
    // Single 断言：scope=1 无反例（宇宙仅 1 原子，断言成立）；scope=3 出反例。
    for b in [1usize, 3] {
        if let Some(out) = exec(&format!("single{b}"), &als_counter(b)) {
            println!(
                "- `check Single for {b}`：classify={:?}（scope 写入证据：结论随 bound 变化）",
                classify(&out)
            );
        }
    }
    println!(
        "\n> 红线：Alloy 在某 scope「无反例」**仅**为该有界域内的 BOUNDED_PASS，非无界证明；须附 CORE-002 §5.4 八项边界元数据。"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// 抓 `java -version` 首行（输出在 stderr）。
fn java_version() -> Option<String> {
    let out = run(
        "java",
        &["-version"],
        &RunOptions {
            timeout: Duration::from_secs(15),
            measure_rss: false,
            ..Default::default()
        },
    )
    .ok()?;
    let text = if out.stderr.trim().is_empty() {
        &out.stdout
    } else {
        &out.stderr
    };
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_string)
}

fn unique_tmpdir() -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "poc08-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    ));
    p
}
