//! `/api/v1/projects` 端点（MLT-14-02）。
//!
//! 提供项目的查询与同步接口。

use axum::Json;
use axum::extract::{Path, Query, State};
use serde::{Deserialize, Serialize};

use crate::error_handler::{ApiResponse, RestError};
use crate::pagination::{PaginatedResponse, PaginationMeta, PaginationParams};
use crate::routes::AppState;

/// 项目列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListProjectsParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
}

/// 项目摘要视图。
#[derive(Debug, Serialize)]
pub struct ProjectSummary {
    /// 项目 ID。
    pub id: String,
    /// 项目名称。
    pub name: String,
    /// 描述。
    pub description: Option<String>,
    /// 创建时间。
    pub created_at: String,
    /// 更新时间。
    pub updated_at: String,
}

/// 项目详情视图。
#[derive(Debug, Serialize)]
pub struct ProjectDetail {
    /// 基础摘要。
    #[serde(flatten)]
    pub summary: ProjectSummary,
    /// 项目根目录。
    pub root_path: String,
    /// 关联模型数量。
    pub model_count: u64,
    /// 关联 Schema 数量。
    pub schema_count: u64,
}

/// `GET /api/v1/projects` — 列出项目。
pub async fn list_projects(
    Query(_params): Query<ListProjectsParams>,
    State(_state): State<AppState>,
) -> Result<Json<PaginatedResponse<ProjectSummary>>, RestError> {
    let pagination = PaginationMeta::new(1, 20, 0);
    Ok(Json(PaginatedResponse::new(vec![], pagination)))
}

/// `GET /api/v1/projects/:id` — 获取项目详情。
pub async fn get_project(
    Path(_project_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<ProjectDetail>>, RestError> {
    Err(RestError::Domain(
        modlattice_kernel::error::DomainError::new(
            modlattice_kernel::error::ErrorCategory::NotFound,
            modlattice_kernel::error::code::RESOURCE_NOT_FOUND,
            "Project not found (endpoint skeleton)".to_string(),
        ),
    ))
}

/// `POST /api/v1/projects/:id/sync` — 同步项目状态。
pub async fn sync_project(
    Path(_project_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, RestError> {
    // 骨架：待接入 project.sync 能力。
    let result = serde_json::json!({ "status": "synced", "changes": [] });
    Ok(Json(ApiResponse::success(result)))
}
