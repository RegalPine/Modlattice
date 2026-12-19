//! IMPL-03 §12 第 9 项：事件表达能力（§6.3 命令与事件分离、纯数据事实）。
//!
//! 取证方式取自**外部实现者视角**：本文件在 crate 之外定义一个领域事件类型并实现
//! `DomainEvent`，以此证明 trait 形状足以承载领域语义，而不是只有 Kernel 自己的
//! `EventEnvelope` 能用。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::*;
use serde_json::{Value, json};
use std::collections::HashSet;

/// 领域模块自定义的事件（IMPL-03 §6.3 的 `ModelCreated`）。
struct ModelCreated {
    event_id: EventId,
    model_id: ModelId,
    revision_id: RevisionId,
    occurred_at: Timestamp,
    correlation: CorrelationId,
}

impl ModelCreated {
    fn new(correlation: CorrelationId) -> Self {
        Self {
            event_id: EventId::generate(),
            model_id: ModelId::generate(),
            revision_id: RevisionId::generate(),
            occurred_at: Timestamp::now_utc(),
            correlation,
        }
    }
}

impl DomainEvent for ModelCreated {
    fn event_id(&self) -> EventId {
        self.event_id
    }

    fn event_type(&self) -> &str {
        "model.created"
    }

    fn occurred_at(&self) -> Timestamp {
        self.occurred_at
    }

    /// 事件指向确定的 Model 身份，而不是 Revision 身份。
    fn subject(&self) -> EntityId {
        EntityId::from(self.model_id)
    }

    fn payload(&self) -> Value {
        json!({ "revision_id": self.revision_id.to_text() })
    }

    fn correlation_id(&self) -> Option<CorrelationId> {
        Some(self.correlation)
    }
}

/// 产生该事件的命令：命令名与事件名互不相同（§6.3）。
struct CreateModel;

impl DomainCommand for CreateModel {
    fn command_type(&self) -> &str {
        "model.create"
    }
}

#[test]
fn domain_modules_can_define_their_own_events() {
    let correlation = CorrelationId::generate();
    let event = ModelCreated::new(correlation);
    assert_eq!(event.event_type(), "model.created");
    assert_eq!(event.correlation_id(), Some(correlation));
    assert!(!event.event_id().is_nil());
    assert_eq!(
        event.payload(),
        json!({ "revision_id": event.revision_id.to_text() })
    );
    // trait 默实现：不提供 payload/correlation 的实现也必须可用（见 EventEnvelope 之外的裸实现）。
    struct Bare;
    impl DomainEvent for Bare {
        fn event_id(&self) -> EventId {
            EventId::generate()
        }
        fn event_type(&self) -> &str {
            "bare.event"
        }
        fn occurred_at(&self) -> Timestamp {
            Timestamp::now_utc()
        }
        fn subject(&self) -> EntityId {
            EntityId::now_v7()
        }
    }
    assert_eq!(Bare.payload(), Value::Null);
    assert_eq!(Bare.correlation_id(), None);
}

#[test]
fn command_and_event_are_two_non_convertible_vocabularies() {
    let command = CreateModel;
    let event = ModelCreated::new(CorrelationId::generate());
    assert_eq!(command.command_type(), "model.create");
    assert_ne!(
        command.command_type(),
        event.event_type(),
        "命令（尚未发生）与事件（已成事实）不得同名"
    );
    // 两个 trait 互不 supertrait：实现命令不会自动获得事件能力。
    fn as_event<E: DomainEvent + ?Sized>(event: &E) -> String {
        event.event_type().to_string()
    }
    assert_eq!(as_event(&event), "model.created");
}

#[test]
fn event_identity_is_the_dedup_key_and_is_independent_of_content() {
    let subject = EntityId::from(ModelId::generate());
    let stamp = Timestamp::now_utc();
    let first = EventEnvelope::new("model.created", subject, stamp, json!({"v": 1})).unwrap();
    let second = EventEnvelope::new("model.created", subject, stamp, json!({"v": 1})).unwrap();
    assert_ne!(
        first.event_id(),
        second.event_id(),
        "两次投递是两个事实行，不得共享去重键"
    );
    // 内容完全相同也不产生身份碰撞。
    assert_ne!(first, second);

    // 重投递：换事件身份，事实内容逐字段保持。
    let reposted = first.repost();
    assert_ne!(reposted.event_id(), first.event_id());
    assert_eq!(reposted.subject(), first.subject());
    assert_eq!(reposted.event_type(), first.event_type());
    assert_eq!(reposted.occurred_at(), first.occurred_at());
    assert_eq!(reposted.payload(), first.payload());
    assert_eq!(reposted.correlation_id(), first.correlation_id());

    // 重放场景可指定既有身份（Outbox 幂等续写）。
    let pinned = EventId::generate();
    let replayed = second.clone().with_event_id(pinned);
    assert_eq!(replayed.event_id(), pinned);
    assert_eq!(replayed.payload(), second.payload());
}

