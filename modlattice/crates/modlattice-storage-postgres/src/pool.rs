//! 同步有界连接池；SQL 连接仅在 adapter 内部使用。

use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU32, Ordering};

use postgres::{Client, config::SslMode};
use postgres_native_tls::MakeTlsConnector;
use r2d2::{Pool, PooledConnection};
use r2d2_postgres::PostgresConnectionManager;

use crate::{PostgresConfig, PostgresError};

type Manager = PostgresConnectionManager<MakeTlsConnector>;

/// 已连接的同步池，普通业务不能占用控制预留额度。
pub struct PostgresPool {
    inner: Pool<Manager>,
    business_limit: u32,
    business_active: AtomicU32,
}

impl std::fmt::Debug for PostgresPool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PostgresPool")
            .field("state", &self.inner.state())
            .field("business_limit", &self.business_limit)
            .field(
                "business_active",
                &self.business_active.load(Ordering::Acquire),
            )
            .finish()
    }
}

impl PostgresPool {
    /// 创建并验证真实连接；服务器必须支持经过证书与主机名验证的 TLS。
    ///
    /// # Errors
    /// 配置、TLS、连接、健康查询失败均拒绝启动，不能返回空壳池。
    pub fn connect(config: PostgresConfig) -> Result<Self, PostgresError> {
        let driver = driver_config(&config)?;
        let mut tls = native_tls::TlsConnector::builder();
        if let Some(pem) = &config.root_certificate_pem {
            tls.add_root_certificate(
                native_tls::Certificate::from_pem(pem).map_err(PostgresError::Tls)?,
            );
        }
        let connector = MakeTlsConnector::new(tls.build().map_err(PostgresError::Tls)?);
        let manager = Manager::new(driver, connector);
        let inner = Pool::builder()
            .max_size(config.max_connections)
            .min_idle(Some(config.min_connections.max(1)))
            .connection_timeout(config.connection_timeout)
            .test_on_check_out(true)
            .build(manager)
            .map_err(PostgresError::Pool)?;
        let pool = Self {
            inner,
            business_limit: config.max_connections - config.reserved_control_connections,
            business_active: AtomicU32::new(0),
        };
        let mut connection = pool.get_control()?;
        connection
            .simple_query("SELECT 1")
            .map_err(PostgresError::Driver)?;
        drop(connection);
        Ok(pool)
    }

    /// 获取普通业务连接，持有额度直至连接释放。
    ///
    /// # Errors
    /// 普通额度用尽或有界获取失败时返回错误；不会占用控制额度。
    pub fn get_business(&self) -> Result<PostgresLease<'_>, PostgresError> {
        self.business_active
            .try_update(Ordering::AcqRel, Ordering::Acquire, |active| {
                (active < self.business_limit).then(|| active + 1)
            })
            .map_err(|_| PostgresError::BusinessCapacity)?;
        let connection = match self.inner.get() {
            Ok(connection) => connection,
            Err(error) => {
                self.business_active.fetch_sub(1, Ordering::AcqRel);
                return Err(PostgresError::Pool(error));
            }
        };
        Ok(PostgresLease {
            connection: Some(connection),
            business_active: Some(&self.business_active),
        })
    }

    /// 获取查询／取消／健康检查使用的连接；调用方必须先授权控制操作。
    ///
    /// # Errors
    /// 池耗尽或连接失效时有界返回错误。
    pub fn get_control(&self) -> Result<PostgresLease<'_>, PostgresError> {
        Ok(PostgresLease {
            connection: Some(self.inner.get().map_err(PostgresError::Pool)?),
            business_active: None,
        })
    }

    /// 当前池状态，仅供健康／预算监测，不包含连接秘密。
    #[must_use]
    pub fn state(&self) -> r2d2::State {
        self.inner.state()
    }
}

