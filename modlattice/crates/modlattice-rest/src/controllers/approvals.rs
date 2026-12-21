//! `/api/v1/approvals` 端点（B08 §291／§6）。
//!
//! 审批的列出与决定经 [`modlattice_adapter_common::ports::ApprovalPort`] 中立端口，宿主内部转调
//! 单库 `approvals` 表（B03 §4 绑定输入摘要，禁止跨输入／跨操作复用同一批准；B11
//! 剩余 §1接线后不再依赖跨进程来源）。REST 受依赖
//! 门禁约束不得直接引用 security，故经端口暴露真实审批工作流（§6）。未注入回 503。

use axum::Json;
use axum::extract::{Path, State};
use serde::Deserialize;

use modlattice_adapter_common::ports::{ApprovalDecisionKind, ApprovalView};

use crate::error_handler::{ApiResponse, RestError};
use crate::routes::AppState;
use crate::typed_query::TypedQuery;

/// 列出审批的查询参数。
#[derive(Debug, Deserialize)]
pub struct ListApprovalsParams {
    /// 主体标识（决定可见范围）。
    pub principal: String,
}

/// 审批决定请求体。
#[derive(Debug, Deserialize)]
pub struct DecisionRequest {
    /// 决定类型（APPROVED／REJECTED）。
    pub decision: ApprovalDecisionKind,
    /// 作出决定的主体（来自已认证边界）。
    pub principal: String,
}

/// `GET /api/v1/approvals` — 列出某主体可见的审批记录。
///
/// 缺 `principal` 时返回契约错误体（400 INVALID_ARGUMENT），不再是纯文本。
pub async fn list_approvals(
    TypedQuery(params): TypedQuery<ListApprovalsParams>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<ApprovalView>>>, RestError> {
    let approvals = state
        .approvals()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let views = approvals.list(&params.principal)?;
    Ok(Json(ApiResponse::success(views)))
}

/// `POST /api/v1/approvals/:id/decision` — 记录一次审批决定。
///
/// 绑定输入摘要；不允许跨输入或跨操作复用同一批准（宿主端口内校验）。
pub async fn decide(
    Path(approval_id): Path<String>,
    State(state): State<AppState>,
    Json(body): Json<DecisionRequest>,
) -> Result<Json<ApiResponse<ApprovalView>>, RestError> {
    let approvals = state
        .approvals()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let view = approvals.decide(&approval_id, body.decision, &body.principal)?;
    Ok(Json(ApiResponse::success(view)))
}
