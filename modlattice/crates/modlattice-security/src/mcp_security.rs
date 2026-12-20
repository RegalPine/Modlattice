//! MCP 安全（MLT-ARCH-012 §8）。
//!
//! MCP 客户端身份、工具安全元数据、请求参数治理。

use serde::{Deserialize, Serialize};

use crate::principal::AuthenticationMethod;

/// MCP 客户端身份（ARCH-012 §8.1）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpClientIdentity {
    /// 客户端身份。
    pub client_id: String,
    /// 来源标识。
    pub source: String,
    /// 认证方式。
    pub authentication_method: AuthenticationMethod,
    /// 授权范围。
    pub authorization_scope: Vec<String>,
    /// 关联的主体身份。
    pub associated_principal: String,
}

/// 工具安全元数据（ARCH-012 §8.2）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolSecurityMetadata {
    /// 工具身份。
    pub tool_id: String,
    /// 能力身份。
    pub capability_id: String,
    /// 输入 Schema（JSON Schema 文本）。
    pub input_schema: String,
    /// 输出 Schema。
    pub output_schema: String,
    /// 所需权限。
    pub required_permission: String,
    /// 风险等级。
    pub risk_level: String,
    /// 副作用类型。
    pub side_effect: String,
    /// 执行限制（每秒最大调用数）。
    pub execution_limit: Option<u32>,
}

/// MCP 请求验证器（ARCH-012 §8.5 请求参数治理）。
pub struct McpRequestValidator {
    /// 最大输入长度（字节）。
    pub max_input_length: usize,
    /// 最大嵌套深度。
    pub max_depth: usize,
    /// 敏感字段名（不得出现在日志中）。
    pub sensitive_fields: Vec<String>,
}

impl McpRequestValidator {
    /// 默认配置。
    pub fn new() -> Self {
        Self {
            max_input_length: 1_048_576, // 1 MiB
            max_depth: 32,
            sensitive_fields: vec![
                "password".to_string(),
                "secret".to_string(),
                "token".to_string(),
                "api_key".to_string(),
                "credential".to_string(),
            ],
        }
    }

    /// 验证输入长度。
    pub fn validate_length(&self, input: &str) -> Result<(), String> {
        if input.len() > self.max_input_length {
            return Err(format!(
                "输入长度 {} 超过限制 {}",
                input.len(),
                self.max_input_length
            ));
        }
        Ok(())
    }

    /// 检查字段是否为敏感字段。
    pub fn is_sensitive_field(&self, field_name: &str) -> bool {
        let lower = field_name.to_lowercase();
        self.sensitive_fields.iter().any(|s| lower.contains(s))
    }

    /// 过滤敏感字段值（替换为 `[REDACTED]`）。
    pub fn redact_sensitive(&self, field_name: &str, value: &str) -> String {
        if self.is_sensitive_field(field_name) {
            "[REDACTED]".to_string()
        } else {
            value.to_string()
        }
    }
}

impl Default for McpRequestValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn validator_rejects_oversized_input() {
        let validator = McpRequestValidator {
            max_input_length: 10,
            ..McpRequestValidator::new()
        };
        assert!(validator.validate_length("short").is_ok());
        assert!(
            validator
                .validate_length("this is way too long input")
                .is_err()
        );
    }

    #[test]
    fn sensitive_fields_are_detected() {
        let validator = McpRequestValidator::new();
        assert!(validator.is_sensitive_field("password"));
        assert!(validator.is_sensitive_field("user_password_hash"));
        assert!(validator.is_sensitive_field("api_key"));
        assert!(!validator.is_sensitive_field("username"));
        assert!(!validator.is_sensitive_field("model_name"));
    }

    #[test]
    fn sensitive_values_are_redacted() {
        let validator = McpRequestValidator::new();
        assert_eq!(
            validator.redact_sensitive("password", "secret123"),
            "[REDACTED]"
        );
        assert_eq!(validator.redact_sensitive("username", "alice"), "alice");
    }
}
