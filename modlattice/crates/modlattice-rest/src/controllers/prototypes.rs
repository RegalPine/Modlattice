//! `/api/v1/prototypes` 端点（MLT-14-02）。
//!
//! 提供 Prototype 的查询与检查接口。

use axum::Json;
use axum::extract::{Path, State};
use serde::Deserialize;

use modlattice_adapter_common::query_ports::{
    PrototypeDetailView, PrototypePackageView, PrototypeSummaryView,
};

use crate::error_handler::{ApiResponse, RestError, require_found};
use crate::pagination::{PaginatedResponse, PaginationParams, paged};
use crate::routes::AppState;
use crate::typed_query::TypedQuery;

/// Prototype 列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListPrototypesParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
    /// 按目标平台过滤（尚未接线，传了就显式拒）。
    pub platform: Option<String>,
}

/// `GET /api/v1/prototypes` — 列出 Prototype。
///
/// `platform` 不能静默忽略：定义聚合上没有平台列（平台属版本记录的 Package
/// 属性），拿不到匹配条件时要么拒要么全返；后者会让调用方以为已经筛过。
pub async fn list_prototypes(
    TypedQuery(params): TypedQuery<ListPrototypesParams>,
    State(state): State<AppState>,
) -> Result<Json<PaginatedResponse<PrototypeSummaryView>>, RestError> {
    if params.platform.is_some() {
        return Err(RestError::bad_request(
            "原型列表不支持按平台过滤：定义聚合无平台列，平台属版本记录的 Package 属性",
        ));
    }
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let envelope = port.list_prototypes(params.pagination.page_query())?;
    Ok(Json(paged(envelope, std::convert::identity)))
}

/// `GET /api/v1/prototypes/:id` — 获取 Prototype 详情（含真实已登记版本行）。
pub async fn get_prototype(
    Path(prototype_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<PrototypeDetailView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let detail = require_found(
        port.prototype(&prototype_id)?,
        &format!("Prototype {prototype_id}"),
    )?;
    Ok(Json(ApiResponse::success(detail)))
}

/// `GET /api/v1/prototypes/:id/versions/:version/package` — 检索已登记版本的包描述符。
///
/// 这是 MLT-14-02 §7.2「查询版本／查询发布状态／查询资产」在 REST 侧的落点：调用方
/// 拿到的 `package_hash` 是 Registry 登记的权威摘要（不来自 Manifest 自述），装载方
/// 据此比对包内容（MLT-ARCH-008 §8.6）。版本必须写确切：不替调用方猜版本。
pub async fn get_prototype_package(
    Path((prototype_id, version)): Path<(String, String)>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<PrototypePackageView>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let view = require_found(
        port.prototype_package(&prototype_id, &version)?,
        &format!("Prototype {prototype_id}@{version} 的包记录"),
    )?;
    Ok(Json(ApiResponse::success(view)))
}

/// `POST /api/v1/prototypes/:id/validate` — 验证 Prototype。
pub async fn validate_prototype(
    Path(_prototype_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, RestError> {
    Err(RestError::unavailable())
}
