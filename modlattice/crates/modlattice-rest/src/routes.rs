//! HTTP Router + 路径版本化 `/api/v1/...`（ARCH-014 §4.4）。
//!
//! 组装所有 P0 API 域控制器到统一路由树，并配置安全头与 CORS。

use axum::Router;
use axum::http::{HeaderName, HeaderValue, Method};
use axum::routing::{get, post};
use std::sync::Arc;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;

use modlattice_adapter_common::execution_bridge::ExecutionAdmission;
use modlattice_adapter_common::ports::{ApprovalPort, AuthPort, TracePort};
use modlattice_adapter_common::query_ports::{AssetQueryPort, ExecutionQueryPort};
use modlattice_application::{CapabilityExecutionService, RequirementStore};
use modlattice_kernel::TenantId;

use crate::controllers::{
    approvals, auth, baselines, executions, generations, models, projects, prototypes,
    requirements, schemas, traces,
};

/// 应用共享状态（供 Local/Server Edition 装配时注入依赖）。
///
/// B08 §6：`AppState` 持有**真实应用服务**与三协议共享的可信入口，
/// 而非在各适配器里复制业务规则：
/// - [`ExecutionAdmission`]：有界受理与持久派发（异步执行主链路）。
/// - [`CapabilityExecutionService`]：同步能力执行（requirement/baseline 等资源写入）。
/// - [`TracePort`]／[`ApprovalPort`]／[`AuthPort`]：由宿主注入、转调真实
///   traceability／security 服务的中立查询端口。
/// - [`ExecutionQueryPort`]／[`AssetQueryPort`]：B11 剩余 §1 的列表／详情／日志读侧，
///   实现同样只转调真实仓储（REST 受依赖门禁约束不得直接持仓储）。
///
/// §十一 A3：`tenant` 是**宿主租户权威**，与请求头无关。存储收敛为 SQLite 单库后
/// 数据库层无 RLS 兜底，租户作用域是跨租户隔离的唯一防线，因此协议层只接受
/// 「已验证会话携带的租户」或「宿主声明的租户」，不得拿客户端自报的 `x-tenant`
/// 当信任输入（那既能把执行行归到任意租户，也能轮换租户绕过按租户预算）。
///
/// 骨架（未注入）时对应端点一律回 503 而非伪成功。
#[derive(Clone, Default)]
pub struct AppState {
    /// 有界受理与持久派发的共享可信入口（None 表示尚未装配）。
    admission: Option<Arc<dyn ExecutionAdmission>>,
    /// 同步能力执行入口（None 表示尚未装配）。
    execution: Option<Arc<CapabilityExecutionService>>,
    /// 需求资产仓储读用例（供 GET 真实回读落库产物；None 表示尚未装配）。
    requirement_store: Option<Arc<RequirementStore>>,
    /// 追溯查询端口（None 表示尚未装配）。
    traces: Option<Arc<dyn TracePort>>,
    /// 审批端口（None 表示尚未装配）。
    approvals: Option<Arc<dyn ApprovalPort>>,
    /// 认证端口（None 表示尚未装配）。
    auth: Option<Arc<dyn AuthPort>>,
    /// 执行读侧端口（None 表示尚未装配）。
    executions: Option<Arc<dyn ExecutionQueryPort>>,
    /// 资产读侧端口（None 表示尚未装配）。
    assets: Option<Arc<dyn AssetQueryPort>>,
    /// 宿主租户权威（None 表示宿主未声明；带租户作用域的端点据此回 503）。
    tenant: Option<TenantId>,
}

impl AppState {
    /// 构造未装配状态（所有业务端点回 503）。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 注入真实受理入口（Local/Server 宿主装配时使用）。
    #[must_use]
    pub fn with_admission(admission: Arc<dyn ExecutionAdmission>) -> Self {
        Self {
            admission: Some(admission),
            ..Self::default()
        }
    }

    /// 注入真实同步能力执行入口与需求仓储读用例（供 Local/Server 宿主装配时使用）。
    #[must_use]
    pub fn with_execution(
        mut self,
        execution: Arc<CapabilityExecutionService>,
        requirement_store: Arc<RequirementStore>,
    ) -> Self {
        self.execution = Some(execution);
        self.requirement_store = Some(requirement_store);
        self
    }

