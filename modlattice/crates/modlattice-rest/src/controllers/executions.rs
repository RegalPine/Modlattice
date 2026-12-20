//! `/api/v1/executions` 端点（MLT-14-02）。
//!
//! 提供执行记录的查询、检查、日志、取消接口。
//! 长操作使用 202 Accepted + 轮询模式（ARCH-014 §4.5）。

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use crate::error_handler::{ApiResponse, RestError};
use crate::pagination::{PaginatedResponse, PaginationMeta, PaginationParams};
use crate::routes::AppState;

/// 执行列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListExecutionsParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
    /// 按能力 ID 过滤。
    pub capability_id: Option<String>,
    /// 按状态过滤。
    pub status: Option<String>,
}

/// 执行摘要视图。
#[derive(Debug, Serialize)]
pub struct ExecutionSummary {
    /// 执行 ID。
    pub id: String,
    /// 能力 ID。
    pub capability_id: String,
    /// 能力版本。
    pub capability_version: String,
    /// 执行状态（11 态之一）。
    pub status: String,
    /// 创建时间。
    pub created_at: String,
    /// 完成时间。
    pub completed_at: Option<String>,
}

/// 执行详情视图。
#[derive(Debug, Serialize)]
pub struct ExecutionDetail {
    /// 基础摘要。
    #[serde(flatten)]
    pub summary: ExecutionSummary,
    /// 输入参数。
    pub input: serde_json::Value,
    /// 输出结果。
    pub output: Option<serde_json::Value>,
    /// 错误信息（如有）。
    pub error: Option<serde_json::Value>,
    /// 关联 ID。
    pub correlation_id: Option<String>,
    /// 是否复用。
    pub reused: bool,
}

/// `GET /api/v1/executions` — 列出执行记录。
pub async fn list_executions(
    Query(_params): Query<ListExecutionsParams>,
    State(_state): State<AppState>,
) -> Result<Json<PaginatedResponse<ExecutionSummary>>, RestError> {
    let pagination = PaginationMeta::new(1, 20, 0);
    Ok(Json(PaginatedResponse::new(vec![], pagination)))
}

/// `GET /api/v1/executions/:id` — 获取执行详情。
pub async fn get_execution(
    Path(_execution_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<ExecutionDetail>>, RestError> {
    Err(RestError::Domain(
        modlattice_kernel::error::DomainError::new(
            modlattice_kernel::error::ErrorCategory::NotFound,
            modlattice_kernel::error::code::RESOURCE_NOT_FOUND,
            "Execution not found (endpoint skeleton)".to_string(),
        ),
    ))
}

/// 执行调用请求体（通用能力调用入口）。
#[derive(Debug, Deserialize)]
pub struct ExecuteRequest {
    /// 能力 ID。
    pub capability_id: String,
    /// 能力版本。
    pub capability_version: Option<String>,
    /// 输入参数。
    pub input: serde_json::Value,
    /// 幂等键。
    pub idempotency_key: Option<String>,
}

/// `POST /api/v1/executions` — 调用能力（同步或异步）。
///
/// 同步操作返回 200 + 结果；
/// 长操作返回 202 Accepted + 执行 ID（客户端轮询 `/executions/:id`）。
pub async fn execute_capability(
    State(_state): State<AppState>,
    Json(_body): Json<ExecuteRequest>,
) -> Result<(StatusCode, Json<ApiResponse<serde_json::Value>>), RestError> {
    // 骨架：待接入 CapabilityExecutionService。
    // 当前返回 202 Accepted 表示异步执行已接受。
    let result = serde_json::json!({
        "execution_id": "pending",
        "status": "ACCEPTED",
        "message": "Execution accepted (endpoint skeleton)"
    });
    Ok((StatusCode::ACCEPTED, Json(ApiResponse::success(result))))
}

/// 日志条目。
#[derive(Debug, Serialize)]
pub struct LogEntry {
    /// 时间戳。
    pub timestamp: String,
    /// 级别。
    pub level: String,
    /// 消息。
    pub message: String,
}

/// `GET /api/v1/executions/:id/logs` — 获取执行日志。
pub async fn get_execution_logs(
    Path(_execution_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<LogEntry>>>, RestError> {
    Ok(Json(ApiResponse::success(vec![])))
}

/// `POST /api/v1/executions/:id/cancel` — 取消执行。
pub async fn cancel_execution(
    Path(_execution_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<StatusCode, RestError> {
    // 骨架：待接入 CancellationSignal。
    Ok(StatusCode::ACCEPTED)
}
