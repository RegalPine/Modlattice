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
//! 4. 审批（[`ApprovalRepository`]）：绑定列按 0009 追加，旧未绑定行以 `NULL` 保留；
//!    决策只在「尚未决过」时生效（`decided_at IS NULL` 作为 CAS 条件），重复裁决
//!    返回 0 行而不是覆盖既有决定；按审批人列出时**只返回该审批人的行**——
//!    SQLite 单库无 RLS 兜底，仓储侧的作用域限定是跨租户／跨主体隔离的唯一防线。

use modlattice_repository::{
    ApprovalRecord, ApprovalRepository, AssetKind, CredentialRecord, CredentialRepository, Page,
    PageOf, RepositoryError, RepositoryResult, TenantRecord, TenantRepository,
};
use rusqlite::params;

use crate::store::{SqliteStore, is_unique_violation, map_sql, window, window_bounds};

/// 凭据列序。
const CREDENTIAL_COLUMNS: &str = "credential_id, principal_id, method, secret_digest, \
    lifecycle_status, created_at, rotated_at";

/// 审批列序（0006 基础列 + 0009 绑定列，读取与映射必须同序）。
const APPROVAL_COLUMNS: &str = "approval_id, requester_id, approver_id, decision, execution_id, \
    delegation_id, created_at, decided_at, subject, operation, workspace_id, project_id, \
    input_digest, expires_at, decided_by";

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

impl ApprovalRepository for SqliteStore {
    fn create(&self, record: &ApprovalRecord) -> RepositoryResult<()> {
        let guard = self.conn()?;
        guard
            .execute(
                &format!(
                    "INSERT INTO approvals({APPROVAL_COLUMNS}) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)"
                ),
                params![
                    record.approval_id,
                    record.requester_id,
                    record.approver_id,
                    record.decision,
                    record.execution_id,
                    record.delegation_id,
                    record.created_at,
                    record.decided_at,
                    record.subject,
                    record.operation,
                    record.workspace_id,
                    record.project_id,
                    record.input_digest,
                    record.expires_at,
                    record.decided_by,
                ],
            )
            .map_err(|error| {
                if is_unique_violation(&error) {
                    return RepositoryError::already_exists(
                        AssetKind::Security,
                        record.approval_id.clone(),
                        "审批身份唯一约束被触发（同一 approval_id 不得重复登记）".to_string(),
                    );
                }
                map_sql(error)
            })?;
        Ok(())
    }

    fn get(&self, approval_id: &str) -> RepositoryResult<Option<ApprovalRecord>> {
        let guard = self.conn()?;
        let cells = window(
            &guard,
            &format!("SELECT {APPROVAL_COLUMNS} FROM approvals WHERE approval_id = ?1 LIMIT 1"),
            &[&approval_id.to_string()],
        )?;
        Ok(cells.first().map(|row| map_approval(row)))
    }

