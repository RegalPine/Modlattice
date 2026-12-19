//! 领域事件（POC-01 §7.2 目标 5：实现领域事件；验收：事件结构稳定、可序列化）。
//!
//! 纯数据，不依赖 DB / 协议 / 推理框架。事件 ID 供 Outbox 消费者去重（ARCH-005 §6.2）。

use crate::identity::{ModelId, ProjectId};
use serde::{Deserialize, Serialize};

/// 事件唯一 ID，供幂等投递去重。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EventId(pub String);

impl EventId {
    pub fn new() -> Self {
        Self(uuid::Uuid::now_v7().to_string())
    }
}

impl Default for EventId {
    fn default() -> Self {
        Self::new()
    }
}

/// 领域事件枚举：首期覆盖模型生命周期关键事件（最小集，避免 R-001 过度复杂）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DomainEvent {
    ModelCreated {
        event_id: EventId,
        model_id: ModelId,
        schema_id: crate::identity::SchemaId,
    },
    ModelRevised {
        event_id: EventId,
        model_id: ModelId,
        revision_id: crate::identity::RevisionId,
    },
    BaselineCreated {
        event_id: EventId,
        baseline_id: crate::identity::BaselineId,
        project_id: ProjectId,
    },
}

impl DomainEvent {
    pub fn event_id(&self) -> &EventId {
        match self {
            DomainEvent::ModelCreated { event_id, .. }
            | DomainEvent::ModelRevised { event_id, .. }
            | DomainEvent::BaselineCreated { event_id, .. } => event_id,
        }
    }
}
