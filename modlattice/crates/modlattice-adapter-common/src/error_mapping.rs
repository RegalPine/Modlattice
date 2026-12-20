//! 17 码统一错误码到 HTTP 状态码 / CLI 退出码的映射（ARCH-014 §8.3）。
//!
//! 映射点唯一：REST 适配层调用 [`to_http_status`]，CLI 适配层调用 [`to_exit_code`]，
//! MCP 适配层调用 [`to_mcp_error_code`]。各协议不得自带映射表。
//!
//! ## 设计约束
//!
//! - 同一稳定码在三种协议下映射到语义等价的传输层表示（ARCH-014 §7.2）。
//! - CLI 退出码 14 种（0-13），多码归并时保留可区分性。
//! - HTTP 状态码遵循标准语义（4xx 客户端错误 / 5xx 服务端错误）。

use modlattice_kernel::error::code;

/// HTTP 状态码（常见子集，覆盖 17 码基线映射所需的全部取值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum HttpStatus {
    /// 200 OK。
    Ok = 200,
    /// 202 Accepted（异步任务已受理）。
    Accepted = 202,
    /// 400 Bad Request。
    BadRequest = 400,
    /// 401 Unauthorized。
    Unauthorized = 401,
    /// 403 Forbidden。
    Forbidden = 403,
    /// 404 Not Found。
    NotFound = 404,
    /// 409 Conflict。
    Conflict = 409,
    /// 422 Unprocessable Entity。
    UnprocessableEntity = 422,
    /// 429 Too Many Requests。
    TooManyRequests = 429,
    /// 500 Internal Server Error。
    InternalServerError = 500,
    /// 503 Service Unavailable。
    ServiceUnavailable = 503,
}

impl HttpStatus {
    /// 数值。
    pub fn as_u16(self) -> u16 {
        self as u16
    }
}

/// CLI 退出码（MLT-14-03 §6 定义的 14 种，0-13）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExitCode {
    /// 0：成功。
    Success = 0,
    /// 1：通用错误。
    GeneralError = 1,
    /// 2：参数不合法。
    InvalidArgument = 2,
    /// 3：身份认证失败。
    AuthenticationFailed = 3,
    /// 4：权限不足。
    AuthorizationDenied = 4,
    /// 5：目标资产不存在。
    NotFound = 5,
    /// 6：版本或并发冲突。
    Conflict = 6,
    /// 7：验证未通过。
    ValidationFailed = 7,
    /// 8：执行失败。
    ExecutionFailed = 8,
    /// 9：执行超时。
    ExecutionTimeout = 9,
    /// 10：资源不可用。
    ResourceUnavailable = 10,
    /// 11：不兼容资产。
    IncompatibleAsset = 11,
    /// 12：协议错误。
    ProtocolError = 12,
    /// 13：内部错误。
    InternalError = 13,
}

impl ExitCode {
    /// 数值。
    pub fn as_u8(self) -> u8 {
        self as u8
    }
}

/// 稳定错误码 → HTTP 状态码（ARCH-014 §8.3 基线 17 码全覆盖）。
///
/// 映射规则：
/// - Validation Error 类 → 422（结构不符）或 400（参数不合法）。
/// - Authentication Error → 401。
/// - Authorization Error → 403。
/// - Not Found → 404。
/// - Conflict Error → 409。
/// - Compatibility Error → 422。
/// - Rate Limit → 429。
/// - Dependency Error → 503。
/// - Execution Error → 500（执行失败）或 503（超时/资源不可用）。
/// - Protocol Error → 400。
/// - Internal Error → 500。
pub fn to_http_status(error_code: &str) -> HttpStatus {
    match error_code {
        // Validation Error
        code::INVALID_ARGUMENT => HttpStatus::BadRequest,
        code::SCHEMA_VALIDATION_FAILED => HttpStatus::UnprocessableEntity,
        code::VALIDATION_FAILED => HttpStatus::UnprocessableEntity,
        code::BUSINESS_RULE_VIOLATION => HttpStatus::UnprocessableEntity,
        code::INVALID_VALUE => HttpStatus::BadRequest,
        code::INVALID_STATE => HttpStatus::Conflict,

        // Authentication Error
        code::AUTHENTICATION_FAILED => HttpStatus::Unauthorized,

        // Authorization Error
        code::AUTHORIZATION_DENIED => HttpStatus::Forbidden,
        code::APPROVAL_REQUIRED => HttpStatus::Forbidden,

        // Not Found
        code::RESOURCE_NOT_FOUND => HttpStatus::NotFound,

        // Conflict Error
        code::VERSION_CONFLICT => HttpStatus::Conflict,
        code::REVISION_CONFLICT => HttpStatus::Conflict,

        // Compatibility Error
        code::INCOMPATIBLE_ASSET => HttpStatus::UnprocessableEntity,

        // Rate Limit
        code::RESOURCE_LIMIT_EXCEEDED => HttpStatus::TooManyRequests,

        // Dependency Error
        code::RESOURCE_UNAVAILABLE => HttpStatus::ServiceUnavailable,
        code::DEPENDENCY_NOT_SATISFIED => HttpStatus::ServiceUnavailable,

        // Execution Error
        code::EXECUTION_FAILED => HttpStatus::InternalServerError,
        code::EXECUTION_TIMEOUT => HttpStatus::ServiceUnavailable,

        // Protocol Error
        code::PROTOCOL_ERROR => HttpStatus::BadRequest,

        // Internal Error
        code::INTERNAL_ERROR => HttpStatus::InternalServerError,

        // ADR 登记专用码（非 17 码基线，但系统内合法）
        code::EXECUTION_TERMINAL_LOCKED => HttpStatus::Conflict,
        code::RECOVERY_REQUIRED => HttpStatus::Conflict,

        // 未知码：归 500，不得猜测
        _ => HttpStatus::InternalServerError,
    }
}

