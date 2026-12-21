//! FVP1-04 Lean4 探针集成测试。双路径：缺 lean 即跳过（保证 `cargo test --workspace` 恒绿）；
//! 存在则真实编译，断言 sorry 夹具派生 HasSorry、已证夹具派生 Proven。

use poc_probe_common::{RunOptions, run};
use poc10_lean4_spike::*;
use std::time::Duration;

fn tmpdir(tag: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("poc10test-{}-{}", std::process::id(), tag));
    std::fs::create_dir_all(&p).expect("create tmpdir");
    p
}

fn opts() -> RunOptions {
    RunOptions {
        timeout: Duration::from_secs(120),
        measure_rss: false,
        ..Default::default()
    }
}

#[test]
fn lean_sorry_detected_when_available() {
    if lean_ready().is_none() {
        eprintln!("SKIP: lean 未就绪（无 elan 工具链），跳过真实执行断言（环境缺件降级）。");
        return;
    }
    let dir = tmpdir("sorry");
    let path = write_lean(&dir, "sorry", &lean_sorry()).expect("write");
    let p = path.to_string_lossy().into_owned();
    let out = run("lean", &[&p], &opts()).expect("run lean");
    assert_eq!(
        classify(&out, "u"),
        LeanVerdict::HasSorry,
        "sorry 夹具须检出 sorryAx"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn lean_proven_detected_when_available() {
    if lean_ready().is_none() {
        eprintln!("SKIP: lean 未就绪（无 elan 工具链）。");
        return;
    }
    let dir = tmpdir("ok");
    let path = write_lean(&dir, "ok", &lean_ok()).expect("write");
    let p = path.to_string_lossy().into_owned();
    let out = run("lean", &[&p], &opts()).expect("run lean");
    assert_eq!(
        classify(&out, "t"),
        LeanVerdict::Proven,
        "trivial 证明仅依赖核心公理"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
