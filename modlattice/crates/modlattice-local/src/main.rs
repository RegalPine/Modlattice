//! Modlattice Local Edition 入口（ARCH-013 §4.3）。
//!
//! 启动本地核心进程，包含 REST API、嵌入式 MCP 和 CLI 子模块。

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

    // 解析子命令。
    match args.get(1).map(|s| s.as_str()) {
        Some("version") => {
            println!("modlattice-local {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("doctor") => {
            run_doctor()?;
            Ok(())
        }
        Some("init") => {
            run_init()?;
            Ok(())
        }
        Some("serve") => {
            run_serve()?;
            Ok(())
        }
        Some(other) => {
            eprintln!("Unknown command: {other}");
            eprintln!("Available commands: version, doctor, init, serve");
            std::process::exit(1);
        }
        None => {
            print_usage();
            Ok(())
        }
    }
}

/// 打印使用帮助。
fn print_usage() {
    println!("Modlattice Local Edition");
    println!();
    println!("Usage: modlattice-local <command>");
    println!();
    println!("Commands:");
    println!("  version    Show version information");
    println!("  doctor     Check system requirements and data directory");
    println!("  init       Initialize local data directory");
    println!("  serve      Start local REST API server");
}

/// `doctor` 子命令：检查系统要求与数据目录完整性。
fn run_doctor() -> Result<(), Box<dyn std::error::Error>> {
    use modlattice_local::data_dir::DataDirectory;

    let data_dir = DataDirectory::new(".modlattice");
    println!("Checking Modlattice Local Edition...");
    println!();

    // 检查数据目录。
    let missing = data_dir.validate_structure();
    if missing.is_empty() {
        println!("  [OK] Data directory structure complete");
    } else {
        println!("  [WARN] Data directory issues:");
        for item in &missing {
            println!("    - {item}");
        }
        println!("  Run 'modlattice-local init' to initialize.");
    }

    println!();
    println!("Doctor check complete.");
    Ok(())
}

/// `init` 子命令：初始化本地数据目录。
fn run_init() -> Result<(), Box<dyn std::error::Error>> {
    use modlattice_local::data_dir::DataDirectory;

    let data_dir = DataDirectory::new(".modlattice");
    data_dir.ensure_structure()?;
    println!(
        "Initialized Modlattice data directory at: {}",
        data_dir.root().display()
    );
    Ok(())
}

/// `serve` 子命令：启动本地 REST API 服务器。
fn run_serve() -> Result<(), Box<dyn std::error::Error>> {
    use modlattice_local::assembly::{LocalAssemblyConfig, LocalInstance};

    let config = LocalAssemblyConfig::default_local();
    let instance = LocalInstance::assemble(&config)?;

    // 启动前检查。
    let issues = instance.preflight_check();
    if !issues.is_empty() {
        eprintln!("Preflight check found issues:");
        for issue in &issues {
            eprintln!("  - {issue}");
        }
        return Err("Preflight check failed".into());
    }

    let addr = format!(
        "{}:{}",
        config.rest_listen_addr.as_deref().unwrap_or("127.0.0.1"),
        config.rest_port.unwrap_or(3847)
    );

    println!("Starting Modlattice Local Edition...");
    println!("REST API listening on http://{addr}/api/v1/");
    println!("Press Ctrl+C to stop.");

    // 骨架：构建 axum Router 并启动服务器。
    // 后续迭代将注入真实的 CapabilityExecutor 等依赖。
    let router = modlattice_rest::create_router();
    let listener = std::net::TcpListener::bind(&addr)?;
    listener.set_nonblocking(true)?;
    let listener = tokio::net::TcpListener::from_std(listener)?;
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async { axum::serve(listener, router).await })?;

    Ok(())
}
