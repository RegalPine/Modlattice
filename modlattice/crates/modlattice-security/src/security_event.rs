//! 安全事件（MLT-ARCH-012 §13.4）。
//!
//! 九种安全事件类型，四级严重度。

use modlattice_kernel::{PrincipalId, Timestamp};
use serde::{Deserialize, Serialize};

/// 安全事件类型（ARCH-012 §13.4 九种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SecurityEventType {
    /// 认证失败。
    AuthenticationFailure,
    /// 授权违反。
    AuthorizationViolation,
    /// 委托滥用。
    DelegationAbuse,
    /// 凭据泄露。
    CredentialLeak,
    /// 异常访问模式。
    AnomalousAccess,
    /// 策略违反。
    PolicyViolation,
    /// 数据泄露。
    DataBreach,
    /// 完整性违反。
    IntegrityViolation,
    /// 其他安全事件。
    Other,
}

impl SecurityEventType {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            SecurityEventType::AuthenticationFailure => "AUTHENTICATION_FAILURE",
            SecurityEventType::AuthorizationViolation => "AUTHORIZATION_VIOLATION",
            SecurityEventType::DelegationAbuse => "DELEGATION_ABUSE",
            SecurityEventType::CredentialLeak => "CREDENTIAL_LEAK",
            SecurityEventType::AnomalousAccess => "ANOMALOUS_ACCESS",
            SecurityEventType::PolicyViolation => "POLICY_VIOLATION",
            SecurityEventType::DataBreach => "DATA_BREACH",
            SecurityEventType::IntegrityViolation => "INTEGRITY_VIOLATION",
            SecurityEventType::Other => "OTHER",
        }
    }

    /// 词表（9 种）。
    pub const ALL: [SecurityEventType; 9] = [
        SecurityEventType::AuthenticationFailure,
        SecurityEventType::AuthorizationViolation,
        SecurityEventType::DelegationAbuse,
        SecurityEventType::CredentialLeak,
        SecurityEventType::AnomalousAccess,
        SecurityEventType::PolicyViolation,
        SecurityEventType::DataBreach,
        SecurityEventType::IntegrityViolation,
        SecurityEventType::Other,
    ];
}

/// 安全事件严重度（四级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SecurityEventSeverity {
    /// S1：信息。
    S1,
    /// S2：警告。
    S2,
    /// S3：严重。
    S3,
    /// S4：紧急。
    S4,
}

impl SecurityEventSeverity {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            SecurityEventSeverity::S1 => "S1",
            SecurityEventSeverity::S2 => "S2",
            SecurityEventSeverity::S3 => "S3",
            SecurityEventSeverity::S4 => "S4",
        }
    }

    /// 词表（4 种）。
    pub const ALL: [SecurityEventSeverity; 4] = [
        SecurityEventSeverity::S1,
        SecurityEventSeverity::S2,
        SecurityEventSeverity::S3,
        SecurityEventSeverity::S4,
    ];
}

/// 安全事件（ARCH-012 §13.4）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityEvent {
    /// 事件身份。
    pub event_id: String,
    /// 事件类型。
    pub event_type: SecurityEventType,
    /// 严重度。
    pub severity: SecurityEventSeverity,
    /// 事件时间。
    pub timestamp: Timestamp,
    /// 关联主体（可空）。
    pub principal_id: Option<PrincipalId>,
    /// 描述。
    pub description: String,
    /// 来源 IP。
    pub source_ip: Option<String>,
    /// 关联审计事件。
    pub audit_event_id: Option<String>,
    /// 响应动作。
    pub response_action: Option<String>,
}

/// 安全事件处理器 trait。
pub trait SecurityEventHandler: Send + Sync {
    /// 处理安全事件。
    fn handle(&self, event: &SecurityEvent) -> Result<(), String>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn security_event_types() {
        assert_eq!(SecurityEventType::ALL.len(), 9);
    }

    #[test]
    fn severity_levels() {
        assert_eq!(SecurityEventSeverity::ALL.len(), 4);
    }

    #[test]
    fn security_event_is_constructable() {
        let event = SecurityEvent {
            event_id: "sec-1".to_string(),
            event_type: SecurityEventType::AuthenticationFailure,
            severity: SecurityEventSeverity::S2,
            timestamp: Timestamp::now_utc(),
            principal_id: Some(PrincipalId::generate()),
            description: "multiple failed login attempts".to_string(),
            source_ip: Some("192.168.1.1".to_string()),
            audit_event_id: None,
            response_action: Some("suspend_principal".to_string()),
        };
        assert_eq!(event.severity, SecurityEventSeverity::S2);
    }
}
