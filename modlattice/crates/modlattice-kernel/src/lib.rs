//! # modlattice-kernel
//!
//! 领域内核（MLT-IMPL-03 / MLT-ARCH-003）。全系统的身份、值对象、错误、事件与执行
//! 上下文的唯一定义处；上层 crate 只能向下依赖本 crate，本 crate 不依赖任何其它
//! `modlattice_*` crate（MLT-IMPL-02 §5.2 依赖矩阵第 1 行）。
//!
//! ## 职责
//!
//! - `error`：统一领域错误模型，L1 分类对齐 MLT-14-01 §9.3 十一类（ADR-002）。
//! - `identity`：newtype 强类型身份与四个受控构造入口（`now_v7` / `from_content` /
//!   `parse` / `from_uuid`）。
//! - `value`：`Timestamp`、`ContentDigest`、`RevisionNumber` 与规范化序列化 `canonical`。
//! - `event`：纯数据 `DomainEvent` 契约与 `EventEnvelope`，命令与事件分立。
//! - `context`：九字段 `ExecutionContext` + `ActorType` 六值 + `TraceContext`。
//!
//! ## 非职责
//!
//! 不承载持久化、协议、UI、Agent 与 async 运行时（ADR-016）。依赖白名单为
//! `serde / serde_json / uuid / thiserror / sha2 / time / unicode-normalization`，
//! 超出即由 `modlattice-runtime/tests/architecture.rs` 与 `scripts/deps-check.py` 拦截。

pub mod context;
pub mod error;
pub mod event;
pub mod identity;
pub mod value;

/// 内核稳定标识：用于诊断输出与「本 crate 未退化为空壳」的哨兵测试。
pub const CRATE_NAME: &str = "modlattice-kernel";

// 公共 API 显式收口（MLT-IMPL-02 §15「公共 API 经过显式控制」）：上层只经 crate 根
// 路径取用核心类型，模块内部项不默认成为 API。新增 API 必须同步本处与文档。
pub use context::{ActorType, ExecutionContext, ExecutionContextBuilder, TraceContext};
pub use error::{DomainError, DomainResult, ErrorCategory, KernelErrorKind, KernelViolation};
pub use event::{DomainCommand, DomainEvent, EventEnvelope};
pub use identity::{
    ActorId, ArtifactId, AssetId, BaselineId, CorrelationId, EntityId, EventId, ExecutionId,
    ModelId, PrincipalId, ProjectId, PrototypeId, RequirementId, RevisionId, SchemaId, TenantId,
    ValidationId, VersionId, WorkflowId, WorkspaceId,
};
pub use value::{ContentDigest, RevisionNumber, Timestamp};

/// L2 稳定错误码词表上浮到 crate 根：上层不得写 `kernel::error::code::...` 长路径，
/// 也不得自带字符串字面量码（MLT-ARCH-014 §8.3「同一语义不得采用不同码」）。
pub use error::code;

/// 规范化序列化口径上浮到 crate 根（ADR-017 唯一入口）：`kernel::canonical::serialize`。
pub use value::canonical;
