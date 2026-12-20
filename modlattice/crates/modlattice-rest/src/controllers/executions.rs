//! `/api/v1/executions` 端点（MLT-14-02）。
//!
//! 提供执行记录的受理、查询、取消接口。异步受理使用 202 Accepted + 轮询模式
//! （ARCH-014 §4.5、B08 §1）；查询与取消复用**三协议共享的可信受理入口**
//! [`ExecutionAdmission`]（B08 §5／§6），不各写一份业务判定。
//!
//! 未装配（`AppState` 无 `admission`）时一律回 503，绝不返回合成成功（B08 纪律）。

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use serde::{Deserialize, Serialize};

use modlattice_adapter_common::execution_bridge::{AdmissionCommand, AdmissionStatus, Receipt};
use modlattice_kernel::{ActorId, CorrelationId, EntityId, WorkspaceId};

use crate::error_handler::{ApiResponse, RestError};
use crate::pagination::{PaginatedResponse, PaginationParams};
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
}

/// 执行详情视图（由 [`AdmissionStatus`] 快照投影，与 CLI／MCP 逐字段一致，B08 §5）。
#[derive(Debug, Serialize)]
pub struct ExecutionDetail {
    /// 执行 ID。
    pub execution_id: String,
    /// 执行状态。
    pub status: String,
    /// 能力 ID。
    pub capability_id: String,
    /// 能力版本。
    pub capability_version: String,
    /// 关联链标识。
    pub correlation_id: String,
    /// 父执行（可空）。
    pub parent_execution_id: Option<String>,
    /// 输入摘要（产物引用）。
    pub input_digest: Option<String>,
    /// 输出摘要（成功时非空）。
    pub output_digest: Option<String>,
    /// 稳定错误码（失败／拒绝类终态非空）。
    pub error_code: Option<String>,
}

impl From<AdmissionStatus> for ExecutionDetail {
    fn from(status: AdmissionStatus) -> Self {
        Self {
            execution_id: status.execution_id,
            status: status.status,
            capability_id: status.capability_id,
            capability_version: status.capability_version,
            correlation_id: status.correlation_id,
            parent_execution_id: status.parent_execution_id,
            input_digest: status.input_digest,
            output_digest: status.output_digest,
            error_code: status.error_code,
        }
    }
}

/// 受理请求携带的身份头部（Local Edition 单用户：缺省时由服务端生成合法 UUID）。
fn header_str(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

/// 从请求体 + 头部构建中性受理命令（B08 §1：字段来自已认证调用上下文）。
fn admission_command(headers: &HeaderMap, body: ExecuteRequest) -> AdmissionCommand {
    AdmissionCommand {
        capability_id: body.capability_id,
        capability_version: body
            .capability_version
            .unwrap_or_else(|| "1.0.0".to_string()),
        tenant: header_str(headers, "x-tenant").unwrap_or_else(|| "local".to_string()),
        actor_id: header_str(headers, "x-actor-id")
            .unwrap_or_else(|| ActorId::new(EntityId::now_v7()).to_text()),
        workspace_id: header_str(headers, "x-workspace-id")
            .unwrap_or_else(|| WorkspaceId::new(EntityId::now_v7()).to_text()),
        correlation_id: header_str(headers, "x-correlation-id")
            .unwrap_or_else(|| CorrelationId::new(EntityId::now_v7()).to_text()),
        idempotency_key: body.idempotency_key,
        input: body.input,
    }
}

/// `GET /api/v1/executions` — 列出执行记录（真实查询属后续批次，未装配回 503）。
pub async fn list_executions(
    Query(_params): Query<ListExecutionsParams>,
    State(_state): State<AppState>,
) -> Result<Json<PaginatedResponse<ExecutionSummary>>, RestError> {
    Err(RestError::unavailable())
}

/// `GET /api/v1/executions/:id` — 获取执行详情（B08 §5：回读真实执行及产物引用）。
pub async fn get_execution(
    Path(execution_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<ExecutionDetail>>, RestError> {
    let admission = state
        .admission()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let status = admission.status(&execution_id)?;
    Ok(Json(ApiResponse::success(ExecutionDetail::from(status))))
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

/// 异步受理回执视图（202 body）。
#[derive(Debug, Serialize)]
pub struct AcceptedReceipt {
    /// 复用给派发器的执行 ID。
    pub execution_id: String,
    /// 受理态（恒 ACCEPTED）。
    pub status: String,
    /// 能力 ID。
    pub capability_id: String,
    /// 输入摘要（产物引用）。
    pub input_digest: String,
    /// 轮询地址。
    pub location: String,
}

impl AcceptedReceipt {
    fn from_receipt(receipt: &Receipt) -> Self {
        let location = format!("/api/v1/executions/{}", receipt.execution_id);
        Self {
            execution_id: receipt.execution_id.clone(),
            status: receipt.status.clone(),
            capability_id: receipt.capability_id.clone(),
            input_digest: receipt.input_digest.clone(),
            location,
        }
    }
}

/// `POST /api/v1/executions` — 异步受理能力调用（B08 §1）。
///
/// 身份／载荷／admission 合格后持久化一条 ACCEPTED 与任务输入引用，返回 **202**；
/// 过载／非法按类别映射 429/503/400，绝不创建虚假 ACCEPTED。
pub async fn execute_capability(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ExecuteRequest>,
) -> Result<(StatusCode, HeaderMap, Json<ApiResponse<AcceptedReceipt>>), RestError> {
    let admission = state
        .admission()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let command = admission_command(&headers, body);
    let receipt = admission.accept(&command)?;
    let view = AcceptedReceipt::from_receipt(&receipt);
    let mut response_headers = HeaderMap::new();
    if let Ok(value) = HeaderValue::from_str(&view.location) {
        response_headers.insert(axum::http::header::LOCATION, value);
    }
    Ok((
        StatusCode::ACCEPTED,
        response_headers,
        Json(ApiResponse::success(view)),
    ))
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

/// `GET /api/v1/executions/:id/logs` — 获取执行日志（真实日志属 B09 受控进程，未装配回 503）。
pub async fn get_execution_logs(
    Path(_execution_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<LogEntry>>>, RestError> {
    Err(RestError::unavailable())
}

/// `POST /api/v1/executions/:id/cancel` — 取消执行（B08 §4）。
///
/// 按合法迁移映射并回读新状态：派发前取消 → REJECTED；运行中 → CANCEL_REQUESTED。
pub async fn cancel_execution(
    Path(execution_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<ExecutionDetail>>, RestError> {
    let admission = state
        .admission()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let status = admission.cancel(&execution_id)?;
    Ok(Json(ApiResponse::success(ExecutionDetail::from(status))))
}
