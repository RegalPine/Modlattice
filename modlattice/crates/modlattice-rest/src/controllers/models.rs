//! `/api/v1/models` 端点（MLT-14-02）。
//!
//! 提供模型的查询、检查、验证等 REST 接口。
//! Controller 仅做 HTTP↔能力 映射，领域逻辑由 Capability Executor 处理。

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use serde::{Deserialize, Serialize};

use modlattice_adapter_common::query_ports::{ModelDetailView, ModelSummaryView};
use modlattice_kernel::EntityId;

use crate::capability_bridge::context_from_headers;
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
    /// FVP4-01：可选携带待验证修订标识（缺省时以模型 ID 作为幂等/五元组标签，不代表领域断言）。
    #[serde(default)]
    pub revision_id: Option<String>,
    /// FVP4-01：可选携带形式化义务集（缺省为空 → 能力诚实 `NOT_EXECUTED`，不伪造结论）。
    #[serde(default)]
    pub obligations: Option<serde_json::Value>,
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

/// 取幂等键：优先客户端头，缺省生成一次性键以满足 REQUEST_KEY 契约（同 `baselines` 纪律）。
fn idempotency_key(headers: &HeaderMap) -> String {
    headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
        .unwrap_or_else(|| format!("rest-{}", EntityId::now_v7().to_text()))
}

/// 把 `model.verify.formal` 回执投影为**既有** `ValidationResult`（契约转换，不重述规则）。
///
/// REV-008 / 计划 D4 边界：`valid` = 无 ERROR 级诊断（工程/契约符合性），**绝不等于 PROVED**；
/// Z3 结论（SATISFIABLE/…）只出现在 `diagnostics` 行里，不折叠进 `valid`。未跑层出一条
/// `warning` 诊断（不省略），使「没跑」不被读成「通过」。
fn project_validation(
    output: &serde_json::Value,
    execution_id: Option<String>,
) -> ValidationResult {
    let tally = output["tallyStatus"].as_str().unwrap_or("NOT_EXECUTED");
    let mut diagnostics: Vec<ValidationDiagnostic> = Vec::new();
    // 逐义务一行：形式化结论只进 diagnostics（含 T 级/映射结果），不改动 valid 语义。
    if let Some(outcomes) = output["outcomes"].as_array() {
        for ob in outcomes {
            let id = ob["obligationId"].as_str().unwrap_or("?");
            let verdict = ob["logicalResult"].as_str().unwrap_or("?");
            diagnostics.push(ValidationDiagnostic {
                severity: "info".to_string(),
                message: format!("形式化结论 {id}: {verdict}"),
                path: Some(id.to_string()),
            });
        }
    }
    // 服务层台账说明（含「台账未执行」原因）逐条转 info，保留行不删。
    if let Some(lines) = output["diagnostics"].as_array() {
        for line in lines.iter().filter_map(serde_json::Value::as_str) {
            diagnostics.push(ValidationDiagnostic {
                severity: "info".to_string(),
                message: line.to_string(),
                path: None,
            });
        }
    }
    match tally {
        // 缺引擎/无可定位义务：诚实标注未执行，仅作 warning（不升级为工程 ERROR）。
        "NOT_EXECUTED" => diagnostics.push(ValidationDiagnostic {
            severity: "warning".to_string(),
            message: "形式化验证未执行（缺引擎环境或无可定位义务），不作为通过依据".to_string(),
            path: None,
        }),
        // 台账判定失败（存在 ERROR 级检查）：转工程 ERROR，使 valid 反映不符合。
        "FAILED" => diagnostics.push(ValidationDiagnostic {
            severity: "error".to_string(),
            message: "形式化验证台账判定为 FAILED".to_string(),
            path: None,
        }),
        _ => {}
    }
    let valid = !diagnostics.iter().any(|d| d.severity == "error");
    ValidationResult {
        valid,
        diagnostics,
        execution_id,
    }
}

