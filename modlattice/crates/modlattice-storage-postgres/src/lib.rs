//! # modlattice-storage-postgres
//!
//! PostgreSQL 存储适配层（ARCH-013 §5.2）。
//!
//! ## 职责
//!
//! - 实现核心 Repository Port（`modlattice-repository` 定义的 trait）。
//! - 支持行级租户隔离（ARCH-013 §5）。
//! - 连接池管理与迁移。
//!
//! ## 状态
//!
//! B02 提供同步、验证 TLS 的真实有界连接池。B10 已交付真实 PostgreSQL 17
//! 结构迁移（内嵌 + SHA-256 校验 + advisory lock 并发互斥 + 事务回滚）、
//! 行级租户隔离（RLS + 非超级用户应用角色 + 事务内 `set_config` 作用域）
//! 与池预算的 conformance，并已实现**身份/安全端口组**（`store::PgRepositories` 的
//! Tenant／Credential／Principal／RoleAssignment 四端口，真库往返/冲突/外键/分页验证）
//! 与**业务端口组 `Project`／`Provenance`／`Trace`／`Mapping`／`WorkspaceJournal`／`Workspace`／`Artifact`／`Schema`／`ValidationResult`**（`business::ScopedRepositories` 经 `mlt_app` + RLS，
//! 跨租户不可达经真库验证）。剩余 15 个 Repository Port 的业务端口（Model／Execution 等）
//! 与双租户 Server 装配仍在推进，不把本层作为完整存储交付。

pub mod business;
mod pool;
pub mod store;
pub mod tenant;

pub use pool::{PostgresLease, PostgresPool};
pub mod migrations;
pub mod scoped;

pub use business::ScopedRepositories;
pub use migrations::{
    LedgerRow, MIGRATIONS, Migration, MigrationReport, apply, checksum, current_version, ledger,
};
pub use scoped::{PgStore, with_tenant};
pub use store::PgRepositories;

/// PostgreSQL 连接配置。
#[derive(Clone)]
pub struct PostgresConfig {
    /// 连接字符串。
    pub connection_string: String,
    /// 最大连接数。
    pub max_connections: u32,
    /// 最小连接数。
    pub min_connections: u32,
    /// 连接建立和池获取的有界等待。
    pub connection_timeout: std::time::Duration,
    /// 普通 SQL 的执行超时。
    pub statement_timeout: std::time::Duration,
    /// 不得被普通业务占用的控制额度。
    pub reserved_control_connections: u32,
    /// 可选自签 CA 的 PEM；不允许关闭系统证书或主机名验证。
    pub root_certificate_pem: Option<Vec<u8>>,
}

impl std::fmt::Debug for PostgresConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PostgresConfig")
            .field("connection_string", &"[REDACTED]")
            .field("max_connections", &self.max_connections)
            .field("min_connections", &self.min_connections)
            .field("connection_timeout", &self.connection_timeout)
            .field("statement_timeout", &self.statement_timeout)
            .field(
                "reserved_control_connections",
                &self.reserved_control_connections,
            )
            .field(
                "custom_root_certificate",
                &self.root_certificate_pem.is_some(),
            )
            .finish()
    }
}

impl PostgresConfig {
    /// 创建默认配置。
    #[must_use]
    pub fn new(connection_string: impl Into<String>) -> Self {
        Self {
            connection_string: connection_string.into(),
            max_connections: 16,
            min_connections: 1,
            connection_timeout: std::time::Duration::from_secs(2),
            statement_timeout: std::time::Duration::from_secs(5),
            reserved_control_connections: 2,
            root_certificate_pem: None,
        }
    }
}

/// PostgreSQL 适配层错误。
#[derive(Debug)]
pub enum PostgresError {
    /// 配置无效；诊断不包含原始 DSN。
    InvalidConfig(&'static str),
    /// 同步驱动错误，保留原始原因。
    Driver(postgres::Error),
    /// 池创建或获取失败，保留原始原因。
    Pool(r2d2::Error),
    /// TLS 配置错误，保留原始原因。
    Tls(native_tls::Error),
    /// 普通业务额度耗尽；控制额度不受影响。
    BusinessCapacity,
    /// 连接失败。
    Connection(String),
    /// 查询失败。
    Query(String),
    /// 迁移失败。
    Migration(String),
}

impl std::fmt::Display for PostgresError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfig(msg) => write!(f, "PostgreSQL 配置无效：{msg}"),
            Self::Driver(error) => write!(f, "PostgreSQL 驱动失败：{error}"),
            Self::Pool(error) => write!(f, "PostgreSQL 连接池失败：{error}"),
            Self::Tls(error) => write!(f, "PostgreSQL TLS 失败：{error}"),
            Self::BusinessCapacity => write!(f, "PostgreSQL 普通业务额度耗尽"),
            Self::Connection(msg) => write!(f, "PostgreSQL connection error: {msg}"),
            Self::Query(msg) => write!(f, "PostgreSQL query error: {msg}"),
            Self::Migration(msg) => write!(f, "PostgreSQL migration error: {msg}"),
        }
    }
}

impl std::error::Error for PostgresError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Driver(error) => Some(error),
            Self::Pool(error) => Some(error),
            Self::Tls(error) => Some(error),
            _ => None,
        }
    }
}
