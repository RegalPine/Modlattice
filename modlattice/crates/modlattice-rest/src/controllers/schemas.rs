//! `/api/v1/schemas` 端点（MLT-14-02）。
//!
//! 提供 Schema Catalog 的查询与验证接口。

use axum::Json;
use axum::extract::{Path, Query, State};
use serde::{Deserialize, Serialize};

use crate::error_handler::{ApiResponse, RestError};
use crate::pagination::{PaginatedResponse, PaginationMeta, PaginationParams};
use crate::routes::AppState;

/// Schema 列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListSchemasParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
    /// 按 Schema 类别过滤。
    pub category: Option<String>,
}

/// Schema 摘要视图。
#[derive(Debug, Serialize)]
pub struct SchemaSummary {
    /// Schema ID。
    pub id: String,
    /// Schema 名称。
    pub name: String,
    /// 版本。
    pub version: String,
    /// 类别。
    pub category: String,
    /// 状态（active/deprecated）。
    pub status: String,
    /// 创建时间。
    pub created_at: String,
}

/// Schema 详情视图。
#[derive(Debug, Serialize)]
pub struct SchemaDetail {
    /// 基础摘要。
    #[serde(flatten)]
    pub summary: SchemaSummary,
    /// JSON Schema 定义。
    pub definition: serde_json::Value,
    /// 描述。
    pub description: Option<String>,
}

/// `GET /api/v1/schemas` — 列出 Schema。
pub async fn list_schemas(
    Query(_params): Query<ListSchemasParams>,
    State(_state): State<AppState>,
) -> Result<Json<PaginatedResponse<SchemaSummary>>, RestError> {
    let pagination = PaginationMeta::new(1, 20, 0);
    Ok(Json(PaginatedResponse::new(vec![], pagination)))
}

/// `GET /api/v1/schemas/:id` — 获取 Schema 详情。
pub async fn get_schema(
    Path(_schema_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<SchemaDetail>>, RestError> {
    Err(RestError::Domain(
        modlattice_kernel::error::DomainError::new(
            modlattice_kernel::error::ErrorCategory::NotFound,
            modlattice_kernel::error::code::RESOURCE_NOT_FOUND,
            "Schema not found (endpoint skeleton)".to_string(),
        ),
    ))
}

/// Schema 验证请求体。
#[derive(Debug, Deserialize)]
pub struct ValidateSchemaRequest {
    /// 要验证的内容。
    pub content: serde_json::Value,
}

/// Schema 验证结果。
#[derive(Debug, Serialize)]
pub struct SchemaValidationResult {
    /// 是否有效。
    pub valid: bool,
    /// 错误列表。
    pub errors: Vec<String>,
}

/// `POST /api/v1/schemas/:id/validate` — 验证内容是否符合 Schema。
pub async fn validate_schema(
    Path(_schema_id): Path<String>,
    State(_state): State<AppState>,
    Json(_body): Json<ValidateSchemaRequest>,
) -> Result<Json<ApiResponse<SchemaValidationResult>>, RestError> {
    // 骨架：待接入 schema.validate 能力。
    let result = SchemaValidationResult {
        valid: true,
        errors: vec![],
    };
    Ok(Json(ApiResponse::success(result)))
}
