//! 授权服务（MLT-ARCH-012 §6）。
//!
//! 组合 RBAC 角色匹配 + ABAC 上下文约束的授权判定引擎。
//! S8 集成时由 runtime 适配 `PermissionCheckPort`。

use modlattice_kernel::{PrincipalId, ProjectId, Timestamp, WorkspaceId};

use crate::abac::{
    AbacContext, AbacPolicy, AuthorizationDecision as AbacDecision, DefaultAbacPolicy,
};
use crate::rbac::{Role, RoleAssignment, has_permission};

/// 授权判定结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorizationResult {
    /// 放行。
    Allowed {
        /// 原因说明。
        reason: String,
        /// 命中的角色（若有）。
        matched_role: Option<Role>,
    },
    /// 拒绝。
    Denied {
        /// 拒绝原因。
        reason: String,
    },
}

impl AuthorizationResult {
    /// 是否放行。
    pub fn is_allowed(&self) -> bool {
        matches!(self, AuthorizationResult::Allowed { .. })
    }
}

/// 授权请求。
#[derive(Debug, Clone)]
pub struct AuthorizationInput<'a> {
    /// 请求主体。
    pub principal_id: PrincipalId,
    /// 请求权限（`resource:action` 格式）。
    pub permission: &'a str,
    /// 目标工作区。
    pub workspace_id: WorkspaceId,
    /// 目标项目（可空）。
    pub project_id: Option<ProjectId>,
    /// 判定时刻。
    pub now: Timestamp,
    /// 主体当前角色列表。
    pub roles: Vec<Role>,
    /// 主体的角色分配列表（用于范围检查）。
    pub assignments: Vec<RoleAssignment>,
}

/// 授权服务。
///
/// 判定流程：RBAC 角色匹配 → ABAC 上下文约束 → Default Deny。
pub struct AuthorizationService {
    /// ABAC 策略（可替换）。
    abac_policy: Box<dyn AbacPolicy>,
}

impl AuthorizationService {
    /// 使用默认 ABAC 策略创建。
    pub fn new() -> Self {
        Self {
            abac_policy: Box::new(DefaultAbacPolicy),
        }
    }

    /// 使用自定义 ABAC 策略创建。
    pub fn with_abac(policy: impl AbacPolicy + 'static) -> Self {
        Self {
            abac_policy: Box::new(policy),
        }
    }

    /// 判定一次授权请求。
    ///
    /// 流程：
    /// 1. 检查主体是否有匹配的角色（RBAC）。
    /// 2. 检查角色分配的范围是否覆盖目标资源。
    /// 3. 检查角色是否包含请求的权限。
    /// 4. 通过 ABAC 策略做上下文约束。
    /// 5. 全部通过 → 放行；任一失败 → Default Deny。
    pub fn authorize(&self, input: &AuthorizationInput<'_>) -> AuthorizationResult {
        // 步骤 1：检查角色分配范围。
        let matching_assignments: Vec<&RoleAssignment> = input
            .assignments
            .iter()
            .filter(|a| {
                a.principal_id == input.principal_id
                    && a.is_active_at(input.now)
                    && a.covers(&input.workspace_id, input.project_id.as_ref())
            })
            .collect();

        if matching_assignments.is_empty() && input.roles.is_empty() {
            return AuthorizationResult::Denied {
                reason: format!(
                    "主体 {} 在当前范围内没有有效角色分配（Default Deny）",
                    input.principal_id.to_text()
                ),
            };
        }

        // 步骤 2：检查角色权限。
        let effective_roles: Vec<Role> = matching_assignments
            .iter()
            .map(|a| a.role)
            .chain(input.roles.iter().copied())
            .collect();

        if !has_permission(&effective_roles, input.permission) {
            return AuthorizationResult::Denied {
                reason: format!(
                    "角色集合 {:?} 不包含权限 `{}`（Default Deny）",
                    effective_roles
                        .iter()
                        .map(|r| r.as_str())
                        .collect::<Vec<_>>(),
                    input.permission
                ),
            };
        }

        // 步骤 3：ABAC 上下文约束。
        let abac_ctx = AbacContext::new()
            .with_subject("principal_id", &input.principal_id.to_text())
            .with_subject(
                "roles",
                &effective_roles
                    .iter()
                    .map(|r| r.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            )
            .with_action("permission", input.permission);

        match self.abac_policy.evaluate(&abac_ctx) {
            AbacDecision::Allowed { reason } => {
                let matched_role = effective_roles.first().copied();
                AuthorizationResult::Allowed {
                    reason,
                    matched_role,
                }
            }
            AbacDecision::Denied { reason } => AuthorizationResult::Denied { reason },
        }
    }
}

impl Default for AuthorizationService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    fn workspace() -> WorkspaceId {
        WorkspaceId::new(EntityId::now_v7())
    }

    fn principal() -> PrincipalId {
        PrincipalId::generate()
    }

    #[test]
    fn default_deny_when_no_roles() {
        let service = AuthorizationService::new();
        let input = AuthorizationInput {
            principal_id: principal(),
            permission: "model:read",
            workspace_id: workspace(),
            project_id: None,
            now: Timestamp::now_utc(),
            roles: vec![],
            assignments: vec![],
        };
        let result = service.authorize(&input);
        assert!(!result.is_allowed(), "无角色必须 Default Deny");
    }

    #[test]
    fn system_admin_is_always_allowed() {
        let service = AuthorizationService::new();
        let pid = principal();
        let input = AuthorizationInput {
            principal_id: pid,
            permission: "system:manage",
            workspace_id: workspace(),
            project_id: None,
            now: Timestamp::now_utc(),
            roles: vec![Role::SystemAdmin],
            assignments: vec![RoleAssignment {
                assignment_id: "ra-1".to_string(),
                principal_id: pid,
                role: Role::SystemAdmin,
                scope: crate::rbac::RoleScope::Global,
                granted_at: Timestamp::now_utc(),
                expires_at: None,
            }],
        };
        assert!(service.authorize(&input).is_allowed());
    }

    #[test]
    fn project_viewer_cannot_write() {
        let service = AuthorizationService::new();
        let pid = principal();
        let ws = workspace();
        let input = AuthorizationInput {
            principal_id: pid,
            permission: "model:write",
            workspace_id: ws,
            project_id: None,
            now: Timestamp::now_utc(),
            roles: vec![],
            assignments: vec![RoleAssignment {
                assignment_id: "ra-2".to_string(),
                principal_id: pid,
                role: Role::ProjectViewer,
                scope: crate::rbac::RoleScope::Workspace(ws),
                granted_at: Timestamp::now_utc(),
                expires_at: None,
            }],
        };
        let result = service.authorize(&input);
        assert!(
            !result.is_allowed(),
            "ProjectViewer 不应有 model:write 权限"
        );
    }

    #[test]
    fn expired_assignment_does_not_count() {
        let service = AuthorizationService::new();
        let pid = principal();
        let ws = workspace();
        let past = Timestamp::from_unix_nanos(0).unwrap();
        let input = AuthorizationInput {
            principal_id: pid,
            permission: "model:read",
            workspace_id: ws,
            project_id: None,
            now: Timestamp::now_utc(),
            roles: vec![],
            assignments: vec![RoleAssignment {
                assignment_id: "ra-3".to_string(),
                principal_id: pid,
                role: Role::ProjectViewer,
                scope: crate::rbac::RoleScope::Workspace(ws),
                granted_at: past,
                expires_at: Some(past),
            }],
        };
        assert!(!service.authorize(&input).is_allowed(), "过期分配不应放行");
    }
}
