//! P0 API 域控制器（MLT-14-02）。
//!
//! 每个子模块对应一个 REST 资源域，handler 函数作为 axum 路由端点。
//! Controller 不包含领域逻辑（ARCH-014 §4.2），仅负责：
//! - HTTP 请求解析（路径参数、查询参数、请求体）
//! - 调用 `CapabilityExecutionService` 或应用服务
//! - 返回统一 JSON 响应

pub mod approvals;
pub mod auth;
pub mod baselines;
pub mod executions;
pub mod generations;
pub mod models;
pub mod projects;
pub mod prototypes;
pub mod requirements;
pub mod schemas;
pub mod traces;
