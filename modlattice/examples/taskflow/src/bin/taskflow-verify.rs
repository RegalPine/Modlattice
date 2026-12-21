//! 生成工程真实构建／测试验证驱动（B11 §3 取证入口）。
//!
//! 复用 phase5 的**受控执行底座**（`modlattice-runtime::worker`）对已渲染的生成工程
//! 真实跑 `cargo build --offline` + `cargo test --offline`，并打印持久化证据
//! （命令、真实退出码、耗时、stdout/stderr 摘要）。判定唯一依据是真实退出码，
//! 文件是否存在不参与成功判定。
//!
//! ```text
//! cargo run -p taskflow --bin taskflow-verify -- ../.verify-taskflow/gen6/generated-taskflow
//! ```
//!
//! 与门禁里的 `MODLATTICE_TASKFLOW_REAL_BUILD` 分支同源，但可在取证时单独复现。

#![allow(clippy::expect_used)]

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(target) = std::env::args().nth(1) else {
        eprintln!("用法: taskflow-verify <生成工程目录>");
        return ExitCode::FAILURE;
    };
    let dir = PathBuf::from(target);
    // 受控执行底座用 work_root 直接拼 cwd：相对路径会拼出假路径被策略拒绝，故先规范化为绝对路径。
    let dir = dir.canonicalize().unwrap_or_else(|e| {
        eprintln!("解析生成工程目录失败（{}）: {e}", dir.display());
        std::process::exit(1);
    });
    if !dir.join("Cargo.toml").exists() {
        eprintln!("目标不是 cargo 工程：{}", dir.display());
        return ExitCode::FAILURE;
    }

    match taskflow::e2e::phase5_verification::verify_project(&dir, "b11-frontend-verify") {
        Ok(result) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&result.build_test_results).expect("序列化验证证据")
            );
            println!(
                "验证结论: {} / build 退出码 {} / test 退出码 {}",
                result.verification_report["status"].as_str().unwrap_or("?"),
                result.verification_report["build_exit_code"],
                result.verification_report["test_exit_code"]
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("真实 Build/Test 未通过: {err}");
            ExitCode::FAILURE
        }
    }
}
