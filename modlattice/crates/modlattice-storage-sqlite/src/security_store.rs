//! `CredentialRepository` / `TenantRepository` 的 SQLite 实现（完整 P0 收口 B03 §2）。
//!
//! 迁移见 `migrations/0009_identity_and_approval_binding.sql`。核心纪律：
//!
//! 1. **只存摘要**——`credentials.secret_digest` 是验证子串的摘要十六进制，本层从不
//!    接收也不落库任何原始秘密；认证路径经 [`CredentialRepository::find_active_by_digest`]
//!    以摘要命中，不回读明文。
//! 2. 活动摘要唯一（部分唯一索引 `WHERE lifecycle_status='ACTIVE'`）：重复登记或
//!    轮换撞到他人活动摘要一律以 `AlreadyExists` 拒绝，避免「一摘要多主体」的越权。
//! 3. 撤销置 `REVOKED` 而非删行：保留审计链，同时释放唯一约束允许将来重登记。

use modlattice_repository::{
    AssetKind, CredentialRecord, CredentialRepository, Page, PageOf, RepositoryError,
    RepositoryResult, TenantRecord, TenantRepository,
};
use rusqlite::params;

use crate::store::{SqliteStore, is_unique_violation, map_sql, window, window_bounds};

/// 凭据列序。
const CREDENTIAL_COLUMNS: &str = "credential_id, principal_id, method, secret_digest, \
    lifecycle_status, created_at, rotated_at";

/// 租户列序。
const TENANT_COLUMNS: &str = "tenant_id, display_name, lifecycle_status, created_at";

impl CredentialRepository for SqliteStore {
    fn create(&self, record: &CredentialRecord) -> RepositoryResult<()> {
        let guard = self.conn()?;
        guard
            .execute(
                "INSERT INTO credentials(\
                    credential_id, principal_id, method, secret_digest, \
                    lifecycle_status, created_at, rotated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    record.credential_id,
                    record.principal_id,
                    record.method,
                    record.secret_digest,
                    record.lifecycle_status,
                    record.created_at,
                    record.rotated_at,
                ],
            )
            .map_err(|error| {
                if is_unique_violation(&error) {
                    return RepositoryError::already_exists(
                        AssetKind::Security,
                        record.credential_id.clone(),
                        "凭据身份或活动摘要唯一约束被触发（同一验证子串不得重复登记）".to_string(),
                    );
                }
                map_sql(error)
            })?;
        Ok(())
    }

    fn get(&self, credential_id: &str) -> RepositoryResult<Option<CredentialRecord>> {
        let guard = self.conn()?;
        let cells = window(
            &guard,
            &format!(
                "SELECT {CREDENTIAL_COLUMNS} FROM credentials WHERE credential_id = ?1 LIMIT 1"
            ),
            &[&credential_id.to_string()],
        )?;
        Ok(cells.first().map(|row| map_credential(row)))
    }

    fn find_active_by_digest(
        &self,
        secret_digest: &str,
    ) -> RepositoryResult<Option<CredentialRecord>> {
        let guard = self.conn()?;
        let cells = window(
            &guard,
            &format!(
                "SELECT {CREDENTIAL_COLUMNS} FROM credentials \
                 WHERE secret_digest = ?1 AND lifecycle_status = 'ACTIVE' LIMIT 1"
            ),
            &[&secret_digest.to_string()],
        )?;
        Ok(cells.first().map(|row| map_credential(row)))
    }

    fn list_for_principal(
        &self,
        principal_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<CredentialRecord>> {
        let guard = self.conn()?;
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            &format!(
                "SELECT {CREDENTIAL_COLUMNS} FROM credentials WHERE principal_id = ?1 \
                 ORDER BY created_at DESC, credential_id ASC LIMIT ?2 OFFSET ?3"
            ),
            &[&principal_id.to_string(), &limit, &offset],
        )?;
        let items = rows.iter().map(|cells| map_credential(cells)).collect();
        Ok(PageOf::from_window(items, page))
    }

    fn rotate_digest(
        &self,
        credential_id: &str,
        new_digest: &str,
        rotated_at: &str,
    ) -> RepositoryResult<usize> {
        let guard = self.conn()?;
        guard
            .execute(
                "UPDATE credentials SET secret_digest = ?2, rotated_at = ?3 \
                 WHERE credential_id = ?1 AND lifecycle_status = 'ACTIVE'",
                params![
                    credential_id.to_string(),
                    new_digest.to_string(),
                    rotated_at.to_string()
                ],
            )
            .map_err(|error| {
                if is_unique_violation(&error) {
                    return RepositoryError::already_exists(
                        AssetKind::Security,
                        credential_id.to_string(),
                        "轮换后的摘要与既有活动凭据冲突".to_string(),
                    );
                }
                map_sql(error)
            })
    }

    fn revoke(&self, credential_id: &str) -> RepositoryResult<usize> {
        let guard = self.conn()?;
        guard
            .execute(
                "UPDATE credentials SET lifecycle_status = 'REVOKED' \
                 WHERE credential_id = ?1 AND lifecycle_status = 'ACTIVE'",
                params![credential_id.to_string()],
            )
            .map_err(map_sql)
    }
}

