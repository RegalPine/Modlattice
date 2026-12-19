//! 事件与命令的基础契约（MLT-IMPL-03 §6.3、§11）。

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{KernelErrorKind, KernelViolation};
use crate::identity::{CorrelationId, EntityId, EventId, ExecutionId};
use crate::value::Timestamp;

/// 已发生的领域事实。
///
/// 只有「已经发生」的东西才能成为事件；命令（见 [`DomainCommand`]）不得实现本 trait。
///
/// `event_type()` 返回稳定字符串，是订阅方与 Outbox 消费方的匹配依据。此处取 `&str`
/// 而非 IMPL-03 §11 示例中的 `&'static str`，理由确切：Outbox 的持久化形态是文本列
/// （MLT-IMPL-06 §5.1），从库里读回的类型名不可能满足 `'static`；而 §11 首句已声明示例
/// 「仅用于说明接口风格」。稳定性的真正来源是构造期校验（见 [`EventEnvelope::new`]）
/// 与「事件名来自领域模块常量而非运行期拼接」的约定，不是生命周期标注。
pub trait DomainEvent {
    /// 事件身份：Outbox 去重键（MLT-IMPL-06 §5.1 `outbox` 表）。
    fn event_id(&self) -> EventId;

    /// 稳定事件类型名，如 `model.created`。
    fn event_type(&self) -> &str;

    /// 事实发生时间。
    fn occurred_at(&self) -> Timestamp;

    /// 事件所涉及的领域对象身份。
    fn subject(&self) -> EntityId;

    /// 事件载荷：仅承载下游所需的派生数据，不回存完整对象快照。
    fn payload(&self) -> Value {
        Value::Null
    }

    /// 跨操作关联标识，用于把多个事件归到同一用户意图。
    fn correlation_id(&self) -> Option<CorrelationId> {
        None
    }
}

/// 尚未发生的操作请求。
///
/// 与 [`DomainEvent`] 分立的理由见 §6.3：`CreateModel` 是命令，`ModelCreated` 是事件。
/// 命令由应用服务受理并可能失败，事件只在事实成立后产生。
pub trait DomainCommand {
    /// 稳定命令类型名，如 `create-model`。
    fn command_type(&self) -> &str;
}

/// Kernel 提供的通用事件信封：可直接作为 Outbox 行落库。
///
/// 领域模块若有更强的字段约束应定义自己的事件类型，本类型服务「结构已知、载荷为
/// JSON」的通用派发场景（阶段 1 的追踪与证据关联即走这条路径）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventEnvelope {
    /// 事件身份。
    pub(crate) event_id: EventId,
    /// 稳定事件类型名。
    pub(crate) event_type: String,
    /// 发生时间。
    pub(crate) occurred_at: Timestamp,
    /// 涉及对象身份。
    pub(crate) subject: EntityId,
    /// 载荷。
    #[serde(default)]
    pub(crate) payload: Value,
    /// 关联标识。
    #[serde(default)]
    pub(crate) correlation_id: Option<CorrelationId>,
    /// 产生该事件的能力执行身份。
    #[serde(default)]
    pub(crate) execution_id: Option<ExecutionId>,
}

impl EventEnvelope {
    /// 受控构造：校验事件类型名是可用的稳定标识。
    pub fn new(
        event_type: &str,
        subject: EntityId,
        occurred_at: Timestamp,
        payload: Value,
    ) -> crate::DomainResult<Self> {
        validate_event_type(event_type)?;
        Ok(Self {
            event_id: EventId::generate(),
            event_type: event_type.to_string(),
            occurred_at,
            subject,
            payload,
            correlation_id: None,
            execution_id: None,
        })
    }

    /// 指定事件身份构造（重放与幂等续写场景）。
    pub fn with_event_id(mut self, event_id: EventId) -> Self {
        self.event_id = event_id;
        self
    }

    /// 附加关联标识（链式）。
    pub fn with_correlation(mut self, correlation_id: CorrelationId) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }

    /// 附加执行身份（链式）。
    pub fn with_execution(mut self, execution_id: ExecutionId) -> Self {
        self.execution_id = Some(execution_id);
        self
    }

    /// 产生该事件的能力执行身份（MLT-IMPL-07 §6.3 ExecutionRecord 关联）。
    pub fn execution_id(&self) -> Option<ExecutionId> {
        self.execution_id
    }

    /// 产生新事件身份而不改变内容，用于「同一事实的另一次投递」。
    pub fn repost(&self) -> Self {
        let mut copy = self.clone();
        copy.event_id = EventId::generate();
        copy
    }
}

