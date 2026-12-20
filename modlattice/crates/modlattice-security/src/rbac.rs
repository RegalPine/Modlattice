//! RBAC 角色模型（MLT-ARCH-012 §6）。
//!
//! 七种预定义角色，每种角色对应一组 `resource:action` 权限。
//! 角色分配可限定范围（全局 / 项目 / 工作区）。

use modlattice_kernel::{PrincipalId, ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

/// 预定义角色（ARCH-012 §6.1 七种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    /// 系统管理员（全局管理权限）。
    SystemAdmin,
    /// 项目所有者（项目级完全控制）。
    ProjectOwner,
    /// 项目编辑者（项目级读写权限）。
    ProjectEditor,
    /// 项目查看者（项目级只读权限）。
    ProjectViewer,
    /// 原型管理员（原型资产完全控制）。
    PrototypeAdmin,
    /// Agent 操作员（Agent 执行与监控）。
    AgentOperator,
    /// 审计员（只读审计日志与追踪信息）。
    Auditor,
}

impl Role {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            Role::SystemAdmin => "SYSTEM_ADMIN",
            Role::ProjectOwner => "PROJECT_OWNER",
            Role::ProjectEditor => "PROJECT_EDITOR",
            Role::ProjectViewer => "PROJECT_VIEWER",
            Role::PrototypeAdmin => "PROTOTYPE_ADMIN",
            Role::AgentOperator => "AGENT_OPERATOR",
            Role::Auditor => "AUDITOR",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> Option<Self> {
        match text {
            "SYSTEM_ADMIN" => Some(Role::SystemAdmin),
            "PROJECT_OWNER" => Some(Role::ProjectOwner),
            "PROJECT_EDITOR" => Some(Role::ProjectEditor),
            "PROJECT_VIEWER" => Some(Role::ProjectViewer),
            "PROTOTYPE_ADMIN" => Some(Role::PrototypeAdmin),
            "AGENT_OPERATOR" => Some(Role::AgentOperator),
            "AUDITOR" => Some(Role::Auditor),
            _ => None,
        }
    }

    /// 词表（7 种）。
    pub const ALL: [Role; 7] = [
        Role::SystemAdmin,
        Role::ProjectOwner,
        Role::ProjectEditor,
        Role::ProjectViewer,
        Role::PrototypeAdmin,
        Role::AgentOperator,
        Role::Auditor,
    ];

    /// 该角色的默认权限集合（`resource:action` 格式）。
    pub fn default_permissions(self) -> &'static [&'static str] {
        match self {
            Role::SystemAdmin => &[
                "system:*",
                "project:*",
                "workspace:*",
                "model:*",
                "schema:*",
                "prototype:*",
                "agent:*",
                "audit:read",
            ],
            Role::ProjectOwner => &[
                "project:*",
                "workspace:read",
                "model:*",
                "schema:read",
                "prototype:*",
                "agent:operate",
            ],
            Role::ProjectEditor => &[
                "project:read",
                "project:write",
                "workspace:read",
                "model:read",
                "model:write",
                "schema:read",
                "prototype:read",
                "prototype:write",
            ],
            Role::ProjectViewer => &[
                "project:read",
                "workspace:read",
                "model:read",
                "schema:read",
                "prototype:read",
            ],
            Role::PrototypeAdmin => &["prototype:*", "model:read", "workspace:read"],
            Role::AgentOperator => &[
                "agent:operate",
                "agent:read",
                "model:read",
                "workspace:read",
            ],
            Role::Auditor => &[
                "audit:read",
                "trace:read",
                "project:read",
                "workspace:read",
                "model:read",
            ],
        }
    }
}

/// 角色分配范围。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoleScope {
    /// 全局范围。
    Global,
    /// 项目范围。
    Project(ProjectId),
    /// 工作区范围。
    Workspace(WorkspaceId),
}