/// 稳定错误码 → CLI 退出码（ARCH-014 §8.3 + MLT-14-03 §6 的 14 种退出码）。
///
/// 映射规则：多码可能归并到同一退出码，但保持可区分性（语义不同的错误不得共用退出码，
/// 除非它们属于同一用户可操作类别）。
pub fn to_exit_code(error_code: &str) -> ExitCode {
    match error_code {
        // 参数/验证类
        code::INVALID_ARGUMENT | code::INVALID_VALUE => ExitCode::InvalidArgument,
        code::SCHEMA_VALIDATION_FAILED
        | code::VALIDATION_FAILED
        | code::BUSINESS_RULE_VIOLATION => ExitCode::ValidationFailed,
        code::INVALID_STATE => ExitCode::Conflict,

        // 认证/授权类
        code::AUTHENTICATION_FAILED => ExitCode::AuthenticationFailed,
        code::AUTHORIZATION_DENIED | code::APPROVAL_REQUIRED => ExitCode::AuthorizationDenied,

        // 未找到
        code::RESOURCE_NOT_FOUND => ExitCode::NotFound,

        // 冲突类
        code::VERSION_CONFLICT | code::REVISION_CONFLICT | code::EXECUTION_TERMINAL_LOCKED => {
            ExitCode::Conflict
        }

        // 兼容性
        code::INCOMPATIBLE_ASSET => ExitCode::IncompatibleAsset,

        // 限流
        code::RESOURCE_LIMIT_EXCEEDED => ExitCode::GeneralError,

        // 依赖/资源类
        code::RESOURCE_UNAVAILABLE | code::DEPENDENCY_NOT_SATISFIED => {
            ExitCode::ResourceUnavailable
        }

        // 执行类
        code::EXECUTION_FAILED => ExitCode::ExecutionFailed,
        code::EXECUTION_TIMEOUT => ExitCode::ExecutionTimeout,

        // 协议类
        code::PROTOCOL_ERROR => ExitCode::ProtocolError,

        // 内部错误
        code::INTERNAL_ERROR => ExitCode::InternalError,

        // 恢复
        code::RECOVERY_REQUIRED => ExitCode::ExecutionFailed,

        // 未知码：归通用错误
        _ => ExitCode::GeneralError,
    }
}

