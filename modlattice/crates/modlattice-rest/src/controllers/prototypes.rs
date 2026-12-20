//! `/api/v1/prototypes` 端点（MLT-14-02）。
//!
//! 提供 Prototype 的查询与检查接口。

use axum::Json;
use axum::extract::{Path, Query, State};
use serde::{Deserialize, Serialize};

use crate::error_handler::{ApiResponse, RestError};
use crate::pagination::{PaginatedResponse, PaginationMeta, PaginationParams};
use crate::routes::AppState;

/// Prototype 列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListPrototypesParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
    /// 按目标平台过滤。
    pub platform: Option<String>,
}

/// Prototype 摘要视图。
#[derive(Debug, Serialize)]
pub struct PrototypeSummary {
    /// Prototype ID。
    pub id: String,
    /// 名称。
    pub name: String,
    /// 版本。
    pub version: String,
    /// 目标平台。
    pub platform: String,
    /// 状态。
    pub status: String,
    /// 创建时间。
    pub created_at: String,
}

/// Prototype 详情视图。
#[derive(Debug, Serialize)]
pub struct PrototypeDetail {
    /// 基础摘要。
    #[serde(flatten)]
    pub summary: PrototypeSummary,
    /// 描述。
    pub description: Option<String>,
    /// 元数据。
    pub metadata: serde_json::Value,
}

/// `GET /api/v1/prototypes` — 列出 Prototype。
pub async fn list_prototypes(
    Query(_params): Query<ListPrototypesParams>,
    State(_state): State<AppState>,
) -> Result<Json<PaginatedResponse<PrototypeSummary>>, RestError> {
    let pagination = PaginationMeta::new(1, 20, 0);
    Ok(Json(PaginatedResponse::new(vec![], pagination)))
}

/// `GET /api/v1/prototypes/:id` — 获取 Prototype 详情。
pub async fn get_prototype(
    Path(_prototype_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<PrototypeDetail>>, RestError> {
    Err(RestError::Domain(
        modlattice_kernel::error::DomainError::new(
            modlattice_kernel::error::ErrorCategory::NotFound,
            modlattice_kernel::error::code::RESOURCE_NOT_FOUND,
            "Prototype not found (endpoint skeleton)".to_string(),
        ),
    ))
}

/// `POST /api/v1/prototypes/:id/validate` — 验证 Prototype。
pub async fn validate_prototype(
    Path(_prototype_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, RestError> {
    // 骨架：待接入 prototype.validate 能力。
    let result = serde_json::json!({ "valid": true, "diagnostics": [] });
    Ok(Json(ApiResponse::success(result)))
}
