//! `/api/v1/schemas` 端点（MLT-14-02）。
//!
//! 提供 Schema Catalog 的查询与验证接口。

use axum::Json;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};

use modlattice_adapter_common::query_ports::{SchemaDetailView, SchemaSummaryView};

use crate::error_handler::{ApiResponse, RestError, require_found};
use crate::pagination::{PaginatedResponse, PaginationParams, paged};
use crate::routes::AppState;
use crate::typed_query::TypedQuery;

/// Schema 列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListSchemasParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
    /// 按 Schema 类别过滤——即模型类型键（注册表只有 `find_by_model_type`
    /// 一种分页查询形状，不给条件就等于目录全表扫，故端口会直接拒 400）。
    pub category: Option<String>,
}

/// `GET /api/v1/schemas` — 列出 Schema。
pub async fn list_schemas(
    TypedQuery(params): TypedQuery<ListSchemasParams>,
    State(state): State<AppState>,
) -> Result<Json<PaginatedResponse<SchemaSummaryView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let envelope = port.list_schemas(params.category.as_deref(), params.pagination.page_query())?;
    Ok(Json(paged(envelope, std::convert::identity)))
}

/// `GET /api/v1/schemas/:id` — 获取 Schema 详情（按已登记的最新版本回读定义正文）。
pub async fn get_schema(
    Path(schema_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<SchemaDetailView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let detail = require_found(port.schema(&schema_id)?, &format!("Schema {schema_id}"))?;
    Ok(Json(ApiResponse::success(detail)))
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
    Err(RestError::unavailable())
}