    /// 注入治理类中立查询／认证端口（宿主转调真实服务）。
    #[must_use]
    pub fn with_governance(mut self, traces: Arc<dyn TracePort>, auth: Arc<dyn AuthPort>) -> Self {
        self.traces = Some(traces);
        self.auth = Some(auth);
        self
    }

    /// 注入读侧列表／详情／日志端口（B11 剩余 §1）。
    #[must_use]
    pub fn with_queries(
        mut self,
        executions: Arc<dyn ExecutionQueryPort>,
        assets: Arc<dyn AssetQueryPort>,
    ) -> Self {
        self.executions = Some(executions);
        self.assets = Some(assets);
        self
    }

    /// 注入审批端口（B10 作废后由单库 `approvals` 表承接，不再回 503）。
    #[must_use]
    pub fn with_approvals(mut self, approvals: Arc<dyn ApprovalPort>) -> Self {
        self.approvals = Some(approvals);
        self
    }

    /// 注入宿主租户权威（§十一 A3：单租户宿主如 Local Edition 声明自身租户）。
    ///
    /// 未调本方法的宿主，其作用域读端点一律回 503（宁可服务不可用，不开一个
    /// 「无租户就能读全库」的旁路）；多租户宿主不得声明单一权威，只能依赖会话租户。
    #[must_use]
    pub fn with_tenant_authority(mut self, tenant: TenantId) -> Self {
        self.tenant = Some(tenant);
        self
    }

    /// 取受理入口；未装配即 `None`（handler 据此回 503）。
    #[must_use]
    pub fn admission(&self) -> Option<&Arc<dyn ExecutionAdmission>> {
        self.admission.as_ref()
    }

    /// 取同步能力执行入口。
    #[must_use]
    pub fn execution(&self) -> Option<&Arc<CapabilityExecutionService>> {
        self.execution.as_ref()
    }

    /// 取需求资产仓储读用例（GET 真实回读）。
    #[must_use]
    pub fn requirement_store(&self) -> Option<&Arc<RequirementStore>> {
        self.requirement_store.as_ref()
    }

    /// 取追溯查询端口。
    #[must_use]
    pub fn traces(&self) -> Option<&Arc<dyn TracePort>> {
        self.traces.as_ref()
    }

    /// 取审批端口。
    #[must_use]
    pub fn approvals(&self) -> Option<&Arc<dyn ApprovalPort>> {
        self.approvals.as_ref()
    }

    /// 取认证端口。
    #[must_use]
    pub fn auth(&self) -> Option<&Arc<dyn AuthPort>> {
        self.auth.as_ref()
    }

    /// 取执行读侧端口。
    #[must_use]
    pub fn executions(&self) -> Option<&Arc<dyn ExecutionQueryPort>> {
        self.executions.as_ref()
    }

    /// 取资产读侧端口。
    #[must_use]
    pub fn assets(&self) -> Option<&Arc<dyn AssetQueryPort>> {
        self.assets.as_ref()
    }

    /// 取宿主租户权威（未声明为 `None`）。
    #[must_use]
    pub fn tenant_authority(&self) -> Option<&TenantId> {
        self.tenant.as_ref()
    }
}

/// 构建完整路由树。
pub fn build_router() -> Router {
    build_router_with_state(AppState::new())
}

/// 构建带自定义状态的完整路由树（供 Local/Server Edition 装配使用）。
///
/// 不放行任何跨域来源；需要浏览器端直连时改用
/// [`build_router_with_state_and_origins`] 显式给出白名单。
pub fn build_router_with_state(state: AppState) -> Router {
    build_router_with_state_and_origins(state, &[])
}

