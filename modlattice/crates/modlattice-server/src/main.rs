//! Modlattice Server Edition 入口（ARCH-013 §5.3）。
//!
//! 启动服务端进程，包含 REST Gateway + SQLite + 隔离执行。

use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        Some("version") => {
            println!("modlattice-server {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("migrate") => {
            use modlattice_server::server_assembly::ServerAssembly;

            println!("Running database migrations...");
            // 真实装配：在 SQLite 数据目录上打开仓储集合（内嵌迁移随打开施加）。
            let assembly = ServerAssembly::assemble(
                modlattice_server::server_assembly::ServerAssemblyConfig::from_env(),
            )?;
            println!(
                "迁移就绪，SQLite 仓储已打开（监听目标 {}）。",
                assembly.listen_addr()
            );
            Ok(())
        }
        Some("serve") | None => {
            run_serve()?;
            Ok(())
        }
        Some(other) => {
            eprintln!("Unknown command: {other}");
            eprintln!("Available commands: version, migrate, serve");
            std::process::exit(1);
        }
    }
}

fn run_serve() -> Result<(), Box<dyn std::error::Error>> {
    use modlattice_server::server_assembly::ServerAssemblyConfig;

    let config = ServerAssemblyConfig::from_env();
    let addr = format!("{}:{}", config.rest_listen_addr, config.rest_port);

    println!("Starting Modlattice Server Edition...");
    println!("REST API listening on http://{addr}/api/v1/");
    println!("(Skeleton: SQLite 仓储已就绪, REST/Scoped RepositorySet 逐端点接线仍属未完成范围)");

    // 骨架：构建 REST Router 并启动（§349 SQLite RepositorySet 已就绪于 ServerAssembly，
    // 逐端点接线进 REST/MCP 宿主仍属本批未完成范围）。
    let router = modlattice_rest::create_router();
    let listener = std::net::TcpListener::bind(&addr)?;
    listener.set_nonblocking(true)?;
    let listener = tokio::net::TcpListener::from_std(listener)?;
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async { axum::serve(listener, router).await })?;

    Ok(())
}
