//! ABAC 属性策略（MLT-ARCH-012 §6.3）。
//!
//! 基于属性的访问控制：根据主体属性、资源属性、操作属性和环境属性做细粒度判定。
//! RBAC 给出「角色能做什么」，ABAC 给出「在这个上下文下是否允许」。

use serde::{Deserialize, Serialize};

/// ABAC 判定上下文（ARCH-012 §6.3 四维属性）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbacContext {
    /// 主体属性（主体类型、角色、部门等）。
    pub subject_attributes: Vec<(String, String)>,
    /// 资源属性（资源类型、分类、所有者等）。
    pub resource_attributes: Vec<(String, String)>,
    /// 操作属性（操作类型、风险等级等）。
    pub action_attributes: Vec<(String, String)>,
    /// 环境属性（时间、IP、会话等）。
    pub environment_attributes: Vec<(String, String)>,
}

impl AbacContext {
    /// 创建空上下文。
    pub fn new() -> Self {
        Self {
            subject_attributes: Vec::new(),
            resource_attributes: Vec::new(),
            action_attributes: Vec::new(),
            environment_attributes: Vec::new(),
        }
    }

    /// 添加主体属性。
    pub fn with_subject(mut self, key: &str, value: &str) -> Self {
        self.subject_attributes
            .push((key.to_string(), value.to_string()));
        self
    }

    /// 添加资源属性。
    pub fn with_resource(mut self, key: &str, value: &str) -> Self {
        self.resource_attributes
            .push((key.to_string(), value.to_string()));
        self
    }

    /// 添加操作属性。
    pub fn with_action(mut self, key: &str, value: &str) -> Self {
        self.action_attributes
            .push((key.to_string(), value.to_string()));
        self
    }

    /// 添加环境属性。
    pub fn with_environment(mut self, key: &str, value: &str) -> Self {
        self.environment_attributes
            .push((key.to_string(), value.to_string()));
        self
    }

    /// 查找属性值。
    pub fn find_attribute<'a>(attributes: &'a [(String, String)], key: &str) -> Option<&'a str> {
        attributes
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

impl Default for AbacContext {
    fn default() -> Self {
        Self::new()
    }
}

/// 授权判定结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorizationDecision {
    /// 放行。
    Allowed {
        /// 原因说明。
        reason: String,
    },
    /// 拒绝。
    Denied {
        /// 拒绝原因。
        reason: String,
    },
}

impl AuthorizationDecision {
    /// 是否放行。
    pub fn is_allowed(&self) -> bool {
        matches!(self, AuthorizationDecision::Allowed { .. })
    }
}

/// ABAC 策略 trait。
pub trait AbacPolicy: Send + Sync {
    /// 评估给定上下文的授权判定。
    fn evaluate(&self, context: &AbacContext) -> AuthorizationDecision;
}

/// 默认 ABAC 策略（Project/Workspace 资源约束）。
///
/// 规则：
/// 1. 系统管理员总是放行。
/// 2. 审计员只允许只读操作。
/// 3. 资源属性中的 `classification` 为 `RESTRICTED` 时，只有 `ProjectOwner` 和 `SystemAdmin` 可访问。
/// 4. 其余情况默认放行（由 RBAC 层做主要判定）。
pub struct DefaultAbacPolicy;

impl AbacPolicy for DefaultAbacPolicy {
    fn evaluate(&self, context: &AbacContext) -> AuthorizationDecision {
        let subject_roles = AbacContext::find_attribute(&context.subject_attributes, "role");
        let resource_classification =
            AbacContext::find_attribute(&context.resource_attributes, "classification");
        let action_type = AbacContext::find_attribute(&context.action_attributes, "type");

        // 规则 1：系统管理员放行。
        if subject_roles == Some("SYSTEM_ADMIN") {
            return AuthorizationDecision::Allowed {
                reason: "系统管理员总是放行".to_string(),
            };
        }

        // 规则 2：审计员只允许只读。
        if subject_roles == Some("AUDITOR") && action_type != Some("read") {
            return AuthorizationDecision::Denied {
                reason: "审计员只允许只读操作".to_string(),
            };
        }

        // 规则 3：受限资源只有特定角色可访问。
        if resource_classification == Some("RESTRICTED") {
            match subject_roles {
                Some("PROJECT_OWNER") | Some("SYSTEM_ADMIN") => {
                    return AuthorizationDecision::Allowed {
                        reason: "受限资源由项目所有者或系统管理员放行".to_string(),
                    };
                }
                _ => {
                    return AuthorizationDecision::Denied {
                        reason: "受限资源需要 PROJECT_OWNER 或 SYSTEM_ADMIN 角色".to_string(),
                    };
                }
            }
        }

        // 规则 4：默认放行（RBAC 层做主要判定）。
        AuthorizationDecision::Allowed {
            reason: "默认放行（由 RBAC 层做主要权限判定）".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn system_admin_always_allowed() {
        let policy = DefaultAbacPolicy;
        let ctx = AbacContext::new()
            .with_subject("role", "SYSTEM_ADMIN")
            .with_resource("classification", "RESTRICTED")
            .with_action("type", "delete");
        assert!(policy.evaluate(&ctx).is_allowed());
    }

    #[test]
    fn auditor_is_read_only() {
        let policy = DefaultAbacPolicy;
        let read_ctx = AbacContext::new()
            .with_subject("role", "AUDITOR")
            .with_action("type", "read");
        assert!(policy.evaluate(&read_ctx).is_allowed());

        let write_ctx = AbacContext::new()
            .with_subject("role", "AUDITOR")
            .with_action("type", "write");
        assert!(!policy.evaluate(&write_ctx).is_allowed());
    }

    #[test]
    fn restricted_resource_requires_elevated_role() {
        let policy = DefaultAbacPolicy;
        let ctx = AbacContext::new()
            .with_subject("role", "PROJECT_VIEWER")
            .with_resource("classification", "RESTRICTED");
        assert!(!policy.evaluate(&ctx).is_allowed());

        let owner_ctx = AbacContext::new()
            .with_subject("role", "PROJECT_OWNER")
            .with_resource("classification", "RESTRICTED");
        assert!(policy.evaluate(&owner_ctx).is_allowed());
    }
}
