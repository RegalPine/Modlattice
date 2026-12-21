//! 统一错误响应处理（ARCH-014 §8）。
//!
//! 将 `CapabilityError` / `DomainError` 转换为 axum HTTP 响应，
//! 使用 `modlattice-adapter-common::error_mapping` 的 17 码→HTTP 状态码映射。

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use modlattice_adapter_common::error_mapping::{HttpStatus, to_http_status};
use modlattice_adapter_common::error_response::ErrorResponse;
use modlattice_capability::CapabilityError;
use modlattice_kernel::error::DomainError;
use serde::Serialize;

/// REST 层统一错误类型。
///
/// 所有 controller handler 返回 `Result<T, RestError>`，
/// 由 `IntoResponse` 实现自动转换为标准错误响应。
#[derive(Debug)]
pub enum RestError {
    /// 能力层错误（来自 Capability Executor）。
    Capability(CapabilityError),
    /// 领域层错误（来自 Domain）。
    Domain(DomainError),
    /// 请求体反序列化失败。
    BadRequest(String),
    /// 路径参数解析失败。
    PathParameterError(String),
    /// 内部错误（不应暴露给客户端的细节）。
    Internal(String),
}

impl RestError {
    /// 从 `CapabilityError` 构造。
    #[must_use]
    pub fn from_capability(err: CapabilityError) -> Self {
        Self::Capability(err)
    }

    /// 从 `DomainError` 构造。
    #[must_use]
    pub fn from_domain(err: DomainError) -> Self {
        Self::Domain(err)
    }

    /// 未装配真实应用服务；沿用依赖不可用的稳定码和 503 映射。
    #[must_use]
    pub fn unavailable() -> Self {
        Self::Capability(CapabilityError::new(
            modlattice_capability::CapabilityErrorKind::DependencyUnavailable,
            "应用服务尚未接线，未受理或执行操作",
        ))
    }

    /// 400 Bad Request。
    #[must_use]
    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::BadRequest(msg.into())
    }

    /// 404 Not Found（沿用 17 码表：`CAPABILITY_NOT_FOUND` → `RESOURCE_NOT_FOUND` → 404）。
    ///
    /// 读侧端口用 `Ok(None)` 表达「库里没有」，协议层必须转成 404，
    /// 不得回 `data: null` 冒充一次成功读取（GT-010 同类纪律）。
    #[must_use]
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::Capability(CapabilityError::new(
            modlattice_capability::CapabilityErrorKind::CapabilityNotFound,
            msg,
        ))
    }

    /// 500 Internal Server Error。
    #[must_use]
    pub fn internal(msg: impl Into<String>) -> Self {
        Self::Internal(msg.into())
    }

    /// 将错误转换为 HTTP 状态码 + `ErrorResponse` JSON。
    fn to_response_parts(&self) -> (StatusCode, ErrorResponse) {
        match self {
            Self::Capability(err) => {
                let status = code_to_status(err.code());
                let body = ErrorResponse::from_capability_error(err);
                (status_to_axum(status), body)
            }
            Self::Domain(err) => {
                let (category, code) = err.to_external();
                let status = code_to_status(code);
                let body = ErrorResponse::from_domain_error(err);
                let _ = category; // 已包含在 ErrorResponse 的 error_code 中
                (status_to_axum(status), body)
            }
            Self::BadRequest(msg) => {
                let body = make_error_response(
                    modlattice_kernel::error::code::INVALID_ARGUMENT,
                    msg.clone(),
                );
                (StatusCode::BAD_REQUEST, body)
            }
            Self::PathParameterError(msg) => {
                let body = make_error_response(
                    modlattice_kernel::error::code::INVALID_ARGUMENT,
                    msg.clone(),
                );
                (StatusCode::BAD_REQUEST, body)
            }
            Self::Internal(msg) => {
                let body = make_error_response(
                    modlattice_kernel::error::code::INTERNAL_ERROR,
                    "Internal server error".to_string(),
                );
                let _ = msg; // 不暴露内部细节
                (StatusCode::INTERNAL_SERVER_ERROR, body)
            }
        }
    }
}

impl IntoResponse for RestError {
    fn into_response(self) -> Response {
        let (status, body) = self.to_response_parts();
        (status, Json(body)).into_response()
    }
}

impl From<CapabilityError> for RestError {
    fn from(err: CapabilityError) -> Self {
        Self::Capability(err)
    }
}

impl From<DomainError> for RestError {
    fn from(err: DomainError) -> Self {
        Self::Domain(err)
    }
}

impl From<modlattice_adapter_common::execution_bridge::AdmissionError> for RestError {
    /// 把中立受理错误映射为带稳定码的 HTTP 错误（复用 17 码→状态码表）。
    fn from(err: modlattice_adapter_common::execution_bridge::AdmissionError) -> Self {
        use modlattice_adapter_common::execution_bridge::AdmissionErrorKind as K;
        use modlattice_capability::CapabilityErrorKind as C;
        let kind = match err.kind {
            // 过载可重试：归依赖不可用（503），与未装配同状态码但携真实原因。
            K::Overloaded => C::DependencyUnavailable,
            K::NotFound => C::CapabilityNotFound,
            K::InvalidIdentity | K::InvalidInput => C::InvalidInput,
            K::RejectedState => C::RevisionConflict,
            K::Storage => C::InternalError,
        };
        Self::Capability(CapabilityError::new(kind, err.message))
    }
}

