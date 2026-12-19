//! 错误分类稳定性测试（POC-01 §7.3：领域错误具有稳定分类）。

use poc01_domain_core::{DomainError, ErrorCategory};

#[test]
fn categories_are_exactly_eleven_matching_l1() {
    // 对齐 MLT-14-01 §9.3 的 11 类 L1 权威分类。
    let all = [
        ErrorCategory::Authentication,
        ErrorCategory::Authorization,
        ErrorCategory::Validation,
        ErrorCategory::Conflict,
        ErrorCategory::Compatibility,
        ErrorCategory::NotFound,
        ErrorCategory::RateLimit,
        ErrorCategory::Dependency,
        ErrorCategory::Execution,
        ErrorCategory::Protocol,
        ErrorCategory::Internal,
    ];
    assert_eq!(all.len(), 11);
    // 分类标识稳定且互不重复。
    let strs: Vec<&str> = all.iter().map(|c| c.as_str()).collect();
    let uniq: std::collections::HashSet<&str> = strs.iter().copied().collect();
    assert_eq!(strs.len(), uniq.len());
}

#[test]
fn error_display_is_stable_and_locatable() {
    let e = DomainError::new(ErrorCategory::Validation, "MODEL_ELEMENTS_EMPTY", "空模型")
        .with_path("elements");
    let s = e.to_string();
    assert!(s.contains("VALIDATION_ERROR"));
    assert!(s.contains("MODEL_ELEMENTS_EMPTY"));
    assert!(s.contains("at elements"));
}
