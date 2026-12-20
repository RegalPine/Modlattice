//! 身份与安全端口的 PostgreSQL 实现（B10 §343 身份/安全组）。
//!
//! 覆盖 [`TenantRepository`]／[`CredentialRepository`]／[`PrincipalRepository`]／
//! [`RoleAssignmentRepository`] 四个 Port，语义严格对齐 SQLite 权威
//! （`modlattice-storage-sqlite::security_store`），但用 PG 方言与错误码翻译：
//!
//! 1. **控制平面定位**——身份表刻意不带 `tenant_id`（全局身份平面，见迁移 `0002` 注释），
//!    故经**控制额度连接**（admin）读写，绕过 RLS 属预期：这些端口的调用者已通过
//!    §347 的独立授权，不是租户业务路径。业务隔离仍由 `projects`／`models` 的 RLS 承担。
//! 2. **冲突分类映射**——PG 唯一冲突 `SQLSTATE 23505` 翻成 [`RepositoryError::already_exists`]，
//!    外键冲突 `23503` 与其余故障一律落 [`RepositoryError::storage`]（与 SQLite 的
//!    `is_unique_violation` 分码策略同口径，绝不把「父行缺失」误报成「身份已存在」）。
//! 3. **只存摘要、撤销不删行、活动摘要部分唯一**——认证路径经 `find_active_by_digest`
//!    以摘要命中，`revoke` 置 `REVOKED` 而非删行，保留审计链并释放唯一约束。

use std::sync::Arc;

use postgres::{Client, Row, error::SqlState};

use modlattice_repository::{
    AssetKind, CredentialRecord, CredentialRepository, Page, PageOf, PrincipalRecord,
    PrincipalRepository, RepositoryError, RepositoryResult, RoleAssignmentRecord,
    RoleAssignmentRepository, TenantRecord, TenantRepository,
};

use crate::pool::PostgresPool;

/// 身份与安全端口的 PG 适配器：持控制平面连接池，逐操作租用一条连接。
///
/// 与 [`crate::PgStore`] 复用同一底层池；`PgStore` 负责迁移，本类型负责端口读写。
pub struct PgRepositories {
    pool: Arc<PostgresPool>,
}

impl PgRepositories {
    /// 以控制平面连接池装配身份/安全端口。
    #[must_use]
    pub fn new(pool: Arc<PostgresPool>) -> Self {
        Self { pool }
    }

    /// 租一条控制额度连接（不受业务额度约束，用于身份/安全管理平面）。
    fn client(&self) -> RepositoryResult<crate::pool::PostgresLease<'_>> {
        self.pool
            .get_control()
            .map_err(|error| RepositoryError::storage(error.to_string()))
    }
}

impl TenantRepository for PgRepositories {
    fn create(&self, record: &TenantRecord) -> RepositoryResult<()> {
        let mut client = self.client()?;
        client
            .execute(
                "INSERT INTO tenants(tenant_id, display_name, lifecycle_status, created_at) \
                 VALUES ($1, $2, $3, $4)",
                &[
                    &record.tenant_id,
                    &record.display_name,
                    &record.lifecycle_status,
                    &record.created_at,
                ],
            )
            .map_err(|error| {
                unique_to_conflict(
                    error,
                    AssetKind::Security,
                    &record.tenant_id,
                    "租户身份唯一约束被触发",
                )
            })?;
        Ok(())
    }

    fn get(&self, tenant_id: &str) -> RepositoryResult<Option<TenantRecord>> {
        let mut client = self.client()?;
        let row = client
            .query_opt(
                "SELECT tenant_id, display_name, lifecycle_status, created_at \
                 FROM tenants WHERE tenant_id = $1",
                &[&tenant_id],
            )
            .map_err(storage_err)?;
        Ok(row.map(|row| TenantRecord {
            tenant_id: row.get(0),
            display_name: row.get(1),
            lifecycle_status: row.get(2),
            created_at: row.get(3),
        }))
    }

    fn update_status(&self, tenant_id: &str, status: &str) -> RepositoryResult<usize> {
        let mut client = self.client()?;
        let affected = client
            .execute(
                "UPDATE tenants SET lifecycle_status = $2 WHERE tenant_id = $1",
                &[&tenant_id, &status],
            )
            .map_err(storage_err)?;
        Ok(rows_affected(affected))
    }

