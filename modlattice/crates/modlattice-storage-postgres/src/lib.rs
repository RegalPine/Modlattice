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
//! **骨架阶段**：PostgreSQL 选型需 PoC 验证（ARCH-013 §15.2 待 PoC 决策项）。
//! 当前仅定义类型骨架与 trait 实现占位，不连接真实数据库。

pub mod tenant;

/// PostgreSQL 连接配置。
#[derive(Debug, Clone)]
pub struct PostgresConfig {
    /// 连接字符串。
    pub connection_string: String,
    /// 最大连接数。
    pub max_connections: u32,
    /// 最小连接数。
    pub min_connections: u32,
}

impl PostgresConfig {
    /// 创建默认配置。
    #[must_use]
    pub fn new(connection_string: impl Into<String>) -> Self {
        Self {
            connection_string: connection_string.into(),
            max_connections: 10,
            min_connections: 1,
        }
    }
}

/// PostgreSQL 连接池（骨架）。
///
/// 后续迭代将替换为真实的 `sqlx::PgPool` 或类似实现。
#[derive(Debug)]
pub struct PostgresPool {
    _config: PostgresConfig,
}

impl PostgresPool {
    /// 创建连接池（骨架：不实际连接）。
    ///
    /// # Errors
    ///
    /// 骨架阶段始终返回 Ok。
    pub fn connect(config: PostgresConfig) -> Result<Self, PostgresError> {
        Ok(Self { _config: config })
    }
}

/// PostgreSQL 适配层错误。
#[derive(Debug)]
pub enum PostgresError {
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
            Self::Connection(msg) => write!(f, "PostgreSQL connection error: {msg}"),
            Self::Query(msg) => write!(f, "PostgreSQL query error: {msg}"),
            Self::Migration(msg) => write!(f, "PostgreSQL migration error: {msg}"),
        }
    }
}

impl std::error::Error for PostgresError {}
