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
        Some("mcp-stdio") => {
            run_mcp_stdio()?;
            Ok(())
        }
        Some(other) => {
            eprintln!("Unknown command: {other}");
            eprintln!("Available commands: version, doctor, init, serve, mcp-stdio");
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
    println!("  serve      Start local REST API + Remote MCP server");
    println!("  mcp-stdio  Run the embedded MCP server over stdio");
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

    // B08 §6：装配带真实受理入口的路由（三协议共享同一 DispatcherAdmission）。
    // 跨域来源白名单由环境变量显式给出（默认不放行任何跨域来源）。
    let allowed_origins = modlattice_local::cors::allowed_origins_from_env();
    if !allowed_origins.is_empty() {
        println!("CORS allowed origins: {}", allowed_origins.join(", "));
    }
    let state = instance.rest_app_state();
    let router =
        modlattice_rest::routes::build_router_with_state_and_origins(state, &allowed_origins);
    // B08 §8／§9：在同一 loopback 监听上挂载 Remote MCP Streamable HTTP（/mcp），
    // 复用与 REST／CLI 同一可信受理入口。
    let router = router.merge(instance.mcp_router()?);
    let dispatcher = std::sync::Arc::clone(instance.dispatcher());

    // B08 §9 启动恢复：把上次进程遗留的 CLAIMED 队列位重新回队。
    match instance.dispatcher().recover() {
        Ok(requeued) if requeued > 0 => {
            println!("Recovered {requeued} in-flight dispatch task(s) from previous run.");
        }
        Ok(_) => {}
        Err(e) => eprintln!("WARN: dispatch recovery failed: {e}; continuing."),
    }

    // B08 §9：在 Tokio Runtime 内建立 listener；绑定失败立即返回非零。
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind(&addr).await?;
        // 后台派发循环：反复领取 ACCEPTED 任务并推进到 RUNNING（B08 §1 异步执行模型）。
        // 真正的进程级执行和终态收尾属 B09。
        let dispatch_handle = tokio::spawn(run_dispatch_loop(dispatcher));
        let result = axum::serve(listener, router).await;
        dispatch_handle.abort();
        result
    })?;

    Ok(())
}

/// `mcp-stdio` 子命令：在标准输入／输出上运行嵌入式 MCP 服务（B08 §7）。
///
/// 与 `serve` 共享同一宿主装配（同一 DispatcherAdmission）；stdout 仅承载
/// JSON-RPC，诊断经 stderr，适用于 Claude Desktop／Cursor 等 stdio 客户端。
fn run_mcp_stdio() -> Result<(), Box<dyn std::error::Error>> {
    use modlattice_local::assembly::{LocalAssemblyConfig, LocalInstance};

    let config = LocalAssemblyConfig::default_local();
    let instance = LocalInstance::assemble(&config)?;
    let gateway = instance.mcp_gateway()?;

    // run_stdio 使用进程真实 stdin/stdout，不得向其打印无关内容。
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(modlattice_mcp::protocol::transport::run_stdio(gateway))?;
    Ok(())
}

/// 后台派发循环：每次把同步 `dispatch_next` 放进 `spawn_blocking`
/// （B08 §3：获取许可先于 spawn_blocking），队空则短暂休眠。
async fn run_dispatch_loop(dispatcher: std::sync::Arc<modlattice_runtime::Dispatcher>) {
    loop {
        let d = std::sync::Arc::clone(&dispatcher);
        match tokio::task::spawn_blocking(move || d.dispatch_next()).await {
            // 有进展，立即再取。
            Ok(Ok(Some(_))) => continue,
            // 队空，休眠。
            Ok(Ok(None)) => {}
            Ok(Err(e)) => eprintln!("WARN: dispatch error: {e}"),
            Err(join_err) => {
                eprintln!("WARN: dispatch task panicked: {join_err}");
                break;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
}
