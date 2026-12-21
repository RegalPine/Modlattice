//! `modlattice` CLI 入口（MLT-ARCH-014 §5 / MLT-14-03）。
//!
//! B08 §6／§300：业务命令经 [`modlattice_cli::rest_client::RestClient`] 作为宿主 REST 的 HTTP 客户端
//! **真调用／回读**，并以错误模型决定退出码；未知命令由 clap 拒绝（非 0），
//! 无可达宿主或未接线端点按 `RESOURCE_UNAVAILABLE`（10）退出，绝不伪造成功。

use clap::Parser;

use modlattice_cli::commands::Cli;
use modlattice_cli::exit_codes;
use modlattice_cli::rest_client::{CallOutcome, RestClient, no_host};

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
    use modlattice_cli::commands::Commands;
    use modlattice_cli::output::{OutputFormat, render, render_message};

    let format = match cli.output {
        modlattice_cli::commands::OutputArg::Human => OutputFormat::Human,
        modlattice_cli::commands::OutputArg::Json => OutputFormat::Json,
        modlattice_cli::commands::OutputArg::Markdown => OutputFormat::Markdown,
    };

    // `version` 为本地真实成功命令，不经宿主。
    if matches!(cli.command, Commands::Version) {
        let msg = format!("modlattice {}", env!("CARGO_PKG_VERSION"));
        println!("{}", render_message(&msg, format));
        return Ok(());
    }

    // 业务命令：有宿主则经 REST 真调用，无宿主则按错误模型报告资源不可用。
    let outcome = match cli.base_url.as_deref() {
        Some(base) => RestClient::new(base).dispatch(&cli.command),
        None => no_host(),
    };

    match outcome {
        CallOutcome::Success(data) => {
            println!("{}", render(&data, format));
            Ok(())
        }
        failure => {
            let response = failure.to_error_response().expect("失败分支必携带错误响应");
            eprintln!("{}", render(&response, format));
            Err(exit_codes::from_error_code(&response.error_code))
        }
    }
}
