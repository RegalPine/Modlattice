//! 生成工程渲染驱动（B11 §3 真实验证入口）。
//!
//! 把 Prototype 模板经**正式生成入口**（`phase4_generation::execute`）渲染到指定
//! 目录（实际落在 `<输出目录>/generated-taskflow/`）并打印产物清单，供外部真实执行
//! `cargo build/test` 与 `npm run typecheck/test` 取证。没有这个入口，验证只能靠
//! 测试里的临时目录（跑完即删），证据不可复现。
//!
//! 每次成功渲染都会把结果（含逐文件摘要，GP-E13 口径）落到 `<输出目录>/.render-record.json`。
//! `--reuse` 读取该记录中的**上次生成摘要**做原地再生成，用于取证「重复生成确定性」
//! 与「用户编辑冲突」——摘要来源是上一轮生成记录，不是当前磁盘字节。
//!
//! ```text
//! cargo run -p taskflow --bin taskflow-render -- /tmp/taskflow-generated
//! cargo run -p taskflow --bin taskflow-render -- /tmp/taskflow-generated --reuse
//! ```

#![allow(clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use taskflow::e2e::phase4_generation::Phase4Result;

const RECORD: &str = ".render-record.json";

fn print_files(result: &Phase4Result) -> usize {
    let files = result.generated_files["files"]
        .as_array()
        .expect("generated_files.files");
    for file in files {
        println!(
            "{}\t{} bytes\t{}",
            file["path"].as_str().unwrap_or("?"),
            file["size_bytes"].as_u64().unwrap_or(0),
            file["content_hash"].as_str().unwrap_or("?")
        );
    }
    files.len()
}

fn persist(out: &Path, result: &Phase4Result) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(result)?;
    std::fs::write(out.join(RECORD), json)?;
    Ok(())
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(target) = args.next() else {
        eprintln!("用法: taskflow-render <输出目录> [--reuse]");
        return ExitCode::FAILURE;
    };
    let reuse = args.any(|a| a == "--reuse");
    let out = PathBuf::from(target);
    if let Err(err) = run(&out, reuse) {
        eprintln!("渲染失败: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(out: &Path, reuse: bool) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(out)?;
    let result = if reuse {
        let raw = std::fs::read_to_string(out.join(RECORD))?;
        let previous: Phase4Result = serde_json::from_str(&raw)?;
        let result = taskflow::e2e::phase4_generation::regenerate(
            out,
            "render-driver",
            "render-reuse",
            &previous,
        )?;
        persist(out, &result)?;
        println!(
            "原地再生成 {} 个产物（消费 {} 登记的上次生成摘要）",
            print_files(&result),
            out.join(RECORD).display()
        );
        return Ok(());
    } else {
        taskflow::e2e::phase4_generation::execute(out, "render-driver", "render-1")?
    };

    let count = print_files(&result);
    persist(out, &result)?;
    println!(
        "总计 {count} 个文件 → {}（记录: {}）",
        result.output_dir,
        out.join(RECORD).display()
    );
    Ok(())
}
