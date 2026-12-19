//! 执行上下文（MLT-IMPL-03 §8、MLT-ARCH-006 §5、MLT-ADR-016）。
//!
//! `ExecutionContext` 描述**一次受控操作所处的上下文**，不承载授权结果、不塞协议对象：
//!
//! - ExecutionContext ≠ 授权上下文：`ActorId` 只表达「谁」，权限判定属安全治理模块（§4.4）。
//! - 阶段 1 的授权钩子（`PermissionCheckPort` / `PolicyGate`，见 F6）读取本上下文做决策，
//!   决策结果不回写本类型，避免「上下文里有一个 approved 标记」这类伪授权状态。
//! - 序列化侧用 `deny_unknown_fields` 关闭夹带通道：HTTP 请求体、CLI 参数对象无法作为
//!   未知字段进入本类型（§8 设计约束最后一条）。

mod execution_context;

pub use execution_context::{ActorType, ExecutionContext, ExecutionContextBuilder, TraceContext};
