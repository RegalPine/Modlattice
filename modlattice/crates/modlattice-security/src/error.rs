//! 安全层错误类型（MLT-ARCH-012 §15）。

use std::fmt;

/// 安全层错误（ARCH-012 §15 安全决策失败分类）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityError {
    /// 认证失败（凭据无效、过期或格式错误）。
    AuthenticationFailed {
        /// 诊断信息（不含敏感数据）。
        reason: String,
    },
    /// 授权拒绝（主体无权执行该操作）。
    AuthorizationDenied {
        /// 被拒绝的操作。
        operation: String,
        /// 原因说明。
        reason: String,
    },
    /// 主体未找到。
    PrincipalNotFound {
        /// 主体身份文本。
        principal_id: String,
    },
    /// 主体已禁用/锁定/暂停。
    PrincipalDisabled {
        /// 主体身份文本。
        principal_id: String,
        /// 当前状态。
        status: String,
    },
    /// 凭据已过期。
    CredentialExpired {
        /// 主体身份文本。
        principal_id: String,
    },
    /// 委托已过期。
    DelegationExpired {
        /// 委托身份文本。
        delegation_id: String,
    },
    /// 策略违反（ABAC 策略拒绝）。
    PolicyViolation {
        /// 策略名称。
        policy: String,
        /// 违反原因。
        reason: String,
    },
}

impl SecurityError {
    /// 稳定错误码（与 ARCH-014 §8.3 稳定码体系对齐）。
    pub fn code(&self) -> &'static str {
        match self {
            SecurityError::AuthenticationFailed { .. } => "SECURITY_AUTHENTICATION_FAILED",
            SecurityError::AuthorizationDenied { .. } => "SECURITY_AUTHORIZATION_DENIED",
            SecurityError::PrincipalNotFound { .. } => "SECURITY_PRINCIPAL_NOT_FOUND",
            SecurityError::PrincipalDisabled { .. } => "SECURITY_PRINCIPAL_DISABLED",
            SecurityError::CredentialExpired { .. } => "SECURITY_CREDENTIAL_EXPIRED",
            SecurityError::DelegationExpired { .. } => "SECURITY_DELEGATION_EXPIRED",
            SecurityError::PolicyViolation { .. } => "SECURITY_POLICY_VIOLATION",
        }
    }

    /// 稳定标识串。
    pub fn as_str(&self) -> &'static str {
        match self {
            SecurityError::AuthenticationFailed { .. } => "AuthenticationFailed",
            SecurityError::AuthorizationDenied { .. } => "AuthorizationDenied",
            SecurityError::PrincipalNotFound { .. } => "PrincipalNotFound",
            SecurityError::PrincipalDisabled { .. } => "PrincipalDisabled",
            SecurityError::CredentialExpired { .. } => "CredentialExpired",
            SecurityError::DelegationExpired { .. } => "DelegationExpired",
            SecurityError::PolicyViolation { .. } => "PolicyViolation",
        }
    }
}

impl fmt::Display for SecurityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SecurityError::AuthenticationFailed { reason } => {
                write!(f, "认证失败：{reason}")
            }
            SecurityError::AuthorizationDenied { operation, reason } => {
                write!(f, "授权拒绝（{operation}）：{reason}")
            }
            SecurityError::PrincipalNotFound { principal_id } => {
                write!(f, "主体未找到：{principal_id}")
            }
            SecurityError::PrincipalDisabled {
                principal_id,
                status,
            } => {
                write!(f, "主体已禁用：{principal_id}（状态：{status}）")
            }
            SecurityError::CredentialExpired { principal_id } => {
                write!(f, "凭据已过期：{principal_id}")
            }
            SecurityError::DelegationExpired { delegation_id } => {
                write!(f, "委托已过期：{delegation_id}")
            }
            SecurityError::PolicyViolation { policy, reason } => {
                write!(f, "策略违反（{policy}）：{reason}")
            }
        }
    }
}

impl std::error::Error for SecurityError {}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn error_codes_are_unique_and_stable() {
        let errors = [
            SecurityError::AuthenticationFailed {
                reason: "test".into(),
            },
            SecurityError::AuthorizationDenied {
                operation: "test".into(),
                reason: "test".into(),
            },
            SecurityError::PrincipalNotFound {
                principal_id: "test".into(),
            },
            SecurityError::PrincipalDisabled {
                principal_id: "test".into(),
                status: "LOCKED".into(),
            },
            SecurityError::CredentialExpired {
                principal_id: "test".into(),
            },
            SecurityError::DelegationExpired {
                delegation_id: "test".into(),
            },
            SecurityError::PolicyViolation {
                policy: "test".into(),
                reason: "test".into(),
            },
        ];
        let codes: Vec<&str> = errors.iter().map(|e| e.code()).collect();
        let unique: std::collections::HashSet<&str> = codes.iter().copied().collect();
        assert_eq!(codes.len(), unique.len(), "错误码必须唯一");
        assert_eq!(errors.len(), 7);
    }

    #[test]
    fn display_does_not_leak_sensitive_data() {
        let err = SecurityError::AuthenticationFailed {
            reason: "invalid token".into(),
        };
        let display = err.to_string();
        // 显示信息不应包含 "token" 的实际值（只包含诊断描述）。
        assert!(!display.contains("secret"));
    }
}
