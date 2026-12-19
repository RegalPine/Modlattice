//! 领域错误 → JSON-RPC 错误码唯一映射表（MLT-14-04 §8.1 / ARCH-014 §8.3）。
//!
//! 映射方向：[`ErrorCategory`]（L1 十一类） → JSON-RPC 标准码 + 领域错误码保留于 `data`。
//! 不得丢失追溯信息（ADR-006 §Decision 3，POC-05 §4.2 已验证方向）。

use modlattice_kernel::ErrorCategory;
use serde::Serialize;

/// JSON-RPC 标准错误码（MCP 协议层使用）。
///
/// 取值遵循 JSON-RPC 2.0 规范与 MCP 扩展错误码约定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
#[allow(dead_code)] // M2~M4 逐步启用：ApprovalRequired / ExecutionTimeout 等变体在安全层实现后使用。
pub enum JsonRpcErrorCode {
    /// 无效请求（参数形状不符）。
    InvalidRequest = -32600,
    /// 方法不存在。
    MethodNotFound = -32601,
    /// 无效参数（语义层校验失败）。
    InvalidParams = -32602,
    /// 内部错误（执行失败 / 依赖不可用 / 内部异常）。
    InternalError = -32603,
    /// 资源不存在（MCP 扩展码）。
    ResourceNotFound = -32002,
    /// 权限不足（MCP 扩展码）。
    AuthorizationDenied = -32001,
    /// 需要人工审批（MCP 扩展码）。
    ApprovalRequired = -32003,
    /// 版本冲突（MCP 扩展码）。
    VersionConflict = -32004,
    /// 执行超时（MCP 扩展码）。
    ExecutionTimeout = -32005,
    /// 资源不可用（MCP 扩展码）。
    ResourceUnavailable = -32006,
}

