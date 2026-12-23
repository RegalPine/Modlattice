//! `DelegationRepository` 的 SQLite 实现（ARCH-012 §7；§8.2 委托签发通道的持久化基座）。
//!
//! 迁移见 `migrations/0006_delegation_and_mcp_security.sql`（`delegations` 表已存在）。
//! 核心纪律：
//!
//! 1. **撤销置 `REVOKED` 而非删行**：保留签发/撤销审计链，与凭据（`credentials`）同构。
//! 2. **委托只能由宿主可信侧写入**：本仓储只被 `delegate`/`revoke` CLI 与装配层调用，
//!    协议适配器/客户端无任何路径写入或读取以伪造委托（§8.2「Delegation 不能被普通
//!    执行参数替代」）。
//! 3. 时间列以规范化文本存取（与 `security_store` 同口径）；`window` 把 NULL 取作空串，
//!    可空列统一按空串→`None` 还原。

use modlattice_repository::{
    AssetKind, DelegationRecord, DelegationRepository, Page, PageOf, RepositoryError,
    RepositoryResult,
};
use rusqlite::params;

use crate::store::{SqliteStore, is_unique_violation, map_sql, window, window_bounds};

/// 委托列序（与 `delegations` 表定义逐列对齐，读取与映射必须同序）。
const DELEGATION_COLUMNS: &str = "delegation_id, principal_id, agent_id, project_scope, \
    capability_scope, resource_scope, risk_limit, expires_at, revocation_status, created_at";

impl DelegationRepository for SqliteStore {
    fn create(&self, record: &DelegationRecord) -> RepositoryResult<()> {
        let guard = self.conn()?;
        guard
            .execute(
                &format!(
                    "INSERT INTO delegations({DELEGATION_COLUMNS}) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)"
                ),
                params![
                    record.delegation_id,
                    record.principal_id,
                    record.agent_id,
                    record.project_scope,
                    record.capability_scope,
                    record.resource_scope,
                    record.risk_limit,
                    record.expires_at,
                    record.revocation_status,
                    record.created_at,
                ],
            )
            .map_err(|error| {
                if is_unique_violation(&error) {
                    return RepositoryError::already_exists(
                        AssetKind::Security,
                        record.delegation_id.clone(),
                        "委托身份唯一约束被触发（同一 delegation_id 不得重复签发）".to_string(),
                    );
                }
                map_sql(error)
            })?;
        Ok(())
    }

    fn get(&self, delegation_id: &str) -> RepositoryResult<Option<DelegationRecord>> {
        let guard = self.conn()?;
        let cells = window(
            &guard,
            &format!(
                "SELECT {DELEGATION_COLUMNS} FROM delegations WHERE delegation_id = ?1 LIMIT 1"
            ),
            &[&delegation_id.to_string()],
        )?;
        Ok(cells.first().map(|row| map_delegation(row)))
    }

    fn list_for_agent(
        &self,
        agent_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<DelegationRecord>> {
        let guard = self.conn()?;
        let (limit, offset) = window_bounds(page);
        // 作用域限定在 SQL 内完成：只返回该 Agent 的委托（单库无 RLS 兜底）。
        let rows = window(
            &guard,
            &format!(
                "SELECT {DELEGATION_COLUMNS} FROM delegations WHERE agent_id = ?1 \
                 ORDER BY created_at DESC, delegation_id ASC LIMIT ?2 OFFSET ?3"
            ),
            &[&agent_id.to_string(), &limit, &offset],
        )?;
        let items = rows.iter().map(|cells| map_delegation(cells)).collect();
        Ok(PageOf::from_window(items, page))
    }

    fn revoke(&self, delegation_id: &str) -> RepositoryResult<usize> {
        let guard = self.conn()?;
        // 只撤销仍处于 ACTIVE 的委托；已撤销/已过期返回 0 行（撤销幂等，不改写历史）。
        guard
            .execute(
                "UPDATE delegations SET revocation_status = 'REVOKED' \
                 WHERE delegation_id = ?1 AND revocation_status = 'ACTIVE'",
                params![delegation_id.to_string()],
            )
            .map_err(map_sql)
    }
}

/// 把委托行映射为记录；`project_scope` 空串视为 `None`（window 把 NULL 取作空串）。
fn map_delegation(cells: &[String]) -> DelegationRecord {
    DelegationRecord {
        delegation_id: cells[0].clone(),
        principal_id: cells[1].clone(),
        agent_id: cells[2].clone(),
        project_scope: (!cells[3].is_empty()).then(|| cells[3].clone()),
        capability_scope: cells[4].clone(),
        resource_scope: cells[5].clone(),
        risk_limit: cells[6].clone(),
        expires_at: cells[7].clone(),
        revocation_status: cells[8].clone(),
        created_at: cells[9].clone(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_repository::{DelegationRepository, Page};

    fn record(id: &str, agent: &str) -> DelegationRecord {
        DelegationRecord {
            delegation_id: id.to_string(),
            principal_id: "principal-1".to_string(),
            agent_id: agent.to_string(),
            project_scope: None,
            capability_scope: "[\"*\"]".to_string(),
            resource_scope: "[\"*\"]".to_string(),
            risk_limit: "R1".to_string(),
            expires_at: "2100-01-01T00:00:00+00:00".to_string(),
            revocation_status: "ACTIVE".to_string(),
            created_at: "2026-01-01T00:00:00+00:00".to_string(),
        }
    }

    fn store() -> SqliteStore {
        let dir = crate::test_util::unique_data_dir("delegation-store");
        SqliteStore::open(&dir).expect("SQLite 必然可开")
    }

    #[test]
    fn delegation_round_trips_through_storage() {
        let store = store();
        store.create(&record("dlg-1", "agent-a")).unwrap();

        let got = DelegationRepository::get(&store, "dlg-1").unwrap().unwrap();
        assert_eq!(got.agent_id, "agent-a");
        assert_eq!(got.revocation_status, "ACTIVE");
        assert!(got.project_scope.is_none());

        let listed = store.list_for_agent("agent-a", Page::first()).unwrap();
        assert_eq!(listed.items.len(), 1);
    }

    #[test]
    fn revoke_marks_revoked_and_is_idempotent() {
        let store = store();
        store.create(&record("dlg-2", "agent-b")).unwrap();

        assert_eq!(store.revoke("dlg-2").unwrap(), 1);
        assert_eq!(
            DelegationRepository::get(&store, "dlg-2")
                .unwrap()
                .unwrap()
                .revocation_status,
            "REVOKED"
        );
        // 已撤销再次撤销命中 0 行（不改写历史）。
        assert_eq!(store.revoke("dlg-2").unwrap(), 0);
    }
}