#[test]
fn one_user_intent_groups_multiple_facts() {
    // correlation_id 的职责：把跨对象、跨事件的多个事实归到同一意图。
    let correlation = CorrelationId::generate();
    let events: Vec<EventEnvelope> = ["model.created", "model.validated", "model.revision.created"]
        .iter()
        .map(|name| {
            EventEnvelope::new(name, EntityId::now_v7(), Timestamp::now_utc(), Value::Null)
                .unwrap()
                .with_correlation(correlation)
        })
        .collect();
    let ids: HashSet<EventId> = events.iter().map(DomainEvent::event_id).collect();
    assert_eq!(ids.len(), 3, "三个事实必须有三个事件身份");
    assert_eq!(
        events
            .iter()
            .map(|event| event.correlation_id())
            .collect::<HashSet<_>>()
            .len(),
        1,
        "同一意图的关联标识必须唯一"
    );
    assert_eq!(
        events
            .iter()
            .map(|event| event.event_type().to_string())
            .collect::<HashSet<_>>()
            .len(),
        3
    );
}

#[test]
fn envelope_is_the_persistable_outbox_row_shape() {
    let stamp = Timestamp::parse_rfc3339("2026-12-19T02:30:00.000000+08:00").unwrap();
    let subject = EntityId::from(ModelId::generate());
    let event = EventEnvelope::new("model.created", subject, stamp, json!({"name": "task"}))
        .unwrap()
        .with_correlation(CorrelationId::generate())
        .with_execution(ExecutionId::generate());

    let text = serde_json::to_string(&event).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    let object = value.as_object().unwrap();
    // IMPL-06 §5.1 的 outbox 行需要这七个字段全部可持久化。
    for key in [
        "event_id",
        "event_type",
        "occurred_at",
        "subject",
        "payload",
        "correlation_id",
        "execution_id",
    ] {
        assert!(object.contains_key(key), "信封缺少落库字段 {key}: {text}");
    }
    assert_eq!(object.len(), 7, "信封字段集合必须稳定，实际: {text}");
    assert_eq!(
        value["occurred_at"].as_str().unwrap(),
        "2026-12-18T18:30:00.000000Z",
        "事件时间必须以 canonical UTC 形态持久化"
    );

    let back: EventEnvelope = serde_json::from_str(&text).unwrap();
    assert_eq!(back, event);
    assert_eq!(back.execution_id(), Some(event.execution_id().unwrap()));
    assert_eq!(back.subject(), subject);

    // 缺省字段可容忍：旧行没有 execution_id 也必须能读回。
    let minimal = json!({
        "event_id": event.event_id().to_text(),
        "event_type": "model.created",
        "occurred_at": "2026-12-18T18:30:00.000000Z",
        "subject": subject.to_text(),
    });
    let sparse: EventEnvelope = serde_json::from_value(minimal).unwrap();
    assert_eq!(sparse.payload(), Value::Null);
    assert_eq!(sparse.correlation_id(), None);
    assert_eq!(sparse.execution_id(), None);
}

#[test]
fn event_type_must_be_a_stable_matchable_key() {
    let stamp = Timestamp::now_utc();
    let subject = EntityId::now_v7();
    // 两种既有命名风格都接受（规范示例中 `ModelCreated` 与点分形式并存）。
    for ok in ["model.created", "ModelCreated", "taskflow.task.updated"] {
        assert!(
            EventEnvelope::new(ok, subject, stamp, Value::Null).is_ok(),
            "{ok} 应被接受"
        );
    }
    let oversized = "x".repeat(129);
    for bad in [
        "",
        "model created",
        "model\tcreated",
        "model\ncreated",
        " model.created",
        "model.created\u{0}",
        oversized.as_str(),
    ] {
        let outcome = EventEnvelope::new(bad, subject, stamp, Value::Null);
        assert!(outcome.is_err(), "{bad:?} 不能作为稳定事件名");
        let error = outcome.unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert!(
            error.message.contains("DomainEvent::event_type"),
            "错误必须指向受约束的入口: {error}"
        );
    }
    // 边界：恰好 128 字节仍可用，避免口径写成硬编码小值。
    let edge = "x".repeat(128);
    assert!(EventEnvelope::new(edge.as_str(), subject, stamp, Value::Null).is_ok());
}

#[test]
fn events_are_pure_data_without_infrastructure_handles() {
    // ADR-002：DomainEvent 纯数据——不得携带连接、句柄或运行时对象。
    let event = EventEnvelope::new(
        "model.created",
        EntityId::now_v7(),
        Timestamp::now_utc(),
        json!({"digest": canonical::digest(&json!({"a": 1})).unwrap().to_hex()}),
    )
    .unwrap();
    let text = serde_json::to_string(&event).unwrap();
    // 只查具体运行痕迹；驱动/库名标识本身不得出现在本 crate（含测试），
    // 那条约束由 `modlattice-runtime/tests/architecture.rs` 统一把关。
    for forbidden in [
        "connection",
        "transaction",
        "journal_mode",
        ":memory:",
        "file:",
        "http://",
        "Bearer ",
        "/Users/",
    ] {
        assert!(
            !text.to_lowercase().contains(forbidden),
            "事件载荷不得出现基础设施痕迹 {forbidden}: {text}"
        );
    }
    // 可复制、可跨线程、无内部可变状态：纯数据的操作性定义。
    fn assert_value_semantics<T: Clone + Send + Sync + 'static>(value: T) -> T {
        value
    }
    assert_eq!(assert_value_semantics(event.clone()), event);
}