/// 构建带自定义状态与显式跨域来源白名单的完整路由树。
///
/// `allowed_origins` 为完整 `Origin` 值（如 `http://127.0.0.1:5173`），按条目精确
/// 匹配，不用 permissive 通配；空白名单等价于不放行任何跨域来源（B11 §1：Web
/// 工作台直连本地宿主时由宿主显式放行）。
pub fn build_router_with_state_and_origins(state: AppState, allowed_origins: &[String]) -> Router {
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
            "/prototypes/{id}/versions/{version}/package",
            get(prototypes::get_prototype_package),
        )
        .route(
            "/prototypes/{id}/validate",
            post(prototypes::validate_prototype),
        )
        // ── 工程生成域 ──
        .route("/generations", get(generations::list_generations))
        .route("/generations/plan", post(generations::plan_generation))
        .route("/generations/run", post(generations::run_generation))
        .route("/generations/{id}", get(generations::get_generation))
        .route(
            "/generations/{id}/diff",
            get(generations::get_generation_diff),
        )
        // ── 项目域 ──
        .route("/projects", get(projects::list_projects))
        .route("/projects/{id}", get(projects::get_project))
        .route("/projects/{id}/sync", post(projects::sync_project))
        // ── 需求域（B08 §291：经共享能力执行入口驱动真实 P0 工作流）──
        .route(
            "/requirements/models",
            post(requirements::create_requirement),
        )
        .route(
            "/requirements/models/{id}",
            get(requirements::read_requirement),
        )
        .route("/requirements/sources", post(requirements::import_source))
        // ── 基线域 ──
        .route("/baselines/model", post(baselines::create_model_baseline))
        .route(
            "/baselines/requirement",
            post(baselines::freeze_requirement_baseline),
        )
        // ── 追溯域（经中立端口转调 traceability）──
        .route("/traces/{id}", get(traces::trace_requirement_to_artifact))
        .route("/traces/coverage", get(traces::coverage))
        // ── 审批域 ──
        .route("/approvals", get(approvals::list_approvals))
        .route("/approvals/{id}/decision", post(approvals::decide))
        // ── 认证域 ──
        .route("/auth/sessions", post(auth::create_session))
        .route("/auth/verify", get(auth::verify))
        .route("/auth/sessions/{id}", axum::routing::delete(auth::revoke));

    // 版本前缀 /api/v1
    let app = Router::new().nest("/api/v1", api_v1);

    // 安全头 + CORS + 请求追踪。
    app.layer(TraceLayer::new_for_http())
        .layer(cors_layer(allowed_origins))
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

