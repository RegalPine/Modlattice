//! 服务端装配（ARCH-013 §5.3）。
//!
//! REST Gateway + Remote MCP + PostgreSQL + 隔离执行。

use modlattice_storage_postgres::PostgresConfig;

/// Server Edition 装配配置。
#[derive(Debug)]
pub struct ServerAssemblyConfig {
    /// PostgreSQL 连接配置。
    pub postgres: PostgresConfig,
    /// REST API 监听地址。
    pub rest_listen_addr: String,
    /// REST API 监听端口。
    pub rest_port: u16,
    /// 是否启用 CORS。
    pub enable_cors: bool,
}

impl ServerAssemblyConfig {
    /// 从环境变量创建配置（骨架）。
    #[must_use]
    pub fn from_env() -> Self {
        Self {
            postgres: PostgresConfig::new(
                std::env::var("MODLATTICE_DATABASE_URL")
                    .unwrap_or_else(|_| "postgresql://localhost/modlattice".to_string()),
            ),
            rest_listen_addr: std::env::var("MODLATTICE_LISTEN_ADDR")
                .unwrap_or_else(|_| "0.0.0.0".to_string()),
            rest_port: std::env::var("MODLATTICE_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8080),
            enable_cors: std::env::var("MODLATTICE_CORS")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
        }
    }
}

/// Server Edition 运行时实例（骨架）。
pub struct ServerInstance {
    _config: ServerAssemblyConfig,
}

impl ServerInstance {
    /// 装配服务端实例。
    ///
    /// # Errors
    ///
    /// 如果数据库连接或配置验证失败。
    pub fn assemble(config: ServerAssemblyConfig) -> Result<Self, ServerAssemblyError> {
        // 骨架：验证配置，后续迭代接入真实 PostgreSQL 连接池。
        let _pool = modlattice_storage_postgres::PostgresPool::connect(config.postgres.clone())
            .map_err(|e| ServerAssemblyError::Database(e.to_string()))?;

        Ok(Self { _config: config })
    }
}

/// 服务端装配错误。
#[derive(Debug)]
pub enum ServerAssemblyError {
    /// 数据库连接失败。
    Database(String),
    /// 配置验证失败。
    Config(String),
}

impl std::fmt::Display for ServerAssemblyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(msg) => write!(f, "Database error: {msg}"),
            Self::Config(msg) => write!(f, "Configuration error: {msg}"),
        }
    }
}

impl std::error::Error for ServerAssemblyError {}
