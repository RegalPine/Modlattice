//! 九字段 `ExecutionContext` 与其构造入口（MLT-IMPL-03 §8 表格逐字转录）。

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{KernelErrorKind, KernelViolation};
use crate::identity::{ActorId, CorrelationId, ExecutionId, ProjectId, WorkflowId, WorkspaceId};
use crate::value::Timestamp;

/// 操作主体类型（MLT-IMPL-03 §4.4 的六个取值，不得增删）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActorType {
    /// 人机界面使用者。
    User,
    /// AI Agent。
    Agent,
    /// 内部服务。
    Service,
    /// MCP 客户端。
    McpClient,
    /// 系统自身（调度、恢复等）。
    System,
    /// 命令行调用方。
    CliClient,
}

impl ActorType {
    /// 稳定标识串，与序列化取值逐字一致。
    pub fn as_str(self) -> &'static str {
        match self {
            ActorType::User => "USER",
            ActorType::Agent => "AGENT",
            ActorType::Service => "SERVICE",
            ActorType::McpClient => "MCP_CLIENT",
            ActorType::System => "SYSTEM",
            ActorType::CliClient => "CLI_CLIENT",
        }
    }

    /// 主体类型词表，供测试断言未增删。
    pub const ALL: [ActorType; 6] = [
        ActorType::User,
        ActorType::Agent,
        ActorType::Service,
        ActorType::McpClient,
        ActorType::System,
        ActorType::CliClient,
    ];

    /// 从持久化列值还原（与 [`ActorType::as_str`] 严格互逆）。
    ///
    /// 未知取值返回 `None`：执行记录读回时它必须成为错误，而不是被归入某个已知主体
    /// 类型（否则审计会把未定义主体当成可信身份）。取值集合仍受 IMPL-03 §4.4 「六值不增删」约束。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.as_str() == text)
    }
}

impl fmt::Display for ActorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 追踪上下文：把一次操作挂到既有调用链上。
///
/// 阶段 1 只要求「可传递、可定位」，因此取 W3C traceparent 的标识形状
/// （trace_id 32 位小写十六进制、span_id 16 位），不引入任何追踪 SDK。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TraceContext {
    trace_id: String,
    span_id: String,
}

impl TraceContext {
    /// trace 标识长度。
    pub const TRACE_ID_LEN: usize = 32;
    /// span 标识长度。
    pub const SPAN_ID_LEN: usize = 16;

    /// 校验构造：长度与字符集不符即失败。
    pub fn new(
        trace_id: impl Into<String>,
        span_id: impl Into<String>,
    ) -> crate::DomainResult<Self> {
        let context = Self {
            trace_id: trace_id.into(),
            span_id: span_id.into(),
        };
        match context.validate() {
            Ok(()) => Ok(context),
            Err(violation) => Err(violation.to_domain_error()),
        }
    }

    /// 生成一条新的随机链路上下文（无上游时用作根）。
    pub fn random() -> Self {
        use uuid::Uuid;

        let trace = Uuid::now_v7().simple().to_string();
        let span = Uuid::now_v7().simple().to_string()[..Self::SPAN_ID_LEN].to_string();
        Self {
            trace_id: trace,
            span_id: span,
        }
    }

    /// 链路标识。
    pub fn trace_id(&self) -> &str {
        &self.trace_id
    }

    /// 跨度标识。
    pub fn span_id(&self) -> &str {
        &self.span_id
    }

    /// 协议层可直接使用的 traceparent 文本（阶段 3 的协议边界复用，不在此引入协议依赖）。
    pub fn to_traceparent(&self) -> String {
        format!("00-{}-{}-01", self.trace_id, self.span_id)
    }

    fn validate(&self) -> Result<(), KernelViolation> {
        for (field, value, expected) in [
            ("trace_id", &self.trace_id, Self::TRACE_ID_LEN),
            ("span_id", &self.span_id, Self::SPAN_ID_LEN),
        ] {
            let shaped = value.len() == expected
                && value
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
            if !shaped {
                return Err(KernelViolation::new(
                    KernelErrorKind::InvariantViolation,
                    "TraceContext",
                    format!("`{field}` 必须是 {expected} 位小写十六进制，实际 {value:?}"),
                )
                .with_path(format!("/trace_context/{field}")));
            }
        }
        Ok(())
    }
}

/// 一次受控操作的上下文。
///
/// 九个字段与 §8 表格逐一对应；`project_id`、`workflow_id` 按规范本身可选，其余七项必填。
/// 构造通道只有两条：[`ExecutionContext::start`]（常见路径）与
/// [`ExecutionContext::builder`]（需要显式给出全部字段的可复现场景）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionContext {
    execution_id: ExecutionId,
    correlation_id: CorrelationId,
    actor_id: ActorId,
    actor_type: ActorType,
    workspace_id: WorkspaceId,
    project_id: Option<ProjectId>,
    workflow_id: Option<WorkflowId>,
    timestamp: Timestamp,
    trace_context: TraceContext,
}

