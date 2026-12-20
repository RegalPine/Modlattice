//! 租户作用域事务原语（B10 §346）。
//!
//! 每个用户请求都在**事务内**用 `set_config('app.tenant_id', $1, true)` 注入租户，
//! 第三参 `true` 表示仅当前事务有效（`SET LOCAL` 等价），提交／回滚后自动复位，
//! 绝不残留到连接池里被下个请求复用。RLS 策略据此限定可见行；无租户上下文的
//! 会话读不到任何业务行（`current_setting(..., true)` 返回 NULL → 谓词不匹配）。
//!
//! 采用参数化 `set_config` 而非字符串拼接 `SET`：彻底规避注入面。

use std::sync::Arc;

use postgres::{Client, Transaction};

use modlattice_kernel::TenantId;
use modlattice_repository::{RepositoryError, RepositoryResult};

use crate::pool::PostgresPool;

/// 在指定租户作用域内运行一段事务。
///
/// 事务先 `set_config` 注入租户，执行 `body`，成功才提交；`body` 返回 `Err` 时事务回滚。
pub fn with_tenant<F, T>(client: &mut Client, tenant: &TenantId, body: F) -> RepositoryResult<T>
where
    F: FnOnce(&mut Transaction<'_>, &TenantId) -> RepositoryResult<T>,
{
    let mut tx = client
        .transaction()
        .map_err(|error| RepositoryError::storage(error.to_string()))?;
    // 事务内、仅本地：租户上下文不可能跨请求泄漏。
    tx.execute(
        "SELECT set_config('app.tenant_id', $1, true)",
        &[&tenant.as_str()],
    )
    .map_err(|error| RepositoryError::storage(error.to_string()))?;
    let out = body(&mut tx, tenant)?;
    tx.commit()
        .map_err(|error| RepositoryError::storage(error.to_string()))?;
    Ok(out)
}

/// 以超级用户管理连接运行迁移，得到就绪的结构版本。
pub struct PgStore {
    admin: Arc<PostgresPool>,
}

impl PgStore {
    /// 用管理连接池装配；迁移以管理员身份执行（RLS 由应用连接验证，见 tenant 测试）。
    #[must_use]
    pub fn new(admin: Arc<PostgresPool>) -> Self {
        Self { admin }
    }

    /// 应用全部内嵌迁移（持 advisory lock，可被多实例安全并发调用）。
    pub fn migrate(&self) -> RepositoryResult<crate::migrations::MigrationReport> {
        let mut connection = self
            .admin
            .get_control()
            .map_err(|error| RepositoryError::storage(error.to_string()))?;
        crate::migrations::apply(&mut connection)
    }
}
