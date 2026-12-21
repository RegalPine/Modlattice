//! 生成工程渲染驱动（B11 §3 真实验证入口，A5 起接平台 Journal）。
//!
//! 把 Prototype 模板经**正式生成入口**（`phase4_generation::execute_indexed`）渲染到指定
//! 目录（实际落在 `<输出目录>/generated-taskflow/`）并打印产物清单，供外部真实执行
//! `cargo build/test` 与前端 `tsc/vitest/vite/playwright` 取证。没有这个入口，验证只能靠
//! 测试里的临时目录（跑完即删），证据不可复现。
//!
//! ## 摘要来源：平台 Journal，不再是驱动侧临时文件
//!
//! 每轮成功生成都把逐文件摘要追写进平台 `GenerationJournal` 主记录
//! （`<输出目录>/.modlattice/generation-journal.jsonl`），并在 SQLite `generation_records`
//! 留一条指向同一文件的索引。`--reuse` 的旧摘要**只**从该主记录回读——历史上的
//! `<输出目录>/.render-record.json` 已被退役：驱动侧一个可随手删改的 JSON 既不是平台
//! 事实，也无法证明「旧摘要来自上一轮生成」而不是来自当前磁盘字节。
//!
//! ```text
//! cargo run -p taskflow --bin taskflow-render -- /tmp/taskflow-generated
//! cargo run -p taskflow --bin taskflow-render -- /tmp/taskflow-generated --reuse
//! ```

#![allow(clippy::expect_used)]

use std::path::Path;
use std::process::ExitCode;
use taskflow::e2e::phase4_generation::{self, GenerationIndex, JOURNAL_REL, Phase4Result};

/// 驱动侧索引归属项目的固定名称（幂等键：同名复用既有行，不每轮长出一个孤儿项目）。
const DRIVER_PROJECT: &str = "taskflow-render 生成索引归属项目";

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

/// 确保驱动索引挂在一行真实 Project 上（`generation_records.project_id` 受 FK 约束）。
fn ensure_driver_project(
    repos: &modlattice_runtime::assembly::RepositorySet,
) -> Result<modlattice_kernel::ProjectId, Box<dyn std::error::Error>> {
    phase4_generation::ensure_index_project(repos.projects().as_ref(), DRIVER_PROJECT)
}

fn main() -> ExitCode {
    let Some(target) = std::env::args().nth(1) else {
        eprintln!("用法: taskflow-render <输出目录> [--reuse]");
        return ExitCode::FAILURE;
    };
    let reuse = std::env::args().skip(2).any(|a| a == "--reuse");
    if let Err(err) = run(Path::new(&target), reuse) {
        eprintln!("渲染失败: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(out: &Path, reuse: bool) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(out)?;
    // 平台持久化句柄：与 E2E 同一套 SQLite 仓储端口，索引与主记录同源。
    let repos = modlattice_runtime::assembly::RepositorySet::open_local(out)?;
    let project_id = ensure_driver_project(&repos)?;
    let generations = repos.generations();
    let index = GenerationIndex {
        repository: generations.as_ref(),
        project_id,
    };

    let result = if reuse {
        phase4_generation::regenerate_from_journal(
            out,
            "render-driver",
            "render-reuse",
            Some(&index),
        )?
    } else {
        phase4_generation::execute_indexed(out, "render-driver", "render-1", Some(&index))?
    };

    let count = print_files(&result);
    println!(
        "总计 {count} 个文件 → {}（{}）",
        result.output_dir,
        if reuse {
            "原地再生成"
        } else {
            "首轮渲染"
        }
    );
    println!(
        "Journal 主记录: {}（本轮登记 {} 条 / 累计 {} 条 / 摘要 {} / 回读 {} 路径 / DB 索引 {}）",
        JOURNAL_REL,
        result.journal["entries_recorded"],
        result.journal["entries_total"],
        result.journal["journal_digest"].as_str().unwrap_or("?"),
        result.journal["readback_paths"],
        result.journal["db_indexed"],
    );
    Ok(())
}
