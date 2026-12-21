//! `/api/v1/requirements` 端点（B08 §291／§6）。
//!
//! 覆盖真实 P0 需求工作流：创建 Requirement Model、按身份回读落库资产、导入原始文档源。
//! 写侧一律经**三协议共享的同步能力执行入口** [`modlattice_application::CapabilityExecutionService`] →
//! 执行器 → Handler → 仓储，controller 只做 HTTP↔能力映射，不另造业务实现（§6）。
//! 读侧经 `RequirementStore` 的**真实仓储回读**（非领域投影）证明「能力调用 → 资产变化 →
//! 可回读」这条链在 REST 下同样成立（§308）。未装配一律回 503，绝不伪成功。

use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use serde::Serialize;
use serde_json::Value;

use modlattice_kernel::{EntityId, ModelId};

use crate::capability_bridge::{ExecutionOutcome, context_from_headers};
use crate::error_handler::{ApiResponse, RestError};
use crate::routes::AppState;

/// 取幂等键：优先用客户端 `idempotency-key` 头（§9.1 由调用方控制去重）；
/// 缺省时生成一次性键，以满足申报 REQUEST_KEY 的能力契约而不伪失败。
fn idempotency_key(headers: &HeaderMap) -> String {
    header_idempotency(headers).unwrap_or_else(|| format!("rest-{}", EntityId::now_v7().to_text()))
}

fn header_idempotency(headers: &HeaderMap) -> Option<String> {
    headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

/// 需求资产回读视图（真实落库载荷 + 修订身份）。
#[derive(Debug, Serialize)]
pub struct RequirementReadView {
    /// 模型身份。
    pub model_id: String,
    /// 当前 head 修订。
    pub revision_id: String,
    /// 落库的 Requirement 规格载荷。
    pub spec: Value,
}

/// `POST /api/v1/requirements/models` — 创建 Requirement Model（真实写库）。
///
/// 请求体即 `RequirementSpec`（顶层 required：identity/statement/traceability/acceptanceCriteria）。
/// 经共享执行入口产出真实 `modelId`／`revisionId`／`contentDigest`（B04 §1）。
pub async fn create_requirement(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<ApiResponse<ExecutionOutcome>>, RestError> {
    let execution = state
        .execution()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let context = context_from_headers(&headers);
    let result = execution
        .execute(
            &context,
            "requirement.model.create",
            "1.0.0",
            body,
            Some(idempotency_key(&headers)),
        )
        .map_err(|err| RestError::from_domain(err.source))?;
    Ok(Json(ApiResponse::success(ExecutionOutcome::from_result(
        &result,
    ))))
}

/// `GET /api/v1/requirements/models/:id` — 按模型身份真实回读落库资产。
///
/// 走 `RequirementStore::read_asset`（内容寻址仓储），证明创建确实持久化且可回读；
/// 未命中回 404，未装配回 503。
pub async fn read_requirement(
    Path(model_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<RequirementReadView>>, RestError> {
    let store = state
        .requirement_store()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let parsed = ModelId::parse(&model_id).map_err(RestError::from_domain)?;
    let (revision_id, payload) = store
        .read_asset(parsed)
        .map_err(|err| RestError::from_domain(err.source))?
        .ok_or_else(|| {
            RestError::Capability(modlattice_capability::CapabilityError::new(
                modlattice_capability::CapabilityErrorKind::CapabilityNotFound,
                format!("需求资产 {model_id} 不存在"),
            ))
        })?;
    Ok(Json(ApiResponse::success(RequirementReadView {
        model_id: model_id.clone(),
        revision_id: revision_id.to_text(),
        spec: payload,
    })))
}

/// `POST /api/v1/requirements/sources` — 导入原始文档源（真实写库）。
///
/// 五类独立内容类型资产经同一执行入口落库；条目一律标未确认（B04 §2）。
pub async fn import_source(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<ApiResponse<ExecutionOutcome>>, RestError> {
    let execution = state
        .execution()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let context = context_from_headers(&headers);
    let result = execution
        .execute(
            &context,
            "requirement.source.import",
            "1.0.0",
            body,
            Some(idempotency_key(&headers)),
        )
        .map_err(|err| RestError::from_domain(err.source))?;
    Ok(Json(ApiResponse::success(ExecutionOutcome::from_result(
        &result,
    ))))
}
