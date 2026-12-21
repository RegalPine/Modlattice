//! FVP1-01 Z3 探针驱动：跑真实 `z3` 子进程并打印可粘贴进报告的 Markdown 取证块。
//!
//! 用法：`cargo run -p poc07-z3-spike`。缺件时打印 BLOCKED 行并正常退出（不 panic、
//! 不伪造数据），保证 `cargo test --workspace` 门禁恒绿。

use poc_probe_common::{RunOptions, available, latency_summary_ms, run};
use poc07_z3_spike::*;
use std::path::PathBuf;
use std::time::Duration;

fn main() {
    println!("# Z3 探针实测取证块（poc07-z3-spike）\n");
    if !available("z3") {
        println!(
            "> **环境缺件**：未探测到 `z3` 可执行文件 → 本探针记为「已结论（因环境 No-Go / BLOCKED）」，不伪造性能数据。"
        );
        return;
    }
    let ver = poc_probe_common::version("z3").unwrap_or_else(|| "unknown".into());
    println!("- z3 版本指纹：`{ver}`");

    let dir = unique_tmpdir();
    std::fs::create_dir_all(&dir).expect("create tmpdir");
    let file = |name: &str, body: &str| {
        write_smt2(&dir, name, body)
            .map(|p| p.to_string_lossy().into_owned())
            .ok()
    };
    let z3_opts = RunOptions {
        timeout: Duration::from_secs(30),
        measure_rss: true,
        ..Default::default()
    };

    // --- 1. 四类夹具单次判定 ---
    println!("\n## 1. 夹具判定（原生三值 + §7.3 保真度）\n");
    println!("| 夹具 | 预期 | 原生结果 | exit | peak RSS(KiB) |");
    println!("|---|---|---|---|---|");
    let cases: [(&str, &str, String); 4] = [
        ("sat", "SAT", file("sat", &smt2_sat()).unwrap_or_default()),
        (
            "unsat",
            "UNSAT",
            file("unsat", &smt2_unsat()).unwrap_or_default(),
        ),
        (
            "unknown",
            "UNKNOWN",
            file("unknown", &smt2_unknown()).unwrap_or_default(),
        ),
        (
            "malformed",
            "Error",
            file("malformed", &smt2_malformed()).unwrap_or_default(),
        ),
    ];
    for (name, expect, path) in &cases {
        let out = run("z3", &["-smt2", path], &z3_opts).expect("run z3");
        let verdict = classify(&out);
        let rss = out.peak_rss_bytes.map(|b| b / 1024);
        println!(
            "| {name} | {expect} | {verdict:?} | {:?} | {} |",
            out.exit_code,
            rss.map(|v| v.to_string()).unwrap_or_else(|| "—".into())
        );
    }

    // --- 2. 轻档延迟（SAT 小约束 × 21）---
    println!("\n## 2. 轻档延迟与峰值 RSS（smt2_sat × 21）\n");
    let sat_file = file("sat", &smt2_sat()).unwrap_or_default();
    let mut samples: Vec<f64> = Vec::new();
    let mut rss_all: Vec<f64> = Vec::new();
    let quick = RunOptions {
        timeout: Duration::from_secs(30),
        measure_rss: true,
        ..Default::default()
    };
    for _ in 0..21 {
        let out = run("z3", &["-smt2", &sat_file], &quick).expect("run z3");
        samples.push(out.wall_ms as f64);
        if let Some(r) = out.peak_rss_bytes {
            rss_all.push(r as f64 / 1024.0);
        }
    }
    let (mn, p50, p95, mx) = latency_summary_ms(&samples);
    println!("- 墙钟延迟(ms)：min={mn:.1} P50={p50:.1} P95={p95:.1} max={mx:.1}（n=21 最近秩）");
    if !rss_all.is_empty() {
        let (rmin, rp50, rp95, rmax) = latency_summary_ms(&rss_all);
        println!(
            "- 峰值 RSS(KiB，/usr/bin/time -l 内核记账)：min={rmin:.0} P50={rp50:.0} P95={rp95:.0} max={rmax:.0}"
        );
    }

    // --- 3. PHP 组合爆炸梯度（超线性拐点）---
    println!("\n## 3. 鸽巢 PHP 梯度（UNSAT 族，测超线性）\n");
    println!("| holes | 原生 | 延迟(ms) | peak RSS(KiB) |");
    println!("|---|---|---|---|");
    for holes in [8usize, 12, 16, 20] {
        let f = file(&format!("php{holes}"), &smt2_php(holes)).unwrap_or_default();
        let out = run("z3", &["-smt2", &f], &z3_opts).expect("run z3");
        let rss = out.peak_rss_bytes.map(|b| (b / 1024) as f64).unwrap_or(0.0);
        println!(
            "| {holes} | {:?} | {:.0} | {:.0} |",
            classify(&out),
            out.wall_ms as f64,
            rss
        );
    }

    // --- 4. 超时能否被强制 ---
    println!("\n## 4. 超时强制验证\n");
    let hard = file("php_hard", &smt2_php(28)).unwrap_or_default();
    // 外部 harness 超时 1.2s 打一个重实例。
    let ext = RunOptions {
        timeout: Duration::from_millis(1200),
        measure_rss: false,
        ..Default::default()
    };
    let out_ext = run("z3", &["-smt2", &hard], &ext).expect("run z3");
    println!(
        "- 外部 SIGTERM/SIGKILL 1.2s：timed_out={} signal={:?} → 取消可强制：{}",
        out_ext.timed_out,
        out_ext.signal,
        if out_ext.timed_out {
            "是"
        } else {
            "否(该实例本就秒回)"
        }
    );
    // z3 自带 -T 超时。
    let tfile = file("php_t", &smt2_php(28)).unwrap_or_default();
    let out_t = run("z3", &["-T:1", "-smt2", &tfile], &z3_opts).expect("run z3");
    println!(
        "- z3 `-T:1` 内部超时：classify={:?}（unknown 即引擎自限）",
        classify(&out_t)
    );

    // --- 5. 畸形输入鲁棒性 ---
    println!("\n## 5. 畸形输入鲁棒性\n");
    let mal = file("malformed", &smt2_malformed()).unwrap_or_default();
    let out_mal = run("z3", &["-smt2", &mal], &quick).expect("run z3");
    println!(
        "- 非法 SMT2：exit={:?} classify={:?}（解析器不 panic，归类 Error/Unknown）",
        out_mal.exit_code,
        classify(&out_mal)
    );

    // --- 6. 红线断言 ---
    println!("\n## 6. 红线自检\n");
    let unsat_out = run(
        "z3",
        &["-smt2", &file("unsat2", &smt2_unsat()).unwrap_or_default()],
        &quick,
    )
    .expect("run z3");
    println!(
        "- smt2_unsat 返回 UNSAT：{:?} → **不得**据此宣称原始属性已证明（UNSAT 仅指该 SMT2 编码不可满足）。",
        classify(&unsat_out)
    );

    let _ = std::fs::remove_dir_all(&dir);
}

fn unique_tmpdir() -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "poc07-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    ));
    p
}
