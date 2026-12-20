//! 统一错误响应结构（ARCH-014 §8.2）。
//!
//! 三契约共享的错误响应负载：各协议适配器将 [`ErrorResponse`] 序列化为各自的外层格式
//! （REST → JSON body、CLI → stderr JSON/human、MCP → error response），但核心字段
//! 保持一致。
//!
//! ## 字段约束
//!
//! - `error_code`：稳定码（`modlattice-kernel::error::code`），不得自带字面量。
//! - `message`：人类可读说明，不得暴露密钥、内部路径或敏感运行信息（ARCH-014 §8.3）。
//! - `context`：可定位上下文（字段路径、判定名），不含输入值。
//! - `details`：扩展诊断信息，仅在非生产模式下填充。

use serde::{Deserialize, Serialize};

/// 统一错误响应（ARCH-014 §8.2 核心字段）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorResponse {
    /// 稳定错误码（`modlattice-kernel::error::code` 常量）。
    pub error_code: String,
    /// 人类可读说明。
    pub message: String,
    /// 可定位上下文（字段路径、判定名）。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(default)]
    pub context: Vec<String>,
    /// 扩展诊断信息（可选）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub details: Option<serde_json::Value>,
    /// 关联执行 ID（可选）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub execution_id: Option<String>,
    /// 关联关联 ID（可选）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub correlation_id: Option<String>,
    /// 是否可重试（提示性，非结论）。
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[serde(default)]
    pub retryable: bool,
}

impl ErrorResponse {
    /// 从 `CapabilityError` 构造统一错误响应。
    ///
    /// 敏感输入不进入 `context`（`CapabilityError` 结构上只携带字段路径，不携带值）。
    pub fn from_capability_error(error: &modlattice_capability::CapabilityError) -> Self {
        Self {
            error_code: error.error_code(),
            message: error.message().to_string(),
            context: error.details().to_vec(),
            details: None,
            execution_id: error.execution_id().map(|id| id.to_string()),
            correlation_id: error.correlation_id().map(|id| id.to_string()),
            retryable: error.retryable(),
        }
    }

    /// 从 `DomainError` 构造统一错误响应。
    pub fn from_domain_error(error: &modlattice_kernel::DomainError) -> Self {
        let context = error
            .path
            .as_ref()
            .map_or_else(Vec::new, |p| vec![p.clone()]);
        Self {
            error_code: error.code.to_string(),
            message: error.message.clone(),
            context,
            details: None,
            execution_id: None,
            correlation_id: None,
            retryable: false,
        }
    }

    /// 添加扩展诊断信息。
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }
}

/// 统一成功响应包络（ARCH-014 §8.2 核心字段）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuccessResponse {
    /// 关联执行 ID。
    pub execution_id: String,
    /// 执行状态（ARCH-014 §8.1 十一态之一）。
    pub status: String,
    /// 能力 ID。
    pub capability_id: String,
    /// 业务结果负载。
    pub result: serde_json::Value,
    /// 关联关联 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub correlation_id: Option<String>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{DomainError, ErrorCategory, code};

    #[test]
    fn error_response_from_domain_error_preserves_code_and_message() {
        let domain = DomainError::new(
            ErrorCategory::Validation,
            code::SCHEMA_VALIDATION_FAILED,
            "缺少必填字段",
        )
        .with_path("/input/name".to_string());

        let response = ErrorResponse::from_domain_error(&domain);
        assert_eq!(response.error_code, code::SCHEMA_VALIDATION_FAILED);
        assert_eq!(response.message, "缺少必填字段");
        assert_eq!(response.context, vec!["/input/name".to_string()]);
        assert!(response.details.is_none());
        assert!(response.execution_id.is_none());
        assert!(!response.retryable);
    }

    #[test]
    fn error_response_from_capability_error_preserves_all_fields() {
        use modlattice_capability::{CapabilityError, CapabilityErrorKind};

        let cap_error = CapabilityError::new(CapabilityErrorKind::AuthorizationDenied, "权限不足")
            .with_detail("/models/secret")
            .with_retryable(false);

        let response = ErrorResponse::from_capability_error(&cap_error);
        assert_eq!(response.error_code, code::AUTHORIZATION_DENIED);
        assert_eq!(response.message, "权限不足");
        assert_eq!(response.context, vec!["/models/secret".to_string()]);
        assert!(!response.retryable);
    }

    #[test]
    fn error_response_serialization_skips_empty_fields() {
        let response = ErrorResponse {
            error_code: code::INTERNAL_ERROR.to_string(),
            message: "未预期错误".to_string(),
            context: vec![],
            details: None,
            execution_id: None,
            correlation_id: None,
            retryable: false,
        };

        let json = serde_json::to_string(&response).unwrap();
        // context 为空数组时跳过。
        assert!(!json.contains("context"));
        // details 为 None 时跳过。
        assert!(!json.contains("details"));
        // retryable 为 false 时跳过。
        assert!(!json.contains("retryable"));
        // 核心字段必须存在。
        assert!(json.contains("error_code"));
        assert!(json.contains("message"));
    }

    #[test]
    fn success_response_contains_required_fields() {
        let response = SuccessResponse {
            execution_id: "exec-001".to_string(),
            status: "SUCCEEDED".to_string(),
            capability_id: "CAP-VAL-04".to_string(),
            result: serde_json::json!({"valid": true, "issues": []}),
            correlation_id: Some("corr-001".to_string()),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("exec-001"));
        assert!(json.contains("SUCCEEDED"));
        assert!(json.contains("CAP-VAL-04"));
    }
}
