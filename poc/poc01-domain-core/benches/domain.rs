//! POC-01 性能证据（ARCH-015 §2.3 要求性能/资源数据；MLT-02-04 §4 对齐）。
//!
//! 关注两件事（对应计划 §B1 明列的两项性能证据）：
//! 1. 大规模不变量校验与内容哈希的复杂度与延迟（R-001 过度复杂风险的量化）。
//! 2. **事件发射吞吐**——领域事件从构造到（可选）序列化再到应用服务端到端的单位成本，
//!    为 ARCH-005 §6.2 Outbox 写入的量级预估提供基线。

use criterion::{Criterion, Throughput, black_box, criterion_group, criterion_main};
use poc01_domain_core::{
    DomainEvent, EventId, InMemoryModelStore, Model, ModelApplicationService, ModelElement,
    ModelId, ModelValidator, SchemaId,
};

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

/// 事件发射吞吐：三档归因，分离「纯发射成本」「序列化成本」「应用服务端到端成本」。
fn bench_event_emit(c: &mut Criterion) {
    let mut g = c.benchmark_group("event_emit");
    let model_id = ModelId::new();
    let schema_id = SchemaId::new();

    for n in [1_000usize, 10_000] {
        // 档位 1：仅发射——EventId 生成（uuid v7）+ 枚举构造 + Vec push，Outbox 入队的理论下限。
        g.throughput(Throughput::Elements(n as u64));
        g.bench_function(format!("construct_{n}"), |b| {
            b.iter(|| {
                let mut out: Vec<DomainEvent> = Vec::with_capacity(n);
                for _ in 0..n {
                    out.push(DomainEvent::ModelCreated {
                        event_id: EventId::new(),
                        model_id: black_box(&model_id).clone(),
                        schema_id: black_box(&schema_id).clone(),
                    });
                }
                black_box(&out).len()
            })
        });

        // 档位 2：发射 + serde 序列化，对应 Outbox 落库前的字节化成本。
        g.throughput(Throughput::Elements(n as u64));
        g.bench_function(format!("construct_serialize_{n}"), |b| {
            b.iter(|| {
                let mut bytes = 0usize;
                for _ in 0..n {
                    let ev = DomainEvent::ModelCreated {
                        event_id: EventId::new(),
                        model_id: model_id.clone(),
                        schema_id: schema_id.clone(),
                    };
                    let payload =
                        serde_json::to_vec(&black_box(&ev)).expect("领域事件必须可序列化");
                    bytes += payload.len();
                }
                black_box(bytes)
            })
        });
    }

    // 档位 3：端到端应用服务用例（校验 → 身份派生 → Port 持久化 → 事件发射）。
    // 吞吐量纲仍取元素数，便于与档位 1/2 同图比较；每次迭代新建服务与内存桩以隔离状态。
    for n in [1_000usize, 10_000] {
        let elements: Vec<ModelElement> = (0..n)
            .map(|i| ModelElement {
                element_key: format!("e{i}"),
                kind: "Task".into(),
            })
            .collect();
        g.throughput(Throughput::Elements(n as u64));
        g.bench_function(format!("service_create_model_{n}"), |b| {
            b.iter(|| {
                let mut svc = ModelApplicationService::new(InMemoryModelStore::default());
                let id = svc
                    .create_model(SchemaId::new(), "1.0", black_box(elements.clone()))
                    .expect("夹具必须满足不变量");
                (id, black_box(svc.events()).len())
            })
        });
    }

    g.finish();
}

criterion_group!(benches, bench_validate_and_hash, bench_event_emit);
criterion_main!(benches);