fn driver_config(config: &PostgresConfig) -> Result<postgres::Config, PostgresError> {
    if config.max_connections == 0
        || config.min_connections > config.max_connections
        || config.reserved_control_connections == 0
        || config.reserved_control_connections >= config.max_connections
    {
        return Err(PostgresError::InvalidConfig("池上下限或控制预留额度无效"));
    }
    if config.connection_timeout.is_zero() || config.statement_timeout.is_zero() {
        return Err(PostgresError::InvalidConfig("超时必须为正数"));
    }
    let mut driver: postgres::Config = config
        .connection_string
        .parse()
        .map_err(|_| PostgresError::InvalidConfig("连接字符串不可解析（已脱敏）"))?;
    if driver.get_ssl_mode() == SslMode::Disable {
        return Err(PostgresError::InvalidConfig("不允许 sslmode=disable"));
    }
    driver
        .ssl_mode(SslMode::Require)
        .connect_timeout(config.connection_timeout)
        .application_name("modlattice");
    driver.options(&format!(
        "-c statement_timeout={} -c lock_timeout={} -c idle_in_transaction_session_timeout={}",
        config.statement_timeout.as_millis().max(1),
        config.connection_timeout.as_millis().max(1),
        config.statement_timeout.as_millis().max(1)
    ));
    Ok(driver)
}

/// adapter 连接租约；Drop 先归还连接，再归还业务额度。
pub struct PostgresLease<'a> {
    connection: Option<PooledConnection<Manager>>,
    business_active: Option<&'a AtomicU32>,
}

impl Deref for PostgresLease<'_> {
    type Target = Client;

    fn deref(&self) -> &Client {
        match &self.connection {
            Some(connection) => connection,
            None => unreachable!("已释放的租约不可访问"),
        }
    }
}

impl DerefMut for PostgresLease<'_> {
    fn deref_mut(&mut self) -> &mut Client {
        match &mut self.connection {
            Some(connection) => connection,
            None => unreachable!("已释放的租约不可访问"),
        }
    }
}

impl Drop for PostgresLease<'_> {
    fn drop(&mut self) {
        drop(self.connection.take());
        if let Some(active) = self.business_active {
            active.fetch_sub(1, Ordering::AcqRel);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn configuration_debug_never_discloses_credentials() {
        let config = PostgresConfig::new("postgresql://owner:secret-value@localhost/database");
        assert!(!format!("{config:?}").contains("secret-value"));
        assert!(!format!("{config:?}").contains("owner"));
    }

    #[test]
    fn invalid_budgets_are_rejected_before_io() {
        let mut config = PostgresConfig::new("host=localhost");
        config.reserved_control_connections = config.max_connections;
        assert!(matches!(
            PostgresPool::connect(config),
            Err(PostgresError::InvalidConfig(_))
        ));
        let mut config = PostgresConfig::new("host=localhost");
        config.connection_timeout = Duration::ZERO;
        assert!(matches!(
            PostgresPool::connect(config),
            Err(PostgresError::InvalidConfig(_))
        ));
    }

    #[test]
    fn malformed_dsn_is_redacted_and_insecure_tls_is_rejected() {
        let config = PostgresConfig::new("password=secret-value invalid=secret-value");
        let Err(error) = PostgresPool::connect(config) else {
            panic!("坏配置不得成功")
        };
        assert!(!format!("{error}").contains("secret-value"));
        assert!(matches!(
            PostgresPool::connect(PostgresConfig::new("host=localhost sslmode=disable")),
            Err(PostgresError::InvalidConfig(_))
        ));
    }

    #[test]
    fn default_driver_requires_tls_and_bounded_statements() {
        let config = PostgresConfig::new("host=localhost");
        let Ok(driver) = driver_config(&config) else {
            panic!("合法配置必须可解析")
        };
        assert_eq!(driver.get_ssl_mode(), SslMode::Require);
        assert_eq!(driver.get_connect_timeout(), Some(&Duration::from_secs(2)));
        assert!(
            driver
                .get_options()
                .is_some_and(|options| options.contains("statement_timeout=5000"))
        );
    }

    #[test]
    fn non_postgres_peer_cannot_create_a_successful_pool() {
        let Ok(listener) = std::net::TcpListener::bind("127.0.0.1:0") else {
            panic!("测试 listener")
        };
        let Ok(address) = listener.local_addr() else {
            panic!("测试地址")
        };
        let mut config =
            PostgresConfig::new(format!("host=127.0.0.1 port={} user=test", address.port()));
        config.connection_timeout = Duration::from_millis(100);
        let start = Instant::now();
        assert!(PostgresPool::connect(config).is_err());
        assert!(start.elapsed() < Duration::from_secs(3));
        drop(listener);
    }
}
