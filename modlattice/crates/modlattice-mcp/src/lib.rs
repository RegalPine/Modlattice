//! # modlattice-mcp
//!
//! MCP 协议适配层（MLT-ARCH-007 / MLT-ARCH-014 / ADR-006）。
//!
//! ## 职责
//!
//! - `identity`：MCP 请求的身份上下文构建与解析（ARCH-007 §10.1）。
//! - `error`：领域错误 → JSON-RPC 错误码唯一映射点（MLT-14-04 §8.1）。
//! - `bridge`：sync → async 桥接层（ADR-016 允许的协议边界例外）。
//! - `tool`：Tool Registry Adapter——Capability → MCP Tool 映射（ARCH-007 §6.3）。
//! - `authorization`：Authorization Adapter——执行前权限检查钩子（ARCH-007 §10.2）。
//! - `validation`：Input Validator——Tool 参数 JSON Schema 校验。
//! - `resource`：MCP Resource 暴露——只读领域资产（ARCH-007 §8.1）。
//! - `record`：Execution Record——调用记录关联（ARCH-007 §12）。
//! - `protocol`：Protocol Handler——MCP 帧解析与传输适配。
//! - `gateway`：MCP Gateway 主入口——七步组件链装配点（ARCH-007 §6.1）。
//! - `workflow`：工作流适配器——外部 Agent 发现与操作工作流（ARCH-007 §5.1~§5.2）。
//! - `approval`：人工确认节点——工作流审批门控（ARCH-007 §5.3）。
//! - `prompt`：MCP Prompts——工作流引导提示词（ARCH-014 §6.5）。
//! - `generation_guard`：工程生成前置条件守卫——9 项检查（ARCH-014 §6.7）。
//!
//! ## 非职责
//!
//! 不实现领域业务规则（领域能力由 `modlattice-capability` + `modlattice-application` 承载）；
//! 不直接操作存储（SQLite Adapter 由 runtime 装配注入）；不替代 Agent Runtime
//! （外部 Agent 优先，ARCH-007 §3.2）；不引入独立执行状态枚举（统一引用
//! ARCH-014 §8.1 十一态，由 `modlattice-capability::status` 承载）。
//!
//! ## 边界纪律
//!
//! **本 crate 是全 workspace 中唯一允许 `use rmcp::` 的地方**（ADR-016 + 架构测试禁令 7）。
//! SDK 类型不得泄漏到任何核心 crate 的类型签名中（POC-05 §5.3 约束的产品化延续）。
//!
//! async 运行时（tokio）仅限本 crate 内的 sync→async 桥接使用，核心 9 crate 一律同步端口
//! （ADR-016 ACCEPTED）。

pub mod approval;
pub mod authorization;
pub mod bridge;
pub mod error;
pub mod gateway;
pub mod generation_guard;
pub mod identity;
pub mod prompt;
pub mod protocol;
pub mod record;
pub mod resource;
pub mod tool;
pub mod validation;
pub mod workflow;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-mcp";

// 公共 API 显式收口（MLT-IMPL-02 §15）。
pub use approval::{ApprovalDecision, ApprovalGate, ApprovalItem, ApprovalRequest, ApprovalStatus};
pub use error::{McpErrorMapping, to_json_rpc_error};
pub use gateway::McpGateway;
pub use generation_guard::{GenerationGuardResult, GuardCheck, run_generation_guards};
pub use identity::{McpIdentityContext, McpIdentityResolver};
pub use prompt::{PromptCatalog, PromptDefinition};
pub use record::{ExecutionRecordBuilder, McpToolCallRecord};
pub use resource::ResourceCatalog;
pub use tool::{ToolRegistry, ToolResolver};
pub use workflow::{WorkflowAdapter, WorkflowDefinition, WorkflowProgress, WorkflowStatus};
