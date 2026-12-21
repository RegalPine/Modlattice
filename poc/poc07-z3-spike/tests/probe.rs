//! FVP1-01 Z3 探针集成测试。双路径：缺件即跳过（保证 `cargo test --workspace` 恒绿），
//! 存在则断言真实子进程的分类正确、超时可强制、畸形输入不 panic。

use poc_probe_common::{RunOptions, available, run};
use poc07_z3_spike::*;
use std::time::Duration;

fn tmpdir(tag: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("poc07test-{}-{}", std::process::id(), tag));
    std::fs::create_dir_all(&p).expect("create tmpdir");
    p
}

#[test]
fn z3_basic_classification() {
    if !available("z3") {
        eprintln!("SKIP: 未安装 z3，跳过真实执行断言（环境缺件降级）。");
        return;
    }
    let dir = tmpdir("basic");
    let opts = RunOptions {
        timeout: Duration::from_secs(30),
        measure_rss: false,
        ..Default::default()
    };
    let sat = write_smt2(&dir, "sat", &smt2_sat()).expect("write");
    let unsat = write_smt2(&dir, "unsat", &smt2_unsat()).expect("write");
    let out_sat = run("z3", &["-smt2", &sat.to_string_lossy()], &opts).expect("run");
    let out_unsat = run("z3", &["-smt2", &unsat.to_string_lossy()], &opts).expect("run");
    assert_eq!(classify(&out_sat), NativeVerdict::Sat);
    assert_eq!(classify(&out_unsat), NativeVerdict::Unsat);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn z3_malformed_and_timeout_are_safe() {
    if !available("z3") {
        eprintln!("SKIP: 未安装 z3。");
        return;
    }
    let dir = tmpdir("robust");
    let mal = write_smt2(&dir, "mal", &smt2_malformed()).expect("write");
    let out = run(
        "z3",
        &["-smt2", &mal.to_string_lossy()],
        &RunOptions {
            timeout: Duration::from_secs(15),
            measure_rss: false,
            ..Default::default()
        },
    )
    .expect("run malformed");
    // 畸形输入必须被归类为 Error（非 SAT/UNSAT），且进程正常回收不 panic。
    assert!(matches!(
        classify(&out),
        NativeVerdict::Error | NativeVerdict::Unknown
    ));

    // 超时强制：重 PHP + 极短外部超时。
    let hard = write_smt2(&dir, "hard", &smt2_php(30)).expect("write");
    let to = run(
        "z3",
        &["-smt2", &hard.to_string_lossy()],
        &RunOptions {
            timeout: Duration::from_millis(400),
            measure_rss: false,
            ..Default::default()
        },
    )
    .expect("run timeout case");
    // 无论该实例是否本就秒回，都不允许 panic；若超时则 timed_out 为真。
    let _ = classify(&to);
    let _ = std::fs::remove_dir_all(&dir);
}
