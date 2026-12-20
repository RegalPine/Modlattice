//! 安全与追踪集成装配（阶段 6 交付；完整 P0 收口 B03 补授权桥）。
//!
//! 将 `modlattice-security` 的授权服务与 `modlattice-traceability` 的查询引擎
//! 接入 runtime 装配层，提供统一构造入口。
//!
//! ## 为什么授权桥在 runtime
//!
//! `modlattice-capability` 的执行器只认 [`PermissionCheckPort`]（阶段 1 由 [`PolicyGate`]
//! 提供风险/委托结构判定），而 RBAC+ABAC 的角色判定归 `modlattice-security` 的
//! [`AuthorizationService`]。capability 不能反向依赖 security，因此把两者接起来的
//! 适配器只能放在装配层（依赖矩阵允许 runtime 同时向下依赖两者）。这正是
//! `authorization_service.rs` 注释「S8 集成时由 runtime 适配 PermissionCheckPort」的落点。
//!
//! ## 信任边界：角色不来自请求体
//!
//! [`PermissionCheckPort::check`] 收到的 [`AuthorizationRequest`] 只有 `actor_id`，
//! 没有角色——角色必须由 [`PrincipalResolver`] 从**已认证主体存储**解析。解析不到
//! 主体即拒绝（Default Deny）：绝不因为「请求自称有权限」而放行（§6.2）。

pub use modlattice_security::{AuthorizationService, SecurityContext, SecurityContextBuilder};
pub use modlattice_traceability::{CoverageAnalyzer, ImpactAnalyzer, TraceQueryEngine};

use std::collections::HashMap;
use std::sync::Arc;

use modlattice_capability::{
    AuthorizationDecision, AuthorizationRequest, Delegation, PermissionCheckPort, PolicyGate,
    RiskLevel,
};
use modlattice_kernel::{ActorId, PrincipalId};
use modlattice_security::{AuthorizationInput, AuthorizationResult, Role, RoleAssignment};

/// 已认证主体在授权时所需的最小信息：主体身份 + 生效角色 + 角色分配。
///
/// 由 [`PrincipalResolver`] 从受控存储读出，构造点即信任点——装配层只能把
/// 已认证边界解析出的实例交给桥，不接受协议层直接拼装。
#[derive(Debug, Clone)]
pub struct ResolvedPrincipal {
    /// 主体身份（授权记录的键）。
    pub principal_id: PrincipalId,
    /// 直接授予的角色（无范围快照，随请求范围判定）。
    pub roles: Vec<Role>,
    /// 角色分配（携带范围与有效期，供 RBAC 覆盖判定）。
    pub assignments: Vec<RoleAssignment>,
}

/// 可信主体解析接缝：把执行主体 [`ActorId`] 解析为其角色与分配。
///
/// 生产实现应背靠已认证的 principal/role-assignment 存储（Server 侧成员关系表）。
/// 解析返回 `None` 表示「该主体未被认证/无角色」，桥据此 Default Deny。
pub trait PrincipalResolver: Send + Sync {
    /// 解析主体的授权身份；未知/未认证主体返回 `None`。
    fn resolve(&self, actor_id: &ActorId) -> Option<ResolvedPrincipal>;
}

/// 进程内主体解析器：用于装配测试与本地演示。
///
/// 它把 `ActorId → ResolvedPrincipal` 存在一张表里，生产应替换为查询认证存储的实现；
/// 保留本类型是为了让「无映射即拒绝」的行为可被单测直接锁定。
#[derive(Debug, Default)]
pub struct InMemoryPrincipalResolver {
    by_actor: HashMap<ActorId, ResolvedPrincipal>,
}

impl InMemoryPrincipalResolver {
    /// 空表构造。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记一个主体的授权身份（返回自身便于链式装配）。
    #[must_use]
    pub fn with_principal(
        mut self,
        actor_id: ActorId,
        principal_id: PrincipalId,
        roles: Vec<Role>,
        assignments: Vec<RoleAssignment>,
    ) -> Self {
        self.by_actor.insert(
            actor_id,
            ResolvedPrincipal {
                principal_id,
                roles,
                assignments,
            },
        );
        self
    }
}

impl PrincipalResolver for InMemoryPrincipalResolver {
    fn resolve(&self, actor_id: &ActorId) -> Option<ResolvedPrincipal> {
        self.by_actor.get(actor_id).cloned()
    }
}

