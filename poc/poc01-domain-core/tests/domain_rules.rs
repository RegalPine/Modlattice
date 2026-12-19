//! 领域不变量测试（POC-01 §7.3：关键不变量可通过自动化测试验证）。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::{ErrorCategory, Model, ModelElement, ModelValidator, SchemaId};

fn model_with(elements: Vec<&str>, version: &str) -> Model {
    Model {
        id: poc01_domain_core::ModelId::new(),
        schema_id: SchemaId::new(),
        schema_version: version.into(),
        elements: elements
            .into_iter()
            .map(|k| ModelElement {
                element_key: k.into(),
                kind: "Task".into(),
            })
            .collect(),
    }
}

#[test]
fn empty_version_is_validation_error() {
    let err = ModelValidator::validate(&model_with(vec!["t1"], "")).unwrap_err();
    assert_eq!(err.category, ErrorCategory::Validation);
    assert_eq!(err.code, "MODEL_SCHEMA_VERSION_REQUIRED");
}

#[test]
fn empty_elements_is_locatable_validation_error() {
    let err = ModelValidator::validate(&model_with(vec![], "1.0")).unwrap_err();
    assert_eq!(err.category, ErrorCategory::Validation);
    assert_eq!(err.path.as_deref(), Some("elements"));
}

#[test]
fn duplicate_element_key_is_conflict_with_path() {
    let err = ModelValidator::validate(&model_with(vec!["a", "a"], "1.0")).unwrap_err();
    assert_eq!(err.category, ErrorCategory::Conflict);
    assert_eq!(err.path.as_deref(), Some("a"));
}

#[test]
fn valid_model_passes() {
    assert!(ModelValidator::validate(&model_with(vec!["p1", "t1"], "1.0")).is_ok());
}

#[test]
fn identity_independent_of_element_insertion_order() {
    // 同一 schema 下，元素插入顺序不影响内容哈希与派生身份（ARCH-015 §8.3）。
    let schema = SchemaId::new();
    let mk = |keys: Vec<&str>| Model {
        id: poc01_domain_core::ModelId::new(),
        schema_id: schema.clone(),
        schema_version: "1.0".into(),
        elements: keys
            .into_iter()
            .map(|k| ModelElement {
                element_key: k.into(),
                kind: "Task".into(),
            })
            .collect(),
    };
    let a = mk(vec!["x", "y"]);
    let b = mk(vec!["y", "x"]);
    assert_eq!(a.content_hash(), b.content_hash());
    let ia = Model::derive_id("ns", &a.canonical_bytes());
    let ib = Model::derive_id("ns", &b.canonical_bytes());
    assert_eq!(ia, ib);
}
