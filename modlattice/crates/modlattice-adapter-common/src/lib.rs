//! # modlattice-adapter-common
//!
//! 三契约（REST/CLI/MCP）共享适配基础设施（MLT-ARCH-014）。
//!
//! ## 职责
//!
//! - [`error_mapping`]：17 码统一错误码到 HTTP 状态码 / CLI 退出码的映射表。
//! - [`error_response`]：统一错误响应结构（error_code + message + context + details）。
//! - [`identity_context`]：从各协议身份入口构建可信 `ExecutionContext`。
//! - [`request`]：统一能力请求模型，各协议外层 → `CapabilityRequest`。
//! - [`result`]：统一能力结果模型，`CapabilityResult` → 各协议外层。
//! - [`execution_bridge`]：中立同步有界预算／受理回执接口（四类预算 + 控制保留容量，
//!   B08 §1／§3）；协议 crate 各自做 Tokio 包装，本层不引 async。
//! - [`query_ports`]：读侧中立端口（执行列表／日志 + 资产列表／详情），由宿主转调
//!   真实仓储（B11 剩余 §1）；协议层拿不到领域类型，也复制不了查询语义。
//!
//! ## 非职责
//!
//! 不依赖任何协议框架（HTTP/CLI/MCP SDK）；不实现领域业务规则；不引入 async
//! 运行时（ADR-016）。各协议适配器 crate 引用本 crate 的共享类型与映射函数，
//! 确保同一 Capability 经三种入口产生相同业务语义（ARCH-014 §7.2）。

pub mod error_mapping;
pub mod error_response;
pub mod execution_bridge;
pub mod identity_context;
pub mod ports;
pub mod query_ports;
pub mod request;
pub mod result;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-adapter-common";
