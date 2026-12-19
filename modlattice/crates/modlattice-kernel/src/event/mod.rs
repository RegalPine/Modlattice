//! 领域事件契约（MLT-IMPL-03 §6.3、ADR-002「纯数据 DomainEvent」）。
//!
//! 事件表达**已经发生**的领域事实；命令是「请求发生」。两者在本模块是两套类型，
//! 不存在相互转换（§6.3「不应将尚未发生的命令包装成事件」）。
//!
//! Kernel 只提供基础事件契约与一个可直接落 Outbox 的通用信封 [`EventEnvelope`]；
//! 具体事件（`ModelCreated`、`SchemaPublished` 等）由所属领域模块定义自己的类型，
//! 再实现 [`DomainEvent`]（§6.3 末段）。

mod domain_event;

pub use domain_event::{DomainCommand, DomainEvent, EventEnvelope};
