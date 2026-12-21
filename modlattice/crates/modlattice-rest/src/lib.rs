//! # modlattice-rest
//!
//! REST API 适配器（MLT-ARCH-014 §4 / MLT-14-02）。
//!
//! ## 职责
//!
//! - HTTP Router + 路径版本化 `/api/v1/...`。
//! - Authentication Middleware：从 HTTP 请求提取身份 → 可信上下文。
//! - Request Validator：HTTP body → Capability Request 映射。
//! - Capability Adapter：Controller → Capability Executor 调用桥接。
//! - 统一错误响应：HTTP 状态码 + 17 码错误码 + 上下文。
//! - 分页/过滤/排序统一约定。
//! - [`typed_query::TypedQuery`]：查询参数解析失败也走统一 `ErrorResponse` 体。
//!
//! ## 非职责
//!
//! 不实现领域业务规则（经 `CapabilityExecutor` 统一执行，ARCH-014 §2.2）；
//! Controller 不包含领域逻辑（ARCH-014 §4.2）；async 仅限本 crate（ADR-016）。

pub mod capability_bridge;
pub mod controllers;
pub mod error_handler;
pub mod pagination;
pub mod routes;
pub mod typed_query;

/// 稳定 crate 标识。
pub const CRATE_NAME: &str = "modlattice-rest";

/// 构建 REST API 路由（供 Local/Server Edition 装配使用）。
pub fn create_router() -> axum::Router {
    routes::build_router()
}
