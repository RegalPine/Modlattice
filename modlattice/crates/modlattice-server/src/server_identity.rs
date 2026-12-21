//! 服务端身份治理（ARCH-013 §5、ARCH-012、ARCH-011）。
//!
//! 用户、组织、服务主体与 Agent 主体的身份与资源权限模型。
//!
//! §349：身份**不再硬编码 `viewer`**——任何主体默认**最小权限（零角色）**，
//! 真实角色须由身份端口（`PrincipalRepository`／`RoleAssignmentRepository`）
//! 解析后显式注入。跨租户资源访问在身份层即被拒绝，呼应 §354「A／B 两租户
//! 通过任意入口均不能交叉」。

/// 主体类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubjectType {
    /// 人类用户。
    User,
    /// 组织。
    Organization,
    /// 服务主体（API Key / Service Account）。
    Service,
    /// 自动化 Agent 主体（经 MCP 受理执行，§343）。
    Agent,
}

impl SubjectType {
    /// 稳定的类型标识串（与身份端口对齐）。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "USER",
            Self::Organization => "ORGANIZATION",
            Self::Service => "SERVICE",
            Self::Agent => "AGENT",
        }
    }
}

/// 服务端身份：主体类型 + 归属租户 + 已授予角色集。
///
/// 角色默认空集——不自动授予 `viewer` 或任何角色（§349 去硬编码）。
#[derive(Debug, Clone)]
pub struct ServerIdentity {
    /// 主体 ID。
    pub subject_id: String,
    /// 主体类型。
    pub subject_type: SubjectType,
    /// 关联租户 ID。
    pub tenant_id: String,
    /// 已显式授予的角色列表（默认空，最小权限）。
    pub roles: Vec<String>,
}

impl ServerIdentity {
    /// 以显式角色集创建身份；调用方负责从身份端口解析角色，
    /// 本类型不做任何隐式授予。
    #[must_use]
    pub fn new(
        subject_id: impl Into<String>,
        subject_type: SubjectType,
        tenant_id: impl Into<String>,
        roles: Vec<String>,
    ) -> Self {
        Self {
            subject_id: subject_id.into(),
            subject_type,
            tenant_id: tenant_id.into(),
            roles,
        }
    }

    /// 创建用户身份（零角色，真实角色须显式注入）。
    #[must_use]
    pub fn user(subject_id: impl Into<String>, tenant_id: impl Into<String>) -> Self {
        Self::new(subject_id, SubjectType::User, tenant_id, Vec::new())
    }

    /// 创建服务主体身份（零角色）。
    #[must_use]
    pub fn service(subject_id: impl Into<String>, tenant_id: impl Into<String>) -> Self {
        Self::new(subject_id, SubjectType::Service, tenant_id, Vec::new())
    }

    /// 创建 Agent 主体身份（零角色，§343 执行受理方）。
    #[must_use]
    pub fn agent(subject_id: impl Into<String>, tenant_id: impl Into<String>) -> Self {
        Self::new(subject_id, SubjectType::Agent, tenant_id, Vec::new())
    }

    /// 追加一个角色（幂等：重复授予不产生第二份）。
    #[must_use]
    pub fn with_role(mut self, role: impl Into<String>) -> Self {
        let role = role.into();
        if !self.roles.iter().any(|r| r == &role) {
            self.roles.push(role);
        }
        self
    }

    /// 检查是否拥有指定角色。
    #[must_use]
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }

    /// 是否拥有给定角色集中的任意一个。
    #[must_use]
    pub fn has_any_role(&self, roles: &[&str]) -> bool {
        roles.iter().any(|role| self.has_role(role))
    }

    /// 身份层资源权限：仅可访问自身归属租户的资源，跨租户一律拒绝（§354）。
    #[must_use]
    pub fn can_access_tenant(&self, resource_tenant_id: &str) -> bool {
        self.tenant_id == resource_tenant_id
    }

    /// 是否具备对某租户资源执行某操作的权限：
    /// 先判租户可达性，再判是否持有任一所需角色。
    #[must_use]
    pub fn can_perform(&self, resource_tenant_id: &str, required_roles: &[&str]) -> bool {
        self.can_access_tenant(resource_tenant_id) && self.has_any_role(required_roles)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn identities_start_with_zero_roles_no_hardcoded_viewer() {
        // §349：三类主体默认零角色，不再自动授予 viewer。
        for id in [
            ServerIdentity::user("user-1", "tenant-1"),
            ServerIdentity::service("svc-1", "tenant-1"),
            ServerIdentity::agent("agent-1", "tenant-1"),
        ] {
            assert!(
                id.roles.is_empty(),
                "{} 主体不应自带任何角色",
                id.subject_type.as_str()
            );
            assert!(!id.has_role("viewer"));
            assert!(!id.has_role("admin"));
        }
    }

    #[test]
    fn agent_subject_type_is_distinct() {
        let id = ServerIdentity::agent("agent-1", "tenant-1");
        assert_eq!(id.subject_type, SubjectType::Agent);
        assert_eq!(id.subject_type.as_str(), "AGENT");
    }

    #[test]
    fn role_grant_is_idempotent() {
        let id = ServerIdentity::user("user-1", "tenant-1")
            .with_role("editor")
            .with_role("editor");
        assert_eq!(id.roles, vec!["editor".to_string()]);
        assert!(id.has_role("editor"));
        assert!(id.has_any_role(&["viewer", "editor"]));
    }

    #[test]
    fn cross_tenant_resource_access_is_denied() {
        let id = ServerIdentity::user("user-1", "tenant-a").with_role("admin");
        // 同租户且持所需角色 → 允许。
        assert!(id.can_perform("tenant-a", &["admin"]));
        // 同租户但缺角色 → 拒绝（最小权限）。
        assert!(!id.can_perform("tenant-a", &["approver"]));
        // 即便持有 admin，跨租户资源亦不可达（§354 A/B 不能交叉）。
        assert!(!id.can_access_tenant("tenant-b"));
        assert!(!id.can_perform("tenant-b", &["admin"]));
    }
}
