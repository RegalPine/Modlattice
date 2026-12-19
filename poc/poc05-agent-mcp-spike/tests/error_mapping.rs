//! 领域错误 → JSON-RPC 错误映射表证据（ARCH-015 §11.3，MLT-ARCH-014 §8.3）。
//!
//! 结论属性：预研 spike。这里验证的是**机制**——映射表唯一、覆盖完备、追溯信息不丢失；
//! 不代表最终对客错误契约（留阶段 3 与 ADR-013 一并裁决）。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::error::{DomainError, ErrorCategory};
use poc05_agent_mcp_spike::edge::to_error_data;
use rmcp::model::ErrorCode;

fn probe(category: ErrorCategory) -> DomainError {
    DomainError::new(category, "POC05_PROBE", "探针消息").with_path("outputs[0].target")
}

/// MLT-14-01 §9.3 的 11 个 L1 分类必须全部有映射，且逐类落到预期的标准错误码。
#[test]
fn all_eleven_l1_categories_map_exclusively() {
    let expected: &[(&str, ErrorCategory, ErrorCode)] = &[
        (
            "参数非法",
            ErrorCategory::Validation,
            ErrorCode::INVALID_PARAMS,
        ),
        (
            "版本不兼容",
            ErrorCategory::Compatibility,
            ErrorCode::INVALID_PARAMS,
        ),
        (
            "资源不存在",
            ErrorCategory::NotFound,
            ErrorCode::RESOURCE_NOT_FOUND,
        ),
        (
            "乐观并发冲突",
            ErrorCategory::Conflict,
            ErrorCode::INVALID_REQUEST,
        ),
        (
            "未认证",
            ErrorCategory::Authentication,
            ErrorCode::INVALID_REQUEST,
        ),
        (
            "无权限",
            ErrorCategory::Authorization,
            ErrorCode::INVALID_REQUEST,
        ),
        ("限流", ErrorCategory::RateLimit, ErrorCode::INVALID_REQUEST),
        (
            "协议违例",
            ErrorCategory::Protocol,
            ErrorCode::INVALID_REQUEST,
        ),
        (
            "执行失败",
            ErrorCategory::Execution,
            ErrorCode::INTERNAL_ERROR,
        ),
        (
            "下游依赖失败",
            ErrorCategory::Dependency,
            ErrorCode::INTERNAL_ERROR,
        ),
        (
            "内部错误",
            ErrorCategory::Internal,
            ErrorCode::INTERNAL_ERROR,
        ),
    ];
    assert_eq!(
        expected.len(),
        11,
        "L1 分类集合应为 11 类（MLT-14-01 §9.3）"
    );

    for (label, category, code) in expected {
        let data = to_error_data(&probe(*category));
        assert_eq!(data.code, *code, "{label} 的映射与预期不符");
        assert_eq!(&data.message, "探针消息", "消息原文应保留，不被协议层改写");
    }
}

/// 服务端故障不得伪装成客户端参数错误（责任归属不可因协议层而模糊）。
#[test]
fn server_side_failures_are_not_downgraded_to_client_errors() {
    for category in [
        ErrorCategory::Execution,
        ErrorCategory::Dependency,
        ErrorCategory::Internal,
    ] {
        let data = to_error_data(&probe(category));
        assert_eq!(data.code, ErrorCode::INTERNAL_ERROR, "{category:?}");
        assert_eq!(data.code, ErrorCode(-32603));
    }
}

/// 领域错误码/分类/定位路径必须随协议错误一起返回，客户端可追溯回 L2 错误码。
#[test]
fn domain_trace_fields_survive_the_protocol_boundary() {
    let data = to_error_data(&probe(ErrorCategory::NotFound));
    let json = data.data.expect("错误必须携带 data 以便追溯");
    assert_eq!(json["code"], "POC05_PROBE");
    assert_eq!(json["category"], "NOT_FOUND");
    assert_eq!(json["path"], "outputs[0].target");
}

/// 缺参路径：`path` 为 None 时映射仍成立（可选项不得导致映射 panic）。
#[test]
fn missing_optional_path_is_serializable_as_null() {
    let bare = DomainError::new(ErrorCategory::Validation, "POC05_BARE", "无路径");
    let data = to_error_data(&bare);
    assert_eq!(data.code, ErrorCode::INVALID_PARAMS);
    let json = data.data.unwrap();
    assert!(json["path"].is_null(), "缺省 path 应显式为 null 而非键缺失");
}
