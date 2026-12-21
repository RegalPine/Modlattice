//! `/api/v1/executions` 端点（MLT-14-02）。
//!
//! 提供执行记录的受理、查询、取消接口。异步受理使用 202 Accepted + 轮询模式
//! （ARCH-014 §4.5、B08 §1）；查询与取消复用**三协议共享的可信受理入口**
//! [`modlattice_adapter_common::execution_bridge::ExecutionAdmission`]（B08 §5／§6），不各写一份业务判定。
//!
//! 未装配（`AppState` 无 `admission`）时一律回 503，绝不返回合成成功（B08 纪律）。

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use serde::{Deserialize, Serialize};

use modlattice_adapter_common::execution_bridge::{AdmissionCommand, AdmissionStatus, Receipt};
use modlattice_adapter_common::query_ports::{
    ExecutionListQuery, ExecutionLogView, ExecutionSummaryView, ReadScope,
};
use modlattice_kernel::{ActorId, CorrelationId, EntityId, TenantId, WorkspaceId};

use crate::controllers::auth::bearer;
use crate::error_handler::{ApiResponse, RestError};
use crate::pagination::{PaginatedResponse, PaginationParams, paged};
use crate::routes::AppState;
use crate::typed_query::TypedQuery;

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
///
/// 租户不从这里取：它由 [`resolve_tenant`] 给定（已验证会话或宿主权威）。
fn admission_command(
    headers: &HeaderMap,
    body: ExecuteRequest,
    tenant: &TenantId,
) -> AdmissionCommand {
    AdmissionCommand {
        capability_id: body.capability_id,
        capability_version: body
            .capability_version
            .unwrap_or_else(|| "1.0.0".to_string()),
        tenant: tenant.as_str().to_string(),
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

/// 解析本次请求的租户权威（§十一 A3：跨租户隔离只能建在可信租户上）。
///
/// 优先级：
/// 1. 携带了 `Authorization: Bearer` → 必须经 [`AuthPort`](modlattice_adapter_common::ports::AuthPort)
///    验真，租户取会话身份；令牌无效直接上浮为拒绝，**不得降级回宿主默认租户**
///    （那等于允许用一个失效令牌蹭宿主租户读全库）。
/// 2. 未携带令牌 → 用宿主声明的租户权威（Local Edition 只有一个宿主租户）。
/// 3. 宿主未声明权威 → 503：宁可服务不可用，也不开一个无作用域的读旁路。
///
/// 请求头 `x-tenant` **不参与判定**：它是客户端自报值，拿它当租户既能把执行行
/// 归到任意租户，也能轮换头部绕过按租户在飞预算（原实现正是这么取的）。
fn resolve_tenant(state: &AppState, headers: &HeaderMap) -> Result<TenantId, RestError> {
    if let Some(token) = bearer(headers) {
        let auth = state.auth().cloned().ok_or_else(RestError::unavailable)?;
        let identity = auth.verify(&token)?;
        return TenantId::parse(&identity.tenant).ok_or_else(|| {
            RestError::bad_request("会话携带的租户标识不合法，无法据此划定读作用域")
        });
    }
    state
        .tenant_authority()
        .cloned()
        .ok_or_else(RestError::unavailable)
}

/// `GET /api/v1/executions` — 列出执行记录（B11 剩余 §1：经宿主读侧端口回查真实库）。
///
/// 过滤条件与分页都下推到 `ExecutionQueryPort`；未注入端口仍回 503。
/// §十一 A3：列表只在解析出的租户作用域内返回（约束下推到查询，不是取全量再筛）。
pub async fn list_executions(
    headers: HeaderMap,
    TypedQuery(params): TypedQuery<ListExecutionsParams>,
    State(state): State<AppState>,
) -> Result<Json<PaginatedResponse<ExecutionSummaryView>>, RestError> {
    // 先解析作用域再碰端口：没有可信租户就不应该发起一次无约束查库。
    let scope = ReadScope::new(resolve_tenant(&state, &headers)?);
    let port = state
        .executions()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let query = ExecutionListQuery {
        capability_id: params.capability_id,
        status: params.status,
    };
    let envelope = port.list(&scope, &query, params.pagination.page_query())?;
    Ok(Json(paged(envelope, std::convert::identity)))
}

/// `GET /api/v1/executions/:id` — 获取执行详情（B08 §5：回读真实执行及产物引用）。
///
/// §十一 A3：详情同样受租户作用域约束，跨租户回 404（与不存在同形，不泄露存在性）。
pub async fn get_execution(
    Path(execution_id): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<ExecutionDetail>>, RestError> {
    let tenant = resolve_tenant(&state, &headers)?;
    let admission = state
        .admission()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let status = admission.status(&tenant, &execution_id)?;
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
    let tenant = resolve_tenant(&state, &headers)?;
    let admission = state
        .admission()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let command = admission_command(&headers, body, &tenant);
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

/// `GET /api/v1/executions/:id/logs` — 回读一次执行的真实日志事实。
///
/// 条目全部由 `ExecutionRecord` 列与已登记证据投影而来（B08 §2：原始 stdout／
/// 任务输入正文不得倒进日志）；因此“日志少”等价于“落库事实少”，不存
/// 在补齐空间。分页而非全量返回：`has_next` 为真时调用方能看到还有未读条目。
///
/// §十一 A3：日志是**内容读取路径**，必须经租户作用域；归属不符与不存在同为 404。
pub async fn get_execution_logs(
    Path(execution_id): Path<String>,
    headers: HeaderMap,
    TypedQuery(params): TypedQuery<PaginationParams>,
    State(state): State<AppState>,
) -> Result<Json<PaginatedResponse<ExecutionLogView>>, RestError> {
    let scope = ReadScope::new(resolve_tenant(&state, &headers)?);
    let port = state
        .executions()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let envelope = port.logs(&scope, &execution_id, params.page_query())?;
    Ok(Json(paged(envelope, std::convert::identity)))
}

/// `POST /api/v1/executions/:id/cancel` — 取消执行（B08 §4）。
///
/// 按合法迁移映射并回读新状态：派发前取消 → REJECTED；运行中 → CANCEL_REQUESTED。
/// §十一 A3：取消也在租户作用域内裁决，跨租户取消回 404 而非 403。
pub async fn cancel_execution(
    Path(execution_id): Path<String>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<ExecutionDetail>>, RestError> {
    let tenant = resolve_tenant(&state, &headers)?;
    let admission = state
        .admission()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let status = admission.cancel(&tenant, &execution_id)?;
    Ok(Json(ApiResponse::success(ExecutionDetail::from(status))))
}
