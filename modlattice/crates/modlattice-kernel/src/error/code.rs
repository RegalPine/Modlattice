//! L2 稳定错误码基线（MLT-ARCH-014 §8.3 全部 17 项 + ADR 已登记的 5 个专用码）。
//!
//! 全系统唯一的错误码常量来源：上层不得自带字符串字面量码；适配层可增加专用码，
//! 但「同一语义不得采用不同码」（ARCH-014 §8.3）。MLT-IMPL-03 §7 的六类内部错误
//! 属正交维度，见 `super::kernel_violation`。

/// 参数不合法。
pub const INVALID_ARGUMENT: &str = "INVALID_ARGUMENT";
/// 输入结构不符合 Schema。
pub const SCHEMA_VALIDATION_FAILED: &str = "SCHEMA_VALIDATION_FAILED";
/// 通用验证未通过。
pub const VALIDATION_FAILED: &str = "VALIDATION_FAILED";
/// 领域业务约束未满足。
pub const BUSINESS_RULE_VIOLATION: &str = "BUSINESS_RULE_VIOLATION";
/// 实例值不符合类型口径（ADR-017 §Decision 2 拦截 NaN/Infinity）。
pub const INVALID_VALUE: &str = "INVALID_VALUE";
/// 非法状态迁移。
pub const INVALID_STATE: &str = "INVALID_STATE";
/// 身份认证失败。
pub const AUTHENTICATION_FAILED: &str = "AUTHENTICATION_FAILED";
/// 权限不足。
pub const AUTHORIZATION_DENIED: &str = "AUTHORIZATION_DENIED";
/// 需要人工审批。
pub const APPROVAL_REQUIRED: &str = "APPROVAL_REQUIRED";
/// 目标资产不存在或不可见。
pub const RESOURCE_NOT_FOUND: &str = "RESOURCE_NOT_FOUND";
/// 版本或并发冲突（基线码）。
pub const VERSION_CONFLICT: &str = "VERSION_CONFLICT";
/// 修订并发冲突（ADR-004 两阶段写入 CAS 失败专用码，属 §8.3 允许的增加码）。
pub const REVISION_CONFLICT: &str = "REVISION_CONFLICT";
/// Schema/Prototype/Mapping 不兼容。
pub const INCOMPATIBLE_ASSET: &str = "INCOMPATIBLE_ASSET";
/// 超出请求频率或资源配额。
pub const RESOURCE_LIMIT_EXCEEDED: &str = "RESOURCE_LIMIT_EXCEEDED";
/// 外部资源不可用。
pub const RESOURCE_UNAVAILABLE: &str = "RESOURCE_UNAVAILABLE";
/// 执行依赖的前置对象未满足。
pub const DEPENDENCY_NOT_SATISFIED: &str = "DEPENDENCY_NOT_SATISFIED";
/// 执行失败。
pub const EXECUTION_FAILED: &str = "EXECUTION_FAILED";
/// 执行超时。
pub const EXECUTION_TIMEOUT: &str = "EXECUTION_TIMEOUT";
/// 执行记录已终态，不得改写（ADR-010 终态锁定）。
pub const EXECUTION_TERMINAL_LOCKED: &str = "EXECUTION_TERMINAL_LOCKED";
/// 协议层错误。
pub const PROTOCOL_ERROR: &str = "PROTOCOL_ERROR";
/// 未预期内部错误。
pub const INTERNAL_ERROR: &str = "INTERNAL_ERROR";
/// 中断修订需要恢复检查（ADR-004 §5）。
pub const RECOVERY_REQUIRED: &str = "RECOVERY_REQUIRED";