impl ExecutionContext {
    /// 常见路径：新建一次执行，链路上下文取随机根。
    pub fn start(
        actor_id: ActorId,
        actor_type: ActorType,
        workspace_id: WorkspaceId,
        correlation_id: CorrelationId,
    ) -> Self {
        Self {
            execution_id: ExecutionId::generate(),
            correlation_id,
            actor_id,
            actor_type,
            workspace_id,
            project_id: None,
            workflow_id: None,
            timestamp: Timestamp::now_utc(),
            trace_context: TraceContext::random(),
        }
    }

    /// 完整构造器：必填缺失在 [`ExecutionContextBuilder::build`] 处显式失败。
    pub fn builder() -> ExecutionContextBuilder {
        ExecutionContextBuilder::default()
    }

    /// 本次执行身份。
    pub fn execution_id(&self) -> ExecutionId {
        self.execution_id
    }

    /// 跨操作关联标识。
    pub fn correlation_id(&self) -> CorrelationId {
        self.correlation_id
    }

    /// 发起主体身份。
    pub fn actor_id(&self) -> ActorId {
        self.actor_id
    }

    /// 主体类型。
    pub fn actor_type(&self) -> ActorType {
        self.actor_type
    }

    /// Workspace 边界。
    pub fn workspace_id(&self) -> WorkspaceId {
        self.workspace_id
    }

    /// 可选 Project。
    pub fn project_id(&self) -> Option<ProjectId> {
        self.project_id
    }

    /// 可选工作流。
    pub fn workflow_id(&self) -> Option<WorkflowId> {
        self.workflow_id
    }

    /// 操作时间。
    pub fn timestamp(&self) -> Timestamp {
        self.timestamp
    }

    /// 追踪上下文。
    pub fn trace_context(&self) -> &TraceContext {
        &self.trace_context
    }

    /// 为同一用户意图下的另一次执行派生新上下文：保留关联、主体与边界，换新执行身份。
    pub fn for_new_execution(&self) -> Self {
        Self {
            execution_id: ExecutionId::generate(),
            correlation_id: self.correlation_id,
            actor_id: self.actor_id,
            actor_type: self.actor_type,
            workspace_id: self.workspace_id,
            project_id: self.project_id,
            workflow_id: self.workflow_id,
            timestamp: Timestamp::now_utc(),
            trace_context: self.trace_context.clone(),
        }
    }
}

/// `ExecutionContext` 的构造器：任一必填缺失都在 `build()` 报告全部缺失字段。
#[derive(Debug, Default, Clone)]
pub struct ExecutionContextBuilder {
    execution_id: Option<ExecutionId>,
    correlation_id: Option<CorrelationId>,
    actor_id: Option<ActorId>,
    actor_type: Option<ActorType>,
    workspace_id: Option<WorkspaceId>,
    project_id: Option<ProjectId>,
    workflow_id: Option<WorkflowId>,
    timestamp: Option<Timestamp>,
    trace_context: Option<TraceContext>,
}

impl ExecutionContextBuilder {
    /// 设置本次执行身份。
    pub fn execution_id(mut self, value: ExecutionId) -> Self {
        self.execution_id = Some(value);
        self
    }

    /// 设置关联标识。
    pub fn correlation_id(mut self, value: CorrelationId) -> Self {
        self.correlation_id = Some(value);
        self
    }

    /// 设置主体身份。
    pub fn actor_id(mut self, value: ActorId) -> Self {
        self.actor_id = Some(value);
        self
    }

    /// 设置主体类型。
    pub fn actor_type(mut self, value: ActorType) -> Self {
        self.actor_type = Some(value);
        self
    }

    /// 设置 Workspace 边界。
    pub fn workspace_id(mut self, value: WorkspaceId) -> Self {
        self.workspace_id = Some(value);
        self
    }

    /// 设置可选 Project。
    pub fn project(mut self, value: ProjectId) -> Self {
        self.project_id = Some(value);
        self
    }

    /// 设置可选工作流。
    pub fn workflow(mut self, value: WorkflowId) -> Self {
        self.workflow_id = Some(value);
        self
    }

    /// 设置操作时间。
    pub fn timestamp(mut self, value: Timestamp) -> Self {
        self.timestamp = Some(value);
        self
    }

    /// 设置追踪上下文。
    pub fn trace_context(mut self, value: TraceContext) -> Self {
        self.trace_context = Some(value);
        self
    }