/// `POST /api/v1/models/:id/validate` — 验证模型（FVP4-01：接真实能力入口，三入口同源）。
///
/// 首句强制取 `state.execution()`，未装配一律 503（守 `routes.rs` 的
/// `every_unassembled_endpoint_fails_without_synthetic_success`，计划 R4）；已装配则经
/// 与 CLI／MCP 同一 `CapabilityExecutionService` 执行 `model.verify.formal`，把回执投影为既有
/// `ValidationResult`（形状冻结，`valid` 保持工程符合性语义、绝不等于 PROVED）。
pub async fn validate_model(
    Path(model_id): Path<String>,
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ValidateModelRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ValidationResult>>), RestError> {
    let execution = state
        .execution()
        .cloned()
        .ok_or_else(RestError::unavailable)?;
    let fv_input = serde_json::json!({
        "modelId": model_id,
        "revisionId": body.revision_id.unwrap_or_else(|| format!("rev:{model_id}")),
        "obligations": body.obligations.unwrap_or_else(|| serde_json::json!([])),
    });
    let context = context_from_headers(&headers);
    let result = execution
        .execute(
            &context,
            "model.verify.formal",
            "1.0.0",
            fv_input,
            Some(idempotency_key(&headers)),
        )
        .map_err(|err| RestError::from_domain(err.source))?;
    let output = result.output.unwrap_or_else(|| serde_json::json!({}));
    let validation = project_validation(&output, Some(result.execution_id.to_text()));
    Ok((StatusCode::OK, Json(ApiResponse::success(validation))))
}

/// `GET /api/v1/models/:id/baseline` — 获取模型基线信息（FVP4-01：经读侧端口取真实修订）。
///
/// 未装配读端口一律 503（双向锁死）；已装配则回读当前修订身份 + 内容 `canonical` 摘要；
/// 无独立已冻结基线记录时 `baseline_id` 诚实为 `null`，绝不伪造一个 ID。
pub async fn get_baseline(
    Path(model_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, RestError> {
    let port = state.assets().cloned().ok_or_else(RestError::unavailable)?;
    let detail = require_found(port.model(&model_id)?, &format!("模型 {model_id}"))?;
    let content_digest = modlattice_kernel::canonical::digest(&detail.content)
        .map(|digest| digest.to_hex())
        .ok();
    let baseline = serde_json::json!({
        "model_id": model_id,
        "revision_id": detail.summary.current_revision_id,
        "content_digest": content_digest,
        "validation_status": detail.validation_status,
        "baseline_id": null,
    });
    Ok(Json(ApiResponse::success(baseline)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_executed_folds_to_warning_and_keeps_engineering_valid() {
        // 缺引擎：tallyStatus NOT_EXECUTED，义务行保留 logicalResult=NOT_EVALUATED。
        let output = serde_json::json!({
            "tallyStatus": "NOT_EXECUTED",
            "outcomes": [{"obligationId": "o1", "logicalResult": "NOT_EVALUATED"}],
            "diagnostics": ["台账未执行：引擎不可用，未执行"]
        });
        let v = project_validation(&output, Some("exec-1".to_string()));
        // 未执行不得被当成失败，但要留一条 warning 说明「不作为通过依据」。
        assert!(v.valid);
        assert!(
            v.diagnostics
                .iter()
                .any(|d| d.severity == "warning" && d.message.contains("不作为通过依据")),
            "未跑层必须留 warning 诊断，不得省略"
        );
        // 义务行不删。
        assert!(
            v.diagnostics
                .iter()
                .any(|d| d.path.as_deref() == Some("o1"))
        );
    }

    #[test]
    fn proved_verdict_never_leaks_into_valid() {
        // 即便 FV 给出 PROVED，valid 也只由 ERROR 诊断决定；结论只进 diagnostics（REV-008）。
        let output = serde_json::json!({
            "tallyStatus": "PASSED",
            "outcomes": [{"obligationId": "o1", "logicalResult": "PROVED"}],
            "diagnostics": []
        });
        let v = project_validation(&output, Some("exec-2".to_string()));
        assert!(v.valid, "无 ERROR 诊断 → 工程符合性通过");
        // valid 不是因为 PROVED；而是因为没有 error 级诊断——把结论显式作为 info 行呈现。
        assert!(
            v.diagnostics
                .iter()
                .any(|d| d.severity == "info" && d.message.contains("PROVED")),
            "PROVED 只出现在 diagnostics，不折叠进 valid"
        );
        assert!(!v.diagnostics.iter().any(|d| d.severity == "error"));
    }

    #[test]
    fn failed_tally_sets_valid_false() {
        let output = serde_json::json!({
            "tallyStatus": "FAILED",
            "outcomes": [{"obligationId": "o1", "logicalResult": "DISPROVED"}],
            "diagnostics": []
        });
        let v = project_validation(&output, Some("exec-3".to_string()));
        assert!(!v.valid, "FAILED 台账必须使工程符合性判 false");
        assert!(v.diagnostics.iter().any(|d| d.severity == "error"));
    }

    #[test]
    fn empty_output_defaults_to_not_executed() {
        let v = project_validation(&serde_json::json!({}), None);
        assert!(
            v.diagnostics
                .iter()
                .any(|d| d.severity == "warning" && d.message.contains("未执行")),
            "空回执也应诚实标注未执行"
        );
        assert_eq!(v.execution_id, None);
    }
}
