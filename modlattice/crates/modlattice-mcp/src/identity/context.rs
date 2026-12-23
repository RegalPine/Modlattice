//! MCP 身份上下文构建与解析（ARCH-007 §10.1~§10.2）。

use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, ExecutionContext, ExecutionId, TraceContext, WorkspaceId,
};

/// MCP 请求的来源信息——尚未经过可信构建的原始输入。
///
/// 从 MCP 请求元数据中提取的字段，由 [`McpIdentityResolver`] 转换为可信的
/// [`ExecutionContext`]。外部提供的身份不得直接作为可信上下文（ARCH-014 §3.3 末句）。
#[derive(Debug, Clone)]
pub struct McpIdentityContext {
    /// 主体身份（可选：外部 MCP Client 可能不提供）。
    actor_id: Option<ActorId>,
    /// 主体类型：MCP 调用固定为 [`ActorType::McpClient`]。
    actor_type: ActorType,
    /// Workspace 边界。
    workspace_id: Option<WorkspaceId>,
    /// 跨操作关联标识（可选：首次调用可无上游关联）。
    correlation_id: Option<CorrelationId>,
    /// 追踪上下文（可选：无上游时由解析器生成随机根）。
    trace_context: Option<TraceContext>,
}

impl McpIdentityContext {
    /// 空上下文：所有字段缺失。
    ///
    /// 用于测试「身份缺失时不默认获得高权限」的负面场景（ARCH-007 §10.1 末句）。
    pub fn empty() -> Self {
        Self {
            actor_id: None,
            actor_type: ActorType::McpClient,
            workspace_id: None,
            correlation_id: None,
            trace_context: None,
        }
    }

    /// 从 MCP 请求元数据构造原始上下文。
    pub fn new(
        actor_id: Option<ActorId>,
        workspace_id: Option<WorkspaceId>,
        correlation_id: Option<CorrelationId>,
        trace_context: Option<TraceContext>,
    ) -> Self {
        Self {
            actor_id,
            actor_type: ActorType::McpClient,
            workspace_id,
            correlation_id,
            trace_context,
        }
    }

    /// 主体身份。
    pub fn actor_id(&self) -> Option<ActorId> {
        self.actor_id
    }

    /// 主体类型（固定为 [`ActorType::McpClient`]）。
    pub fn actor_type(&self) -> ActorType {
        self.actor_type
    }

    /// Workspace 边界。
    pub fn workspace_id(&self) -> Option<WorkspaceId> {
        self.workspace_id
    }

    /// 跨操作关联标识。
    pub fn correlation_id(&self) -> Option<CorrelationId> {
        self.correlation_id
    }

    /// 追踪上下文。
    pub fn trace_context(&self) -> Option<&TraceContext> {
        self.trace_context.as_ref()
    }
}

/// MCP 身份解析器：将原始来源信息转换为可信 [`ExecutionContext`]。
///
/// 职责（ARCH-007 §10.1~§10.2）：
///
/// 1. 为缺失字段提供安全默认值（身份缺失 → 生成受限匿名身份，不授予高权限）。
/// 2. 固定 `actor_type` 为 `McpClient`（不接受外部指定）。
/// 3. 生成或传递追踪上下文。
///
/// 解析器本身是纯同步的——不涉及 I/O 或 async。
#[derive(Debug, Clone)]
pub struct McpIdentityResolver {
    /// 缺失身份时使用的匿名主体标识。
    anonymous_actor_id: ActorId,
}

impl McpIdentityResolver {
    /// 构造解析器。匿名主体标识每次生成唯一（避免不同匿名调用共享身份）。
    pub fn new() -> Self {
        Self {
            anonymous_actor_id: ActorId::generate(),
        }
    }

    /// 以**持久化稳定**主体构造解析器（§8.2 委托通道）。
    ///
    /// 默认 [`new`](Self::new) 每次进程随机生成匿名主体，跨重启无法匹配已签发的委托；
    /// 本地宿主改用数据目录里落盘的稳定 agent id，令 stdio 会话身份在不同进程间一致，
    /// 从而 `delegate` CLI 签发的委托能被后续会话解析命中。actor_type 仍固定为
    /// `McpClient`（不改判，保留 ADR-006 安全语义）。
    #[must_use]
    pub fn with_actor(actor: ActorId) -> Self {
        Self {
            anonymous_actor_id: actor,
        }
    }