    fn list(&self, page: Page) -> RepositoryResult<PageOf<TenantRecord>> {
        let mut client = self.client()?;
        let rows = fetch_window(
            &mut client,
            "SELECT tenant_id, display_name, lifecycle_status, created_at \
             FROM tenants ORDER BY created_at DESC, tenant_id ASC",
            page,
        )?;
        let items = rows
            .into_iter()
            .map(|row| TenantRecord {
                tenant_id: row.get(0),
                display_name: row.get(1),
                lifecycle_status: row.get(2),
                created_at: row.get(3),
            })
            .collect();
        Ok(PageOf::from_window(items, page))
    }
}

impl CredentialRepository for PgRepositories {
    fn create(&self, record: &CredentialRecord) -> RepositoryResult<()> {
        let mut client = self.client()?;
        client
            .execute(
                "INSERT INTO credentials(\
                    credential_id, principal_id, method, secret_digest, \
                    lifecycle_status, created_at, rotated_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
                &[
                    &record.credential_id,
                    &record.principal_id,
                    &record.method,
                    &record.secret_digest,
                    &record.lifecycle_status,
                    &record.created_at,
                    &record.rotated_at,
                ],
            )
            .map_err(|error| {
                unique_to_conflict(
                    error,
                    AssetKind::Security,
                    &record.credential_id,
                    "凭据身份或活动摘要唯一约束被触发（同一验证子串不得重复登记）",
                )
            })?;
        Ok(())
    }

    fn get(&self, credential_id: &str) -> RepositoryResult<Option<CredentialRecord>> {
        let mut client = self.client()?;
        let row = client
            .query_opt(
                "SELECT credential_id, principal_id, method, secret_digest, \
                        lifecycle_status, created_at, rotated_at \
                 FROM credentials WHERE credential_id = $1",
                &[&credential_id],
            )
            .map_err(storage_err)?;
        Ok(row.as_ref().map(map_credential))
    }

    fn find_active_by_digest(
        &self,
        secret_digest: &str,
    ) -> RepositoryResult<Option<CredentialRecord>> {
        let mut client = self.client()?;
        let row = client
            .query_opt(
                "SELECT credential_id, principal_id, method, secret_digest, \
                        lifecycle_status, created_at, rotated_at \
                 FROM credentials WHERE secret_digest = $1 AND lifecycle_status = 'ACTIVE' \
                 LIMIT 1",
                &[&secret_digest],
            )
            .map_err(storage_err)?;
        Ok(row.as_ref().map(map_credential))
    }

    fn list_for_principal(
        &self,
        principal_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<CredentialRecord>> {
        let mut client = self.client()?;
        let rows = fetch_window_bound(
            &mut client,
            "SELECT credential_id, principal_id, method, secret_digest, \
                    lifecycle_status, created_at, rotated_at \
             FROM credentials WHERE principal_id = $1 \
             ORDER BY created_at DESC, credential_id ASC",
            &[&principal_id],
            page,
        )?;
        let items = rows.iter().map(map_credential).collect();
        Ok(PageOf::from_window(items, page))
    }

    fn rotate_digest(
        &self,
        credential_id: &str,
        new_digest: &str,
        rotated_at: &str,
    ) -> RepositoryResult<usize> {
        let mut client = self.client()?;
        let affected = client
            .execute(
                "UPDATE credentials SET secret_digest = $2, rotated_at = $3 \
                 WHERE credential_id = $1 AND lifecycle_status = 'ACTIVE'",
                &[&credential_id, &new_digest, &rotated_at],
            )
            .map_err(|error| {
                unique_to_conflict(
                    error,
                    AssetKind::Security,
                    credential_id,
                    "轮换后的摘要与既有活动凭据冲突",
                )
            })?;
        Ok(rows_affected(affected))
    }

    fn revoke(&self, credential_id: &str) -> RepositoryResult<usize> {
        let mut client = self.client()?;
        let affected = client
            .execute(
                "UPDATE credentials SET lifecycle_status = 'REVOKED' \
                 WHERE credential_id = $1 AND lifecycle_status = 'ACTIVE'",
                &[&credential_id],
            )
            .map_err(storage_err)?;
        Ok(rows_affected(affected))
    }
}

impl PrincipalRepository for PgRepositories {
    fn create(&self, record: &PrincipalRecord) -> RepositoryResult<()> {
        let mut client = self.client()?;
        client
            .execute(
                "INSERT INTO principals(\
                    principal_id, principal_type, display_name, lifecycle_status, \
                    authentication_method, created_at) \
                 VALUES ($1, $2, $3, $4, $5, $6)",
                &[
                    &record.principal_id,
                    &record.principal_type,
                    &record.display_name,
                    &record.lifecycle_status,
                    &record.authentication_method,
                    &record.created_at,
                ],
            )
            .map_err(|error| {
                unique_to_conflict(
                    error,
                    AssetKind::Security,
                    &record.principal_id,
                    "主体身份唯一约束被触发",
                )
            })?;
        Ok(())
    }

