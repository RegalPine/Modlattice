//! `/api/v1/models` 端点（MLT-14-02）。
//!
//! 提供模型的查询、检查、验证等 REST 接口。
//! Controller 仅做 HTTP↔能力 映射，领域逻辑由 Capability Executor 处理。

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use crate::error_handler::{ApiResponse, RestError};
use crate::pagination::{PaginatedResponse, PaginationMeta, PaginationParams};
use crate::routes::AppState;

/// 模型列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListModelsParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
    /// 按 Schema 类型过滤。
    pub schema_type: Option<String>,
}

/// 模型摘要视图。
#[derive(Debug, Serialize)]
pub struct ModelSummary {
    /// 模型 ID。
    pub id: String,
    /// 模型名称。
    pub name: String,
    /// 关联 Schema ID。
    pub schema_id: String,
    /// 模型版本。
    pub version: String,
    /// 创建时间（ISO 8601）。
    pub created_at: String,
    /// 更新时间（ISO 8601）。
    pub updated_at: String,
}

/// 模型详情视图。
#[derive(Debug, Serialize)]
pub struct ModelDetail {
    /// 基础摘要。
    #[serde(flatten)]
    pub summary: ModelSummary,
    /// 模型内容（JSON）。
    pub content: serde_json::Value,
    /// 验证状态。
    pub validation_status: String,
    /// 验证结果（如有）。
    pub validation_result: Option<serde_json::Value>,
}

/// `GET /api/v1/models` — 列出模型。
pub async fn list_models(
    Query(_params): Query<ListModelsParams>,
    State(_state): State<AppState>,
) -> Result<Json<PaginatedResponse<ModelSummary>>, RestError> {
    // 骨架：待接入 Capability Executor 或 Repository Port。
    // 当前返回空列表，结构已就绪。
    let pagination = PaginationMeta::new(1, 20, 0);
    Ok(Json(PaginatedResponse::new(vec![], pagination)))
}

/// `GET /api/v1/models/:id` — 获取模型详情。
pub async fn get_model(
    Path(model_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<ModelDetail>>, RestError> {
    // 骨架：待接入 Repository Port。
    let _ = model_id;
    Err(RestError::Domain(
        modlattice_kernel::error::DomainError::new(
            modlattice_kernel::error::ErrorCategory::NotFound,
            modlattice_kernel::error::code::RESOURCE_NOT_FOUND,
            "Model not found (endpoint skeleton)".to_string(),
        ),
    ))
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
    // 骨架：待接入 model.validate 能力。
    let result = ValidationResult {
        valid: true,
        diagnostics: vec![],
        execution_id: None,
    };
    Ok((StatusCode::OK, Json(ApiResponse::success(result))))
}

/// `GET /api/v1/models/:id/baseline` — 获取模型基线信息。
pub async fn get_baseline(
    Path(_model_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, RestError> {
    // 骨架：待接入 Repository Port。
    Err(RestError::Domain(
        modlattice_kernel::error::DomainError::new(
            modlattice_kernel::error::ErrorCategory::NotFound,
            modlattice_kernel::error::code::RESOURCE_NOT_FOUND,
            "Baseline not found (endpoint skeleton)".to_string(),
        ),
    ))
}
