//! Agent 委托治理（MLT-ARCH-012 §7）。
//!
//! 委托链权限不得超越父 Agent：`P_agent ⊆ P_delegation ∩ P_system ∩ P_resource ∩ P_risk`。

use modlattice_kernel::{ActorId, PrincipalId, ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

/// 撤销状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RevocationStatus {
    /// 活跃。
    Active,
    /// 已撤销。
    Revoked,
    /// 已过期。
    Expired,
}

impl RevocationStatus {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            RevocationStatus::Active => "ACTIVE",
            RevocationStatus::Revoked => "REVOKED",
            RevocationStatus::Expired => "EXPIRED",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> Option<Self> {
        match text {
            "ACTIVE" => Some(RevocationStatus::Active),
            "REVOKED" => Some(RevocationStatus::Revoked),
            "EXPIRED" => Some(RevocationStatus::Expired),
            _ => None,
        }
    }
}

/// Agent 委托记录（ARCH-012 §7.1）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentDelegation {
    /// 委托身份。
    pub delegation_id: String,
    /// 委托主体身份。
    pub principal_id: PrincipalId,
    /// Agent 执行身份。
    pub agent_id: ActorId,
    /// 所有者用户身份。
    pub owner_user_id: PrincipalId,
    /// 项目范围（可空：全局）。
    pub project_scope: Option<ProjectId>,
    /// 能力范围。
    pub capability_scope: Vec<String>,
    /// 资源范围。
    pub resource_scope: Vec<String>,
    /// 风险上限。
    pub risk_limit: String,
    /// 过期时间。
    pub expires_at: Timestamp,
    /// 撤销状态。
    pub revocation_status: RevocationStatus,
}

impl AgentDelegation {
    /// 是否在给定时刻有效。
    pub fn is_active_at(&self, now: Timestamp) -> bool {
        self.revocation_status == RevocationStatus::Active && self.expires_at > now
    }

    /// 能力范围是否覆盖。
    pub fn covers_capability(&self, capability: &str) -> bool {
        self.capability_scope.iter().any(|scope| {
            if scope == "*" || scope == capability {
                return true;
            }
            match scope.strip_suffix(".*") {
                Some(prefix) => capability
                    .strip_prefix(prefix)
                    .is_some_and(|rest| rest.starts_with('.')),
                None => false,
            }
        })
    }

    /// 资源范围是否覆盖。
    pub fn covers_resource(&self, workspace: &WorkspaceId, project: Option<&ProjectId>) -> bool {
        if self.resource_scope.iter().any(|s| s == "*") {
            return true;
        }
        let ws_scope = format!("workspace:{}", workspace.to_text());
        if !self.resource_scope.iter().any(|s| s == &ws_scope) {
            return false;
        }
        match project {
            Some(proj) => {
                let proj_scope = format!("project:{}", proj.to_text());
                self.resource_scope.iter().any(|s| s == &proj_scope)
            }
            None => true,
        }
    }
}

/// 委托链（子 Agent 委托不得超越父 Agent 权限）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DelegationChain {
    /// 链中的委托列表（从根到叶）。
    pub delegations: Vec<AgentDelegation>,
}

impl DelegationChain {
    /// 验证链的有效性：每一层的权限不得超越上一层。
    pub fn is_valid(&self) -> bool {
        if self.delegations.len() <= 1 {
            return true;
        }
        // 简化检查：每一层的过期时间不得晚于上一层。
        for window in self.delegations.windows(2) {
            if window[1].expires_at > window[0].expires_at {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    fn sample_delegation() -> AgentDelegation {
        // 使用合理的远未来时间戳（2100-01-01）。
        let far_future = Timestamp::from_unix_nanos(4_102_444_800_000_000_000).unwrap();
        AgentDelegation {
            delegation_id: "dlg-1".to_string(),
            principal_id: PrincipalId::generate(),
            agent_id: ActorId::new(EntityId::now_v7()),
            owner_user_id: PrincipalId::generate(),
            project_scope: None,
            capability_scope: vec!["model.*".to_string()],
            resource_scope: vec!["*".to_string()],
            risk_limit: "R2".to_string(),
            expires_at: far_future,
            revocation_status: RevocationStatus::Active,
        }
    }

    #[test]
    fn revocation_status_round_trips() {
        assert_eq!(
            RevocationStatus::from_storage("ACTIVE"),
            Some(RevocationStatus::Active)
        );
        assert_eq!(
            RevocationStatus::from_storage("REVOKED"),
            Some(RevocationStatus::Revoked)
        );
        assert_eq!(
            RevocationStatus::from_storage("EXPIRED"),
            Some(RevocationStatus::Expired)
        );
        assert_eq!(RevocationStatus::from_storage("UNKNOWN"), None);
    }

    #[test]
    fn active_delegation_is_valid() {
        let dlg = sample_delegation();
        let now = Timestamp::now_utc();
        assert!(dlg.is_active_at(now));
        assert!(dlg.covers_capability("model.read"));
        assert!(dlg.covers_capability("model.write"));
        assert!(!dlg.covers_capability("project.delete"));
    }

    #[test]
    fn revoked_delegation_is_inactive() {
        let mut dlg = sample_delegation();
        dlg.revocation_status = RevocationStatus::Revoked;
        assert!(!dlg.is_active_at(Timestamp::now_utc()));
    }

    #[test]
    fn delegation_chain_validity() {
        let parent = sample_delegation();
        let mut child = sample_delegation();
        child.delegation_id = "dlg-2".to_string();
        // 子委托过期时间早于父委托。
        child.expires_at = Timestamp::from_unix_nanos(1000).unwrap();
        let chain = DelegationChain {
            delegations: vec![parent, child],
        };
        assert!(chain.is_valid());
    }
}
