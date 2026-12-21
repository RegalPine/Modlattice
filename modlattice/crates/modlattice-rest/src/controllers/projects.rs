//! `/api/v1/projects` 端点（MLT-14-02）。
//!
//! 提供项目的查询与同步接口。

use axum::Json;
use axum::extract::{Path, State};
use serde::Deserialize;

use modlattice_adapter_common::query_ports::{ProjectDetailView, ProjectSummaryView};

use crate::error_handler::{ApiResponse, RestError, require_found};
use crate::pagination::{PaginatedResponse, PaginationParams, paged};
use crate::routes::AppState;
use crate::typed_query::TypedQuery;

/// 项目列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListProjectsParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
}

/// `GET /api/v1/projects` — 列出项目。
pub async fn list_projects(
    TypedQuery(params): TypedQuery<ListProjectsParams>,
    State(state): State<AppState>,
) -> Result<Json<PaginatedResponse<ProjectSummaryView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let envelope = port.list_projects(params.pagination.page_query())?;
    Ok(Json(paged(envelope, std::convert::identity)))
}

/// `GET /api/v1/projects/:id` — 获取项目详情。
///
/// `root_path` 只从已绑定的工作区行取（未绑定为 `null`）；旧契约里的
/// `model_count`／`schema_count` 已删——models 表没有项目列，保留它们
/// 只能靠编数字。
pub async fn get_project(
    Path(project_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<ProjectDetailView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let detail = require_found(port.project(&project_id)?, &format!("项目 {project_id}"))?;
    Ok(Json(ApiResponse::success(detail)))
}

/// `POST /api/v1/projects/:id/sync` — 同步项目状态。
pub async fn sync_project(
    Path(_project_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, RestError> {
    Err(RestError::unavailable())
}
