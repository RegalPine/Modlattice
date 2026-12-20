//! `/api/v1/generations` 端点（MLT-14-02）。
//!
//! 提供工程生成的计划、执行、差异查看接口。

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};

use crate::error_handler::{ApiResponse, RestError};
use crate::pagination::{PaginatedResponse, PaginationMeta, PaginationParams};
use crate::routes::AppState;

/// 生成列表查询参数。
#[derive(Debug, Deserialize)]
pub struct ListGenerationsParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
    /// 按项目 ID 过滤。
    pub project_id: Option<String>,
}

/// 生成记录摘要。
#[derive(Debug, Serialize)]
pub struct GenerationSummary {
    /// 生成 ID。
    pub id: String,
    /// 项目 ID。
    pub project_id: String,
    /// 状态。
    pub status: String,
    /// 创建时间。
    pub created_at: String,
}

/// 生成计划请求体。
#[derive(Debug, Deserialize)]
pub struct GenerationPlanRequest {
    /// 项目 ID。
    pub project_id: String,
    /// 目标 Prototype ID。
    pub prototype_id: String,
    /// 生成选项。
    pub options: Option<serde_json::Value>,
}

/// 生成计划响应。
#[derive(Debug, Serialize)]
pub struct GenerationPlan {
    /// 计划 ID。
    pub plan_id: String,
    /// 待生成文件列表。
    pub files: Vec<GenerationFileEntry>,
    /// 前置条件检查结果。
    pub guards: Vec<GenerationGuard>,
}

/// 生成文件条目。
#[derive(Debug, Serialize)]
pub struct GenerationFileEntry {
    /// 文件路径。
    pub path: String,
    /// 操作类型（create/update/delete）。
    pub action: String,
}

/// 生成前置条件守卫。
#[derive(Debug, Serialize)]
pub struct GenerationGuard {
    /// 守卫名称。
    pub name: String,
    /// 是否通过。
    pub passed: bool,
    /// 描述。
    pub message: String,
}

/// 生成执行请求体。
#[derive(Debug, Deserialize)]
pub struct GenerationRunRequest {
    /// 计划 ID。
    pub plan_id: String,
    /// 幂等键。
    pub idempotency_key: Option<String>,
}

/// `GET /api/v1/generations` — 列出工程生成记录。
pub async fn list_generations(
    Query(_params): Query<ListGenerationsParams>,
    State(_state): State<AppState>,
) -> Result<Json<PaginatedResponse<GenerationSummary>>, RestError> {
    let pagination = PaginationMeta::new(1, 20, 0);
    Ok(Json(PaginatedResponse::new(vec![], pagination)))
}

/// `POST /api/v1/generations/plan` — 创建生成计划。
pub async fn plan_generation(
    State(_state): State<AppState>,
    Json(_body): Json<GenerationPlanRequest>,
) -> Result<Json<ApiResponse<GenerationPlan>>, RestError> {
    // 骨架：待接入 generation.plan 能力（须验证 9 项前置条件，ARCH-014 §6.7）。
    let plan = GenerationPlan {
        plan_id: "pending".to_string(),
        files: vec![],
        guards: vec![],
    };
    Ok(Json(ApiResponse::success(plan)))
}

/// `POST /api/v1/generations/run` — 执行生成。
pub async fn run_generation(
    State(_state): State<AppState>,
    Json(_body): Json<GenerationRunRequest>,
) -> Result<(StatusCode, Json<ApiResponse<serde_json::Value>>), RestError> {
    // 骨架：待接入 generation.run 能力。
    let result = serde_json::json!({
        "execution_id": "pending",
        "status": "ACCEPTED"
    });
    Ok((StatusCode::ACCEPTED, Json(ApiResponse::success(result))))
}

/// `GET /api/v1/generations/:id/diff` — 查看生成差异。
pub async fn get_generation_diff(
    Path(_generation_id): Path<String>,
    State(_state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, RestError> {
    // 骨架：待接入 Repository Port。
    let diff = serde_json::json!({ "files": [] });
    Ok(Json(ApiResponse::success(diff)))
}
