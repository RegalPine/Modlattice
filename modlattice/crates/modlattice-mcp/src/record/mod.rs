//! Execution Record——调用记录关联（ARCH-007 §12）。
//!
//! 本模块提供 MCP Tool 调用与领域执行记录之间的关联。每次 Tool 调用都会产生
//! 一条执行记录，包含：
//!
//! - MCP 请求元数据（tool name、arguments）；
//! - 领域执行结果（execution_id、status、output）；
//! - 身份上下文（actor_id、workspace_id、correlation_id）。
//!
//! 记录本身不持久化——持久化由 [`modlattice_capability::ExecutionJournal`] 端口承载（由 runtime 装配注入）。
//! 本模块只提供记录结构和关联逻辑。

use modlattice_capability::CapabilityExecutionResult;
use modlattice_kernel::ExecutionContext;
use serde::{Deserialize, Serialize};

/// MCP Tool 调用记录。
///
/// 关联 MCP 协议层与领域执行层的事实，供审计、诊断和幂等判定使用。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolCallRecord {
    /// 关联的领域执行 ID。
    pub execution_id: String,
    /// Tool 名称（等于 capability_id）。
    pub tool_name: String,
    /// 能力版本。
    pub capability_version: String,
    /// 主体身份。
    pub actor_id: String,
    /// 主体类型。
    pub actor_type: String,
    /// Workspace 边界。
    pub workspace_id: String,
    /// 跨操作关联标识。
    pub correlation_id: String,
    /// 执行状态。
    pub status: String,
    /// 是否为幂等复用。
    pub reused: bool,
    /// 输入摘要（可选，不落原文）。
    pub input_digest: Option<String>,
    /// 输出摘要（可选，不落原文）。
    pub output_digest: Option<String>,
}

impl McpToolCallRecord {
    /// 从执行上下文和结果构建记录。
    pub fn from_execution(
        context: &ExecutionContext,
        tool_name: &str,
        capability_version: &str,
        result: &CapabilityExecutionResult,
    ) -> Self {
        Self {
            execution_id: result.execution_id.to_string(),
            tool_name: tool_name.to_string(),
            capability_version: capability_version.to_string(),
            actor_id: context.actor_id().to_string(),
            actor_type: format!("{:?}", context.actor_type()),
            workspace_id: context.workspace_id().to_string(),
            correlation_id: context.correlation_id().to_string(),
            status: result.status.as_str().to_string(),
            reused: result.reused,
            input_digest: None, // 由调用方补充
            output_digest: result.output_digest.as_ref().map(|d| d.to_string()),
        }
    }

    /// 关联 ID（用于日志和诊断）。
    pub fn correlation_id(&self) -> &str {
        &self.correlation_id
    }
}

/// 调用记录关联器：从 MCP 请求构建执行记录。
///
/// 这是 Gateway 七步链的最后一步——将领域执行结果映射回 MCP 协议层事实。
#[derive(Debug, Clone)]
pub struct ExecutionRecordBuilder;

impl ExecutionRecordBuilder {
    /// 构建调用记录。
    pub fn build(
        context: &ExecutionContext,
        tool_name: &str,
        capability_version: &str,
        result: &CapabilityExecutionResult,
    ) -> McpToolCallRecord {
        McpToolCallRecord::from_execution(context, tool_name, capability_version, result)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_capability::{CapabilityExecutionResult, CapabilityId, CapabilityVersion};
    use modlattice_kernel::{
        ActorId, ActorType, CorrelationId, EntityId, ExecutionId, WorkspaceId,
    };

    fn test_context() -> ExecutionContext {
        ExecutionContext::start(
            ActorId::new(EntityId::now_v7()),
            ActorType::McpClient,
            WorkspaceId::new(EntityId::now_v7()),
            CorrelationId::new(EntityId::now_v7()),
        )
    }

    fn test_result() -> CapabilityExecutionResult {
        CapabilityExecutionResult::succeeded(
            ExecutionId::new(EntityId::now_v7()),
            CapabilityId::parse("model.read").unwrap(),
            CapabilityVersion::new(1, 0, 0),
            serde_json::json!({"model": {"id": "m-1"}}),
        )
    }

    #[test]
    fn record_captures_execution_identity() {
        let context = test_context();
        let result = test_result();
        let record = McpToolCallRecord::from_execution(&context, "model.read", "1.0.0", &result);

        assert_eq!(record.execution_id, result.execution_id.to_string());
        assert_eq!(record.tool_name, "model.read");
        assert_eq!(record.capability_version, "1.0.0");
        assert_eq!(record.actor_type, "McpClient");
        assert_eq!(record.status, "SUCCEEDED");
        assert!(!record.reused);
    }

    #[test]
    fn record_preserves_correlation_id() {
        let context = test_context();
        let result = test_result();
        let record = McpToolCallRecord::from_execution(&context, "model.read", "1.0.0", &result);

        assert_eq!(
            record.correlation_id(),
            context.correlation_id().to_string()
        );
    }

    #[test]
    fn record_is_serializable() {
        let context = test_context();
        let result = test_result();
        let record = McpToolCallRecord::from_execution(&context, "model.read", "1.0.0", &result);

        let json = serde_json::to_string(&record).unwrap();
        assert!(json.contains("model.read"));
        assert!(json.contains("SUCCEEDED"));
    }

    #[test]
    fn builder_produces_same_record() {
        let context = test_context();
        let result = test_result();
        let record1 = McpToolCallRecord::from_execution(&context, "model.read", "1.0.0", &result);
        let record2 = ExecutionRecordBuilder::build(&context, "model.read", "1.0.0", &result);

        assert_eq!(record1.execution_id, record2.execution_id);
        assert_eq!(record1.tool_name, record2.tool_name);
    }
}