impl TenantRepository for SqliteStore {
    fn create(&self, record: &TenantRecord) -> RepositoryResult<()> {
        let guard = self.conn()?;
        guard
            .execute(
                "INSERT INTO tenants(tenant_id, display_name, lifecycle_status, created_at) \
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    record.tenant_id,
                    record.display_name,
                    record.lifecycle_status,
                    record.created_at,
                ],
            )
            .map_err(|error| {
                if is_unique_violation(&error) {
                    return RepositoryError::already_exists(
                        AssetKind::Security,
                        record.tenant_id.clone(),
                        "租户身份唯一约束被触发".to_string(),
                    );
                }
                map_sql(error)
            })?;
        Ok(())
    }

    fn get(&self, tenant_id: &str) -> RepositoryResult<Option<TenantRecord>> {
        let guard = self.conn()?;
        let cells = window(
            &guard,
            &format!("SELECT {TENANT_COLUMNS} FROM tenants WHERE tenant_id = ?1 LIMIT 1"),
            &[&tenant_id.to_string()],
        )?;
        Ok(cells.first().map(|row| TenantRecord {
            tenant_id: row[0].clone(),
            display_name: row[1].clone(),
            lifecycle_status: row[2].clone(),
            created_at: row[3].clone(),
        }))
    }

    fn update_status(&self, tenant_id: &str, status: &str) -> RepositoryResult<usize> {
        let guard = self.conn()?;
        guard
            .execute(
                "UPDATE tenants SET lifecycle_status = ?2 WHERE tenant_id = ?1",
                params![tenant_id.to_string(), status.to_string()],
            )
            .map_err(map_sql)
    }

    fn list(&self, page: Page) -> RepositoryResult<PageOf<TenantRecord>> {
        let guard = self.conn()?;
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            &format!(
                "SELECT {TENANT_COLUMNS} FROM tenants \
                 ORDER BY created_at DESC, tenant_id ASC LIMIT ?1 OFFSET ?2"
            ),
            &[&limit, &offset],
        )?;
        let items = rows
            .iter()
            .map(|row| TenantRecord {
                tenant_id: row[0].clone(),
                display_name: row[1].clone(),
                lifecycle_status: row[2].clone(),
                created_at: row[3].clone(),
            })
            .collect();
        Ok(PageOf::from_window(items, page))
    }
}

