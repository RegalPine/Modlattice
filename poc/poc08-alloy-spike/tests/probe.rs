//! FVP1-02 Alloy 探针集成测试。双路径：缺 jar / 缺 java 即跳过（保证 `cargo test --workspace`
//! 恒绿）；存在则真实运行断言分类正确、反例夹具确实产出反例。

use poc_probe_common::{RunOptions, available, run};
use poc08_alloy_spike::*;
use std::time::Duration;

fn tmpdir(tag: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("poc08test-{}-{}", std::process::id(), tag));
    std::fs::create_dir_all(&p).expect("create tmpdir");
    p
}

/// 环境是否具备真实跑 Alloy 的条件（返回 jar 路径字符串）。
fn ready() -> Option<String> {
    let jar = find_alloy_jar()?;
    if !available("java") {
        return None;
    }
    Some(jar.to_string_lossy().into_owned())
}

#[test]
fn alloy_counterexample_fixture_yields_counterexample() {
    let Some(jar_str) = ready() else {
        eprintln!("SKIP: 缺 Alloy jar 或 java，跳过真实执行断言（环境缺件降级）。");
        return;
    };
    let dir = tmpdir("ce");
    let path = write_als(&dir, "counter", &als_counter(3)).expect("write");
    let args = alloy_exec_args(&jar_str, &path.to_string_lossy());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = run(
        "java",
        &refs,
        &RunOptions {
            timeout: Duration::from_secs(90),
            measure_rss: false,
            cwd: Some(dir.clone()),
            ..Default::default()
        },
    )
    .expect("run java");
    assert_eq!(
        classify(&out),
        AlloyVerdict::Counterexample,
        "反例夹具应产出 Counterexample"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn alloy_proven_fixture_yields_no_counterexample() {
    let Some(jar_str) = ready() else {
        eprintln!("SKIP: 缺 Alloy jar 或 java。");
        return;
    };
    let dir = tmpdir("proven");
    let path = write_als(&dir, "proven", &als_proven(4)).expect("write");
    let args = alloy_exec_args(&jar_str, &path.to_string_lossy());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = run(
        "java",
        &refs,
        &RunOptions {
            timeout: Duration::from_secs(90),
            measure_rss: false,
            cwd: Some(dir.clone()),
            ..Default::default()
        },
    )
    .expect("run java");
    assert_eq!(classify(&out), AlloyVerdict::NoCounterexample);
    let _ = std::fs::remove_dir_all(&dir);
}