/// 按显式白名单构建 CORS 层。
///
/// 空白名单返回默认层（不放行任何跨域来源，保持既有安全默认）；非空时只放行
/// 列出的来源，并只允许本 API 契约实际使用的方法与请求头，不启用凭据（会话令牌
/// 走 `Authorization` 头，不依赖 Cookie）。非法条目被忽略，等价于不放行。
fn cors_layer(allowed_origins: &[String]) -> CorsLayer {
    let origins: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter_map(|origin| HeaderValue::from_str(origin.trim()).ok())
        .filter(|origin| !origin.is_empty())
        .collect();
    if origins.is_empty() {
        return CorsLayer::new();
    }
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
        .allow_headers([
            HeaderName::from_static("authorization"),
            HeaderName::from_static("content-type"),
            HeaderName::from_static("idempotency-key"),
            // 仍列入白名单以不破坏已有工作台预检，但服务端**不再据它作信任判定**
            // （§十一 A3：租户权威只来自已验证会话或宿主配置）。
            HeaderName::from_static("x-tenant"),
            HeaderName::from_static("x-actor-id"),
            HeaderName::from_static("x-workspace-id"),
            HeaderName::from_static("x-correlation-id"),
        ])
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
            "prototypes/id/versions/1.0.0/package",
            "generations",
            "generations/id",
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

    /// B11 §1：显式白名单只放行列出的来源，白名单外来源仍无跨域许可。
    #[tokio::test]
    async fn allowlisted_origin_is_allowed_and_others_are_not() {
        let router = build_router_with_state_and_origins(
            AppState::new(),
            &["http://127.0.0.1:5173".to_string()],
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let client = reqwest::Client::new();
        let allowed = client
            .get(format!("http://{addr}/api/v1/models"))
            .header("Origin", "http://127.0.0.1:5173")
            .send()
            .await
            .unwrap();
        assert_eq!(allowed.status(), 503);
        assert_eq!(
            allowed
                .headers()
                .get("access-control-allow-origin")
                .unwrap()
                .to_str()
                .unwrap(),
            "http://127.0.0.1:5173"
        );

        let denied = client
            .get(format!("http://{addr}/api/v1/models"))
            .header("Origin", "https://untrusted.invalid")
            .send()
            .await
            .unwrap();
        assert!(
            denied
                .headers()
                .get("access-control-allow-origin")
                .is_none(),
            "白名单外来源不得被放行"
        );
    }

    /// B11 §1：白名单来源的预检被应答，且只声明契约实际使用的方法与请求头。
    #[tokio::test]
    async fn preflight_from_allowlisted_origin_is_answered() {
        let router = build_router_with_state_and_origins(
            AppState::new(),
            &["http://127.0.0.1:5173".to_string()],
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let client = reqwest::Client::new();
        let resp = client
            .request(
                reqwest::Method::OPTIONS,
                format!("http://{addr}/api/v1/auth/sessions"),
            )
            .header("Origin", "http://127.0.0.1:5173")
            .header("Access-Control-Request-Method", "POST")
            .header(
                "Access-Control-Request-Headers",
                "authorization,content-type,idempotency-key",
            )
            .send()
            .await
            .unwrap();

        assert!(resp.status().is_success(), "预检应被应答");
        assert_eq!(
            resp.headers()
                .get("access-control-allow-origin")
                .unwrap()
                .to_str()
                .unwrap(),
            "http://127.0.0.1:5173"
        );
        let methods = resp
            .headers()
            .get("access-control-allow-methods")
            .unwrap()
            .to_str()
            .unwrap()
            .to_uppercase();
        assert!(methods.contains("POST"), "methods: {methods}");
        let headers = resp
            .headers()
            .get("access-control-allow-headers")
            .unwrap()
            .to_str()
            .unwrap()
            .to_lowercase();
        for expected in ["authorization", "content-type", "idempotency-key"] {
            assert!(headers.contains(expected), "headers: {headers}");
        }
        assert!(
            resp.headers()
                .get("access-control-allow-credentials")
                .is_none(),
            "令牌走 Authorization 头，不启用凭据"
        );
    }

    /// 分页查询参数是数字（ARCH-014 §4.6），而 query string 恒为字符串：
    /// 必须能解析并走到 handler（此处未装配回 503），不得退化成 400；
    /// 非法数字仍须被拒，且**必须走统一 `ErrorResponse` 契约体**（B11 剩余 §2）。
    #[tokio::test]
    async fn numeric_pagination_query_params_are_parsed() {
        let router = build_router();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let client = reqwest::Client::new();
        for query in [
            "page=1&page_size=20",
            "page=2",
            "page_size=50",
            "sort_by=name&sort_order=asc",
            "page=2&page_size=50&sort_by=name",
        ] {
            let response = client
                .get(format!("http://{addr}/api/v1/projects?{query}"))
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), 503, "{query}");
            let body: serde_json::Value = response.json().await.unwrap();
            assert_eq!(body["error_code"], "RESOURCE_UNAVAILABLE", "{query}");
        }

        for query in [
            "page=abc",
            "page_size=-1",
            "page=1.5",
            "page=99999999999999",
        ] {
            let invalid = client
                .get(format!("http://{addr}/api/v1/projects?{query}"))
                .send()
                .await
                .unwrap();
            assert_eq!(invalid.status(), 400, "非法数字必须被拒：{query}");
            // 关键契约点：不再是纯文本，而是带稳定码的 JSON 体。
            assert_eq!(
                invalid
                    .headers()
                    .get("content-type")
                    .unwrap()
                    .to_str()
                    .unwrap(),
                "application/json",
                "{query}"
            );
            let body: serde_json::Value = invalid.json().await.unwrap();
            assert_eq!(body["error_code"], "INVALID_ARGUMENT", "{query}");
            assert!(
                body["message"].as_str().unwrap().contains("分页参数"),
                "应保留可诊断原因：{body}"
            );
            assert!(body["execution_id"].is_null(), "{query}");
        }
    }

    /// 缺必填查询参数也走契约体（不再是 axum 默认的裸文本 400）。
    #[tokio::test]
    async fn missing_required_query_param_returns_contract_error_body() {
        let router = build_router();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let client = reqwest::Client::new();
        let response = client
            .get(format!("http://{addr}/api/v1/approvals"))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 400, "缺 principal 不得当作空主体继续跑");
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["error_code"], "INVALID_ARGUMENT");
        assert!(
            body["message"].as_str().unwrap().contains("principal"),
            "应指出缺哪个字段：{body}"
        );
    }
}