/// 把凭据行映射为记录；`rotated_at` 空串视为 `None`（window 把 NULL 取作空串）。
fn map_credential(cells: &[String]) -> CredentialRecord {
    CredentialRecord {
        credential_id: cells[0].clone(),
        principal_id: cells[1].clone(),
        method: cells[2].clone(),
        secret_digest: cells[3].clone(),
        lifecycle_status: cells[4].clone(),
        created_at: cells[5].clone(),
        rotated_at: (!cells[6].is_empty()).then(|| cells[6].clone()),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn store() -> SqliteStore {
        let dir = std::env::temp_dir().join(format!(
            "modlattice-security-store-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        SqliteStore::open(&dir).expect("SQLite 必然可开")
    }

    fn seed_principal(store: &SqliteStore, principal_id: &str) {
        // 外键要求凭据必须先有主体；principals 尚无 SQLite 端口实现（属 B10），
        // 故测试直接经 crate 内部连接播种一行，不裸依赖尚未存在的适配器。
        let guard = store.conn().unwrap();
        guard
            .execute(
                "INSERT INTO principals(\
                    principal_id, principal_type, display_name, lifecycle_status, \
                    authentication_method, created_at) \
                 VALUES (?1, 'USER', '测试主体', 'ACTIVE', 'PASSWORD', '2026-01-01T00:00:00Z')",
                params![principal_id.to_string()],
            )
            .unwrap();
    }

    fn credential(principal: &str, digest: &str) -> CredentialRecord {
        CredentialRecord {
            credential_id: format!("cred-{digest}"),
            principal_id: principal.to_string(),
            method: "API_TOKEN".to_string(),
            secret_digest: digest.to_string(),
            lifecycle_status: "ACTIVE".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            rotated_at: None,
        }
    }

    #[test]
    fn credential_roundtrips_and_locates_by_digest() {
        let store = store();
        seed_principal(&store, "p-1");
        CredentialRepository::create(&store, &credential("p-1", "aaa")).unwrap();

        let loaded = CredentialRepository::get(&store, "cred-aaa")
            .unwrap()
            .unwrap();
        assert_eq!(loaded.secret_digest, "aaa");
        assert_eq!(loaded.rotated_at, None);

        let hit = CredentialRepository::find_active_by_digest(&store, "aaa")
            .unwrap()
            .expect("活动摘要可命中");
        assert_eq!(hit.principal_id, "p-1");
    }

    #[test]
    fn revoked_credential_is_not_located_by_digest() {
        let store = store();
        seed_principal(&store, "p-2");
        CredentialRepository::create(&store, &credential("p-2", "bbb")).unwrap();
        let changed = CredentialRepository::revoke(&store, "cred-bbb").unwrap();
        assert_eq!(changed, 1);
        assert!(
            CredentialRepository::find_active_by_digest(&store, "bbb")
                .unwrap()
                .is_none()
        );
        // 二次撤销不命中。
        assert_eq!(CredentialRepository::revoke(&store, "cred-bbb").unwrap(), 0);
    }

    #[test]
    fn duplicate_active_digest_is_rejected() {
        let store = store();
        seed_principal(&store, "p-3");
        CredentialRepository::create(&store, &credential("p-3", "ccc")).unwrap();
        let other = CredentialRecord {
            credential_id: "cred-other".to_string(),
            ..credential("p-3", "ccc")
        };
        let err = CredentialRepository::create(&store, &other).unwrap_err();
        assert!(
            matches!(err, RepositoryError::AlreadyExists { .. }),
            "同一活动摘要必须冲突：{err:?}"
        );
    }

    #[test]
    fn rotate_updates_digest_and_blocks_stale_lookup() {
        let store = store();
        seed_principal(&store, "p-4");
        CredentialRepository::create(&store, &credential("p-4", "old")).unwrap();
        let n =
            CredentialRepository::rotate_digest(&store, "cred-old", "new", "2026-02-01T00:00:00Z")
                .unwrap();
        assert_eq!(n, 1);
        assert!(
            CredentialRepository::find_active_by_digest(&store, "old")
                .unwrap()
                .is_none()
        );
        let after = CredentialRepository::find_active_by_digest(&store, "new")
            .unwrap()
            .unwrap();
        assert_eq!(after.rotated_at.as_deref(), Some("2026-02-01T00:00:00Z"));
    }

    #[test]
    fn credential_requires_existing_principal() {
        let store = store();
        // 无主体的凭据必须被外键拒绝——不静默写入孤儿身份。
        let err = CredentialRepository::create(&store, &credential("ghost", "ddd")).unwrap_err();
        assert!(
            matches!(
                err,
                RepositoryError::StorageFailure { .. } | RepositoryError::Conflict { .. }
            ) || format!("{err:?}").contains("FOREIGN KEY"),
            "缺主体应触发外键约束：{err:?}"
        );
    }

    #[test]
    fn tenant_lifecycle_roundtrip() {
        let store = store();
        let page = Page::new(0, 10).unwrap();
        assert!(
            TenantRepository::list(&store, page)
                .unwrap()
                .items
                .is_empty()
        );
        TenantRepository::create(
            &store,
            &TenantRecord {
                tenant_id: "acme".to_string(),
                display_name: "Acme".to_string(),
                lifecycle_status: "ACTIVE".to_string(),
                created_at: "2026-01-01T00:00:00Z".to_string(),
            },
        )
        .unwrap();
        // 重复身份被拒。
        let dup = TenantRepository::create(
            &store,
            &TenantRecord {
                tenant_id: "acme".to_string(),
                display_name: "Dup".to_string(),
                lifecycle_status: "ACTIVE".to_string(),
                created_at: "2026-01-01T00:00:00Z".to_string(),
            },
        )
        .unwrap_err();
        assert!(matches!(dup, RepositoryError::AlreadyExists { .. }));

        assert_eq!(
            TenantRepository::update_status(&store, "acme", "SUSPENDED").unwrap(),
            1
        );
        let loaded = TenantRepository::get(&store, "acme").unwrap().unwrap();
        assert_eq!(loaded.lifecycle_status, "SUSPENDED");
        assert_eq!(TenantRepository::list(&store, page).unwrap().items.len(), 1);
    }
}
