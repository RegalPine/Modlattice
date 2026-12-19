//! 能力应用服务（MLT-IMPL-07 §12 `modlattice-application/capability/*`）。
//!
//! ## 三个服务的边界
//!
//! | 服务 | 负责 | 明确不负责 |
//! |---|---|---|
//! | [`CapabilityRegistrationService`] | 契约登记与状态推进 | 执行能力、判定授权 |
//! | [`CapabilityDiscoveryService`] | 对外发现、按版本解析、定义/实现对账 | 替调用方选版本、放宽隐藏项 |
//! | [`CapabilityExecutionService`] | 把协议层输入收成执行请求并交给执行器 | 构造身份、跳过流水线 |
//!
//! ## 为什么这里只吃端口
//!
//! ADR-005 要求应用服务是唯一能力入口，MLT-IMPL-02 §5.2 又禁止
//! `application → runtime`（装配方向相反）。因此本模块**只依赖
//! `modlattice-capability` 定义的端口 trait**，SQLite 适配与接线全由
//! `modlattice-runtime` 注入。这让「换存储」和「加协议适配器」都不需要改用例代码。
//!
//! ## 用例逻辑的归属
//!
//! 领域规则（TaskFlow 的七条规则一类）在 `modlattice-schema` 的语义/引用校验层，
//! 不在这里；这里只做**编排**：取契约、组请求、贴用例名、投影结论（ADR-005 末段
//! 「Handler 只做契约转换」的对偶）。

pub mod discovery_service;
pub mod execution_service;
pub mod registration_service;

pub use discovery_service::CapabilityDiscoveryService;
pub use execution_service::CapabilityExecutionService;
pub use registration_service::CapabilityRegistrationService;