impl RoleScope {
    /// 稳定标识串。
    pub fn as_str(&self) -> String {
        match self {
            RoleScope::Global => "GLOBAL".to_string(),
            RoleScope::Project(id) => format!("PROJECT:{}", id.to_text()),
            RoleScope::Workspace(id) => format!("WORKSPACE:{}", id.to_text()),
        }
    }
}

/// 角色分配记录（ARCH-012 §6.2）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleAssignment {
    /// 分配标识。
    pub assignment_id: String,
    /// 被分配主体。
    pub principal_id: PrincipalId,
    /// 角色。
    pub role: Role,
    /// 范围。
    pub scope: RoleScope,
    /// 授予时间。
    pub granted_at: Timestamp,
    /// 过期时间（可空：无期限）。
    pub expires_at: Option<Timestamp>,
}

impl RoleAssignment {
    /// 是否在给定时刻有效。
    pub fn is_active_at(&self, now: Timestamp) -> bool {
        self.expires_at.is_none_or(|exp| exp > now)
    }

    /// 范围是否覆盖目标项目/工作区。
    pub fn covers(&self, workspace: &WorkspaceId, project: Option<&ProjectId>) -> bool {
        match &self.scope {
            RoleScope::Global => true,
            RoleScope::Workspace(ws) => ws == workspace,
            RoleScope::Project(proj) => project.is_some_and(|p| p == proj),
        }
    }
}

/// 检查给定角色集合是否包含特定权限。
pub fn has_permission(roles: &[Role], permission: &str) -> bool {
    roles.iter().any(|role| {
        role.default_permissions().iter().any(|perm| {
            if *perm == permission {
                return true;
            }
            // 同域通配。
            match perm.split_once(':') {
                Some((domain, "*")) => permission
                    .split_once(':')
                    .is_some_and(|(target, _)| target == domain),
                _ => false,
            }
        })
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn role_round_trips() {
        for role in Role::ALL {
            assert_eq!(Role::from_storage(role.as_str()), Some(role));
        }
        assert_eq!(Role::ALL.len(), 7);
        assert_eq!(Role::from_storage("UNKNOWN"), None);
    }

    #[test]
    fn system_admin_has_all_permissions() {
        assert!(has_permission(&[Role::SystemAdmin], "system:manage"));
        assert!(has_permission(&[Role::SystemAdmin], "project:create"));
        assert!(has_permission(&[Role::SystemAdmin], "audit:read"));
    }

    #[test]
    fn project_viewer_is_read_only() {
        assert!(has_permission(&[Role::ProjectViewer], "model:read"));
        assert!(has_permission(&[Role::ProjectViewer], "project:read"));
        assert!(!has_permission(&[Role::ProjectViewer], "model:write"));
        assert!(!has_permission(&[Role::ProjectViewer], "project:delete"));
    }

    #[test]
    fn wildcard_permission_matching() {
        // SystemAdmin 有 system:* 通配，覆盖 system 域内任意操作。
        assert!(has_permission(&[Role::SystemAdmin], "system:manage"));
        assert!(has_permission(&[Role::SystemAdmin], "project:create"));
        // 但跨域通配不被支持：system:* 不覆盖 model:read。
        assert!(has_permission(&[Role::SystemAdmin], "model:read"));
        // ProjectViewer 只有只读权限。
        assert!(!has_permission(&[Role::ProjectViewer], "model:write"));
    }

    #[test]
    fn role_assignment_expiry() {
        let now = Timestamp::now_utc();
        let past = Timestamp::from_unix_nanos(0).unwrap();
        let assignment = RoleAssignment {
            assignment_id: "ra-1".to_string(),
            principal_id: PrincipalId::generate(),
            role: Role::ProjectEditor,
            scope: RoleScope::Global,
            granted_at: now,
            expires_at: Some(past),
        };
        assert!(!assignment.is_active_at(now), "过期分配必须无效");
    }
}
