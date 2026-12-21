//! `/api/v1/auth` 端点（B08 §291／§6）。
//!
//! 认证工作流经 [`modlattice_adapter_common::ports::AuthPort`] 中立端口，宿主内部转调 `modlattice-security::Authenticator`
//! （B03：短期可撤销会话，服务端只存令牌摘要）。REST 受依赖门禁约束不得直接引用
//! security，故经端口暴露真实签发／校验／撤销（§6）。未注入端口一律回 503。

use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};

use modlattice_adapter_common::ports::{IdentityView, SessionRequest, SessionView};

use crate::error_handler::{ApiResponse, RestError};
use crate::routes::AppState;
use crate::typed_query::TypedQuery;

/// 令牌校验查询参数。
#[derive(Debug, Deserialize)]
pub struct VerifyParams {
    /// 待校验令牌（也可经 Authorization: Bearer 头提供）。
    pub token: Option<String>,
}

/// 撤销结果视图。
#[derive(Debug, Serialize)]
pub struct RevokeResult {
    /// 被撤销的会话 ID。
    pub session_id: String,
    /// 撤销是否生效。
    pub revoked: bool,
}

/// 从 Authorization 头解析 Bearer 令牌。
///
/// §十一 A3：执行域端点也需要它——读作用域的租户只能来自**已验证会话**，
/// 因此提取为 crate 内共用而不是只在 `/auth/verify` 里用一份。
pub(crate) fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|raw| raw.strip_prefix("Bearer "))
        .map(str::to_string)
}

/// `POST /api/v1/auth/sessions` — 为已认证主体签发一条短期会话。
///
/// 主体字段来自已认证的宿主入口，返回一次性明文令牌（服务端仅存摘要）。
pub async fn create_session(
    State(state): State<AppState>,
    Json(request): Json<SessionRequest>,
) -> Result<Json<ApiResponse<SessionView>>, RestError> {
    let auth = state.auth().cloned().ok_or_else(RestError::unavailable)?;
    let view = auth.create_session(request)?;
    Ok(Json(ApiResponse::success(view)))
}

/// `GET /api/v1/auth/verify` — 校验令牌并回读可信身份。
///
/// 令牌可经 `?token=` 或 `Authorization: Bearer` 提供；无效／过期拒绝，不伪成功。
pub async fn verify(
    State(state): State<AppState>,
    headers: HeaderMap,
    TypedQuery(params): TypedQuery<VerifyParams>,
) -> Result<Json<ApiResponse<IdentityView>>, RestError> {
    let auth = state.auth().cloned().ok_or_else(RestError::unavailable)?;
    let token = bearer(&headers).or(params.token).ok_or_else(|| {
        RestError::bad_request("缺少令牌：请经 ?token= 或 Authorization: Bearer 提供")
    })?;
    let identity = auth.verify(&token)?;
    Ok(Json(ApiResponse::success(identity)))
}

/// `DELETE /api/v1/auth/sessions/:id` — 撤销指定会话。
pub async fn revoke(
    Path(session_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<RevokeResult>>, RestError> {
    let auth = state.auth().cloned().ok_or_else(RestError::unavailable)?;
    auth.revoke(&session_id)?;
    Ok(Json(ApiResponse::success(RevokeResult {
        session_id,
        revoked: true,
    })))
}
