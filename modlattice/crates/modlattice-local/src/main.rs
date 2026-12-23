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
        Some("delegate") => {
            run_delegate(&args)?;
            Ok(())
        }
        Some("revoke") => {
            run_revoke(&args)?;
            Ok(())
        }
        Some("delegations") => {
            run_delegations(&args)?;
            Ok(())
        }
        Some(other) => {
            eprintln!("Unknown command: {other}");
            eprintln!(
                "Available commands: version, doctor, init, serve, mcp-stdio, delegate, revoke, delegations"
            );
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
    println!("  delegate   Issue an agent delegation for the §8.2 MCP execution channel");
    println!(
        "             [--scope a,b|json] [--risk R0..R3] [--ttl-days N] [--agent <id>] [--principal <id>]"
    );
    println!("  revoke     Revoke a delegation by id: revoke <delegation_id>");
    println!("  delegations List issued delegations [--agent <id>] (defaults to the local agent)");
}

/// `doctor` 子命令：检查系统要求与数据目录完整性。
fn run_doctor() -> Result<(), Box<dyn std::error::Error>> {
    use modlattice_local::data_dir::{self, DataDirectory};

    let data_dir = DataDirectory::new(data_dir::default_data_dir());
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
    use modlattice_local::data_dir::{self, DataDirectory};

    let data_dir = DataDirectory::new(data_dir::default_data_dir());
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

/// 解析 `--name value` 或 `--name=value` 形式的旗标值（从子命令之后的参数区扫描）。
fn flag_value(args: &[String], name: &str) -> Option<String> {
    let mut iter = args.iter().skip(2);
    while let Some(arg) = iter.next() {
        if let Some(rest) = arg.strip_prefix(&format!("{name}=")) {
            return Some(rest.to_string());
        }
        if arg == name {
            return iter.next().cloned();
        }
    }
    None
}

/// 把 `--scope` 文本归一为 JSON 数组字符串：以 `[` 开头视为已是 JSON（校验可解析），
/// 否则按逗号分隔（默认 `*`）。产出必须是字符串数组，供 resolver 回读。
fn scope_to_json(text: &str) -> Result<String, Box<dyn std::error::Error>> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(String::from(r#"["*"]"#));
    }
    if trimmed.starts_with('[') {
        let parsed: Vec<String> = serde_json::from_str(trimmed)
            .map_err(|e| format!("--scope 作为 JSON 数组解析失败: {e}"))?;
        return serde_json::to_string(&parsed).map_err(Into::into);
    }
    let parts: Vec<String> = trimmed
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect();
    let parts = if parts.is_empty() {
        vec![String::from("*")]
    } else {
        parts
    };
    serde_json::to_string(&parts).map_err(Into::into)
}

/// 打开本地数据目录上的 SQLite 存储（自动建目录 + 跑迁移，保证 `delegations` 表就绪）。
fn open_local_store() -> Result<modlattice_storage_sqlite::SqliteStore, Box<dyn std::error::Error>>
{
    use modlattice_local::data_dir::{self, DataDirectory};

    let dir = DataDirectory::new(data_dir::default_data_dir());
    dir.ensure_structure()?;
    let store = modlattice_storage_sqlite::SqliteStore::open(dir.root())?;
    Ok(store)
}

/// `delegate` 子命令：宿主可信侧签发一条 Agent 委托（§8.2 委托签发通道）。
///
/// 缺省：`agent`=本地稳定 mcp_agent_id、`principal`=agent、`scope=["*"]`、`risk=R1`、`ttl=30d`。
fn run_delegate(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    use modlattice_kernel::{ActorId, Timestamp};
    use modlattice_local::data_dir::DataDirectory;
    use modlattice_repository::DelegationRepository;

    let dir = DataDirectory::new(modlattice_local::data_dir::default_data_dir());
    let agent = match flag_value(args, "--agent") {
        Some(raw) => ActorId::parse(&raw)?.to_text(),
        None => dir.mcp_agent_id().to_text(),
    };
    let principal = match flag_value(args, "--principal") {
        Some(raw) => ActorId::parse(&raw)?.to_text(),
        None => agent.clone(),
    };
    let risk = flag_value(args, "--risk").unwrap_or_else(|| "R1".to_string());
    if !matches!(risk.as_str(), "R0" | "R1" | "R2" | "R3") {
        return Err(format!("--risk 必须是 R0/R1/R2/R3，收到 {risk:?}").into());
    }
    let ttl_days: i64 = flag_value(args, "--ttl-days")
        .unwrap_or_else(|| "30".to_string())
        .parse()
        .map_err(|_| "--ttl-days 必须是整数天数")?;
    let capability_scope =
        scope_to_json(&flag_value(args, "--scope").unwrap_or_else(|| "*".into()))?;
    let resource_scope =
        scope_to_json(&flag_value(args, "--resource-scope").unwrap_or_else(|| "*".into()))?;

    let now = Timestamp::now_utc();
    let ttl_nanos = i128::from(ttl_days) * 86_400 * 1_000_000_000;
    let expires_nanos = now
        .unix_nanos()
        .checked_add(ttl_nanos)
        .ok_or("--ttl-days 过大，溢出可表示时间范围")?;
    let expires_at = Timestamp::from_unix_nanos(expires_nanos)?.to_canonical_text();

    let record = modlattice_repository::DelegationRecord {
        delegation_id: format!("dlg-{}", modlattice_kernel::EntityId::now_v7().to_text()),
        principal_id: principal,
        agent_id: agent,
        project_scope: flag_value(args, "--project"),
        capability_scope,
        resource_scope,
        risk_limit: risk.clone(),
        expires_at: expires_at.clone(),
        revocation_status: "ACTIVE".to_string(),
        created_at: now.to_canonical_text(),
    };
    let store = open_local_store()?;
    DelegationRepository::create(&store, &record)?;
    println!("Issued delegation {}", record.delegation_id);
    println!("  agent     = {}", record.agent_id);
    println!("  principal = {}", record.principal_id);
    println!("  scope     = {}", record.capability_scope);
    println!("  risk      = {risk}");
    println!("  expires   = {expires_at}");
    Ok(())
}

/// `revoke` 子命令：按 delegation_id 撤销委托（置 REVOKED，保留审计历史）。
fn run_revoke(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    use modlattice_repository::DelegationRepository;

    let id = args
        .get(2)
        .filter(|value| !value.starts_with("--"))
        .cloned()
        .ok_or("用法: modlattice-local revoke <delegation_id>")?;
    let store = open_local_store()?;
    let changed = DelegationRepository::revoke(&store, &id)?;
    if changed == 0 {
        println!("No active delegation named {id} to revoke (不存在或已撤销/过期)");
    } else {
        println!("Revoked delegation {id}");
    }
    Ok(())
}

/// `delegations` 子命令：列出某 Agent 的委托（缺省列出本地稳定 agent）。
fn run_delegations(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    use modlattice_kernel::ActorId;
    use modlattice_local::data_dir::DataDirectory;
    use modlattice_repository::{DelegationRepository, Page};

    let dir = DataDirectory::new(modlattice_local::data_dir::default_data_dir());
    let agent = match flag_value(args, "--agent") {
        Some(raw) => ActorId::parse(&raw)?.to_text(),
        None => dir.mcp_agent_id().to_text(),
    };
    let store = open_local_store()?;
    let page = DelegationRepository::list_for_agent(&store, &agent, Page::first())?;
    if page.items.is_empty() {
        println!("No delegations for agent {agent}");
        return Ok(());
    }
    println!("Delegations for agent {agent}:");
    for record in &page.items {
        println!(
            "  {} [{}] risk={} scope={} expires={}",
            record.delegation_id,
            record.revocation_status,
            record.risk_limit,
            record.capability_scope,
            record.expires_at
        );
    }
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