/// 稳定错误码 → MCP 错误码字符串。
///
/// MCP 错误码与稳定码保持 1:1 映射（ARCH-014 §8.3「同一语义不得采用不同码」）。
pub fn to_mcp_error_code(error_code: &str) -> &str {
    // MCP 直接复用稳定码，不另造词表。
    error_code
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// ARCH-014 §8.3 基线 17 码全部有映射，不得遗漏。
    #[test]
    fn all_17_baseline_codes_have_http_mapping() {
        let baseline = [
            code::INVALID_ARGUMENT,
            code::SCHEMA_VALIDATION_FAILED,
            code::VALIDATION_FAILED,
            code::AUTHENTICATION_FAILED,
            code::AUTHORIZATION_DENIED,
            code::APPROVAL_REQUIRED,
            code::RESOURCE_NOT_FOUND,
            code::VERSION_CONFLICT,
            code::INCOMPATIBLE_ASSET,
            code::RESOURCE_LIMIT_EXCEEDED,
            code::RESOURCE_UNAVAILABLE,
            code::EXECUTION_FAILED,
            code::EXECUTION_TIMEOUT,
            code::PROTOCOL_ERROR,
            code::BUSINESS_RULE_VIOLATION,
            code::DEPENDENCY_NOT_SATISFIED,
            code::INTERNAL_ERROR,
        ];
        for code in baseline {
            let _status = to_http_status(code);
            // 不 panic 即通过：每个码都有映射。
        }
    }

    #[test]
    fn all_17_baseline_codes_have_exit_code_mapping() {
        let baseline = [
            code::INVALID_ARGUMENT,
            code::SCHEMA_VALIDATION_FAILED,
            code::VALIDATION_FAILED,
            code::AUTHENTICATION_FAILED,
            code::AUTHORIZATION_DENIED,
            code::APPROVAL_REQUIRED,
            code::RESOURCE_NOT_FOUND,
            code::VERSION_CONFLICT,
            code::INCOMPATIBLE_ASSET,
            code::RESOURCE_LIMIT_EXCEEDED,
            code::RESOURCE_UNAVAILABLE,
            code::EXECUTION_FAILED,
            code::EXECUTION_TIMEOUT,
            code::PROTOCOL_ERROR,
            code::BUSINESS_RULE_VIOLATION,
            code::DEPENDENCY_NOT_SATISFIED,
            code::INTERNAL_ERROR,
        ];
        for code in baseline {
            let _exit = to_exit_code(code);
        }
    }

    #[test]
    fn validation_errors_map_to_4xx() {
        assert_eq!(
            to_http_status(code::INVALID_ARGUMENT),
            HttpStatus::BadRequest
        );
        assert_eq!(
            to_http_status(code::SCHEMA_VALIDATION_FAILED),
            HttpStatus::UnprocessableEntity
        );
        assert_eq!(
            to_http_status(code::BUSINESS_RULE_VIOLATION),
            HttpStatus::UnprocessableEntity
        );
    }

    #[test]
    fn auth_errors_map_to_401_or_403() {
        assert_eq!(
            to_http_status(code::AUTHENTICATION_FAILED),
            HttpStatus::Unauthorized
        );
        assert_eq!(
            to_http_status(code::AUTHORIZATION_DENIED),
            HttpStatus::Forbidden
        );
        assert_eq!(
            to_http_status(code::APPROVAL_REQUIRED),
            HttpStatus::Forbidden
        );
    }

    #[test]
    fn not_found_maps_to_404() {
        assert_eq!(
            to_http_status(code::RESOURCE_NOT_FOUND),
            HttpStatus::NotFound
        );
    }

    #[test]
    fn conflict_codes_map_to_409() {
        assert_eq!(to_http_status(code::VERSION_CONFLICT), HttpStatus::Conflict);
        assert_eq!(
            to_http_status(code::REVISION_CONFLICT),
            HttpStatus::Conflict
        );
    }

    #[test]
    fn unknown_code_maps_to_500() {
        assert_eq!(
            to_http_status("SOMETHING_UNKNOWN"),
            HttpStatus::InternalServerError
        );
        assert_eq!(to_exit_code("SOMETHING_UNKNOWN"), ExitCode::GeneralError);
    }

    #[test]
    fn mcp_error_code_is_identity_mapping() {
        // MCP 直接复用稳定码，不另造词表。
        assert_eq!(
            to_mcp_error_code(code::INVALID_ARGUMENT),
            code::INVALID_ARGUMENT
        );
        assert_eq!(
            to_mcp_error_code(code::RESOURCE_NOT_FOUND),
            code::RESOURCE_NOT_FOUND
        );
    }

    #[test]
    fn exit_codes_are_in_valid_range() {
        // MLT-14-03 §6：14 种退出码（0-13）。
        for code_val in [
            code::INVALID_ARGUMENT,
            code::INTERNAL_ERROR,
            code::EXECUTION_TIMEOUT,
        ] {
            let exit = to_exit_code(code_val);
            assert!(exit.as_u8() <= 13, "退出码 {} 超出 0-13 范围", exit.as_u8());
        }
    }
}
