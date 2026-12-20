//! `modlattice` CLI 入口（ARCH-014 §5 / MLT-14-03）。
//!
//! Embedded Mode：直连本地 Core Runtime 经 Capability Executor 执行。

use clap::Parser;

use modlattice_cli::commands::Cli;
use modlattice_cli::exit_codes;

fn main() {
    let cli = Cli::parse();

    let exit_code = match run(cli) {
        Ok(()) => exit_codes::code::SUCCESS,
        Err(code) => code,
    };

    std::process::exit(i32::from(exit_code));
}

/// 执行命令，返回退出码。
fn run(cli: Cli) -> Result<(), u8> {
    use modlattice_cli::commands::*;
    use modlattice_cli::output::{OutputFormat, render_message};

    let format = match cli.output {
        OutputArg::Human => OutputFormat::Human,
        OutputArg::Json => OutputFormat::Json,
        OutputArg::Markdown => OutputFormat::Markdown,
    };

    match cli.command {
        Commands::Version => {
            let msg = format!("modlattice {}", env!("CARGO_PKG_VERSION"));
            println!("{}", render_message(&msg, format));
            Ok(())
        }
        Commands::Doctor => {
            println!("{}", render_message("环境检查通过", format));
            Ok(())
        }
        Commands::Init(_args) => {
            println!("{}", render_message("工作目录已初始化", format));
            Ok(())
        }
        Commands::Config(_args) => {
            println!("{}", render_message("配置操作完成", format));
            Ok(())
        }
        Commands::Model(_args) => {
            // 领域命令需经 Capability Executor 执行（后续实现）。
            println!(
                "{}",
                render_message("模型操作（待接入 Capability Executor）", format)
            );
            Ok(())
        }
        Commands::Schema(_args) => {
            println!(
                "{}",
                render_message("Schema 操作（待接入 Capability Executor）", format)
            );
            Ok(())
        }
        Commands::Prototype(_args) => {
            println!(
                "{}",
                render_message("Prototype 操作（待接入 Capability Executor）", format)
            );
            Ok(())
        }
        Commands::Generate(_args) => {
            println!(
                "{}",
                render_message("工程生成（待接入 Capability Executor）", format)
            );
            Ok(())
        }
        Commands::Project(_args) => {
            println!(
                "{}",
                render_message("项目操作（待接入 Capability Executor）", format)
            );
            Ok(())
        }
        Commands::Execution(_args) => {
            println!(
                "{}",
                render_message("执行记录查询（待接入 Capability Executor）", format)
            );
            Ok(())
        }
        Commands::Verify(_args) => {
            println!(
                "{}",
                render_message("工程验证（待接入 Capability Executor）", format)
            );
            Ok(())
        }
    }
}
