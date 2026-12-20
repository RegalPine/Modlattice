//! 服务端身份治理（ARCH-013 §5, ARCH-012）。
//!
//! 用户、组织、租户和服务主体的身份管理骨架。

/// 主体类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubjectType {
    /// 人类用户。
    User,
    /// 组织。
    Organization,
    /// 服务主体（API Key / Service Account）。
    Service,
}

/// 服务端身份。
#[derive(Debug, Clone)]
pub struct ServerIdentity {
    /// 主体 ID。
    pub subject_id: String,
    /// 主体类型。
    pub subject_type: SubjectType,
    /// 关联租户 ID。
    pub tenant_id: String,
    /// 角色列表。
    pub roles: Vec<String>,
}

impl ServerIdentity {
    /// 创建用户身份。
    #[must_use]
    pub fn user(subject_id: impl Into<String>, tenant_id: impl Into<String>) -> Self {
        Self {
            subject_id: subject_id.into(),
            subject_type: SubjectType::User,
            tenant_id: tenant_id.into(),
            roles: vec!["viewer".to_string()],
        }
    }

    /// 创建服务主体身份。
    #[must_use]
    pub fn service(subject_id: impl Into<String>, tenant_id: impl Into<String>) -> Self {
        Self {
            subject_id: subject_id.into(),
            subject_type: SubjectType::Service,
            tenant_id: tenant_id.into(),
            roles: vec![],
        }
    }

    /// 检查是否拥有指定角色。
    #[must_use]
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn user_identity_has_default_role() {
        let id = ServerIdentity::user("user-1", "tenant-1");
        assert_eq!(id.subject_type, SubjectType::User);
        assert!(id.has_role("viewer"));
        assert!(!id.has_role("admin"));
    }

    #[test]
    fn service_identity_has_no_roles() {
        let id = ServerIdentity::service("svc-1", "tenant-1");
        assert_eq!(id.subject_type, SubjectType::Service);
        assert!(!id.has_role("viewer"));
    }
}
