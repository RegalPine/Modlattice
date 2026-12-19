//! POC-01 性能证据（ARCH-015 §2.3 要求性能/资源数据；MLT-02-04 §4 对齐）。
//!
//! 关注：大规模不变量校验与内容哈希的复杂度与延迟（R-001 过度复杂风险的量化）。

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use poc01_domain_core::{Model, ModelElement, ModelId, ModelValidator, SchemaId};

fn build_model(n: usize) -> Model {
    Model {
        id: ModelId::new(),
        schema_id: SchemaId::new(),
        schema_version: "1.0".into(),
        elements: (0..n)
            .map(|i| ModelElement {
                element_key: format!("e{i}"),
                kind: "Task".into(),
            })
            .collect(),
    }
}

fn bench_validate_and_hash(c: &mut Criterion) {
    let mut g = c.benchmark_group("domain_core");
    for n in [1_000usize, 10_000] {
        let m = build_model(n);
        g.bench_function(format!("validate_{n}"), |b| {
            b.iter(|| ModelValidator::validate(black_box(&m)).is_ok())
        });
        g.bench_function(format!("content_hash_{n}"), |b| {
            b.iter(|| black_box(&m).content_hash())
        });
    }
    g.finish();
}

criterion_group!(benches, bench_validate_and_hash);
criterion_main!(benches);