/// MCP 错误映射结果：包含 JSON-RPC 标准码、领域错误码、分类与追溯信息。
///
/// 这是 [`to_json_rpc_error`] 的返回值，供 Gateway 的 Result Mapper 直接使用。
#[derive(Debug, Clone, Serialize)]
pub struct McpErrorMapping {
    /// JSON-RPC 标准错误码。
    pub json_rpc_code: i64,
    /// 领域稳定错误码（ARCH-014 §8.3 L2 基线），保留在 `data.code` 中。
    pub domain_code: String,
    /// L1 错误分类（MLT-14-01 §9.3 十一类），保留在 `data.category` 中。
    pub domain_category: String,
    /// 人类可读错误消息。
    pub message: String,
    /// 错误路径（如适用），保留在 `data.path` 中。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// 将领域错误分类映射为 JSON-RPC 标准码（MLT-14-04 §8.1 映射表）。
///
/// **这是全 workspace 唯一的 L1 → JSON-RPC 映射点**。
/// 映射规则：
///
/// | ErrorCategory | JSON-RPC Code | 说明 |
/// |---|---|---|
/// | Validation | InvalidParams (-32602) | 输入校验失败 |
/// | NotFound | ResourceNotFound (-32002) | 资源不存在 |
/// | Conflict | VersionConflict (-32004) | 版本/并发冲突 |
/// | Authentication | AuthorizationDenied (-32001) | 身份认证失败 |
/// | Authorization | AuthorizationDenied (-32001) | 权限不足 |
/// | Execution | InternalError (-32603) | 执行失败 |
/// | Dependency | ResourceUnavailable (-32006) | 外部依赖不可用 |
/// | Internal | InternalError (-32603) | 内部异常 |
/// | Compatibility | VersionConflict (-32004) | 兼容性错误 |
/// | Protocol | InvalidRequest (-32600) | 协议不符 |
/// | RateLimit | ResourceUnavailable (-32006) | 请求频率/配额受限 |
///
/// 执行 / 依赖 / 内部三类**必须**映射为 `-32603`（INTERNAL_ERROR），不得降级为参数错误
/// （POC-05 §4.2 约束延续）。
pub fn to_json_rpc_error(
    category: ErrorCategory,
    domain_code: &str,
    message: &str,
    path: Option<&str>,
) -> McpErrorMapping {
    let json_rpc_code = match category {
        ErrorCategory::Validation => JsonRpcErrorCode::InvalidParams,
        ErrorCategory::NotFound => JsonRpcErrorCode::ResourceNotFound,
        ErrorCategory::Conflict => JsonRpcErrorCode::VersionConflict,
        ErrorCategory::Authentication => JsonRpcErrorCode::AuthorizationDenied,
        ErrorCategory::Authorization => JsonRpcErrorCode::AuthorizationDenied,
        ErrorCategory::Execution => JsonRpcErrorCode::InternalError,
        ErrorCategory::Dependency => JsonRpcErrorCode::ResourceUnavailable,
        ErrorCategory::Internal => JsonRpcErrorCode::InternalError,
        ErrorCategory::Compatibility => JsonRpcErrorCode::VersionConflict,
        ErrorCategory::Protocol => JsonRpcErrorCode::InvalidRequest,
        ErrorCategory::RateLimit => JsonRpcErrorCode::ResourceUnavailable,
    };

    McpErrorMapping {
        json_rpc_code: json_rpc_code as i64,
        domain_code: domain_code.to_string(),
        domain_category: format!("{category:?}"),
        message: message.to_string(),
        path: path.map(str::to_string),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// MLT-14-04 §8.1 映射完备性：11 类 L1 错误全部有映射（无 `_ =>` 兆底漏项风险）。
    #[test]
    fn all_eleven_l1_categories_have_mapping() {
        let categories = [
            ErrorCategory::Validation,
            ErrorCategory::NotFound,
            ErrorCategory::Conflict,
            ErrorCategory::Authentication,
            ErrorCategory::Authorization,
            ErrorCategory::Execution,
            ErrorCategory::Dependency,
            ErrorCategory::Internal,
            ErrorCategory::Compatibility,
            ErrorCategory::Protocol,
            ErrorCategory::RateLimit,
        ];

        for category in categories {
            let mapping = to_json_rpc_error(category, "TEST_CODE", "test message", None);
            assert_eq!(mapping.domain_code, "TEST_CODE");
            assert_eq!(mapping.message, "test message");
            assert!(mapping.path.is_none());
        }
    }

    /// POC-05 §4.2 约束：Execution / Internal 必须是 -32603，不得伪装成参数错误。
    /// Dependency 映射为 ResourceUnavailable（-32006），同样不得降级。
    #[test]
    fn execution_internal_must_map_to_internal_error() {
        for category in [ErrorCategory::Execution, ErrorCategory::Internal] {
            let mapping = to_json_rpc_error(category, "CODE", "msg", None);
            assert_eq!(
                mapping.json_rpc_code,
                JsonRpcErrorCode::InternalError as i64,
                "{category:?} 必须映射为 -32603 (InternalError)，不得降级"
            );
        }
        // Dependency 映射为 ResourceUnavailable，也不得伪装成参数错误
        let dep = to_json_rpc_error(ErrorCategory::Dependency, "CODE", "msg", None);
        assert_eq!(
            dep.json_rpc_code,
            JsonRpcErrorCode::ResourceUnavailable as i64
        );
    }

    #[test]
    fn validation_maps_to_invalid_params() {
        let mapping = to_json_rpc_error(
            ErrorCategory::Validation,
            "SCHEMA_VALIDATION_FAILED",
            "bad input",
            Some("/name"),
        );
        assert_eq!(
            mapping.json_rpc_code,
            JsonRpcErrorCode::InvalidParams as i64
        );
        assert_eq!(mapping.path.as_deref(), Some("/name"));
    }

    #[test]
    fn not_found_maps_to_resource_not_found() {
        let mapping = to_json_rpc_error(
            ErrorCategory::NotFound,
            "MODEL_NOT_FOUND",
            "no such model",
            None,
        );
        assert_eq!(
            mapping.json_rpc_code,
            JsonRpcErrorCode::ResourceNotFound as i64
        );
    }

    #[test]
    fn authorization_maps_to_denied() {
        let mapping = to_json_rpc_error(
            ErrorCategory::Authorization,
            "ACCESS_DENIED",
            "insufficient perms",
            None,
        );
        assert_eq!(
            mapping.json_rpc_code,
            JsonRpcErrorCode::AuthorizationDenied as i64
        );
    }

    #[test]
    fn conflict_maps_to_version_conflict() {
        let mapping = to_json_rpc_error(
            ErrorCategory::Conflict,
            "REVISION_CONFLICT",
            "concurrent edit",
            None,
        );
        assert_eq!(
            mapping.json_rpc_code,
            JsonRpcErrorCode::VersionConflict as i64
        );
    }

    #[test]
    fn mapping_preserves_domain_trace_info() {
        let mapping = to_json_rpc_error(
            ErrorCategory::Validation,
            "SCHEMA_VALIDATION_FAILED",
            "field 'name' is required",
            Some("/input/name"),
        );

        assert_eq!(mapping.domain_code, "SCHEMA_VALIDATION_FAILED");
        assert!(mapping.domain_category.contains("Validation"));
        assert_eq!(mapping.path.as_deref(), Some("/input/name"));
        assert_eq!(mapping.message, "field 'name' is required");
    }

    /// 映射结果可序列化为 JSON（供 MCP ErrorData.data 使用）。
    #[test]
    fn mapping_is_serializable() {
        let mapping = to_json_rpc_error(ErrorCategory::NotFound, "NOT_FOUND", "gone", None);
        let json = serde_json::to_value(&mapping).unwrap();
        assert_eq!(json["domain_code"], "NOT_FOUND");
        assert_eq!(json["json_rpc_code"], -32002);
        // path 为 None 时不出现
        assert!(json.get("path").is_none());
    }
}
