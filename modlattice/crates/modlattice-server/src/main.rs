//! Modlattice Server Edition 入口（ARCH-013 §5.3）。
//!
//! 启动服务端进程，包含 REST Gateway + PostgreSQL + 隔离执行。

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
            println!("Running database migrations...");
            println!("(Skeleton: no real PostgreSQL connection yet)");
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
    println!("(Skeleton: PostgreSQL not connected, using in-memory stubs)");

    // 骨架：构建 REST Router 并启动。
    let router = modlattice_rest::create_router();
    let listener = std::net::TcpListener::bind(&addr)?;
    listener.set_nonblocking(true)?;
    let listener = tokio::net::TcpListener::from_std(listener)?;
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        axum::serve(listener, router).await
    })?;

    Ok(())
}