impl DomainEvent for EventEnvelope {
    fn event_id(&self) -> EventId {
        self.event_id
    }

    fn event_type(&self) -> &str {
        &self.event_type
    }

    fn occurred_at(&self) -> Timestamp {
        self.occurred_at
    }

    fn subject(&self) -> EntityId {
        self.subject
    }

    fn payload(&self) -> Value {
        self.payload.clone()
    }

    fn correlation_id(&self) -> Option<CorrelationId> {
        self.correlation_id
    }
}

/// 事件类型名口径：非空、不超过 128 字节、不含空白与控制字符。
///
/// 本阶段不强制命名风格（规范中事件示例既有 `ModelCreated` 也有点分形式），只锁住
/// 「可作为稳定匹配键」这一必要性质。
fn validate_event_type(event_type: &str) -> crate::DomainResult<()> {
    let usable = !event_type.is_empty()
        && event_type.len() <= 128
        && !event_type
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control());
    if usable {
        return Ok(());
    }
    Err(KernelViolation::new(
        KernelErrorKind::InvariantViolation,
        "DomainEvent::event_type",
        format!("事件类型名必须是稳定的非空标识，实际 {event_type:?}"),
    )
    .to_domain_error())
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::identity::ModelId;

    /// 领域模块自定义命令的形状：命令与事件是两个互不转换的类型。
    struct CreateModel {
        name: &'static str,
    }

    impl DomainCommand for CreateModel {
        fn command_type(&self) -> &str {
            "create-model"
        }
    }

    /// 由命令成功产生的事实：命令名与事件名互不相同。
    #[test]
    fn command_and_event_are_separate_vocabulary() {
        let command = CreateModel { name: "task" };
        let event = envelope();
        assert_eq!(command.command_type(), "create-model");
        assert_eq!(command.name, "task");
        assert_eq!(event.event_type(), "model.created");
        assert_ne!(
            command.command_type(),
            event.event_type(),
            "命令名不得冒充事件名（MLT-IMPL-03 §6.3）"
        );
    }

    fn envelope() -> EventEnvelope {
        envelope_for(subject())
    }

    fn envelope_for(subject: EntityId) -> EventEnvelope {
        EventEnvelope::new(
            "model.created",
            subject,
            Timestamp::now_utc(),
            serde_json::json!({"name": "task"}),
        )
        .unwrap()
    }

    fn subject() -> EntityId {
        EntityId::from(ModelId::generate())
    }

    #[test]
    fn envelope_carries_dedup_identity_and_subject() {
        let base = subject();
        let event = envelope_for(base);
        assert_eq!(event.event_type(), "model.created");
        assert_eq!(event.subject(), base, "事件必须指向确定的对象身份");
        assert_eq!(event.payload(), serde_json::json!({"name": "task"}));
        assert_ne!(
            event.event_id(),
            event.repost().event_id(),
            "重投递必须换新事件身份"
        );
        assert_eq!(
            event.repost().payload(),
            event.payload(),
            "重投递不得改变事实内容"
        );
    }

    #[test]
    fn unstable_event_type_names_are_rejected() {
        let oversized = "x".repeat(200);
        let multiline = "model\ncreated";
        for bad in ["", "model created", multiline, oversized.as_str()] {
            let error =
                EventEnvelope::new(bad, EntityId::now_v7(), Timestamp::now_utc(), Value::Null)
                    .expect_err("非法事件类型名必须被拒");
            assert_eq!(error.code, crate::code::BUSINESS_RULE_VIOLATION);
        }
    }

    #[test]
    fn serde_round_trip_keeps_envelope_equal() {
        let event = envelope().with_execution(ExecutionId::generate());
        let text = serde_json::to_string(&event).unwrap();
        let back: EventEnvelope = serde_json::from_str(&text).unwrap();
        assert_eq!(back, event);
        assert_eq!(back.execution_id, event.execution_id);
    }
}
