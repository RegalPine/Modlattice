//! 风险分级执行策略（ARCH-007 §10.3）。
//!
//! [`RiskBasedAuthorizationPolicy`] 根据能力风险等级决定执行策略：
//!
//! - R0（只读）：允许执行，无需额外授权；
//! - R1（写操作）：允许执行，记录审计日志；
//! - R2（高风险）：需要显式授权记录；
//! - R3（极高风险）：默认阻断，需人工审批。

use modlattice_capability::RiskLevel;
use serde::{Deserialize, Serialize};

/// 授权决策。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthorizationDecision {
    /// 允许执行。
    Allowed,
    /// 允许但需要记录审计日志。
    AllowedWithAudit,
    /// 需要显式授权记录。
    RequiresExplicitGrant,
    /// 阻断执行，需人工审批。
    Blocked,
}

/// 基于风险等级的授权策略。
///
/// 阶段 1 实现：根据风险等级直接映射到授权决策。
/// 未来扩展：可结合调用方身份、workspace 权限等因素综合判定。
#[derive(Debug, Clone, Default)]
pub struct RiskBasedAuthorizationPolicy;

impl RiskBasedAuthorizationPolicy {
    /// 构造策略。
    pub fn new() -> Self {
        Self
    }

    /// 根据风险等级判定授权决策。
    pub fn decide(&self, risk_level: RiskLevel) -> AuthorizationDecision {
        match risk_level {
            RiskLevel::R0 => AuthorizationDecision::Allowed,
            RiskLevel::R1 => AuthorizationDecision::AllowedWithAudit,
            RiskLevel::R2 => AuthorizationDecision::RequiresExplicitGrant,
            RiskLevel::R3 => AuthorizationDecision::Blocked,
        }
    }

    /// 检查是否允许执行（R0/R1 允许，R2/R3 阻断）。
    pub fn is_allowed(&self, risk_level: RiskLevel) -> bool {
        matches!(
            self.decide(risk_level),
            AuthorizationDecision::Allowed | AuthorizationDecision::AllowedWithAudit
        )
    }

    /// 检查是否需要人工审批（R3 需要）。
    pub fn requires_approval(&self, risk_level: RiskLevel) -> bool {
        matches!(self.decide(risk_level), AuthorizationDecision::Blocked)
    }
}

/// 授权检查请求。
#[derive(Debug, Clone)]
pub struct AuthorizationRequest {
    /// 能力 ID。
    pub capability_id: String,
    /// 风险等级。
    pub risk_level: RiskLevel,
    /// 主体身份。
    pub actor_id: String,
    /// Workspace 边界。
    pub workspace_id: String,
}

/// 授权检查结果。
#[derive(Debug, Clone)]
pub struct AuthorizationResult {
    /// 决策。
    pub decision: AuthorizationDecision,
    /// 阻断原因（决策为 Blocked 时必填）。
    pub reason: Option<String>,
}

impl AuthorizationResult {
    /// 允许执行。
    pub fn allowed(decision: AuthorizationDecision) -> Self {
        Self {
            decision,
            reason: None,
        }
    }

    /// 阻断执行。
    pub fn blocked(reason: impl Into<String>) -> Self {
        Self {
            decision: AuthorizationDecision::Blocked,
            reason: Some(reason.into()),
        }
    }

    /// 是否允许。
    pub fn is_allowed(&self) -> bool {
        matches!(
            self.decision,
            AuthorizationDecision::Allowed | AuthorizationDecision::AllowedWithAudit
        )
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn r0_is_allowed_without_audit() {
        let policy = RiskBasedAuthorizationPolicy::new();
        assert_eq!(policy.decide(RiskLevel::R0), AuthorizationDecision::Allowed);
        assert!(policy.is_allowed(RiskLevel::R0));
        assert!(!policy.requires_approval(RiskLevel::R0));
    }

    #[test]
    fn r1_is_allowed_with_audit() {
        let policy = RiskBasedAuthorizationPolicy::new();
        assert_eq!(
            policy.decide(RiskLevel::R1),
            AuthorizationDecision::AllowedWithAudit
        );
        assert!(policy.is_allowed(RiskLevel::R1));
        assert!(!policy.requires_approval(RiskLevel::R1));
    }

    #[test]
    fn r2_requires_explicit_grant() {
        let policy = RiskBasedAuthorizationPolicy::new();
        assert_eq!(
            policy.decide(RiskLevel::R2),
            AuthorizationDecision::RequiresExplicitGrant
        );
        assert!(!policy.is_allowed(RiskLevel::R2));
        assert!(!policy.requires_approval(RiskLevel::R2));
    }

    #[test]
    fn r3_is_blocked() {
        let policy = RiskBasedAuthorizationPolicy::new();
        assert_eq!(policy.decide(RiskLevel::R3), AuthorizationDecision::Blocked);
        assert!(!policy.is_allowed(RiskLevel::R3));
        assert!(policy.requires_approval(RiskLevel::R3));
    }

    #[test]
    fn authorization_result_allowed_has_no_reason() {
        let result = AuthorizationResult::allowed(AuthorizationDecision::Allowed);
        assert!(result.is_allowed());
        assert!(result.reason.is_none());
    }

    #[test]
    fn authorization_result_blocked_has_reason() {
        let result = AuthorizationResult::blocked("R3 operations require approval");
        assert!(!result.is_allowed());
        assert!(result.reason.is_some());
    }

    #[test]
    fn authorization_result_allowed_with_audit_is_allowed() {
        let result = AuthorizationResult::allowed(AuthorizationDecision::AllowedWithAudit);
        assert!(result.is_allowed());
        assert!(result.reason.is_none());
    }

    #[test]
    fn authorization_result_requires_explicit_grant_is_not_allowed() {
        let result = AuthorizationResult::allowed(AuthorizationDecision::RequiresExplicitGrant);
        assert!(!result.is_allowed());
    }

    #[test]
    fn authorization_result_blocked_reason_text() {
        let result = AuthorizationResult::blocked("test reason");
        assert_eq!(result.reason.as_deref(), Some("test reason"));
        assert_eq!(result.decision, AuthorizationDecision::Blocked);
    }

    #[test]
    fn authorization_decision_is_clone_and_eq() {
        let d1 = AuthorizationDecision::Allowed;
        let d2 = d1.clone();
        assert_eq!(d1, d2);
    }

    #[test]
    fn authorization_decision_serializes() {
        let decision = AuthorizationDecision::AllowedWithAudit;
        let json = serde_json::to_value(&decision).unwrap();
        assert_eq!(json, serde_json::json!("AllowedWithAudit"));
    }
}