    fn get(&self, principal_id: &str) -> RepositoryResult<Option<PrincipalRecord>> {
        let mut client = self.client()?;
        let row = client
            .query_opt(
                &format!("SELECT {PRINCIPAL_COLUMNS} FROM principals WHERE principal_id = $1"),
                &[&principal_id],
            )
            .map_err(storage_err)?;
        Ok(row.as_ref().map(map_principal))
    }

    fn find_by_type(
        &self,
        principal_type: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<PrincipalRecord>> {
        let mut client = self.client()?;
        let rows = fetch_window_bound(
            &mut client,
            &format!(
                "SELECT {PRINCIPAL_COLUMNS} FROM principals WHERE principal_type = $1 \
                 ORDER BY created_at DESC, principal_id ASC"
            ),
            &[&principal_type],
            page,
        )?;
        let items = rows.iter().map(map_principal).collect();
        Ok(PageOf::from_window(items, page))
    }

    fn update_status(&self, principal_id: &str, status: &str) -> RepositoryResult<usize> {
        let mut client = self.client()?;
        let affected = client
            .execute(
                "UPDATE principals SET lifecycle_status = $2 WHERE principal_id = $1",
                &[&principal_id, &status],
            )
            .map_err(storage_err)?;
        Ok(rows_affected(affected))
    }

    fn list(&self, page: Page) -> RepositoryResult<PageOf<PrincipalRecord>> {
        let mut client = self.client()?;
        let rows = fetch_window(
            &mut client,
            &format!(
                "SELECT {PRINCIPAL_COLUMNS} FROM principals \
                 ORDER BY created_at DESC, principal_id ASC"
            ),
            page,
        )?;
        let items = rows.iter().map(map_principal).collect();
        Ok(PageOf::from_window(items, page))
    }
}

impl RoleAssignmentRepository for PgRepositories {
    fn assign(&self, record: &RoleAssignmentRecord) -> RepositoryResult<()> {
        let mut client = self.client()?;
        client
            .execute(
                "INSERT INTO role_assignments(\
                    assignment_id, principal_id, role, scope, granted_at, expires_at) \
                 VALUES ($1, $2, $3, $4, $5, $6)",
                &[
                    &record.assignment_id,
                    &record.principal_id,
                    &record.role,
                    &record.scope,
                    &record.granted_at,
                    &record.expires_at,
                ],
            )
            .map_err(|error| {
                unique_to_conflict(
                    error,
                    AssetKind::Security,
                    &record.assignment_id,
                    "角色分配身份唯一约束被触发",
                )
            })?;
        Ok(())
    }

    fn revoke(&self, assignment_id: &str) -> RepositoryResult<usize> {
        let mut client = self.client()?;
        let affected = client
            .execute(
                "DELETE FROM role_assignments WHERE assignment_id = $1",
                &[&assignment_id],
            )
            .map_err(storage_err)?;
        Ok(rows_affected(affected))
    }

