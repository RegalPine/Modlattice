//! POC-02 性能证据（ARCH-015 §2.3）：不同规模元素模型的 Schema 校验延迟。
//!
//! 对齐 MLT-02-04 §4.1「典型模型 Schema 验证 P95 ≤ 2s」。引擎编译一次、多次校验。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use poc02_model_schema::runtime::{JsonSchemaValidator, SchemaValidator};
use poc02_model_schema::schema_def::taskflow_schema_v1;
use serde_json::{Value, json};

fn instance_with_elements(n: usize) -> Value {
    let elements: Vec<Value> = (0..n)
        .map(|i| json!({"id": format!("t{i}"), "type": "Task", "status": "todo", "name": format!("任务 {i}")}))
        .collect();
    json!({"kind": "TaskFlow", "name": "bench", "elements": elements})
}

fn bench_validate(c: &mut Criterion) {
    let validator = JsonSchemaValidator::compile(&taskflow_schema_v1()).expect("compiles");
    let mut group = c.benchmark_group("schema_validation");
    for n in [1_000usize, 10_000, 50_000] {
        let inst = instance_with_elements(n);
        group.bench_function(format!("validate_{n}_elements"), |b| {
            b.iter(|| validator.validate(black_box(&inst)).unwrap());
        });
    }
    group.finish();
}

criterion_group!(benches, bench_validate);
criterion_main!(benches);
