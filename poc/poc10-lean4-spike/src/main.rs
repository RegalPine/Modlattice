//! FVP1-04 Lean4 探针驱动：`lean` 编译 `.lean` 并解析 `#print axioms`，打印取证块。
//! 缺 lean（含 elan 未装 stable 工具链）→ BLOCKED 正常退出（不 panic、不伪造）。

use poc_probe_common::{RunOptions, latency_summary_ms, run};
use poc10_lean4_spike::*;
use std::path::PathBuf;
use std::time::Duration;

fn main() {
    println!("# Lean4 探针实测取证块（poc10-lean4-spike）\n");

    let ver = match lean_ready() {
        Some(v) => v,
        None => {
            println!(
                "> **环境缺件**：`lean` 未就绪（elan 已装但 stable/工具链下载因网络未完成）→ \
                 本探针记为「已结论（因环境 No-Go / BLOCKED）」，不伪造公理集/延迟。"
            );
            return;
        }
    };
    println!("- lean 版本指纹：`{ver}`");

    let dir = unique_tmpdir();
    std::fs::create_dir_all(&dir).expect("create tmpdir");
    let opts = RunOptions {
        timeout: Duration::from_secs(60),
        measure_rss: true,
        ..Default::default()
    };

    // --- 1. 两类夹具：已证 / sorry ---
    println!("\n## 1. 公理审计（`#print axioms` 派生结论）\n");
    println!("| 夹具 | 声明 | 预期 | 派生结论 | exit | peak RSS(KiB) |");
    println!("|---|---|---|---|---|---|");
    let cases = [
        ("ok", "t", "Proven", lean_ok()),
        ("sorry", "u", "HasSorry", lean_sorry()),
    ];
    for (name, decl, expect, body) in &cases {
        let path = write_lean(&dir, name, body).expect("write lean");
        let args = [path.to_string_lossy().into_owned()];
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        match run("lean", &refs, &opts) {
            Ok(out) => {
                let v = classify(&out, decl);
                let rss = out.peak_rss_bytes.map(|b| b / 1024);
                println!(
                    "| {name} | {decl} | {expect} | {v:?} | {:?} | {} |",
                    out.exit_code,
                    rss.map(|x| x.to_string()).unwrap_or_else(|| "—".into())
                );
            }
            Err(e) => println!("| {name} | {decl} | {expect} | spawn失败:{e} | — | — |"),
        }
    }

    // --- 2. 轻档延迟（lean_ok × 21）---
    println!("\n## 2. 轻档编译延迟（lean_ok × 21）\n");
    let path = write_lean(&dir, "ok2", &lean_ok()).expect("write");
    let p = path.to_string_lossy().into_owned();
    let quick = RunOptions {
        timeout: Duration::from_secs(60),
        measure_rss: false,
        ..Default::default()
    };
    let mut samples: Vec<f64> = Vec::new();
    for _ in 0..21 {
        if let Ok(out) = run("lean", &[&p], &quick) {
            samples.push(out.wall_ms as f64);
        }
    }
    let (mn, p50, p95, mx) = latency_summary_ms(&samples);
    println!(
        "- 墙钟延迟(ms)：min={mn:.1} P50={p50:.1} P95={p95:.1} max={mx:.1}（n=21 最近秩，单文件冷编译）"
    );

    println!(
        "\n> 红线：sorryAx 出现即「未证明」；核心公理（propext/Classical.choice/Quot.sound 等）外的\
         公理须登记方可采信。本轨道**无 mathlib**，能力受限如实声明，**不以 UNKNOWN 冒充**（FV-001 §6.6 V3 不支持）。"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

fn unique_tmpdir() -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "poc10-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    ));
    p
}