impl From<axum::extract::rejection::JsonRejection> for RestError {
    fn from(rejection: axum::extract::rejection::JsonRejection) -> Self {
        Self::BadRequest(rejection.body_text())
    }
}

impl From<axum::extract::rejection::QueryRejection> for RestError {
    /// 非法查询参数（如非数值 `page`）走统一 `ErrorResponse` 体（B11 剩余 §2）。
    ///
    /// axum 默认把 `Query` 拒绝直接渲染成 400 纯文本，绕过 §8 的错误契约；这里
    /// 保留拒绝原因文本（诊断价值）但换成带稳定码的 JSON 体，不放宽解析规则。
    fn from(rejection: axum::extract::rejection::QueryRejection) -> Self {
        Self::BadRequest(rejection.body_text())
    }
}

/// 把读侧端口的 `Ok(None)` 如实转成 404（带主体描述便于定位）。
pub fn require_found<T>(value: Option<T>, subject: &str) -> Result<T, RestError> {
    value.ok_or_else(|| RestError::not_found(format!("{subject} 不存在")))
}

/// 构造简单错误响应（无上下文/执行 ID）。
fn make_error_response(code: &str, message: String) -> ErrorResponse {
    ErrorResponse {
        error_code: code.to_string(),
        message,
        context: vec![],
        details: None,
        execution_id: None,
        correlation_id: None,
        retryable: false,
    }
}

/// 将稳定错误码映射到 HTTP 状态码。
fn code_to_status(code: &str) -> HttpStatus {
    to_http_status(code)
}

/// 将 `HttpStatus` 枚举转换为 axum `StatusCode`。
fn status_to_axum(status: HttpStatus) -> StatusCode {
    match status {
        HttpStatus::Ok => StatusCode::OK,
        HttpStatus::Accepted => StatusCode::ACCEPTED,
        HttpStatus::BadRequest => StatusCode::BAD_REQUEST,
        HttpStatus::Unauthorized => StatusCode::UNAUTHORIZED,
        HttpStatus::Forbidden => StatusCode::FORBIDDEN,
        HttpStatus::NotFound => StatusCode::NOT_FOUND,
        HttpStatus::Conflict => StatusCode::CONFLICT,
        HttpStatus::UnprocessableEntity => StatusCode::UNPROCESSABLE_ENTITY,
        HttpStatus::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
        HttpStatus::InternalServerError => StatusCode::INTERNAL_SERVER_ERROR,
        HttpStatus::ServiceUnavailable => StatusCode::SERVICE_UNAVAILABLE,
    }
}

/// 统一 JSON 成功响应包装。
#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    /// 响应数据。
    pub data: T,
}

impl<T: Serialize> ApiResponse<T> {
    /// 构造成功响应。
    #[must_use]
    pub fn success(data: T) -> Self {
        Self { data }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn bad_request_maps_to_400() {
        let err = RestError::bad_request("invalid input");
        let (status, body) = err.to_response_parts();
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            body.error_code,
            modlattice_kernel::error::code::INVALID_ARGUMENT
        );
    }

    /// 查询参数拒绝的契约体形状在 `routes` 的真实 HTTP 测试里验证（那里能构造
    /// `QueryRejection`）；本层只需保证 `BadRequest` 分支产稳定码。
    #[test]
    fn bad_request_keeps_reason_and_stable_code() {
        let err = RestError::bad_request("Failed to deserialize query string: page");
        let (status, body) = err.to_response_parts();
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body.message, "Failed to deserialize query string: page");
        assert!(body.execution_id.is_none(), "参数错误无执行身份可绑");
    }

    #[test]
    fn unavailable_maps_to_503_without_execution_identity() {
        let (status, body) = RestError::unavailable().to_response_parts();
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(
            body.error_code,
            modlattice_kernel::error::code::RESOURCE_UNAVAILABLE
        );
        assert!(body.execution_id.is_none());
    }

    #[test]
    fn internal_maps_to_500() {
        let err = RestError::internal("something broke");
        let (status, body) = err.to_response_parts();
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body.message, "Internal server error");
    }

    #[test]
    fn capability_error_maps_correctly() {
        let cap_err = CapabilityError::new(
            modlattice_capability::CapabilityErrorKind::InvalidInput,
            "bad field",
        );
        let err = RestError::from_capability(cap_err);
        let (status, _body) = err.to_response_parts();
        // InvalidInput → INVALID_ARGUMENT → 400
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[test]
    fn domain_error_maps_correctly() {
        let dom_err = DomainError::new(
            modlattice_kernel::error::ErrorCategory::NotFound,
            modlattice_kernel::error::code::RESOURCE_NOT_FOUND,
            "model not found".to_string(),
        );
        let err = RestError::from_domain(dom_err);
        let (status, _body) = err.to_response_parts();
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}
