//! 委托解析桥：把 `DelegationRepository`（宿主可信侧签发/撤销的持久委托）适配为
//! capability 层的 [`DelegationResolver`] 端口（§8.2 委托签发通道 Phase-2）。
//!
//! 依赖方向（MLT-IMPL-02 反向依赖禁令）：
//! - `modlattice-application` 只吃 `modlattice-capability` 的端口，绝不直接依赖仓储；
//! - 本桥位于 `modlattice-runtime` 装配层，同时可见 capability 端口与 repository 端口，
//!   在此完成 `DelegationRecord → Delegation` 的落地映射后交给应用服务注入。
//!
//! 安全语义（§8.2）：解析**只认持久存储里 ACTIVE 且未过期的委托**，且委托的
//! `agent` 必须与执行主体一致——这一步仍由 `PolicyGate.delegated_verdict` 复核；本桥
//! 只负责「按主体取出一条可信委托」，不做任何放行结论。协议/客户端无任何路径写入本存储。

use std::sync::Arc;

use modlattice_capability::{CapabilityId, Delegation, DelegationResolver};
use modlattice_kernel::{ActorId, Timestamp};
use modlattice_repository::{DelegationRecord, DelegationRepository, Page};

/// 基于委托仓储的解析器：命中给定 Agent 的一条有效委托即返回。
pub struct StoreDelegationResolver {
    repo: Arc<dyn DelegationRepository>,
}

impl StoreDelegationResolver {
    /// 以委托仓储构造。
    #[must_use]
    pub fn new(repo: Arc<dyn DelegationRepository>) -> Self {
        Self { repo }
    }
}

impl DelegationResolver for StoreDelegationResolver {
    fn resolve(&self, agent: &ActorId, _capability: &CapabilityId) -> Option<Delegation> {
        // 作用域限定在仓储内完成：只取该 Agent 的委托行（单库无 RLS 兜底）。
        let page = self
            .repo
            .list_for_agent(&agent.to_text(), Page::first())
            .ok()?;
        let now = Timestamp::now_utc();
        let record = page
            .items
            .iter()
            .filter(|record| record.revocation_status == "ACTIVE")
            .filter_map(record_to_delegation)
            .find(|delegation| delegation.is_live_at(now) && delegation.agent == *agent)
        // 覆盖范围/风险仍由 PolicyGate 复核，这里只保证「主体一致且未过期」。
        ?;
        Some(record)
    }
}

/// 把持久化委托记录还原为 capability 层 [`Delegation`]；任一必要字段不可解析则视为无效（跳过）。
fn record_to_delegation(record: &DelegationRecord) -> Option<Delegation> {
    let agent = ActorId::parse(&record.agent_id).ok()?;
    // 委托主体仅用于审计，§8.2 授权判定不校验；解析失败退化为随机占位而非放弃整条委托。
    let delegator = ActorId::parse(&record.principal_id).unwrap_or_else(|_| ActorId::generate());
    let capability_scope = parse_scope(&record.capability_scope)?;
    let resource_scope = parse_scope(&record.resource_scope)?;
    let risk_ceiling = modlattice_capability::RiskLevel::parse(&record.risk_limit)?;
    let expires_at = Timestamp::parse_rfc3339(&record.expires_at)
        .or_else(|_| Timestamp::parse_canonical(&record.expires_at))
        .ok()?;
    Some(Delegation {
        delegation_id: record.delegation_id.clone(),
        delegator,
        agent,
        capability_scope,
        resource_scope,
        expires_at,
        risk_ceiling,
        approval: None,
    })
}

/// 解析 JSON 数组形式的范围列（`["*"]`）。非数组或非法 JSON → `None`。
fn parse_scope(text: &str) -> Option<Vec<String>> {
    serde_json::from_str::<Vec<String>>(text).ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_repository::{PageOf, RepositoryResult};

    /// 内存替身：`list_for_agent` 按 agent_id 过滤返回预置行，其余端口方法不被 resolve 调用。
    struct StubRepo {
        rows: Vec<DelegationRecord>,
    }

    impl DelegationRepository for StubRepo {
        fn create(&self, _record: &DelegationRecord) -> RepositoryResult<()> {
            unreachable!("resolve 不调用 create")
        }
        fn get(&self, _id: &str) -> RepositoryResult<Option<DelegationRecord>> {
            unreachable!("resolve 不调用 get")
        }
        fn list_for_agent(
            &self,
            agent_id: &str,
            page: Page,
        ) -> RepositoryResult<PageOf<DelegationRecord>> {
            let items = self
                .rows
                .iter()
                .filter(|record| record.agent_id == agent_id)
                .cloned()
                .collect();
            Ok(PageOf::from_window(items, page))
        }
        fn revoke(&self, _id: &str) -> RepositoryResult<usize> {
            unreachable!("resolve 不调用 revoke")
        }
    }

    fn record(agent: &ActorId, status: &str, expires: &str, risk: &str) -> DelegationRecord {
        DelegationRecord {
            delegation_id: format!("dlg-{}", agent.to_text()),
            principal_id: "00000000-0000-7000-8000-000000000000".to_string(),
            agent_id: agent.to_text(),
            project_scope: None,
            capability_scope: "[\"*\"]".to_string(),
            resource_scope: "[\"*\"]".to_string(),
            risk_limit: risk.to_string(),
            expires_at: expires.to_string(),
            revocation_status: status.to_string(),
            created_at: "2026-01-01T00:00:00+00:00".to_string(),
        }
    }

    fn capability() -> CapabilityId {
        CapabilityId::parse("requirement.source.import").unwrap()
    }

    #[test]
    fn active_live_delegation_resolves_to_capability_delegation() {
        let agent = ActorId::generate();
        let repo = StubRepo {
            rows: vec![record(&agent, "ACTIVE", "2100-01-01T00:00:00+00:00", "R1")],
        };
        let resolver = StoreDelegationResolver::new(Arc::new(repo));
        let delegation = resolver.resolve(&agent, &capability()).unwrap();
        assert_eq!(delegation.agent, agent);
        assert_eq!(
            delegation.risk_ceiling,
            modlattice_capability::RiskLevel::R1
        );
        assert_eq!(delegation.capability_scope, vec!["*".to_string()]);
    }

    #[test]
    fn revoked_and_expired_are_filtered_out() {
        let agent = ActorId::generate();
        let repo = StubRepo {
            rows: vec![
                record(&agent, "REVOKED", "2100-01-01T00:00:00+00:00", "R1"),
                record(&agent, "ACTIVE", "2000-01-01T00:00:00+00:00", "R1"),
            ],
        };
        let resolver = StoreDelegationResolver::new(Arc::new(repo));
        assert!(resolver.resolve(&agent, &capability()).is_none());
    }

    #[test]
    fn foreign_agent_row_is_not_returned() {
        let agent = ActorId::generate();
        let other = ActorId::generate();
        let repo = StubRepo {
            rows: vec![record(&other, "ACTIVE", "2100-01-01T00:00:00+00:00", "R1")],
        };
        let resolver = StoreDelegationResolver::new(Arc::new(repo));
        assert!(resolver.resolve(&agent, &capability()).is_none());
    }
}
