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
        _ => {
            let error = modlattice_capability::CapabilityError::new(
                modlattice_capability::CapabilityErrorKind::DependencyUnavailable,
                "CLI 尚未接入真实应用服务，未执行操作",
            );
            let response =
                modlattice_adapter_common::error_response::ErrorResponse::from_capability_error(
                    &error,
                );
            eprintln!("{}", modlattice_cli::output::render(&response, format));
            Err(exit_codes::from_error_code(error.code()))
        }
    }
}
