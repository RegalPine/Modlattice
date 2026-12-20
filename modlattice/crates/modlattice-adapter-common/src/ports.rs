//! 中立服务端口（完整 P0 收口 B08 §291）。
//!
//! REST／CLI／MCP 三个协议适配器受依赖门禁约束（MLT-IMPL-02 §5.3）不得直接引用
//! `modlattice-traceability`／`modlattice-security`，但又要暴露真实的追溯查询、审批
//! 与认证工作流。与 [`crate::execution_bridge::ExecutionAdmission`] 同一手法：在本层
//! 定义**中立 trait + 中立视图**，由宿主（Local／Server）在装配时实现并注入，
//! 实现内部再转调真实领域服务。协议层因此拿不到领域类型、也复制不了业务规则，
//! 「同一操作在三协议下产生同一事实」由端口契约保证，而不是各写一份。

use serde::{Deserialize, Serialize};

use modlattice_capability::CapabilityError;

/// 追溯查询端口：由宿主转调 `modlattice-traceability::TraceQueryEngine`（B07 §3 真实边）。
pub trait TracePort: Send + Sync {
    /// 沿真实追踪边回溯 `Requirement → … → Artifact`；受租户／项目／深度限界约束。
    fn trace_requirement_to_artifact(
        &self,
        requirement_ref: &str,
        tenant: &str,
        project: &str,
        max_depth: usize,
    ) -> Result<TraceChainView, CapabilityError>;

    /// 计算某项目的真实需求覆盖率：分母为项目内有效需求，分子为有追踪链的需求。
    fn coverage(&self, tenant: &str, project: &str) -> Result<CoverageView, CapabilityError>;
}

/// 追踪链节点（中立投影，不泄露领域类型）。
#[derive(Debug, Clone, Serialize)]
pub struct TraceNode {
    /// 节点引用（Requirement／Model Revision／Mapping／Artifact 的真实身份）。
    pub reference: String,
    /// 节点类别。
    pub kind: String,
}

/// 追踪边。
#[derive(Debug, Clone, Serialize)]
pub struct TraceEdge {
    /// 起点引用。
    pub from: String,
    /// 终点引用。
    pub to: String,
    /// 关系语义。
    pub relation: String,
}

/// 追踪链视图。
#[derive(Debug, Clone, Serialize)]
pub struct TraceChainView {
    /// 起点引用。
    pub origin: String,
    /// 节点集合。
    pub nodes: Vec<TraceNode>,
    /// 边集合。
    pub edges: Vec<TraceEdge>,
    /// 链路是否完整（可达产物）。
    pub complete: bool,
    /// 完整性状态（traceability 的 `CompletenessStatus` 文本投影）。
    pub completeness: String,
}

/// 覆盖率视图。
#[derive(Debug, Clone, Serialize)]
pub struct CoverageView {
    /// 已追踪需求数。
    pub traced: usize,
    /// 有效需求总数（分母）。
    pub total: usize,
    /// 覆盖率（0.0–1.0，真实计算，不伪造）。
    pub ratio: f64,
    /// 无来源／未追踪项引用。
    pub untraced: Vec<String>,
}

/// 审批端口：由宿主转调 `modlattice-security` 的审批与仓储（B03 §4 绑定输入摘要）。
pub trait ApprovalPort: Send + Sync {
    /// 列出某主体可见的待决／已决审批。
    fn list(&self, principal: &str) -> Result<Vec<ApprovalView>, CapabilityError>;

    /// 记录一次审批决定；不允许跨输入或跨操作复用同一批准。
    fn decide(
        &self,
        approval_id: &str,
        decision: ApprovalDecisionKind,
        principal: &str,
    ) -> Result<ApprovalView, CapabilityError>;
}

/// 审批决定类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApprovalDecisionKind {
    /// 批准。
    Approved,
    /// 驳回。
    Rejected,
}

/// 审批视图。
#[derive(Debug, Clone, Serialize)]
pub struct ApprovalView {
    /// 审批记录 ID。
    pub approval_id: String,
    /// 被批准的操作（能力 ID）。
    pub operation: String,
    /// 目标资源引用。
    pub target_resource: String,
    /// 绑定输入摘要（防跨输入复用）。
    pub input_digest: String,
    /// 状态：PENDING／APPROVED／REJECTED／EXPIRED。
    pub status: String,
    /// 决定主体（未决为 None）。
    pub decided_by: Option<String>,
}

/// 认证端口：由宿主转调 `modlattice-security::Authenticator`（B03 短期可撤销会话）。
pub trait AuthPort: Send + Sync {
    /// 为已认证主体签发一条短期会话（返回一次性明文令牌，服务端只存摘要）。
    fn create_session(&self, request: SessionRequest) -> Result<SessionView, CapabilityError>;

    /// 校验令牌，成功返回可信身份。
    fn verify(&self, token: &str) -> Result<IdentityView, CapabilityError>;

    /// 撤销指定会话。
    fn revoke(&self, session_id: &str) -> Result<(), CapabilityError>;
}

/// 会话签发请求（主体字段来自已认证的宿主入口，非任意客户端自报）。
#[derive(Debug, Clone, Deserialize)]
pub struct SessionRequest {
    /// 主体 ID。
    pub principal_id: String,
    /// 执行主体（actor）ID。
    pub actor_id: String,
    /// 租户。
    pub tenant: String,
    /// 角色集合。
    pub roles: Vec<String>,
    /// 会话 TTL（秒，受宿主上界约束）。
    pub ttl_secs: i64,
}

/// 会话签发结果。
#[derive(Debug, Clone, Serialize)]
pub struct SessionView {
    /// 会话 ID。
    pub session_id: String,
    /// 一次性明文令牌（仅本次返回）。
    pub token: String,
    /// 过期时间（RFC 3339）。
    pub expires_at: String,
}

/// 校验后的可信身份视图。
#[derive(Debug, Clone, Serialize)]
pub struct IdentityView {
    /// 主体 ID。
    pub principal_id: String,
    /// actor ID。
    pub actor_id: String,
    /// 租户。
    pub tenant: String,
    /// 角色集合。
    pub roles: Vec<String>,
    /// 会话 ID。
    pub session_id: String,
}