    fn list_for_approver(
        &self,
        approver_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ApprovalRecord>> {
        let guard = self.conn()?;
        let (limit, offset) = window_bounds(page);
        // 作用域限定在 SQL 内完成：不得先取全量再在内存里筛（单库无 RLS 兜底）。
        let rows = window(
            &guard,
            &format!(
                "SELECT {APPROVAL_COLUMNS} FROM approvals WHERE approver_id = ?1 \
                 ORDER BY created_at DESC, approval_id ASC LIMIT ?2 OFFSET ?3"
            ),
            &[&approver_id.to_string(), &limit, &offset],
        )?;
        let items = rows.iter().map(|cells| map_approval(cells)).collect();
        Ok(PageOf::from_window(items, page))
    }

    fn decide(
        &self,
        approval_id: &str,
        decision: &str,
        decided_at: &str,
        decided_by: &str,
    ) -> RepositoryResult<usize> {
        let guard = self.conn()?;
        // `decided_at IS NULL` 是 CAS 条件：已决记录不可重写（审计事实不可篡改）。
        // 决定主体与决定本身同一条语句落库，不允许多一次往返把两者写岔。
        guard
            .execute(
                "UPDATE approvals SET decision = ?2, decided_at = ?3, decided_by = ?4 \
                 WHERE approval_id = ?1 AND decided_at IS NULL",
                params![
                    approval_id.to_string(),
                    decision.to_string(),
                    decided_at.to_string(),
                    decided_by.to_string()
                ],
            )
            .map_err(map_sql)
    }
}

/// 把审批行映射为记录；`window` 把 NULL 取作空串，可空列统一按空串→`None`。
fn map_approval(cells: &[String]) -> ApprovalRecord {
    fn opt(text: &str) -> Option<String> {
        (!text.is_empty()).then(|| text.to_string())
    }
    ApprovalRecord {
        approval_id: cells[0].clone(),
        requester_id: cells[1].clone(),
        approver_id: cells[2].clone(),
        decision: cells[3].clone(),
        execution_id: opt(&cells[4]),
        delegation_id: opt(&cells[5]),
        created_at: cells[6].clone(),
        decided_at: opt(&cells[7]),
        subject: opt(&cells[8]),
        operation: opt(&cells[9]),
        workspace_id: opt(&cells[10]),
        project_id: opt(&cells[11]),
        input_digest: opt(&cells[12]),
        expires_at: opt(&cells[13]),
        decided_by: opt(&cells[14]),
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
        // 复用 crate 级唯一目录夹具：macOS 的 as_nanos() 粒度不足以区分并行测试，
        // 两个 open 解析到同一目录会互相踩迁移（lib.rs::test_util 已记录该坑）。
        let dir = crate::test_util::unique_data_dir("security-store");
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

    fn approval(approval_id: &str, approver: &str) -> ApprovalRecord {
        ApprovalRecord {
            approval_id: approval_id.to_string(),
            requester_id: "requester-1".to_string(),
            approver_id: approver.to_string(),
            decision: "PENDING".to_string(),
            execution_id: Some("EXEC-1".to_string()),
            delegation_id: Some("DLG-1".to_string()),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            decided_at: None,
            subject: Some("actor-1".to_string()),
            operation: Some("generation.run".to_string()),
            workspace_id: Some("ws-1".to_string()),
            project_id: Some("prj-1".to_string()),
            input_digest: Some("sha256:input".to_string()),
            expires_at: Some("2026-01-02T00:00:00Z".to_string()),
            decided_by: None,
        }
    }

    /// 绑定列逐字段往返：六要素齐全才算有效高风险批准（B03 §4）。
    #[test]
    fn approval_binding_columns_roundtrip_and_validate_binding() {
        let store = store();
        ApprovalRepository::create(&store, &approval("apr-1", "approver-1")).unwrap();
        let loaded = ApprovalRepository::get(&store, "apr-1")
            .unwrap()
            .expect("已登记的审批必然可回读");
        assert_eq!(loaded.operation.as_deref(), Some("generation.run"));
        assert_eq!(loaded.input_digest.as_deref(), Some("sha256:input"));
        assert_eq!(loaded.expires_at.as_deref(), Some("2026-01-02T00:00:00Z"));
        assert_eq!(loaded.decided_at, None);
        assert_eq!(loaded.decided_by, None, "未决时不得有决定主体");
        // PENDING 即使绑定齐全也不算有效批准。
        assert!(!loaded.is_bound(), "未批准的记录不得当作有效批准");

        assert_eq!(
            ApprovalRepository::decide(
                &store,
                "apr-1",
                "APPROVED",
                "2026-01-01T01:00:00Z",
                "approver-1",
            )
            .unwrap(),
            1
        );
        let decided = ApprovalRepository::get(&store, "apr-1").unwrap().unwrap();
        assert!(decided.is_bound(), "批准 + 四要素绑定才生效");
        assert_eq!(decided.decided_at.as_deref(), Some("2026-01-01T01:00:00Z"));
        // 决定主体与决定同时落库：B11 审批页要能回答「谁批准的」。
        assert_eq!(decided.decided_by.as_deref(), Some("approver-1"));
    }

    /// 旧未绑定行（绑定列为 NULL）保留但不能当作有效批准。
    #[test]
    fn legacy_unbound_approval_is_readable_but_not_valid() {
        let store = store();
        let guard = store.conn().unwrap();
        guard
            .execute(
                "INSERT INTO approvals(approval_id, requester_id, approver_id, decision, \n                     created_at) VALUES ('legacy-1', 'r', 'a', 'APPROVED', '2025-01-01T00:00:00Z')",
                [],
            )
            .unwrap();
        drop(guard);
        let loaded = ApprovalRepository::get(&store, "legacy-1")
            .unwrap()
            .expect("历史行不得丢失");
        assert_eq!(loaded.subject, None);
        assert_eq!(loaded.input_digest, None);
        assert_eq!(
            loaded.decided_by, None,
            "0014 前的已决行不得拿 approver_id 回填成决定主体"
        );
        assert!(!loaded.is_bound(), "跨输入／无绑定的旧批准无效");
    }

    /// 审批身份重复登记被拒（不静默覆盖已有决定）。
    #[test]
    fn duplicate_approval_identity_is_rejected() {
        let store = store();
        ApprovalRepository::create(&store, &approval("apr-dup", "approver-1")).unwrap();
        let err =
            ApprovalRepository::create(&store, &approval("apr-dup", "approver-2")).unwrap_err();
        assert!(
            matches!(err, RepositoryError::AlreadyExists { .. }),
            "重复审批身份应报已存在：{err:?}"
        );
        // 原行仍属于第一个审批人，未被覆盖。
        assert_eq!(
            ApprovalRepository::get(&store, "apr-dup")
                .unwrap()
                .unwrap()
                .approver_id,
            "approver-1"
        );
    }

    /// 已决记录不可重写：二次 `decide` 影响 0 行（CAS）且原决定保留。
    #[test]
    fn decide_is_compare_and_swap_and_history_is_immutable() {
        let store = store();
        ApprovalRepository::create(&store, &approval("apr-cas", "approver-1")).unwrap();
        assert_eq!(
            ApprovalRepository::decide(
                &store,
                "apr-cas",
                "APPROVED",
                "2026-01-01T01:00:00Z",
                "approver-1",
            )
            .unwrap(),
            1
        );
        assert_eq!(
            ApprovalRepository::decide(
                &store,
                "apr-cas",
                "REJECTED",
                "2026-01-01T02:00:00Z",
                "approver-2",
            )
            .unwrap(),
            0,
            "已决记录不得被二次裁决改写"
        );
        let loaded = ApprovalRepository::get(&store, "apr-cas").unwrap().unwrap();
        assert_eq!(loaded.decision, "APPROVED");
        assert_eq!(loaded.decided_at.as_deref(), Some("2026-01-01T01:00:00Z"));
        // CAS 拦下的第二次写不得留下任何痕迹（决定主体仍属首次裁决者）。
        assert_eq!(loaded.decided_by.as_deref(), Some("approver-1"));
        // 不存在的审批同样返回 0 行（不是错误，也不是伪成功）。
        assert_eq!(
            ApprovalRepository::decide(
                &store,
                "apr-missing",
                "APPROVED",
                "2026-01-01T03:00:00Z",
                "approver-1",
            )
            .unwrap(),
            0
        );
    }

    /// 跨主体隔离负例：按审批人列表不得泄露他人行，也不得按请求人误命中。
    #[test]
    fn list_for_approver_is_scoped_and_does_not_leak() {
        let store = store();
        ApprovalRepository::create(&store, &approval("apr-a", "approver-a")).unwrap();
        ApprovalRepository::create(&store, &approval("apr-b", "approver-b")).unwrap();
        let page = Page::new(0, 10).unwrap();
        let mine = ApprovalRepository::list_for_approver(&store, "approver-a", page).unwrap();
        assert_eq!(mine.items.len(), 1, "只能看到自己的待办");
        assert_eq!(mine.items[0].approval_id, "apr-a");
        // 他人身份不得通过“请求人”字段误命中（requester_id 同为 requester-1）。
        assert!(
            ApprovalRepository::list_for_approver(&store, "requester-1", page)
                .unwrap()
                .items
                .is_empty()
        );
        assert_eq!(
            ApprovalRepository::list_for_approver(&store, "approver-b", page)
                .unwrap()
                .items
                .len(),
            1
        );
    }
}