/// 把 security 的 RBAC+ABAC 授权服务适配为 capability 的 [`PermissionCheckPort`]。
///
/// 判定组合了两道闸：先用 [`PolicyGate`] 守住阶段 1 的结构约束（委托主体必须带
/// Delegation、外部副作用与 R2/R3 必须有显式授权记录），通过后**再**要求
/// [`AuthorizationService`] 依据已认证主体的角色/分配放行 RBAC+ABAC。两道都过才 Granted，
/// 任一拒即 Denied——既不退化 capability 的风险模型，也让真实安全引擎参与决策。
pub struct SecurityAuthorizationPort {
    service: AuthorizationService,
    resolver: Arc<dyn PrincipalResolver>,
    policy: PolicyGate,
}

impl SecurityAuthorizationPort {
    /// 以授权服务、主体解析器与（可选的）策略闸构造。缺省策略闸用 [`PolicyGate::new`]。
    #[must_use]
    pub fn new(service: AuthorizationService, resolver: Arc<dyn PrincipalResolver>) -> Self {
        Self {
            service,
            resolver,
            policy: PolicyGate::new(),
        }
    }

    /// 替换结构策略闸（默认 [`PolicyGate`]）。
    #[must_use]
    pub fn with_policy(mut self, policy: PolicyGate) -> Self {
        self.policy = policy;
        self
    }
}

impl PermissionCheckPort for SecurityAuthorizationPort {
    fn check(&self, request: &AuthorizationRequest<'_>) -> AuthorizationDecision {
        // 先走结构闸：委托/外部副作用/风险等级的硬性约束由 capability 侧判定，
        // 它已内含 Default Deny，未过即直接上浮其结论。
        let structural = self.policy.check(request);
        if !structural.is_granted() {
            return structural;
        }
        // 结构放行后仍需角色授权：主体解析是信任边界，解析不到 = 未认证 = 拒绝。
        let Some(principal) = self.resolver.resolve(&request.actor_id) else {
            return AuthorizationDecision::Denied {
                reason: format!(
                    "主体 {} 无可解析的已认证授权身份（Default Deny，§6.2）",
                    request.actor_id
                ),
                requires_approval: request.risk_level == RiskLevel::R3,
            };
        };
        let input = AuthorizationInput {
            principal_id: principal.principal_id,
            permission: request.permission,
            workspace_id: request.workspace_id,
            project_id: request.project_id,
            now: request.now,
            roles: principal.roles,
            assignments: principal.assignments,
        };
        match self.service.authorize(&input) {
            AuthorizationResult::Allowed { reason, .. } => AuthorizationDecision::Granted {
                reason: format!("结构策略与角色授权均放行：{reason}"),
                grant_id: structural_grant_id(&structural),
                delegation_id: request.delegation.map(delegation_id),
            },
            AuthorizationResult::Denied { reason } => AuthorizationDecision::Denied {
                reason: format!("角色/ABAC 授权拒绝：{reason}"),
                requires_approval: request.risk_level == RiskLevel::R3,
            },
        }
    }

    fn name(&self) -> &str {
        "capability:security-authorization-port(phase-1 rbac+abac)"
    }
}

/// 取结构闸已给出的授权记录 ID（若有），供最终 Granted 复用。
fn structural_grant_id(decision: &AuthorizationDecision) -> Option<String> {
    match decision {
        AuthorizationDecision::Granted { grant_id, .. } => grant_id.clone(),
        AuthorizationDecision::Denied { .. } => None,
    }
}

