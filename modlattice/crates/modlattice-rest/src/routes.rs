//! HTTP Router + 路径版本化 `/api/v1/...`（ARCH-014 §4.4）。
//!
//! 组装所有 P0 API 域控制器到统一路由树，并配置安全头与 CORS。

use axum::Router;
use axum::routing::{get, post};
use tower_http::cors::CorsLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;

use crate::controllers::{executions, generations, models, projects, prototypes, schemas};

/// 应用共享状态（供 Local/Server Edition 装配时注入依赖）。
///
/// 骨架阶段仅包含占位字段；后续接入 `CapabilityExecutionService` 等。
#[derive(Clone, Default)]
pub struct AppState {
    /// 保留字段：未来注入 `Arc<dyn CapabilityExecutor>`。
    _placeholder: (),
}

impl AppState {
    /// 构造默认状态。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// 构建完整路由树。
pub fn build_router() -> Router {
    build_router_with_state(AppState::new())
}

/// 构建带自定义状态的完整路由树（供 Local/Server Edition 装配使用）。
pub fn build_router_with_state(state: AppState) -> Router {
    let api_v1 = Router::new()
        // ── 模型域 ──
        .route("/models", get(models::list_models))
        .route("/models/{id}", get(models::get_model))
        .route("/models/{id}/validate", post(models::validate_model))
        .route("/models/{id}/baseline", get(models::get_baseline))
        // ── Schema 域 ──
        .route("/schemas", get(schemas::list_schemas))
        .route("/schemas/{id}", get(schemas::get_schema))
        .route("/schemas/{id}/validate", post(schemas::validate_schema))
        // ── 执行域 ──
        .route("/executions", get(executions::list_executions))
        .route("/executions", post(executions::execute_capability))
        .route("/executions/{id}", get(executions::get_execution))
        .route("/executions/{id}/logs", get(executions::get_execution_logs))
        .route(
            "/executions/{id}/cancel",
            post(executions::cancel_execution),
        )
        // ── Prototype 域 ──
        .route("/prototypes", get(prototypes::list_prototypes))
        .route("/prototypes/{id}", get(prototypes::get_prototype))
        .route(
            "/prototypes/{id}/validate",
            post(prototypes::validate_prototype),
        )
        // ── 工程生成域 ──
        .route("/generations", get(generations::list_generations))
        .route("/generations/plan", post(generations::plan_generation))
        .route("/generations/run", post(generations::run_generation))
        .route(
            "/generations/{id}/diff",
            get(generations::get_generation_diff),
        )
        // ── 项目域 ──
        .route("/projects", get(projects::list_projects))
        .route("/projects/{id}", get(projects::get_project))
        .route("/projects/{id}/sync", post(projects::sync_project));

    // 版本前缀 /api/v1
    let app = Router::new().nest("/api/v1", api_v1);

    // 安全头 + CORS + 请求追踪。
    app.layer(TraceLayer::new_for_http())
        .layer(CorsLayer::new())
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::X_CONTENT_TYPE_OPTIONS,
            axum::http::HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::X_FRAME_OPTIONS,
            axum::http::HeaderValue::from_static("DENY"),
        ))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn router_builds_without_panic() {
        let _router = build_router();
    }

    #[test]
    fn router_with_state_builds_without_panic() {
        let state = AppState::new();
        let _router = build_router_with_state(state);
    }

    #[tokio::test]
    async fn health_check_returns_404_for_unknown_path() {
        let router = build_router();
        // 使用 axum test 工具验证路由存在性。
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let client = reqwest::Client::new();
        // 未知路径应返回 404。
        let resp = client
            .get(format!("http://{addr}/api/v1/nonexistent"))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 404);
    }

    #[tokio::test]
    async fn unassembled_models_endpoint_returns_unavailable() {
        let router = build_router();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let client = reqwest::Client::new();
        let resp = client
            .get(format!("http://{addr}/api/v1/models"))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 503);
        let body: serde_json::Value = resp.json().await.unwrap();
        assert_eq!(body["error_code"], "RESOURCE_UNAVAILABLE");
        assert!(body["execution_id"].is_null());
    }

    #[tokio::test]
    async fn unassembled_executions_post_is_not_accepted() {
        let router = build_router();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let client = reqwest::Client::new();
        let resp = client
            .post(format!("http://{addr}/api/v1/executions"))
            .json(&serde_json::json!({
                "capability_id": "test.capability",
                "input": {}
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 503);
        let body: serde_json::Value = resp.json().await.unwrap();
        assert_eq!(body["error_code"], "RESOURCE_UNAVAILABLE");
        assert!(body["execution_id"].is_null());
    }

    #[tokio::test]
    async fn every_unassembled_endpoint_fails_without_synthetic_success() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, build_router()).await.unwrap();
        });
        let client = reqwest::Client::new();
        for path in [
            "models",
            "models/id",
            "models/id/baseline",
            "schemas",
            "schemas/id",
            "executions",
            "executions/id",
            "executions/id/logs",
            "prototypes",
            "prototypes/id",
            "generations",
            "generations/id/diff",
            "projects",
            "projects/id",
        ] {
            let response = client
                .get(format!("http://{addr}/api/v1/{path}"))
                .header("Origin", "https://untrusted.invalid")
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), 503, "{path}");
            assert!(
                response
                    .headers()
                    .get("access-control-allow-origin")
                    .is_none()
            );
            let body: serde_json::Value = response.json().await.unwrap();
            assert_eq!(body["error_code"], "RESOURCE_UNAVAILABLE", "{path}");
        }
        for (path, body) in [
            ("models/id/validate", serde_json::json!({})),
            ("schemas/id/validate", serde_json::json!({"content": {}})),
            (
                "executions",
                serde_json::json!({"capability_id": "test", "input": {}}),
            ),
            ("executions/id/cancel", serde_json::json!({})),
            ("prototypes/id/validate", serde_json::json!({})),
            (
                "generations/plan",
                serde_json::json!({"project_id": "p", "prototype_id": "t"}),
            ),
            ("generations/run", serde_json::json!({"plan_id": "plan"})),
            ("projects/id/sync", serde_json::json!({})),
        ] {
            let response = client
                .post(format!("http://{addr}/api/v1/{path}"))
                .json(&body)
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), 503, "{path}");
            let body: serde_json::Value = response.json().await.unwrap();
            assert_eq!(body["error_code"], "RESOURCE_UNAVAILABLE", "{path}");
            assert!(body["execution_id"].is_null());
        }
        server.abort();
    }

    #[tokio::test]
    async fn security_headers_present() {
        let router = build_router();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let client = reqwest::Client::new();
        let resp = client
            .get(format!("http://{addr}/api/v1/models"))
            .send()
            .await
            .unwrap();
        assert_eq!(
            resp.headers()
                .get("x-content-type-options")
                .unwrap()
                .to_str()
                .unwrap(),
            "nosniff"
        );
        assert_eq!(
            resp.headers()
                .get("x-frame-options")
                .unwrap()
                .to_str()
                .unwrap(),
            "DENY"
        );
    }
}
