//! Schema 版本变化不静默改变历史语义 + 兼容性判定 + Model 绑定（ARCH-015 §8.2 验收）。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::identity::SchemaId;
use poc02_model_schema::binding::ModelBinding;
use poc02_model_schema::compat::assess_compatibility;
use poc02_model_schema::instance::ModelInstance;
use poc02_model_schema::runtime::{JsonSchemaValidator, SchemaRuntime};
use poc02_model_schema::schema_def::SchemaDef;
use serde_json::json;

fn v1_task_instance(schema_id: &SchemaId, version: u32) -> ModelInstance {
    // Task 无 priority：在 v1 合法，在 v2（新增必填 priority）不合法。
    ModelInstance {
        schema_id: schema_id.clone(),
        schema_version: version,
        data: json!({
            "kind": "TaskFlow", "name": "demo",
            "elements": [{"id": "t1", "type": "Task", "status": "todo"}]
        }),
    }
}

#[test]
fn historical_instance_keeps_its_own_version_semantics() {
    let schema_id = SchemaId::new();
    let v1 = SchemaDef::taskflow_v1(schema_id.clone());
    let v2 = SchemaDef::taskflow_v2(schema_id.clone());

    let mut rt = SchemaRuntime::new();
    rt.register(
        schema_id.clone(),
        1,
        Box::new(JsonSchemaValidator::compile(&v1.schema).unwrap()),
    );
    rt.register(
        schema_id.clone(),
        2,
        Box::new(JsonSchemaValidator::compile(&v2.schema).unwrap()),
    );

    // 同一份数据，绑定 v1 → 通过；绑定 v2 → 因新增必填 priority 失败。
    rt.validate(&v1_task_instance(&schema_id, 1))
        .expect("绑定 v1 的历史实例应始终按 v1 语义通过");
    let against_v2 = rt.validate(&v1_task_instance(&schema_id, 2));
    assert!(
        against_v2.is_err(),
        "同数据按 v2 应失败，证明版本绑定决定语义、不被静默改写"
    );
}

#[test]
fn unregistered_version_is_not_found_not_guessed() {
    let schema_id = SchemaId::new();
    let mut rt = SchemaRuntime::new();
    // 只注册 v1
    rt.register(
        schema_id.clone(),
        1,
        Box::new(
            JsonSchemaValidator::compile(&SchemaDef::taskflow_v1(schema_id.clone()).schema)
                .unwrap(),
        ),
    );
    let err = rt
        .validate(&v1_task_instance(&schema_id, 9))
        .expect_err("未注册版本不应被猜测");
    assert_eq!(
        err.category,
        poc01_domain_core::error::ErrorCategory::NotFound
    );
}

#[test]
fn compat_detects_new_required_field_as_breaking() {
    let schema_id = SchemaId::new();
    let v1 = SchemaDef::taskflow_v1(schema_id.clone());
    let v2 = SchemaDef::taskflow_v2(schema_id.clone());
    let verdict = assess_compatibility(&v1, &v2);
    assert!(
        !verdict.is_backward_compatible(),
        "新增必填 priority 应判为破坏性"
    );
    let reasons = match verdict {
        poc02_model_schema::compat::CompatVerdict::Breaking { reasons } => reasons,
        _ => unreachable!(),
    };
    assert!(reasons.iter().any(|r| r.contains("priority")));
}

#[test]
fn compat_identical_schema_is_backward_compatible() {
    let schema_id = SchemaId::new();
    let v1 = SchemaDef::taskflow_v1(schema_id.clone());
    let v1_again = SchemaDef::taskflow_v1(schema_id);
    assert!(assess_compatibility(&v1, &v1_again).is_backward_compatible());
}

#[test]
fn binding_records_schema_id_and_version() {
    let schema_id = SchemaId::new();
    let instance = v1_task_instance(&schema_id, 1);
    let binding = ModelBinding::from_instance(&instance);
    assert_eq!(binding.schema_id, schema_id);
    assert_eq!(binding.schema_version, 1);
    assert_eq!(
        binding.model_id,
        instance.derive_id(),
        "绑定 model_id 由内容派生"
    );
    assert_eq!(binding.targets(&schema_id), Some(1));
}
