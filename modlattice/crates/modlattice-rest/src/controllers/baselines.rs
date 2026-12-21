//! `/api/v1/baselines` 端点（B08 §291／§6）。
//!
//! Model Baseline 冻结与 Requirement Baseline 冻结都是**已发布的能力**（B04 §4）：
//! 校验成员模型、COMMITTED 修订、摘要、重复项与跨资源访问，返回真实 BaselineId。
//! REST 侧只把 HTTP 请求映射为一次同步能力调用，复用与 CLI／MCP 完全相同的
//! [`modlattice_application::CapabilityExecutionService`] 入口，绝不在此重述冻结规则（§6「不另造业务实现」）。
//! 未装配一律回 503。

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use serde_json::Value;

use modlattice_kernel::EntityId;

use crate::capability_bridge::{ExecutionOutcome, context_from_headers};
use crate::error_handler::{ApiResponse, RestError};
use crate::routes::AppState;

/// 取幂等键：优先用客户端头，缺省生成一次性键以满足 REQUEST_KEY 契约。
fn idempotency_key(headers: &HeaderMap) -> String {
    headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
        .unwrap_or_else(|| format!("rest-{}", EntityId::now_v7().to_text()))
}

/// `POST /api/v1/baselines/model` — 冻结 Model Baseline（真实写库）。
pub async fn create_model_baseline(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<ApiResponse<ExecutionOutcome>>, RestError> {
    let execution = state
        .execution()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let context = context_from_headers(&headers);
    let result = execution
        .execute(
            &context,
            "model.baseline.create",
            "1.0.0",
            body,
            Some(idempotency_key(&headers)),
        )
        .map_err(|err| RestError::from_domain(err.source))?;
    Ok(Json(ApiResponse::success(ExecutionOutcome::from_result(
        &result,
    ))))
}

/// `POST /api/v1/baselines/requirement` — 冻结 Requirement Baseline（真实写库）。
pub async fn freeze_requirement_baseline(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<ApiResponse<ExecutionOutcome>>, RestError> {
    let execution = state
        .execution()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let context = context_from_headers(&headers);
    let result = execution
        .execute(
            &context,
            "requirement.baseline.freeze",
            "1.0.0",
            body,
            Some(idempotency_key(&headers)),
        )
        .map_err(|err| RestError::from_domain(err.source))?;
    Ok(Json(ApiResponse::success(ExecutionOutcome::from_result(
        &result,
    ))))
}
