//! FVP1-03 TLA+/TLC 探针集成测试。双路径：缺 jar / 缺 java 即跳过（保证 `cargo test
//! --workspace` 恒绿）；存在则真实运行断言有限计数 spec 完成并采到状态数。

use poc_probe_common::{RunOptions, available, run};
use poc09_tlaplus_spike::*;
use std::time::Duration;

fn tmpdir(tag: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("poc09test-{}-{}", std::process::id(), tag));
    std::fs::create_dir_all(&p).expect("create tmpdir");
    p
}

#[test]
fn tlc_simple_spec_completes_when_available() {
    let Some(jar) = find_tlaplus_jar() else {
        eprintln!("SKIP: 缺 tla2tools.jar，跳过真实执行断言（环境缺件降级）。");
        return;
    };
    if !available("java") {
        eprintln!("SKIP: 缺 java。");
        return;
    }
    let jar_str = jar.to_string_lossy().into_owned();
    let dir = tmpdir("run");
    let tla = write_file(&dir, "Counter.tla", &tla_simple(4)).expect("write tla");
    let cfg = write_file(&dir, "Counter.cfg", cfg_invariant()).expect("write cfg");
    let args = tlc_java_args(
        &jar_str,
        &tla.to_string_lossy(),
        Some(&cfg.to_string_lossy()),
    );
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = run(
        "java",
        &refs,
        &RunOptions {
            timeout: Duration::from_secs(120),
            measure_rss: false,
            cwd: Some(dir.clone()),
            ..Default::default()
        },
    )
    .expect("run java");
    assert_eq!(
        classify(&out),
        TlcVerdict::Completed,
        "有限计数 spec 应穷举完成"
    );
    let st = parse_stats(&format!("{}\n{}", out.stdout, out.stderr));
    assert!(
        st.states.is_some() && st.states >= Some(1),
        "应采到 states 计数: {st:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