    /// 将原始 MCP 来源信息转换为可信执行上下文。
    ///
    /// 安全默认策略：
    ///
    /// - `actor_id` 缺失 → 使用匿名主体（低权限，审计可追踪）。
    /// - `workspace_id` 缺失 → 生成随机 Workspace（隔离，不关联既有项目）。
    /// - `correlation_id` 缺失 → 生成新的关联标识。
    /// - `trace_context` 缺失 → 生成随机根追踪上下文。
    #[allow(clippy::expect_used)]
    pub fn resolve(&self, raw: &McpIdentityContext) -> ExecutionContext {
        let actor_id = raw.actor_id.unwrap_or(self.anonymous_actor_id);
        let workspace_id = raw.workspace_id.unwrap_or_else(WorkspaceId::generate);
        let correlation_id = raw.correlation_id.unwrap_or_else(CorrelationId::generate);

        ExecutionContext::builder()
            .execution_id(ExecutionId::generate())
            .actor_id(actor_id)
            .actor_type(raw.actor_type)
            .workspace_id(workspace_id)
            .correlation_id(correlation_id)
            .trace_context(
                raw.trace_context
                    .clone()
                    .unwrap_or_else(TraceContext::random),
            )
            .timestamp(modlattice_kernel::Timestamp::now_utc())
            .build()
            .expect("McpIdentityResolver 已填充全部必填字段，build 不应失败")
    }
}

impl Default for McpIdentityResolver {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::{ActorId, CorrelationId, WorkspaceId};

    #[test]
    fn empty_context_resolves_with_safe_defaults() {
        let resolver = McpIdentityResolver::new();
        let raw = McpIdentityContext::empty();
        let ctx = resolver.resolve(&raw);

        assert_eq!(ctx.actor_type(), ActorType::McpClient);
        // 身份缺失时解析器仍然产生有效上下文
        assert_eq!(
            ctx.trace_context().trace_id().len(),
            modlattice_kernel::TraceContext::TRACE_ID_LEN
        );
    }

    #[test]
    fn full_context_preserves_provided_fields() {
        let resolver = McpIdentityResolver::new();
        let actor = ActorId::generate();
        let workspace = WorkspaceId::generate();
        let correlation = CorrelationId::generate();
        let trace = TraceContext::random();

        let raw = McpIdentityContext::new(
            Some(actor),
            Some(workspace),
            Some(correlation),
            Some(trace.clone()),
        );
        let ctx = resolver.resolve(&raw);

        assert_eq!(ctx.actor_id(), actor);
        assert_eq!(ctx.actor_type(), ActorType::McpClient);
        assert_eq!(ctx.workspace_id(), workspace);
        assert_eq!(ctx.correlation_id(), correlation);
        assert_eq!(ctx.trace_context(), &trace);
    }

    #[test]
    fn actor_type_is_always_mcp_client() {
        // 外部不能通过 McpIdentityContext 指定其他 ActorType
        let raw = McpIdentityContext::empty();
        assert_eq!(raw.actor_type(), ActorType::McpClient);

        let resolver = McpIdentityResolver::new();
        let ctx = resolver.resolve(&raw);
        assert_eq!(ctx.actor_type(), ActorType::McpClient);
    }

    #[test]
    fn different_resolutions_produce_different_execution_ids() {
        let resolver = McpIdentityResolver::new();
        let raw = McpIdentityContext::empty();
        let ctx1 = resolver.resolve(&raw);
        let ctx2 = resolver.resolve(&raw);

        assert_ne!(ctx1.execution_id(), ctx2.execution_id());
    }

    #[test]
    fn anonymous_actor_is_stable_within_same_resolver() {
        let resolver = McpIdentityResolver::new();
        let raw = McpIdentityContext::empty();
        let ctx1 = resolver.resolve(&raw);
        let ctx2 = resolver.resolve(&raw);

        // 同一解析器的匿名主体一致（审计可追踪）
        assert_eq!(ctx1.actor_id(), ctx2.actor_id());
    }

    #[test]
    fn different_resolvers_produce_different_anonymous_actors() {
        let resolver1 = McpIdentityResolver::new();
        let resolver2 = McpIdentityResolver::new();
        let raw = McpIdentityContext::empty();
        let ctx1 = resolver1.resolve(&raw);
        let ctx2 = resolver2.resolve(&raw);

        // 不同解析器的匿名主体不同（隔离）
        assert_ne!(ctx1.actor_id(), ctx2.actor_id());
    }

    #[test]
    fn with_actor_yields_stable_identity_across_resolvers() {
        // §8.2：本地宿主用持久化稳定 agent id，跨构造/跨进程身份一致。
        let actor = ActorId::generate();
        let raw = McpIdentityContext::empty();
        let ctx1 = McpIdentityResolver::with_actor(actor).resolve(&raw);
        let ctx2 = McpIdentityResolver::with_actor(actor).resolve(&raw);
        assert_eq!(ctx1.actor_id(), actor);
        assert_eq!(ctx2.actor_id(), actor);
        // 但 actor_type 仍钉死为 McpClient（不改判）。
        assert_eq!(ctx1.actor_type(), ActorType::McpClient);
    }

    #[test]
    fn partial_context_fills_only_missing_fields() {
        let resolver = McpIdentityResolver::new();
        let actor = ActorId::generate();
        let workspace = WorkspaceId::generate();

        let raw = McpIdentityContext::new(Some(actor), Some(workspace), None, None);
        let ctx = resolver.resolve(&raw);

        assert_eq!(ctx.actor_id(), actor);
        assert_eq!(ctx.workspace_id(), workspace);
        // correlation_id 和 trace_context 缺失，由解析器填充
        assert!(!ctx.trace_context().trace_id().is_empty());
    }
}