    fn list_for_principal(
        &self,
        principal_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<RoleAssignmentRecord>> {
        let mut client = self.client()?;
        let rows = fetch_window_bound(
            &mut client,
            &format!(
                "SELECT {ROLE_COLUMNS} FROM role_assignments WHERE principal_id = $1 \
                 ORDER BY granted_at DESC, assignment_id ASC"
            ),
            &[&principal_id],
            page,
        )?;
        let items = rows.iter().map(map_role).collect();
        Ok(PageOf::from_window(items, page))
    }

    fn list_for_resource(
        &self,
        scope: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<RoleAssignmentRecord>> {
        let mut client = self.client()?;
        let rows = fetch_window_bound(
            &mut client,
            &format!(
                "SELECT {ROLE_COLUMNS} FROM role_assignments WHERE scope = $1 \
                 ORDER BY granted_at DESC, assignment_id ASC"
            ),
            &[&scope],
            page,
        )?;
        let items = rows.iter().map(map_role).collect();
        Ok(PageOf::from_window(items, page))
    }
}

/// 主体列序（与 `map_principal` 索引一致）。
const PRINCIPAL_COLUMNS: &str = "principal_id, principal_type, display_name, lifecycle_status, authentication_method, created_at";

/// 角色分配列序（与 `map_role` 索引一致）。
const ROLE_COLUMNS: &str = "assignment_id, principal_id, role, scope, granted_at, expires_at";

fn map_credential(row: &Row) -> CredentialRecord {
    CredentialRecord {
        credential_id: row.get(0),
        principal_id: row.get(1),
        method: row.get(2),
        secret_digest: row.get(3),
        lifecycle_status: row.get(4),
        created_at: row.get(5),
        rotated_at: row.get(6),
    }
}

fn map_principal(row: &Row) -> PrincipalRecord {
    PrincipalRecord {
        principal_id: row.get(0),
        principal_type: row.get(1),
        display_name: row.get(2),
        lifecycle_status: row.get(3),
        authentication_method: row.get(4),
        created_at: row.get(5),
    }
}

fn map_role(row: &Row) -> RoleAssignmentRecord {
    RoleAssignmentRecord {
        assignment_id: row.get(0),
        principal_id: row.get(1),
        role: row.get(2),
        scope: row.get(3),
        granted_at: row.get(4),
        expires_at: row.get(5),
    }
}

/// 无参分页取窗口（多取一行判定 `has_more`）。
fn fetch_window(client: &mut Client, sql: &str, page: Page) -> RepositoryResult<Vec<Row>> {
    fetch_window_bound(client, sql, &[], page)
}

/// 带前置绑定参数的分页取窗口：`sql` 的 `$1..$n` 由 `params` 提供，末尾追加 `LIMIT/OFFSET`。
/// 多取一行（`limit + 1`）交 [`PageOf::from_window`] 判定 `has_more` 并截断。
fn fetch_window_bound(
    client: &mut Client,
    sql: &str,
    params: &[&(dyn postgres::types::ToSql + Sync)],
    page: Page,
) -> RepositoryResult<Vec<Row>> {
    let limit = i64::from(page.limit) + 1;
    let offset = i64::try_from(page.offset).unwrap_or(i64::MAX);
    // 既有绑定参数占 `1..=params.len()`，LIMIT/OFFSET 续接其后编号。
    let placeholder_start = params.len() + 1;
    let sql = format!(
        "{sql} LIMIT ${} OFFSET ${}",
        placeholder_start,
        placeholder_start + 1
    );
    let mut owned: Vec<&(dyn postgres::types::ToSql + Sync)> = params.to_vec();
    owned.push(&limit);
    owned.push(&offset);
    let rows = client
        .query(sql.as_str(), owned.as_slice())
        .map_err(storage_err)?;
    Ok(rows)
}

/// 把「唯一冲突」翻译成 `AlreadyExists`，其余 SQL 故障翻译成 `StorageFailure`。
fn unique_to_conflict(
    error: postgres::Error,
    asset: AssetKind,
    identity: &str,
    detail: &str,
) -> RepositoryError {
    if is_unique_violation(&error) {
        return RepositoryError::already_exists(asset, identity.to_string(), detail.to_string());
    }
    storage_err(error)
}

/// PG 唯一约束/主键/部分唯一索引冲突判定（SQLSTATE `23505`）。
fn is_unique_violation(error: &postgres::Error) -> bool {
    error.code() == Some(&SqlState::UNIQUE_VIOLATION)
}

/// 把 PG `execute` 的 `u64` 受影响行数收敛为端口的 `usize`（饱和转，不 panic）。
fn rows_affected(affected: u64) -> usize {
    usize::try_from(affected).unwrap_or(usize::MAX)
}

/// 通用 SQL 故障映射：保留原始文本，不外泄连接串。
fn storage_err(error: postgres::Error) -> RepositoryError {
    RepositoryError::storage(format!("PostgreSQL 执行失败：{error}"))
}
