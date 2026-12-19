//! 同一 Schema 校验多实例 + 不合法结构给出可定位 instance path（ARCH-015 §8.3 验收）。

use poc01_domain_core::identity::SchemaId;
use poc02_model_schema::runtime::{JsonSchemaValidator, SchemaValidator};
use poc02_model_schema::schema_def::taskflow_schema_v1;

fn validator() -> Box<dyn SchemaValidator> {
    Box::new(JsonSchemaValidator::compile(&taskflow_schema_v1()).expect("schema compiles"))
}

#[test]
fn same_schema_validates_multiple_instances() {
    let v = validator();
    let good = vec![
        serde_json::json!({
            "kind": "TaskFlow", "name": "A",
            "elements": [{"id": "p1", "type": "Project"}, {"id": "t1", "type": "Task", "status": "todo"}]
        }),
        serde_json::json!({
            "kind": "TaskFlow", "name": "B",
            "elements": [{"id": "t9", "type": "Task", "status": "done", "name": "写文档"}]
        }),
        serde_json::json!({
            "kind": "TaskFlow", "name": "C",
            "elements": [{"id": "p0", "type": "Project", "name": "只项目"}]
        }),
    ];
    for inst in good {
        v.validate(&inst)
            .unwrap_or_else(|e| panic!("合法实例应通过，实际失败: {e}"));
    }
}

#[test]
fn invalid_task_missing_status_yields_locatable_path() {
    let v = validator();
    // Task 缺 status，且 type=Task 不满足 Project 分支 → oneOf 失败。
    let bad = serde_json::json!({
        "kind": "TaskFlow", "name": "X",
        "elements": [{"id": "t1", "type": "Task", "status": "todo"}, {"id": "t2", "type": "Task"}]
    });
    let err = v.validate(&bad).expect_err("缺 status 的 Task 应校验失败");
    assert_eq!(
        err.category,
        poc01_domain_core::error::ErrorCategory::Validation
    );
    let path = err.path.expect("错误应携带可定位 instance path");
    assert!(
        path.contains("elements"),
        "定位路径应指向出错元素，实际: {path}"
    );
}

#[test]
fn unknown_element_type_rejected() {
    let v = validator();
    let bad = serde_json::json!({
        "kind": "TaskFlow", "name": "X",
        "elements": [{"id": "e1", "type": "Milestone"}]
    });
    assert!(v.validate(&bad).is_err(), "非 Project/Task 类型应被拒绝");
}

#[test]
fn engine_is_abstract_behind_trait() {
    // 证明引擎经 trait 封装、未焊死：调用方只依赖 SchemaValidator 抽象。
    let v: Box<dyn SchemaValidator> = validator();
    assert_eq!(v.engine(), "jsonschema");
    let _ = &v;
    let _ = SchemaId::new();
}
