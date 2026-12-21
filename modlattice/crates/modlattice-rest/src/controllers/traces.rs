//! `/api/v1/traces` 端点（B08 §291／§6）。
//!
//! 追溯查询与覆盖率由 [`modlattice_adapter_common::ports::TracePort`] 中立端口提供，宿主内部转调
//! `modlattice-traceability::TraceQueryEngine`（B07 §3 真实边）。REST 受依赖门禁
//! 约束不得直接引用 traceability，故经端口暴露真实查询而非各写一份（§6）。
//! 未注入端口一律回 503。

use axum::Json;
use axum::extract::{Path, State};
use serde::Deserialize;

use modlattice_adapter_common::ports::{CoverageView, TraceChainView};

use crate::error_handler::{ApiResponse, RestError};
use crate::routes::AppState;
use crate::typed_query::TypedQuery;

/// 追溯链查询参数（限界：租户／项目／深度）。
#[derive(Debug, Deserialize)]
pub struct TraceParams {
    /// 租户标识。
    #[serde(default = "default_tenant")]
    pub tenant: String,
    /// 项目标识。
    pub project: String,
    /// 最大回溯深度。
    #[serde(default = "default_depth")]
    pub max_depth: usize,
}

fn default_tenant() -> String {
    "local".to_string()
}

fn default_depth() -> usize {
    32
}

/// 覆盖率查询参数。
#[derive(Debug, Deserialize)]
pub struct CoverageParams {
    /// 租户标识。
    #[serde(default = "default_tenant")]
    pub tenant: String,
    /// 项目标识。
    pub project: String,
}

/// `GET /api/v1/traces/:id` — 从需求引用回溯到工程产物的真实追踪链。
pub async fn trace_requirement_to_artifact(
    Path(requirement_ref): Path<String>,
    TypedQuery(params): TypedQuery<TraceParams>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<TraceChainView>>, RestError> {
    let traces = state.traces().cloned().ok_or_else(RestError::unavailable)?;
    let chain = traces.trace_requirement_to_artifact(
        &requirement_ref,
        &params.tenant,
        &params.project,
        params.max_depth,
    )?;
    Ok(Json(ApiResponse::success(chain)))
}

/// `GET /api/v1/traces/coverage` — 计算某项目真实需求覆盖率（真算，不伪造）。
pub async fn coverage(
    TypedQuery(params): TypedQuery<CoverageParams>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<CoverageView>>, RestError> {
    let traces = state.traces().cloned().ok_or_else(RestError::unavailable)?;
    let view = traces.coverage(&params.tenant, &params.project)?;
    Ok(Json(ApiResponse::success(view)))
}
