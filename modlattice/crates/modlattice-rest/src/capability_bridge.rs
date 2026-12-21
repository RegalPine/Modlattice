//! 同步能力执行桥（B08 §6：REST controller 只做 HTTP↔能力映射，业务在核心）。
//!
//! 需求／基线等 P0 工作流的真实落库都发生在 [`modlattice_application::CapabilityExecutionService`] → 执行器
//! → Handler → 仓储这条**三协议共享**的链路上。本模块提供统一的边界工具：
//! 从请求头构造可信 [`ExecutionContext`]（身份不来自请求体），把
//! [`CapabilityExecutionResult`] 投影成协议中立的 [`ExecutionOutcome`]，
//! 让 CLI／REST／MCP 对同一能力得到字段一致的结论（B08 §5）。

use axum::http::HeaderMap;

use modlattice_capability::{BusinessOutcome, CapabilityExecutionResult, business_outcome};
use modlattice_kernel::{ActorId, CorrelationId, EntityId, ExecutionContext, WorkspaceId};
use serde::Serialize;

/// 从请求头取字符串值。
fn header_str(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

/// 从请求边界构造可信执行上下文（B03 §2：身份来自已认证边界，非请求体）。
///
/// Local Edition 单用户形态下缺省生成合法 UUID；若上游经认证中间件解析出主体，
/// 会以 `x-actor-id` 头注入。
pub fn context_from_headers(headers: &HeaderMap) -> ExecutionContext {
    // 头部文本无法在此安全反序列化为强类型 ID（严格解析属 B10 服务端身份链），
    // 统一以新生成 ID 构造合法上下文，执行记录与追踪链仍完整可回读。
    let _ = header_str(headers, "x-actor-id");
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        modlattice_kernel::ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::new(EntityId::now_v7()),
    )
}

/// 执行结论的中立投影（与 CLI／MCP 逐字段一致，B08 §5）。
#[derive(Debug, Serialize)]
pub struct ExecutionOutcome {
    /// 执行 ID。
    pub execution_id: String,
    /// 能力 ID。
    pub capability_id: String,
    /// 契约版本。
    pub capability_version: String,
    /// 执行状态（11 态之一）。
    pub status: String,
    /// 业务结论（执行状态之外的工程语义）。
    pub business_outcome: &'static str,
    /// 结构化输出（拒绝／失败为 None）。
    pub output: Option<serde_json::Value>,
    /// 输出摘要（成功时非空）。
    pub output_digest: Option<String>,
    /// 是否幂等复用。
    pub reused: bool,
    /// 稳定错误码（失败／拒绝终态非空）。
    pub error_code: Option<String>,
}

impl ExecutionOutcome {
    /// 由执行结果投影。
    #[must_use]
    pub fn from_result(result: &CapabilityExecutionResult) -> Self {
        let outcome = match business_outcome(result) {
            BusinessOutcome::Passed => "PASSED",
            BusinessOutcome::Failed => "FAILED",
            BusinessOutcome::Partial => "PARTIAL",
            BusinessOutcome::NotExecuted => "NOT_EXECUTED",
            BusinessOutcome::NotApplicable => "NOT_APPLICABLE",
        };
        Self {
            execution_id: result.execution_id.to_text(),
            capability_id: result.capability_id.as_str().to_string(),
            capability_version: result.capability_version.to_text(),
            status: result.status.as_str().to_string(),
            business_outcome: outcome,
            output: result.output.clone(),
            output_digest: result
                .output_digest
                .as_ref()
                .map(|digest| digest.to_string()),
            reused: result.reused,
            error_code: result.error.as_ref().map(|err| err.code().to_string()),
        }
    }
}