    /// 完成构造：缺字段报 `InvariantViolation`，追踪上下文形状不符报同一类别。
    pub fn build(self) -> crate::DomainResult<ExecutionContext> {
        let mut missing: Vec<&'static str> = Vec::new();
        if self.execution_id.is_none() {
            missing.push("execution_id");
        }
        if self.correlation_id.is_none() {
            missing.push("correlation_id");
        }
        if self.actor_id.is_none() {
            missing.push("actor_id");
        }
        if self.actor_type.is_none() {
            missing.push("actor_type");
        }
        if self.workspace_id.is_none() {
            missing.push("workspace_id");
        }
        if self.timestamp.is_none() {
            missing.push("timestamp");
        }
        if self.trace_context.is_none() {
            missing.push("trace_context");
        }
        if !missing.is_empty() {
            return Err(KernelViolation::new(
                KernelErrorKind::InvariantViolation,
                "ExecutionContext",
                format!("缺少必填字段: {}", missing.join(", ")),
            )
            .to_domain_error());
        }
        // 上面的检查已保证以下七项为 Some；可选两项原样传递。
        let context = ExecutionContext {
            execution_id: self.execution_id.unwrap_or_else(ExecutionId::generate),
            correlation_id: self.correlation_id.unwrap_or_else(CorrelationId::generate),
            actor_id: self.actor_id.unwrap_or_else(ActorId::generate),
            actor_type: self.actor_type.unwrap_or(ActorType::System),
            workspace_id: self.workspace_id.unwrap_or_else(WorkspaceId::generate),
            project_id: self.project_id,
            workflow_id: self.workflow_id,
            timestamp: self.timestamp.unwrap_or_else(Timestamp::now_utc),
            trace_context: self.trace_context.unwrap_or_else(TraceContext::random),
        };
        Ok(context)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn full_builder() -> ExecutionContextBuilder {
        ExecutionContext::builder()
            .execution_id(ExecutionId::generate())
            .correlation_id(CorrelationId::generate())
            .actor_id(ActorId::generate())
            .actor_type(ActorType::Agent)
            .workspace_id(WorkspaceId::generate())
            .timestamp(Timestamp::now_utc())
            .trace_context(TraceContext::random())
    }

    #[test]
    fn actor_type_vocabulary_is_reused_not_invented() {
        let rendered: Vec<&str> = ActorType::ALL
            .iter()
            .copied()
            .map(ActorType::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec![
                "USER",
                "AGENT",
                "SERVICE",
                "MCP_CLIENT",
                "SYSTEM",
                "CLI_CLIENT"
            ],
            "MLT-IMPL-03 §4.4 的六个主体类型不得增删"
        );
        assert_eq!(
            serde_json::to_value(ActorType::McpClient).unwrap(),
            serde_json::json!("MCP_CLIENT")
        );
    }

    #[test]
    fn build_reports_every_missing_required_field() {
        let error = ExecutionContext::builder()
            .actor_type(ActorType::User)
            .build()
            .expect_err("空构造器必须失败");
        for field in [
            "execution_id",
            "correlation_id",
            "actor_id",
            "workspace_id",
            "timestamp",
            "trace_context",
        ] {
            assert!(
                error.message.contains(field),
                "缺失清单应包含 {field}: {error}"
            );
        }
        assert_eq!(error.code, crate::code::BUSINESS_RULE_VIOLATION);
    }

    #[test]
    fn start_and_builder_agree_on_shape() {
        let started = ExecutionContext::start(
            ActorId::generate(),
            ActorType::CliClient,
            WorkspaceId::generate(),
            CorrelationId::generate(),
        );
        assert!(started.project_id().is_none());
        assert!(started.workflow_id().is_none());
        assert_eq!(started.actor_type(), ActorType::CliClient);

        let project = crate::ProjectId::generate();
        let built = full_builder().project(project).build().unwrap();
        assert_eq!(built.project_id(), Some(project));
        assert_eq!(
            built.trace_context().trace_id().len(),
            TraceContext::TRACE_ID_LEN
        );
    }

    #[test]
    fn trace_context_shape_is_enforced() {
        assert!(TraceContext::new("0".repeat(32), "1".repeat(16)).is_ok());
        assert!(TraceContext::new("0".repeat(31), "1".repeat(16)).is_err());
        assert!(TraceContext::new("0".repeat(32), "F".repeat(16)).is_err());
        let bad = TraceContext::new("0".repeat(32), "short").expect_err("长度不符必须报错");
        assert_eq!(bad.path.as_deref(), Some("/trace_context/span_id"));
    }

    #[test]
    fn serde_rejects_unknown_fields_and_round_trips() {
        let context = full_builder()
            .workflow(crate::WorkflowId::generate())
            .build()
            .unwrap();
        let text = serde_json::to_string(&context).unwrap();
        let back: ExecutionContext = serde_json::from_str(&text).unwrap();
        assert_eq!(back, context);

        let smuggled = text.replace(
            "{\"execution_id\"",
            "{\"http_request\":\"GET /x\",\"execution_id\"",
        );
        let error = serde_json::from_str::<ExecutionContext>(&smuggled)
            .expect_err("协议对象不得夹带进 ExecutionContext");
        assert!(error.to_string().contains("unknown field"), "{error}");
    }

    #[test]
    fn derived_execution_keeps_correlation_but_switches_execution() {
        let parent = full_builder().build().unwrap();
        let child = parent.for_new_execution();
        assert_ne!(child.execution_id(), parent.execution_id());
        assert_eq!(child.correlation_id(), parent.correlation_id());
        assert_eq!(child.actor_id(), parent.actor_id());
        assert_eq!(child.trace_context(), parent.trace_context());
    }
}
