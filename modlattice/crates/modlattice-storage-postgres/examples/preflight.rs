//! B02：只读 PostgreSQL 17／TLS／同步池预算预检；缺配置必须非零退出。

use std::error::Error;
use std::time::{Duration, Instant};

use modlattice_storage_postgres::{PostgresConfig, PostgresError, PostgresPool};

fn probe() -> Result<(), Box<dyn Error>> {
    // 秘密只从环境传入，不进入命令参数或输出。
    let dsn = std::env::var("MODLATTICE_PREFLIGHT_PG_DSN")
        .map_err(|_| "BLOCKED：未配置 MODLATTICE_PREFLIGHT_PG_DSN")?;
    let mut config = PostgresConfig::new(dsn);
    config.max_connections = 4;
    config.min_connections = 4;
    config.reserved_control_connections = 2;
    config.connection_timeout = Duration::from_millis(500);
    if let Some(path) = std::env::var_os("MODLATTICE_PREFLIGHT_PG_CA") {
        config.root_certificate_pem = Some(std::fs::read(path)?);
    }
    let pool = PostgresPool::connect(config)?;
    let mut first = pool.get_business()?;
    let version: i32 = first
        .query_one("SELECT current_setting('server_version_num')::integer", &[])?
        .get(0);
    if version / 10000 != 17 {
        return Err("FAILED：验收基线必须为 PostgreSQL 17".into());
    }
    let tls: bool = first
        .query_one(
            "SELECT ssl FROM pg_stat_ssl WHERE pid = pg_backend_pid()",
            &[],
        )?
        .get(0);
    if !tls {
        return Err("FAILED：连接未启用 TLS".into());
    }
    let statement_timeout: String = first.query_one("SHOW statement_timeout", &[])?.get(0);
    if statement_timeout != "5s" {
        return Err("FAILED：statement_timeout 未生效".into());
    }
    let second = pool.get_business()?;
    if !matches!(pool.get_business(), Err(PostgresError::BusinessCapacity)) {
        return Err("FAILED：普通业务突破控制预留额度".into());
    }
    let mut control = pool.get_control()?;
    control.simple_query("SELECT 1")?;
    let last = pool.get_control()?;
    let start = Instant::now();
    if !matches!(pool.get_control(), Err(PostgresError::Pool(_))) {
        return Err("FAILED：池耗尽未返回错误".into());
    }
    if start.elapsed() > Duration::from_secs(2) {
        return Err("FAILED：池耗尽等待未受预算约束".into());
    }
    drop((first, second, control, last));
    pool.get_business()?.simple_query("SELECT 1")?;
    println!(
        "PASSED：PostgreSQL {version}；证书／主机名验证 TLS；statement_timeout={statement_timeout}；业务预留／池耗尽／释放后回读"
    );
    Ok(())
}

fn main() -> std::process::ExitCode {
    match probe() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
