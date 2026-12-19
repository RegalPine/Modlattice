//! IMPL-03 §12 第 8 项：错误分类与映射。
//!
//! 三套口径的关系必须可验证而非只写在注释里：
//! - **L1 分类** = MLT-14-01 §9.3 十一类（全系统唯一权威，不得另造）；
//! - **L2 稳定码** = MLT-ARCH-014 §8.3 基线 + ADR 已登记增加码；
//! - **Kernel 内部六类** = MLT-IMPL-03 §7，属正交维度，只能经显式映射抵达 L1/L2。
//!
//! 本文件从**公开 API 的真实失败路径**取证：不是自造错误对象再断言自己的分类，
//! 而是让 Kernel 的实际入口失败，检查它产出的 `(category, code)`。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::*;
use std::collections::HashSet;

/// 全部 22 个 L2 稳定码（ARCH-014 §8.3 的 17 项 + ADR 登记的 5 项）。
const STABLE_CODES: [&str; 22] = [
    code::INVALID_ARGUMENT,
    code::SCHEMA_VALIDATION_FAILED,
    code::VALIDATION_FAILED,
    code::BUSINESS_RULE_VIOLATION,
    code::INVALID_VALUE,
    code::INVALID_STATE,
    code::AUTHENTICATION_FAILED,
    code::AUTHORIZATION_DENIED,
    code::APPROVAL_REQUIRED,
    code::RESOURCE_NOT_FOUND,
    code::VERSION_CONFLICT,
    code::REVISION_CONFLICT,
    code::INCOMPATIBLE_ASSET,
    code::RESOURCE_LIMIT_EXCEEDED,
    code::RESOURCE_UNAVAILABLE,
    code::DEPENDENCY_NOT_SATISFIED,
    code::EXECUTION_FAILED,
    code::EXECUTION_TIMEOUT,
    code::EXECUTION_TERMINAL_LOCKED,
    code::PROTOCOL_ERROR,
    code::INTERNAL_ERROR,
    code::RECOVERY_REQUIRED,
];

#[test]
fn l1_vocabulary_equals_the_authoritative_eleven() {
    let rendered: Vec<&str> = ErrorCategory::ALL
        .iter()
        .copied()
        .map(ErrorCategory::as_str)
        .collect();
    assert_eq!(
        rendered,
        vec![
            "AUTHENTICATION_ERROR",
            "AUTHORIZATION_ERROR",
            "VALIDATION_ERROR",
            "CONFLICT_ERROR",
            "COMPATIBILITY_ERROR",
            "NOT_FOUND",
            "RATE_LIMIT",
            "DEPENDENCY_ERROR",
            "EXECUTION_ERROR",
            "PROTOCOL_ERROR",
            "INTERNAL_ERROR",
        ],
        "L1 分类必须逐项等于 MLT-14-01 §9.3，既不多也不少"
    );
    assert_eq!(
        rendered.iter().copied().collect::<HashSet<&str>>().len(),
        11,
        "分类标识必须互不相同，否则契约对账无法区分"
    );
}

#[test]
fn l2_codes_are_unique_screaming_snake() {
    assert_eq!(
        STABLE_CODES
            .iter()
            .copied()
            .collect::<HashSet<&str>>()
            .len(),
        22
    );
    for value in STABLE_CODES {
        assert!(
            value
                .chars()
                .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_'),
            "稳定码必须是大写下划线形式: {value}"
        );
        assert!(
            !value.starts_with('_') && !value.ends_with('_'),
            "稳定码不得以下划线起止: {value}"
        );
    }
    // 分类串与码串不得互相冒充：`PROTOCOL_ERROR`/`INTERNAL_ERROR` 同名歧义要靠类型区分，
    // 这里显式记录该事实，避免后续误把二者当成同一语义。
    assert_eq!(code::PROTOCOL_ERROR, ErrorCategory::Protocol.as_str());
    assert_eq!(code::INTERNAL_ERROR, ErrorCategory::Internal.as_str());
    assert_ne!(code::VALIDATION_FAILED, ErrorCategory::Validation.as_str());
}

