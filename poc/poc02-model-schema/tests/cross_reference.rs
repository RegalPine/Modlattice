//! 跨模型引用解析（ARCH-015 §8.2 验收）。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::error::ErrorCategory;
use poc01_domain_core::identity::ModelId;
use poc02_model_schema::reference::{ModelRegistry, parse_reference};
use serde_json::json;

#[test]
fn parse_and_resolve_cross_model_reference() {
    let target_id = ModelId::new();
    let mut reg = ModelRegistry::new();
    reg.register(
        target_id.clone(),
        json!({"elements": [{"id": "t-root", "type": "Task", "status": "done"}]}),
    );

    let reference =
        parse_reference(&format!("model://{target_id}/t-root")).expect("valid reference");
    assert_eq!(reference.target_model, target_id);
    assert_eq!(reference.element_id, "t-root");

    let element = reg.resolve(&reference).expect("应解析到目标元素");
    assert_eq!(element["type"], "Task");
    assert_eq!(element["status"], "done");
}

#[test]
fn dangling_element_reference_is_not_found_with_path() {
    let target_id = ModelId::new();
    let mut reg = ModelRegistry::new();
    reg.register(
        target_id.clone(),
        json!({"elements": [{"id": "p1", "type": "Project"}]}),
    );

    let reference = parse_reference(&format!("model://{target_id}/ghost")).unwrap();
    let err = reg.resolve(&reference).expect_err("缺失元素应 NotFound");
    assert_eq!(err.category, ErrorCategory::NotFound);
    assert!(err.path.is_some(), "NotFound 应携带定位路径");
}

#[test]
fn missing_target_model_reference_is_not_found() {
    let absent = ModelId::new();
    let reg = ModelRegistry::new();
    let reference = parse_reference(&format!("model://{absent}/x")).unwrap();
    let err = reg.resolve(&reference).expect_err("未注册模型应 NotFound");
    assert_eq!(err.category, ErrorCategory::NotFound);
}

#[test]
fn malformed_reference_is_validation_error() {
    // 缺 scheme
    assert_eq!(
        parse_reference("model/abc/e1").unwrap_err().category,
        ErrorCategory::Validation
    );
    // 非法 uuid
    assert_eq!(
        parse_reference("model://not-a-uuid/e1")
            .unwrap_err()
            .category,
        ErrorCategory::Validation
    );
}
