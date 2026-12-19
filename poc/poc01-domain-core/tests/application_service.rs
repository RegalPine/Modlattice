//! 应用服务组合领域能力测试（POC-01 §7.3：应用服务能够组合多个领域能力，
//! 领域核心不依赖 REST/CLI/MCP/DB——用内存桩即可运行）。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::{
    ErrorCategory, InMemoryModelStore, ModelApplicationService, ModelElement, SchemaId,
};

fn elems(keys: &[&str]) -> Vec<ModelElement> {
    keys.iter()
        .map(|k| ModelElement {
            element_key: (*k).into(),
            kind: "Task".into(),
        })
        .collect()
}

#[test]
fn create_model_composes_validation_identity_store_event() {
    let mut svc = ModelApplicationService::new(InMemoryModelStore::default());
    let schema = SchemaId::new();
    let id = svc
        .create_model(schema.clone(), "1.0", elems(&["project", "task"]))
        .unwrap();

    // 能力：持久化可回读。
    let loaded = svc.get_model(&id).unwrap();
    assert_eq!(loaded.schema_id, schema);

    // 能力：产生一条领域事件。
    assert_eq!(svc.events().len(), 1);
}

#[test]
fn create_model_rejects_invalid_before_persisting() {
    let mut svc = ModelApplicationService::new(InMemoryModelStore::default());
    let err = svc
        .create_model(SchemaId::new(), "1.0", vec![])
        .unwrap_err();
    assert_eq!(err.category, ErrorCategory::Validation);
    // 校验失败不发射事件（不变量前置于副作用）。
    assert!(svc.events().is_empty());
}

#[test]
fn derived_identity_is_deterministic_across_calls() {
    let mut s1 = ModelApplicationService::new(InMemoryModelStore::default());
    let mut s2 = ModelApplicationService::new(InMemoryModelStore::default());
    let schema = SchemaId::new();
    let a = s1
        .create_model(schema.clone(), "1.0", elems(&["x", "y"]))
        .unwrap();
    let b = s2.create_model(schema, "1.0", elems(&["y", "x"])).unwrap();
    // 内容相同（顺序无关）→ 身份相同，证明身份非路径/名称/顺序驱动。
    assert_eq!(a, b);
}
