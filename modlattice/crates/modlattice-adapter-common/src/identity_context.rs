//! 可信身份上下文构建（ARCH-014 §3.4/§9）。
//!
//! 各协议适配器负责从各自的身份入口提取原始身份信息，然后通过本模块的
//! [`IdentityContextBuilder`] 构建可信的 [`ExecutionContext`]。客户端提供的身份字段
//! 不得直接作为可信上下文（ARCH-014 §3.3）。
//!
//! ## 身份入口
//!
//! | 协议 | 身份来源 | 构建方式 |
//! |---|---|---|
//! | REST | Authorization header / API key | [`IdentityContextBuilder::from_rest`] |
//! | CLI | 安全存储凭据 / 环境变量 | [`IdentityContextBuilder::from_cli`] |
//! | MCP | 传输层上下文 | [`IdentityContextBuilder::from_mcp`] |

use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, ExecutionContext, ProjectId, WorkspaceId,
};

/// 协议类型（标识身份来源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolType {
    /// REST API。
    Rest,
    /// CLI。
    Cli,
    /// MCP。
    Mcp,
    /// 内部调用。
    Internal,
}

impl ProtocolType {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ProtocolType::Rest => "REST",
            ProtocolType::Cli => "CLI",
            ProtocolType::Mcp => "MCP",
            ProtocolType::Internal => "INTERNAL",
        }
    }
}

/// 身份上下文构建器。
///
/// 从各协议身份入口提取原始信息，构建可信 `ExecutionContext`。
pub struct IdentityContextBuilder {
    actor_id: ActorId,
    actor_type: ActorType,
    workspace_id: WorkspaceId,
    correlation_id: CorrelationId,
    project_id: Option<ProjectId>,
}

impl IdentityContextBuilder {
    /// 新建构建器。
    pub fn new(
        actor_id: ActorId,
        actor_type: ActorType,
        workspace_id: WorkspaceId,
        correlation_id: CorrelationId,
    ) -> Self {
        Self {
            actor_id,
            actor_type,
            workspace_id,
            correlation_id,
            project_id: None,
        }
    }

    /// 从 REST 请求构建身份上下文。
    ///
    /// REST 身份来源：Authorization header / API key。本方法只接受已认证的身份信息，
    /// 不直接信任客户端提供的 actor_id 字段。
    pub fn from_rest(
        actor_id: ActorId,
        workspace_id: WorkspaceId,
        correlation_id: CorrelationId,
    ) -> Self {
        Self::new(actor_id, ActorType::User, workspace_id, correlation_id)
    }

    /// 从 CLI 调用构建身份上下文。
    ///
    /// CLI 身份来源：安全存储凭据 / 环境变量。
    pub fn from_cli(
        actor_id: ActorId,
        workspace_id: WorkspaceId,
        correlation_id: CorrelationId,
    ) -> Self {
        Self::new(actor_id, ActorType::CliClient, workspace_id, correlation_id)
    }

    /// 从 MCP 传输层构建身份上下文。
    ///
    /// MCP 身份来源：传输层上下文。
    pub fn from_mcp(
        actor_id: ActorId,
        workspace_id: WorkspaceId,
        correlation_id: CorrelationId,
    ) -> Self {
        Self::new(actor_id, ActorType::McpClient, workspace_id, correlation_id)
    }

    /// 设置项目上下文。
    pub fn with_project(mut self, project_id: ProjectId) -> Self {
        self.project_id = Some(project_id);
        self
    }

    /// 构建可信 `ExecutionContext`。
    ///
    /// 生成的 context 中 `execution_id` 和 `trace_context` 由内核自动生成，
    /// 不受协议层控制。
    pub fn build(self) -> ExecutionContext {
        let mut ctx = ExecutionContext::start(
            self.actor_id,
            self.actor_type,
            self.workspace_id,
            self.correlation_id,
        );
        if let Some(project_id) = self.project_id {
            ctx = ctx.with_project(project_id);
        }
        ctx
    }
}

/// 扩展 `ExecutionContext` 以支持可选字段的设置。
trait ExecutionContextExt {
    fn with_project(self, project_id: ProjectId) -> Self;
}

impl ExecutionContextExt for ExecutionContext {
    fn with_project(self, project_id: ProjectId) -> Self {
        // ExecutionContext 的 project_id 是 Option 字段，但 start() 构造器不设 project。
        // 通过 builder 模式设置。
        ExecutionContext::builder()
            .execution_id(self.execution_id())
            .correlation_id(self.correlation_id())
            .actor_id(self.actor_id())
            .actor_type(self.actor_type())
            .workspace_id(self.workspace_id())
            .project(project_id)
            .timestamp(self.timestamp())
            .trace_context(self.trace_context().clone())
            .build()
            .expect("builder fields are complete")
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    #[test]
    fn rest_builder_sets_user_actor_type() {
        let actor = ActorId::new(EntityId::now_v7());
        let workspace = WorkspaceId::new(EntityId::now_v7());
        let correlation = CorrelationId::new(EntityId::now_v7());

        let ctx = IdentityContextBuilder::from_rest(actor, workspace, correlation).build();
        assert_eq!(ctx.actor_type(), ActorType::User);
        assert_eq!(ctx.actor_id(), actor);
    }

    #[test]
    fn cli_builder_sets_cli_client_actor_type() {
        let actor = ActorId::new(EntityId::now_v7());
        let workspace = WorkspaceId::new(EntityId::now_v7());
        let correlation = CorrelationId::new(EntityId::now_v7());

        let ctx = IdentityContextBuilder::from_cli(actor, workspace, correlation).build();
        assert_eq!(ctx.actor_type(), ActorType::CliClient);
    }

    #[test]
    fn mcp_builder_sets_mcp_client_actor_type() {
        let actor = ActorId::new(EntityId::now_v7());
        let workspace = WorkspaceId::new(EntityId::now_v7());
        let correlation = CorrelationId::new(EntityId::now_v7());

        let ctx = IdentityContextBuilder::from_mcp(actor, workspace, correlation).build();
        assert_eq!(ctx.actor_type(), ActorType::McpClient);
    }

    #[test]
    fn builder_generates_unique_execution_ids() {
        let actor = ActorId::new(EntityId::now_v7());
        let workspace = WorkspaceId::new(EntityId::now_v7());
        let correlation = CorrelationId::new(EntityId::now_v7());

        let ctx1 =
            IdentityContextBuilder::new(actor, ActorType::System, workspace, correlation).build();
        let ctx2 =
            IdentityContextBuilder::new(actor, ActorType::System, workspace, correlation).build();
        assert_ne!(
            ctx1.execution_id(),
            ctx2.execution_id(),
            "每次构建必须生成唯一 execution_id"
        );
    }

    #[test]
    fn protocol_type_vocabulary() {
        assert_eq!(ProtocolType::Rest.as_str(), "REST");
        assert_eq!(ProtocolType::Cli.as_str(), "CLI");
        assert_eq!(ProtocolType::Mcp.as_str(), "MCP");
        assert_eq!(ProtocolType::Internal.as_str(), "INTERNAL");
    }
}