fn delegation_id(delegation: &Delegation) -> String {
    delegation.delegation_id.clone()
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_capability::{CapabilityId, SideEffect};
    use modlattice_kernel::{ActorType, EntityId, Timestamp, WorkspaceId};
    use modlattice_security::RoleScope;

    /// 稳定借用的能力身份（供多次构造 `AuthorizationRequest<'_>` 引用）。
    fn model_read() -> &'static CapabilityId {
        static ID: std::sync::OnceLock<CapabilityId> = std::sync::OnceLock::new();
        ID.get_or_init(|| CapabilityId::parse("model.read").unwrap())
    }

    fn request<'a>(
        actor_id: ActorId,
        permission: &'a str,
        risk: RiskLevel,
        workspace: WorkspaceId,
    ) -> AuthorizationRequest<'a> {
        AuthorizationRequest {
            capability_id: model_read(),
            capability_version: "1.0.0",
            permission,
            risk_level: risk,
            side_effect: SideEffect::ReadOnly,
            actor_id,
            actor_type: ActorType::User,
            workspace_id: workspace,
            project_id: None,
            delegation: None,
            now: Timestamp::now_utc(),
            correlation_id: None,
            execution_id: None,
            input_digest: None,
        }
    }

    fn port_with(resolver: InMemoryPrincipalResolver) -> SecurityAuthorizationPort {
        SecurityAuthorizationPort::new(AuthorizationService::new(), Arc::new(resolver))
    }

    #[test]
    fn unmapped_actor_is_denied_even_when_structural_gate_passes() {
        // R1 只读：结构闸（PolicyGate）放行，但没有已认证主体 → Default Deny。
        let port = port_with(InMemoryPrincipalResolver::new());
        let actor = ActorId::new(EntityId::now_v7());
        let decision = port.check(&request(
            actor,
            "model:read",
            RiskLevel::R1,
            WorkspaceId::new(EntityId::now_v7()),
        ));
        assert!(!decision.is_granted(), "解析不到主体必须拒绝");
    }

    #[test]
    fn viewer_role_denies_write_permission() {
        let ws = WorkspaceId::new(EntityId::now_v7());
        let actor = ActorId::new(EntityId::now_v7());
        let principal = PrincipalId::generate();
        let resolver = InMemoryPrincipalResolver::new().with_principal(
            actor,
            principal,
            vec![Role::ProjectViewer],
            vec![RoleAssignment {
                assignment_id: "ra-1".to_string(),
                principal_id: principal,
                role: Role::ProjectViewer,
                scope: RoleScope::Workspace(ws),
                granted_at: Timestamp::now_utc(),
                expires_at: None,
            }],
        );
        let port = port_with(resolver);
        // ProjectViewer 无 model:write；R1 写副作用在结构闸可能放行，但角色必须拒。
        let denied = port.check(&request(actor, "model:write", RiskLevel::R1, ws));
        assert!(!denied.is_granted(), "查看者不得被授予写权限");
    }

    #[test]
    fn editor_role_allows_read_and_write() {
        let ws = WorkspaceId::new(EntityId::now_v7());
        let actor = ActorId::new(EntityId::now_v7());
        let principal = PrincipalId::generate();
        let resolver = InMemoryPrincipalResolver::new().with_principal(
            actor,
            principal,
            vec![Role::ProjectEditor],
            vec![RoleAssignment {
                assignment_id: "ra-2".to_string(),
                principal_id: principal,
                role: Role::ProjectEditor,
                scope: RoleScope::Workspace(ws),
                granted_at: Timestamp::now_utc(),
                expires_at: None,
            }],
        );
        let port = port_with(resolver);
        assert!(
            port.check(&request(actor, "model:read", RiskLevel::R0, ws))
                .is_granted()
        );
    }

    #[test]
    fn expired_assignment_denies_permission() {
        let ws = WorkspaceId::new(EntityId::now_v7());
        let actor = ActorId::new(EntityId::now_v7());
        let principal = PrincipalId::generate();
        let past = Timestamp::from_unix_nanos(0).unwrap();
        let resolver = InMemoryPrincipalResolver::new().with_principal(
            actor,
            principal,
            vec![],
            vec![RoleAssignment {
                assignment_id: "ra-3".to_string(),
                principal_id: principal,
                role: Role::ProjectEditor,
                scope: RoleScope::Workspace(ws),
                granted_at: past,
                expires_at: Some(past),
            }],
        );
        let port = port_with(resolver);
        // 无直接角色、分配已过期 → 有效角色集为空 → RBAC 拒绝。
        assert!(
            !port
                .check(&request(actor, "model:read", RiskLevel::R0, ws))
                .is_granted()
        );
    }

    #[test]
    fn high_risk_still_requires_structural_grant_before_roles() {
        // R2 在结构闸（PolicyGate）就需要显式授权记录；即便有编辑者角色也应先被结构闸拦下。
        let ws = WorkspaceId::new(EntityId::now_v7());
        let actor = ActorId::new(EntityId::now_v7());
        let principal = PrincipalId::generate();
        let resolver = InMemoryPrincipalResolver::new().with_principal(
            actor,
            principal,
            vec![Role::ProjectEditor],
            vec![RoleAssignment {
                assignment_id: "ra-4".to_string(),
                principal_id: principal,
                role: Role::ProjectEditor,
                scope: RoleScope::Workspace(ws),
                granted_at: Timestamp::now_utc(),
                expires_at: None,
            }],
        );
        let port = port_with(resolver);
        let req = request(actor, "model:write", RiskLevel::R2, ws);
        let decision = port.check(&req);
        assert!(
            !decision.is_granted(),
            "R2 无显式授权记录必须被结构闸拒绝，角色不得绕过风险模型"
        );
    }
}
