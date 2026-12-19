//! 领域事件结构与序列化稳定性测试（POC-01 §7.2 目标 5 / §7.3 验收）。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::{DomainEvent, EventId, ModelId, SchemaId};

#[test]
fn event_roundtrip_serialization() {
    let ev = DomainEvent::ModelCreated {
        event_id: EventId::new(),
        model_id: ModelId::new(),
        schema_id: SchemaId::new(),
    };
    let json = serde_json::to_string(&ev).unwrap();
    let back: DomainEvent = serde_json::from_str(&json).unwrap();
    assert_eq!(ev, back);
}

#[test]
fn event_tag_is_stable_screaming_snake() {
    let ev = DomainEvent::ModelRevised {
        event_id: EventId::new(),
        model_id: ModelId::new(),
        revision_id: poc01_domain_core::RevisionId::new(),
    };
    let v: serde_json::Value = serde_json::to_value(&ev).unwrap();
    assert_eq!(v["type"], "MODEL_REVISED");
    // 事件 ID 稳定存在，供 Outbox 去重（ARCH-005 §6.2）。
    assert!(v.get("event_id").is_some());
}