#[test]
fn internal_kinds_map_onto_l1_without_inventing_a_fifth_set() {
    let pairs: HashSet<(ErrorCategory, &'static str)> = KernelErrorKind::ALL
        .iter()
        .copied()
        .map(|kind| (kind.category(), kind.code()))
        .collect();
    assert_eq!(pairs.len(), 6, "六类内部错误映射后不得塌缩");

    let categories: HashSet<ErrorCategory> = pairs.iter().map(|(category, _)| *category).collect();
    for category in &categories {
        assert!(
            ErrorCategory::ALL.contains(category),
            "内部映射产生了第五套分类: {category}"
        );
    }
    for (_, code_value) in &pairs {
        assert!(
            STABLE_CODES.contains(code_value),
            "内部映射不得引用未登记的稳定码: {code_value}"
        );
    }
    // IMPL-03 §243：授权拒绝不得由 Kernel 内部类别表达，必须由上层显式给出。
    assert!(
        !categories.contains(&ErrorCategory::Authorization),
        "Kernel 不得自带权限语义（阶段 1 授权走 F6 钩子）"
    );
}

#[test]
fn real_public_api_failures_carry_the_documented_pair() {
    // NFC 归一后重名的键必须报错（否则摘要不可逆）。
    let mut colliding = serde_json::Map::new();
    colliding.insert("\u{e9}".to_string(), serde_json::json!(1));
    colliding.insert("e\u{301}".to_string(), serde_json::json!(2));

    // 每个断言都来自一次真实调用失败，而不是手工构造的错误对象。
    let cases: Vec<(DomainError, ErrorCategory, &'static str, &str)> = vec![
        (
            EntityId::parse("NOT-A-UUID").unwrap_err(),
            ErrorCategory::Validation,
            code::INVALID_ARGUMENT,
            "身份格式",
        ),
        (
            ModelId::parse("0F8FAD5B-D9CB-469F-A165-70867728950E").unwrap_err(),
            ErrorCategory::Validation,
            code::INVALID_ARGUMENT,
            "大写身份文本",
        ),
        (
            Timestamp::parse_rfc3339("2026-13-45T99:99:99Z").unwrap_err(),
            ErrorCategory::Validation,
            code::INVALID_VALUE,
            "时间文本",
        ),
        (
            ContentDigest::from_hex("zz").unwrap_err(),
            ErrorCategory::Validation,
            code::INVALID_VALUE,
            "摘要文本",
        ),
        (
            canonical::serialize(&serde_json::Value::Object(colliding)).unwrap_err(),
            ErrorCategory::Validation,
            code::INVALID_VALUE,
            "归一后重名键",
        ),
        (
            TraceContext::new("0".repeat(31), "1".repeat(16)).unwrap_err(),
            ErrorCategory::Validation,
            code::BUSINESS_RULE_VIOLATION,
            "trace 形状不变量",
        ),
        (
            ExecutionContext::builder().build().unwrap_err(),
            ErrorCategory::Validation,
            code::BUSINESS_RULE_VIOLATION,
            "上下文必填不变量",
        ),
        (
            EventEnvelope::new(
                "has space",
                EntityId::now_v7(),
                Timestamp::now_utc(),
                serde_json::Value::Null,
            )
            .unwrap_err(),
            ErrorCategory::Validation,
            code::BUSINESS_RULE_VIOLATION,
            "事件名不变量",
        ),
    ];

    for (error, category, stable_code, label) in cases {
        assert_eq!(error.category, category, "{label} 的 L1 分类漂移");
        assert_eq!(error.code, stable_code, "{label} 的 L2 码漂移");
        assert!(
            STABLE_CODES.contains(&error.code),
            "{label} 引用了未登记的码: {}",
            error.code
        );
        assert!(!error.message.is_empty(), "{label} 必须带人读说明");
    }
}

#[test]
fn every_error_category_the_kernel_needs_is_expressible_and_distinct() {
    // F5/F6 依赖的三类语义必须互不塌缩：并发冲突、目标不存在、权限不足。
    let conflict = DomainError::new(ErrorCategory::Conflict, code::REVISION_CONFLICT, "基线已变");
    let missing = DomainError::new(
        ErrorCategory::NotFound,
        code::RESOURCE_NOT_FOUND,
        "模型不存在",
    );
    let denied = DomainError::new(
        ErrorCategory::Authorization,
        code::AUTHORIZATION_DENIED,
        "缺少授权记录",
    );
    let external = [
        conflict.to_external(),
        missing.to_external(),
        denied.to_external(),
    ];
    assert_eq!(
        external.iter().collect::<HashSet<_>>().len(),
        3,
        "IMPL-05 §8「NotFound 与权限拒绝保持不同语义」要求三者可区分"
    );

    // NotFound 与 Authorization 的 Display 前缀不同，日志侧不会互相掩盖。
    assert!(conflict.to_string().starts_with("[CONFLICT_ERROR]"));
    assert!(missing.to_string().starts_with("[NOT_FOUND]"));
    assert!(denied.to_string().starts_with("[AUTHORIZATION_ERROR]"));
}

#[test]
fn human_text_and_path_do_not_affect_the_contract_pair() {
    let a = DomainError::new(ErrorCategory::Conflict, code::VERSION_CONFLICT, "中文说明");
    let b = DomainError::new(
        ErrorCategory::Conflict,
        code::VERSION_CONFLICT,
        "english note",
    )
    .with_path("/model/members[3]");
    assert_eq!(a.to_external(), b.to_external());
    assert_ne!(a, b, "path 与 message 仍是值相等性的一部分，用于定位");
    assert_eq!(a.path, None);
    assert_eq!(b.path.as_deref(), Some("/model/members[3]"));

    let text = b.to_string();
    assert!(text.contains("CONFLICT_ERROR") && text.contains("VERSION_CONFLICT"));
    assert!(text.ends_with("(at /model/members[3])"), "{text}");
    assert!(!a.to_string().contains("(at "), "无 path 不得输出定位后缀");
}

#[test]
fn domain_error_is_usable_as_a_std_error() {
    // 上层 crate 以 `Box<dyn Error>` 汇总时需要这条链路存在。
    let error = EntityId::parse("x").unwrap_err();
    let boxed: Box<dyn std::error::Error + Send + Sync> = Box::new(error.clone());
    assert_eq!(boxed.to_string(), error.to_string());
    // `DomainError` 必须可跨线程传递（执行入口是同步但可能并发）。
    fn assert_send_sync<T: std::panic::RefUnwindSafe + Send + Sync>(_: &T) {}
    assert_send_sync(&error);
}

#[test]
fn violation_message_names_the_subject_type_for_localisation() {
    // IMPL-03 §7 设计要求：错误应指出受影响的类型，否则「InvalidState」无法定位缺陷。
    let violation = KernelViolation::new(
        KernelErrorKind::InvalidState,
        "ModelStatus",
        "ARCHIVED 不允许直接编辑",
    )
    .with_path("$.status");
    let error = violation.to_domain_error();
    assert_eq!(error.category, ErrorCategory::Conflict);
    assert_eq!(error.code, code::INVALID_STATE);
    assert!(
        error.message.contains("InvalidState")
            && error.message.contains("ModelStatus")
            && error.message.contains("ARCHIVED"),
        "{}",
        error.message
    );
    assert_eq!(error.path.as_deref(), Some("$.status"));
    assert_eq!(violation.kind, KernelErrorKind::InvalidState);
    assert_eq!(violation.subject, "ModelStatus");
}
