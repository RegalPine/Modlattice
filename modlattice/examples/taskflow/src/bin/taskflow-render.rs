//! 生成工程渲染驱动（B11 §3 真实验证入口）。
//!
//! 把 Prototype 模板经**正式生成入口**（`phase4_generation::execute`）渲染到指定
//! 目录并打印产物清单，供外部真实执行 `cargo build/test` 与 `npm run typecheck/test`
//! 取证。没有这个入口，验证只能靠测试里的临时目录（跑完即删），证据不可复现。
//!
//! ```text
//! cargo run -p taskflow --bin taskflow-render -- /tmp/taskflow-generated
//! ```

#![allow(clippy::expect_used)]

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(target) = std::env::args().nth(1) else {
        eprintln!("用法: taskflow-render <输出目录>");
        return ExitCode::FAILURE;
    };
    let out = PathBuf::from(target);
    std::fs::create_dir_all(&out).expect("创建输出目录");

    match taskflow::e2e::phase4_generation::execute(&out, "render-driver", "render-1") {
        Ok(result) => {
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
            println!("总计 {} 个文件 → {}", files.len(), out.display());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("渲染失败: {err}");
            ExitCode::FAILURE
        }
    }
}
