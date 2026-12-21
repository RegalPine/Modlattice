//! `/api/v1/models` 端点（MLT-14-02）。
//!
//! 提供模型的查询、检查、验证等 REST 接口。
//! Controller 仅做 HTTP↔能力 映射，领域逻辑由 Capability Executor 处理。

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use modlattice_adapter_common::query_ports::{ModelDetailView, ModelSummaryView};

use crate::error_handler::{ApiResponse, RestError, require_found};
use crate::pagination::{PaginatedResponse, PaginationParams, paged};
use crate::routes::AppState;
use crate::typed_query::TypedQuery;

/// 模型列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListModelsParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
    /// 按 Schema 类型过滤（即模型类型键）。
    pub schema_type: Option<String>,
}

/// `GET /api/v1/models` — 列出模型（B11 剩余 §1）。
///
/// 视图直接用中立端口类型（与 [`crate::controllers::approvals`]／[`crate::controllers::traces`]
/// 同手法）：两处各定义一个同形结构只会让契约漂移。
pub async fn list_models(
    TypedQuery(params): TypedQuery<ListModelsParams>,
    State(state): State<AppState>,
) -> Result<Json<PaginatedResponse<ModelSummaryView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let envelope = port.list_models(
        params.schema_type.as_deref(),
        params.pagination.page_query(),
    )?;
    Ok(Json(paged(envelope, std::convert::identity)))
}

/// `GET /api/v1/models/:id` — 获取模型详情（真实回读当前修订内容与验证结果）。
pub async fn get_model(
    Path(model_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<ModelDetailView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let detail = require_found(port.model(&model_id)?, &format!("模型 {model_id}"))?;
    Ok(Json(ApiResponse::success(detail)))
}

/// 模型验证请求体。
#[derive(Debug, Deserialize)]
pub struct ValidateModelRequest {
    /// 要验证的模型内容（可选，不提供则验证已存储版本）。
    pub content: Option<serde_json::Value>,
    /// 严格模式。
    pub strict: Option<bool>,
}

/// 验证结果响应。
#[derive(Debug, Serialize)]
pub struct ValidationResult {
    /// 是否通过。
    pub valid: bool,
    /// 诊断列表。
    pub diagnostics: Vec<ValidationDiagnostic>,
    /// 执行 ID（关联审计）。
    pub execution_id: Option<String>,
}

/// 单条诊断信息。
#[derive(Debug, Serialize)]
pub struct ValidationDiagnostic {
    /// 严重级别。
    pub severity: String,
    /// 诊断消息。
    pub message: String,
    /// 路径（模型内的定位）。
    pub path: Option<String>,
}

/// `POST /api/v1/models/:id/validate` — 验证模型。
pub async fn validate_model(
    Path(_model_id): Path<String>,
    State(_state): State<AppState>,
    Json(_body): Json<ValidateModelRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ValidationResult>>), RestError> {
    Err(RestError::unavailable())
}

/// `GET /api/v1/models/:id/baseline` — 获取模型基线信息。
pub async fn get_baseline(
    Path(_model_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, RestError> {
    Err(RestError::unavailable())
}
