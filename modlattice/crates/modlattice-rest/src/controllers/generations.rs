//! `/api/v1/generations` 端点（MLT-14-02）。
//!
//! 提供工程生成的计划、执行、差异查看接口。

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use modlattice_adapter_common::query_ports::{
    GenerationDetailView, GenerationDiffView, GenerationSummaryView,
};

use crate::error_handler::{ApiResponse, RestError, require_found};
use crate::pagination::{PaginatedResponse, PaginationParams, paged};
use crate::routes::AppState;
use crate::typed_query::TypedQuery;

/// 生成列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListGenerationsParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
    /// 按项目 ID 过滤（必填：生成记录不按项目检索就会跨项目全表扫）。
    pub project_id: Option<String>,
}

/// 生成计划请求体。
#[derive(Debug, Deserialize)]
pub struct GenerationPlanRequest {
    /// 项目 ID。
    pub project_id: String,
    /// 目标 Prototype ID。
    pub prototype_id: String,
    /// 生成选项。
    pub options: Option<serde_json::Value>,
}

/// 生成计划响应。
#[derive(Debug, Serialize)]
pub struct GenerationPlan {
    /// 计划 ID。
    pub plan_id: String,
    /// 待生成文件列表。
    pub files: Vec<GenerationFileEntry>,
    /// 前置条件检查结果。
    pub guards: Vec<GenerationGuard>,
}

/// 生成文件条目。
#[derive(Debug, Serialize)]
pub struct GenerationFileEntry {
    /// 文件路径。
    pub path: String,
    /// 操作类型（create/update/delete）。
    pub action: String,
}

/// 生成前置条件守卫。
#[derive(Debug, Serialize)]
pub struct GenerationGuard {
    /// 守卫名称。
    pub name: String,
    /// 是否通过。
    pub passed: bool,
    /// 描述。
    pub message: String,
}

/// 生成执行请求体。
#[derive(Debug, Deserialize)]
pub struct GenerationRunRequest {
    /// 计划 ID。
    pub plan_id: String,
    /// 幂等键。
    pub idempotency_key: Option<String>,
}

/// `GET /api/v1/generations` — 列出工程生成记录（按项目检索，最近优先）。
pub async fn list_generations(
    TypedQuery(params): TypedQuery<ListGenerationsParams>,
    State(state): State<AppState>,
) -> Result<Json<PaginatedResponse<GenerationSummaryView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let envelope =
        port.list_generations(params.project_id.as_deref(), params.pagination.page_query())?;
    Ok(Json(paged(envelope, std::convert::identity)))
}

/// `GET /api/v1/generations/:id` — 生成记录详情（真实写入／跳过路径与失败原因）。
pub async fn get_generation(
    Path(generation_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<GenerationDetailView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let detail = require_found(
        port.generation(&generation_id)?,
        &format!("生成记录 {generation_id}"),
    )?;
    Ok(Json(ApiResponse::success(detail)))
}

/// `POST /api/v1/generations/plan` — 创建生成计划。
pub async fn plan_generation(
    State(_state): State<AppState>,
    Json(_body): Json<GenerationPlanRequest>,
) -> Result<Json<ApiResponse<GenerationPlan>>, RestError> {
    Err(RestError::unavailable())
}

/// `POST /api/v1/generations/run` — 执行生成。
pub async fn run_generation(
    State(_state): State<AppState>,
    Json(_body): Json<GenerationRunRequest>,
) -> Result<(StatusCode, Json<ApiResponse<serde_json::Value>>), RestError> {
    Err(RestError::unavailable())
}

/// `GET /api/v1/generations/:id/diff` — 查看生成差异。
///
/// 条目只由已落库的 `written_paths`／`skipped_paths` 构成（写入＝UPDATED、
/// 跳过＝UNCHANGED），不按目录重新比对——那是另一套事实来源。
pub async fn get_generation_diff(
    Path(generation_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<GenerationDiffView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let diff = require_found(
        port.generation_diff(&generation_id)?,
        &format!("生成记录 {generation_id}"),
    )?;
    Ok(Json(ApiResponse::success(diff)))
}
