//! 授权钩子（MLT-IMPL-07 §8 + ARCH-006 §8.1；真实 RBAC/ABAC 属阶段 6，ADR-011）。
//!
//! ## 阶段 1 的边界（计划 §F6 原文）
//!
//! > `PermissionCheckPort` 同步接口 + 内置策略 `PolicyGate`（R0/R1 放行、R2/R3 需显式
//! > 授权记录）；真实 RBAC+ABAC / Delegation 属阶段 6（ARCH-012），**不得在阶段 1 自造
//! > 权限体系**，Delegation 缺失即拒绝（IMPL-07 §16 安全测试项）。
//!
//! 因此本模块只提供**钩子形状 + 一个刻意保守的最小策略**，不是权限系统：
//! 没有角色表、没有属性表达式引擎、没有策略语言。[`PolicyGate`] 的判定规则全部写在
//! 一处并可逐条测试，就是为了让人一眼看出「这里没有偷偷长出一套权限体系」。
//!
//! ## 「可发现 ≠ 已授权」（ARCH-006 §6.3）
//!
//! 端口签名不接受 `CapabilityDescriptor`，只接受 [`AuthorizationRequest`]：执行时由
//! Executor 从**能力定义**重新取权限要求与风险等级，而不是复用发现结果里的字段，
//! 否则 Registry 的可见列表就成了事实上的授权凭证。
//!
//! ## 判定失败 ≠ Handler 失败（§7.1）
//!
//! [`AuthorizationDecision::Denied`] 只产生 REJECTED 所需的拒绝原因，其分类是
//! `AuthorizationDenied`（稳定码 `AUTHORIZATION_DENIED` / `APPROVAL_REQUIRED`），
//! 与 `InternalError`（Handler 崩）在类型上就已分开。

use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, ExecutionId, ProjectId, Timestamp,
    WorkspaceId,
};

use crate::definition::{RiskLevel, SideEffect};
use crate::error::CapabilityError;
use crate::identity::CapabilityId;

/// 审批记录（§8.1「高风险操作审批」的凭据形状）。
///
/// 完整 P0 收口 B03 §4：审批必须**绑定**到确切的一次执行——主体、操作、目标资源、
/// 输入摘要、有效期与决定缺一不可，跨输入或跨操作不得复用同一张批准。
/// 历史遗留的未绑定记录（缺任一绑定要素）仍可读、可审计，但**不得**再被当作有效
/// 高风险批准（见 [`ApprovalRecord::authorizes`] 与 [`ApprovalRecord::is_legacy_unbound`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRecord {
    /// 审批单标识（外部审批系统的引用，不是结论本身）。
    pub ticket: String,
    /// 审批人。
    pub approver: ActorId,
    /// 审批时间。
    pub approved_at: Timestamp,
    /// 被批准的执行主体；`None` = 历史未绑定记录。
    pub subject: Option<ActorId>,
    /// 被批准的操作权限名（`域:动作`）；`None` = 未绑定。
    pub operation: Option<String>,
    /// 被批准的目标工作区；`None` = 未绑定。
    pub workspace_id: Option<WorkspaceId>,
    /// 被批准的目标项目（可空：工作区级批准）。
    pub project_id: Option<ProjectId>,
    /// 被批准的具体输入摘要；跨输入不得复用。`None` = 未绑定。
    pub input_digest: Option<ContentDigest>,
    /// 审批有效期；`None` = 无期限（阶段 1 允许但会进诊断）。
    pub expires_at: Option<Timestamp>,
    /// 审批决定；非 `Approved` 一律不作有效批准。
    pub decision: ApprovalOutcome,
}

/// 审批决定（§8.1 高风险须明确批准，不能拿"待定/已拒"顶替）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalOutcome {
    /// 明确批准。
    Approved,
    /// 明确拒绝。
    Rejected,
    /// 待定（尚未决定，不作有效批准）。
    Pending,
}

impl ApprovalRecord {
    /// 由一次授权请求绑定构造有效批准（推荐入口，避免手工漏填绑定要素）。
    #[must_use]
    pub fn bound(
        request: &AuthorizationRequest<'_>,
        approver: ActorId,
        ticket: impl Into<String>,
        approved_at: Timestamp,
        expires_at: Option<Timestamp>,
    ) -> Self {
        Self {
            ticket: ticket.into(),
            approver,
            approved_at,
            subject: Some(request.actor_id),
            operation: Some(request.permission.to_string()),
            workspace_id: Some(request.workspace_id),
            project_id: request.project_id,
            input_digest: request.input_digest,
            expires_at,
            decision: ApprovalOutcome::Approved,
        }
    }

    /// 是否批准并**绑定命中**给定授权请求（B03 §4 的核心判据）。
    ///
    /// 要求：决定为 `Approved`、未过期、主体/操作/工作区/项目/输入摘要逐项相等；
    /// 请求无输入摘要时不放行（无法核对绑定即视为跨输入）。
    #[must_use]
    pub fn authorizes(&self, request: &AuthorizationRequest<'_>) -> bool {
        self.decision == ApprovalOutcome::Approved
            && self.expires_at.is_none_or(|expiry| expiry > request.now)
            && self.subject == Some(request.actor_id)
            && self.operation.as_deref() == Some(request.permission)
            && self.workspace_id == Some(request.workspace_id)
            && self.project_id == request.project_id
            && request.input_digest.is_some()
            && self.input_digest == request.input_digest
    }

    /// 是否属历史遗留的未绑定记录（缺任一绑定要素）：保留可读但不作有效批准。
    #[must_use]
    pub fn is_legacy_unbound(&self) -> bool {
        self.subject.is_none()
            || self.operation.is_none()
            || self.workspace_id.is_none()
            || self.input_digest.is_none()
            || self.decision != ApprovalOutcome::Approved
    }
}

/// 显式授权记录（§8.1「显式授权」+「所有授权决策可追踪」）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantRecord {
    /// 授权标识（进诊断，便于回溯是哪条授权放行的）。
    pub grant_id: String,
    /// 被授权主体。
    pub subject: ActorId,
    /// 权限模式：`model:publish` 精确，或 `model:*` 域内通配。
    pub permission: String,
    /// 资源范围：`workspace:<id>` / `project:<id>` / `*`。
    pub resource_scope: Vec<String>,
    /// 签发人。
    pub issued_by: ActorId,
    /// 签发时间。
    pub issued_at: Timestamp,
    /// 到期时间（`None` = 无期限，阶段 1 允许但会进诊断）。
    pub expires_at: Option<Timestamp>,
    /// 关联审批（R3 必备，见 [`GrantRecord::satisfies_risk`]）。
    pub approval: Option<ApprovalRecord>,
}

impl GrantRecord {
    /// 权限模式是否覆盖目标权限。
    pub fn covers_permission(&self, permission: &str) -> bool {
        if self.permission == permission {
            return true;
        }
        // 只支持「同域 `*`」一档通配：自造更复杂的匹配语言属阶段 6（ADR-011）。
        match self.permission.split_once(':') {
            Some((domain, "*")) => permission
                .split_once(':')
                .is_some_and(|(target, _)| target == domain),
            _ => false,
        }
    }

    /// 资源范围是否覆盖当前工作区/项目。
    pub fn covers_resource(&self, workspace: &WorkspaceId, project: Option<ProjectId>) -> bool {
        if self.resource_scope.iter().any(|scope| scope == "*") {
            return true;
        }
        let workspace_scope = format!("workspace:{workspace}");
        if !self.resource_scope.contains(&workspace_scope) {
            return false;
        }
        match project {
            Some(project) => {
                let target = format!("project:{project}");
                self.resource_scope.iter().any(|scope| scope == &target)
            }
            // 请求未限定项目：工作区级授权即足够。
            None => true,
        }
    }

    /// 是否在有效期内。
    pub fn is_live_at(&self, now: Timestamp) -> bool {
        self.expires_at.is_none_or(|expiry| expiry > now)
    }

    /// 该授权是否满足给定风险等级的要求（§8.1 高风险须审批）。
    ///
    /// R2 需有效授权记录；R3 额外要求记录携带**绑定命中本次请求**的审批凭据
    /// （跨输入/跨操作复用旧批准无效）。R0/R1 不调用此函数。
    pub fn satisfies_risk(&self, risk: RiskLevel, request: &AuthorizationRequest<'_>) -> bool {
        match risk {
            RiskLevel::R0 | RiskLevel::R1 => true,
            RiskLevel::R2 => true,
            RiskLevel::R3 => self
                .approval
                .as_ref()
                .is_some_and(|approval| approval.authorizes(request)),
        }
    }
}

/// Agent 委托（§8.2 七要素逐项落地）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delegation {
    /// 委托标识。
    pub delegation_id: String,
    /// 委托主体（人类用户或其他有权主体）。
    pub delegator: ActorId,
    /// 被委托 Agent。
    pub agent: ActorId,
    /// 授权能力范围：`model.read` 精确或 `model.*` 域内通配。
    pub capability_scope: Vec<String>,
    /// 资源范围。
    pub resource_scope: Vec<String>,
    /// 有效期限。
    pub expires_at: Timestamp,
    /// 风险上限（Agent 不得执行高于上限的能力）。
    pub risk_ceiling: RiskLevel,
    /// 审批信息（高风险委托须带；普通委托可为空）。
    pub approval: Option<ApprovalRecord>,
}

impl Delegation {
    /// 能力范围是否覆盖（§16「Delegation 超出范围时拒绝执行」）。
    pub fn covers_capability(&self, capability_id: &CapabilityId) -> bool {
        let text = capability_id.as_str();
        self.capability_scope.iter().any(|scope| {
            if scope == "*" || scope == text {
                return true;
            }
            match scope.strip_suffix(".*") {
                Some(prefix) => text
                    .strip_prefix(prefix)
                    .is_some_and(|rest| rest.starts_with('.')),
                None => false,
            }
        })
    }

    /// 资源范围是否覆盖。
    pub fn covers_resource(&self, workspace: &WorkspaceId, project: Option<ProjectId>) -> bool {
        if self.resource_scope.iter().any(|scope| scope == "*") {
            return true;
        }
        let workspace_scope = format!("workspace:{workspace}");
        if !self.resource_scope.contains(&workspace_scope) {
            return false;
        }
        match project {
            Some(project) => {
                let target = format!("project:{project}");
                self.resource_scope.iter().any(|scope| scope == &target)
            }
            None => true,
        }
    }

    /// 风险是否在上限内（§8.2「Agent 不得自动继承用户全部权限」）。
    pub fn allows_risk(&self, risk: RiskLevel) -> bool {
        risk_rank(risk) <= risk_rank(self.risk_ceiling)
    }

    /// 是否在有效期内。
    pub fn is_live_at(&self, now: Timestamp) -> bool {
        self.expires_at > now
    }
}

fn risk_rank(level: RiskLevel) -> u8 {
    RiskLevel::ALL
        .iter()
        .position(|candidate| *candidate == level)
        .unwrap_or(usize::MAX) as u8
}

/// 是否属「受委托主体」：Agent 与 MCP 客户端不得自动继承用户全权（§8.2 首句）。
///
/// 只把这两类当受委托主体：`User` 是委托的源头，`Service` / `System` 属阶段 1
/// 的内部调用方（它们的权限走授权记录而非委托），`CliClient` 同理。
pub fn is_delegated_subject(kind: ActorType) -> bool {
    matches!(kind, ActorType::Agent | ActorType::McpClient)
}

/// 授权判定输入（由 Executor 从**定义**而非发现结果装配）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizationRequest<'a> {
    /// 目标能力。
    pub capability_id: &'a CapabilityId,
    /// 契约版本。
    pub capability_version: &'a str,
    /// 定义声明的权限要求（§8.1 `域:动作`）。
    pub permission: &'a str,
    /// 定义声明的风险等级。
    pub risk_level: RiskLevel,
    /// 定义声明的副作用。
    pub side_effect: SideEffect,
    /// 执行主体。
    pub actor_id: ActorId,
    /// 主体类型（Agent / MCP 客户端等受委托主体需 Delegation）。
    pub actor_type: ActorType,
    /// 工作区。
    pub workspace_id: WorkspaceId,
    /// 项目。
    pub project_id: Option<ProjectId>,
    /// 携带的委托（仅受委托主体有意义；缺失即拒）。
    pub delegation: Option<&'a Delegation>,
    /// 判定时刻（显式传入而不是读系统时钟，便于测到期分支）。
    pub now: Timestamp,
    /// 关联链（授权决策必须可追踪，§8.1）。
    pub correlation_id: Option<CorrelationId>,
    /// 本次执行身份。
    pub execution_id: Option<ExecutionId>,
    /// 本次执行的输入摘要（审批绑定核对用；缺省 `None` 表示无可核对输入）。
    ///
    /// R3 批准必须绑到具体输入，故无此字段时高风险批准不予采信（B03 §4）。
    pub input_digest: Option<ContentDigest>,
}

/// 授权结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorizationDecision {
    /// 放行，携带**放行依据**（不是布尔值——§8.1「所有授权决策可追踪」）。
    Granted {
        /// 依据说明。
        reason: String,
        /// 命中的授权记录（若有）。
        grant_id: Option<String>,
        /// 命中的委托（若有）。
        delegation_id: Option<String>,
    },
    /// 拒绝，携带可操作原因。
    Denied {
        /// 拒绝原因（进 ExecutionRecord 的拒绝原因，§7.1）。
        reason: String,
        /// 是否属「补审批即可放行」（决定稳定码 APPROVAL_REQUIRED vs AUTHORIZATION_DENIED）。
        requires_approval: bool,
    },
}

impl AuthorizationDecision {
    /// 是否放行。
    pub fn is_granted(&self) -> bool {
        matches!(self, AuthorizationDecision::Granted { .. })
    }

    /// 转成能力层错误（未放行时调用；分类落在授权维，不冒充 Handler 失败）。
    pub fn into_error(self) -> CapabilityError {
        match self {
            AuthorizationDecision::Granted { reason, .. } => CapabilityError::new(
                crate::error::CapabilityErrorKind::InternalError,
                format!("已放行的决策不应转成错误：{reason}"),
            ),
            AuthorizationDecision::Denied {
                reason,
                requires_approval,
            } => {
                if requires_approval {
                    CapabilityError::approval_required(reason)
                } else {
                    CapabilityError::new(
                        crate::error::CapabilityErrorKind::AuthorizationDenied,
                        reason,
                    )
                }
            }
        }
    }
}

/// 授权端口（§8.1「Executor 调用统一授权服务，不自行实现另一套权限体系」）。
pub trait PermissionCheckPort: Send + Sync {
    /// 判定一次能力调用是否被授权。
    fn check(&self, request: &AuthorizationRequest<'_>) -> AuthorizationDecision;

    /// 判定者标识（进诊断，RISK-LEDGER R-13 的可归因要求）。
    fn name(&self) -> &str;
}

/// 委托解析端口（§8.2：为受委托主体取回宿主可信侧签发/校验的 [`Delegation`]）。
///
/// 这是「执行器没有委托传递通道」这一阶段 1 缺口的 Phase-2 补位：由应用服务在
/// 受理期按 `context.actor_id` 从可信存储（如 `delegations` 表）解析，命中后经
/// [`crate::execution::CapabilityExecutionRequest::with_delegation`] 贴入请求。
/// 协议适配器/客户端无路径向本端口注入，故委托不可被普通执行参数伪造。
pub trait DelegationResolver: Send + Sync {
    /// 解析给定 Agent 主体对某能力调用的有效委托；无有效委托返回 `None`。
    fn resolve(&self, agent: &ActorId, capability: &CapabilityId) -> Option<Delegation>;
}

/// 阶段 1 内置最小策略。
///
/// 规则按顺序命中，先拒后放：
///
/// 1. **受委托主体必须有 Delegation**（§8.2 末句 + §16 安全项）：Agent / MCP 客户端
///    没有有效委托一律拒；有委托但范围、资源、风险上限、期限任一不满足也拒。
/// 2. **外部副作用必须显式授权**（§8.2 副作用治理）：`EXTERNAL_EXECUTION` 不接受
///    「R0/R1 就放行」的捷径。
/// 3. **R0/R1 默认放行**（计划 §F6 口径：低风险读操作与受控数据修改走正式权限名，
///    但无需额外授权记录）。
/// 4. **R2/R3 必须有显式授权记录**：R2 需有效 grant；R3 还需 grant 携带审批凭据，
///    缺审批即 `requires_approval = true`。
/// 5. 其余一律**默认拒绝**（§8.1）。
#[derive(Debug, Default, Clone)]
pub struct PolicyGate {
    grants: Vec<GrantRecord>,
}

impl PolicyGate {
    /// 空策略（只有 R0/R1 读操作能过）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 带授权记录构造。
    pub fn with_grants(grants: impl IntoIterator<Item = GrantRecord>) -> Self {
        Self {
            grants: grants.into_iter().collect(),
        }
    }

    /// 追加一条授权记录。
    pub fn grant(&mut self, record: GrantRecord) {
        self.grants.push(record);
    }

    /// 撤销授权（按 grant_id）。
    pub fn revoke(&mut self, grant_id: &str) -> bool {
        let before = self.grants.len();
        self.grants.retain(|grant| grant.grant_id != grant_id);
        self.grants.len() != before
    }

    /// 当前有效授权条数（诊断用）。
    pub fn grant_count(&self) -> usize {
        self.grants.len()
    }

    fn find_grant(&self, request: &AuthorizationRequest<'_>) -> Option<&GrantRecord> {
        self.grants.iter().find(|grant| {
            grant.subject == request.actor_id
                && grant.covers_permission(request.permission)
                && grant.covers_resource(&request.workspace_id, request.project_id)
                && grant.is_live_at(request.now)
        })
    }

    /// 受委托主体判定（规则 1）。返回 `Some` 表示已由委托分支给出结论。
    fn delegated_verdict(
        &self,
        request: &AuthorizationRequest<'_>,
    ) -> Option<AuthorizationDecision> {
        if !is_delegated_subject(request.actor_type) {
            return None;
        }
        let Some(delegation) = request.delegation else {
            return Some(AuthorizationDecision::Denied {
                reason: format!(
                    "{} 主体调用 `{}` 缺少 Delegation（§8.2：Delegation 不能被普通执行参数替代）",
                    request.actor_type.as_str(),
                    request.capability_id.as_str()
                ),
                requires_approval: false,
            });
        };
        if !delegation.is_live_at(request.now) {
            return Some(AuthorizationDecision::Denied {
                reason: format!("Delegation `{}` 已过期", delegation.delegation_id),
                requires_approval: true,
            });
        }
        if delegation.agent != request.actor_id {
            return Some(AuthorizationDecision::Denied {
                reason: "Delegation 的被委托 Agent 与当前执行主体不一致".to_string(),
                requires_approval: false,
            });
        }
        if !delegation.covers_capability(request.capability_id) {
            return Some(AuthorizationDecision::Denied {
                reason: format!(
                    "Delegation 能力范围 {:?} 不覆盖 `{}`",
                    delegation.capability_scope,
                    request.capability_id.as_str()
                ),
                requires_approval: false,
            });
        }
        if !delegation.covers_resource(&request.workspace_id, request.project_id) {
            return Some(AuthorizationDecision::Denied {
                reason: "Delegation 资源范围不覆盖当前工作区/项目".to_string(),
                requires_approval: false,
            });
        }
        if !delegation.allows_risk(request.risk_level) {
            return Some(AuthorizationDecision::Denied {
                reason: format!(
                    "Delegation 风险上限 {} 低于能力要求的 {}",
                    delegation.risk_ceiling.as_str(),
                    request.risk_level.as_str()
                ),
                requires_approval: true,
            });
        }
        // 委托成立后仍要继续走授权记录判定：委托 ≠ 全权（§8.2 首句）。
        None
    }
}

impl PermissionCheckPort for PolicyGate {
    fn check(&self, request: &AuthorizationRequest<'_>) -> AuthorizationDecision {
        if let Some(verdict) = self.delegated_verdict(request) {
            return verdict;
        }
        if request.side_effect == SideEffect::ExternalExecution {
            let Some(grant) = self.find_grant(request) else {
                return AuthorizationDecision::Denied {
                    reason: format!(
                        "外部副作用能力 `{}` 必须有显式授权记录（§8.2）",
                        request.capability_id.as_str()
                    ),
                    requires_approval: true,
                };
            };
            return AuthorizationDecision::Granted {
                reason: format!("外部副作用由授权记录 {} 显式放行", grant.grant_id),
                grant_id: Some(grant.grant_id.clone()),
                delegation_id: request.delegation.map(|d| d.delegation_id.clone()),
            };
        }
        match request.risk_level {
            RiskLevel::R0 | RiskLevel::R1 => AuthorizationDecision::Granted {
                reason: format!("风险等级 {} 属阶段 1 放行区间", request.risk_level.as_str()),
                grant_id: self.find_grant(request).map(|grant| grant.grant_id.clone()),
                delegation_id: request
                    .delegation
                    .map(|delegation| delegation.delegation_id.clone()),
            },
            RiskLevel::R2 | RiskLevel::R3 => {
                let Some(grant) = self.find_grant(request) else {
                    return AuthorizationDecision::Denied {
                        reason: format!(
                            "风险等级 {} 的能力 `{}` 需要针对 `{}` 的显式授权记录（§8.1）",
                            request.risk_level.as_str(),
                            request.capability_id.as_str(),
                            request.permission
                        ),
                        requires_approval: request.risk_level == RiskLevel::R3,
                    };
                };
                if !grant.satisfies_risk(request.risk_level, request) {
                    return AuthorizationDecision::Denied {
                        reason: format!("授权记录 {} 缺少 R3 能力所需的审批凭据", grant.grant_id),
                        requires_approval: true,
                    };
                }
                AuthorizationDecision::Granted {
                    reason: format!("由授权记录 {} 显式放行", grant.grant_id),
                    grant_id: Some(grant.grant_id.clone()),
                    delegation_id: request
                        .delegation
                        .map(|delegation| delegation.delegation_id.clone()),
                }
            }
        }
    }

    fn name(&self) -> &str {
        "capability:policy-gate(phase-1)"
    }
}

/// 阶段 1 之外形态的占位实现：**一律拒绝**，绝不默认放行。
///
/// 存在的意义是让「没有接授权服务」这件事在运行时是显式失败，而不是静默放行；
/// 装配层若忘记注入真实端口，`tests/cap_executor_authorization.rs` 会立刻暴露它。
#[derive(Debug, Default, Clone, Copy)]
pub struct DenyAll;

impl PermissionCheckPort for DenyAll {
    fn check(&self, request: &AuthorizationRequest<'_>) -> AuthorizationDecision {
        AuthorizationDecision::Denied {
            reason: format!(
                "未装配授权服务，默认拒绝 `{}`（§8.1 默认拒绝）",
                request.capability_id.as_str()
            ),
            requires_approval: true,
        }
    }

    fn name(&self) -> &str {
        "capability:deny-all"
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    fn workspace() -> WorkspaceId {
        WorkspaceId::new(EntityId::now_v7())
    }

    /// 构造一次授权判定输入。
    ///
    /// 能力标识由调用方持有、此处只借用——端口吃的是「一次判定的上下文」，
    /// 不在钩子内部造身份（真实执行时 Executor 传进来的是 Registry 里的定义 ID）。
    fn request<'a>(
        capability_id: &'a CapabilityId,
        risk: RiskLevel,
        side: SideEffect,
        actor_type: ActorType,
    ) -> AuthorizationRequest<'a> {
        AuthorizationRequest {
            capability_id,
            capability_version: "1.0.0",
            permission: "model:publish",
            risk_level: risk,
            side_effect: side,
            actor_id: ActorId::new(EntityId::now_v7()),
            actor_type,
            workspace_id: workspace(),
            project_id: None,
            delegation: None,
            now: Timestamp::now_utc(),
            correlation_id: None,
            execution_id: None,
            input_digest: Some(ContentDigest::of_bytes(b"approved-input")),
        }
    }

    fn grant(
        subject: ActorId,
        permission: &str,
        scope: Vec<String>,
        approval: Option<ApprovalRecord>,
        expires_at: Option<Timestamp>,
    ) -> GrantRecord {
        GrantRecord {
            grant_id: format!("grant-{permission}"),
            subject,
            permission: permission.to_string(),
            resource_scope: scope,
            issued_by: ActorId::new(EntityId::now_v7()),
            issued_at: Timestamp::now_utc(),
            expires_at,
            approval,
        }
    }

    /// 构造绑定到给定请求的有效批准（B03 §4：跨输入/跨操作复用无效）。
    fn bound_approval(request: &AuthorizationRequest<'_>) -> ApprovalRecord {
        ApprovalRecord::bound(
            request,
            ActorId::new(EntityId::now_v7()),
            "CHG-1",
            Timestamp::now_utc(),
            None,
        )
    }

    /// 构造历史遗留的未绑定批准（缺绑定要素，不得作为有效高风险批准）。
    fn legacy_approval() -> ApprovalRecord {
        ApprovalRecord {
            ticket: "CHG-LEGACY".to_string(),
            approver: ActorId::new(EntityId::now_v7()),
            approved_at: Timestamp::now_utc(),
            subject: None,
            operation: None,
            workspace_id: None,
            project_id: None,
            input_digest: None,
            expires_at: None,
            decision: ApprovalOutcome::Approved,
        }
    }

    #[test]
    fn low_risk_is_granted_and_high_risk_needs_an_explicit_record() {
        let publish = CapabilityId::parse("model.publish").unwrap();
        let gate = PolicyGate::new();
        // R0 只读：放行且给出依据文本（不是裸布尔）。
        let read = gate.check(&request(
            &publish,
            RiskLevel::R0,
            SideEffect::ReadOnly,
            ActorType::User,
        ));
        assert!(read.is_granted(), "{read:?}");
        // R1 受控修改：阶段 1 放行区间内。
        let draft = gate.check(&request(
            &publish,
            RiskLevel::R1,
            SideEffect::ModelMutation,
            ActorType::User,
        ));
        assert!(draft.is_granted());
        assert_eq!(
            draft.into_error().kind(),
            crate::error::CapabilityErrorKind::InternalError,
            "已放行不应被当错误使用"
        );

        // R2 无授权记录：拒绝，且不是「需审批」分支。
        let denied_req = request(
            &publish,
            RiskLevel::R2,
            SideEffect::ModelMutation,
            ActorType::User,
        );
        let subject = denied_req.actor_id;
        let denied = gate.check(&denied_req);
        let AuthorizationDecision::Denied {
            reason,
            requires_approval,
        } = &denied
        else {
            panic!("R2 无授权必须被拒");
        };
        assert!(!requires_approval, "{reason}");
        assert!(reason.contains("显式授权记录"), "{reason}");
        let err = denied.into_error();
        assert_eq!(
            err.kind(),
            crate::error::CapabilityErrorKind::AuthorizationDenied
        );
        assert_eq!(
            err.code(),
            modlattice_kernel::error::code::AUTHORIZATION_DENIED
        );

        // 有记录即放行，且放行依据带得回 grant 标识。
        let mut gate = PolicyGate::new();
        gate.grant(grant(
            subject,
            "model:publish",
            vec!["*".to_string()],
            None,
            None,
        ));
        let granted = gate.check(&denied_req);
        assert!(granted.is_granted(), "{granted:?}");
        let AuthorizationDecision::Granted {
            grant_id, reason, ..
        } = granted
        else {
            unreachable!()
        };
        assert_eq!(grant_id.as_deref(), Some("grant-model:publish"));
        assert!(reason.contains("grant-model:publish"), "{reason}");
    }

    #[test]
    fn r3_requires_an_approval_ticket_not_just_a_grant() {
        let publish = CapabilityId::parse("model.publish").unwrap();
        let subject = ActorId::new(EntityId::now_v7());
        // 只有授权、没有审批凭据：R3 仍拒，且标记为「补审批即可」。
        let gate =
            PolicyGate::with_grants([grant(subject, "model:*", vec!["*".to_string()], None, None)]);
        let mut req = request(
            &publish,
            RiskLevel::R3,
            SideEffect::ProjectMutation,
            ActorType::User,
        );
        req.actor_id = subject;
        let denied = gate.check(&req);
        let AuthorizationDecision::Denied {
            reason,
            requires_approval,
        } = &denied
        else {
            panic!("R3 缺审批必须被拒：{denied:?}");
        };
        assert!(*requires_approval, "{reason}");
        assert!(reason.contains("审批"), "{reason}");
        let err = denied.into_error();
        assert_eq!(
            err.code(),
            modlattice_kernel::error::code::APPROVAL_REQUIRED
        );

        // 带绑定本次请求的审批凭据后放行（同一条记录，域内通配命中精确权限）。
        let gate = PolicyGate::with_grants([grant(
            subject,
            "model:*",
            vec!["*".to_string()],
            Some(bound_approval(&req)),
            None,
        )]);
        assert!(gate.check(&req).is_granted(), "{:?}", gate.check(&req));

        // B03 §4：未绑定的历史批准不得当作有效高风险批准。
        let legacy = PolicyGate::with_grants([grant(
            subject,
            "model:*",
            vec!["*".to_string()],
            Some(legacy_approval()),
            None,
        )]);
        assert!(
            !legacy.check(&req).is_granted(),
            "未绑定批准不得放行 R3：{:?}",
            legacy.check(&req)
        );

        // B03 §4：绑定到另一输入摘要的批准不得复用到本次请求（跨输入）。
        let mut other_input = req.clone();
        other_input.input_digest = Some(ContentDigest::of_bytes(b"different-input"));
        let cross_input = PolicyGate::with_grants([grant(
            subject,
            "model:*",
            vec!["*".to_string()],
            Some(bound_approval(&req)),
            None,
        )]);
        assert!(
            !cross_input.check(&other_input).is_granted(),
            "批准绑定具体输入，跨输入复用必须被拒"
        );

        // B03 §4：绑定到其它操作主体的批准不得顶替（跨主体）。
        let mut stranger = req.clone();
        stranger.actor_id = ActorId::new(EntityId::now_v7());
        assert!(
            !gate.check(&stranger).is_granted(),
            "批准绑主体，换主体复用必须被拒"
        );
    }

    /// 以 Unix 原点为基准取相对天数（0 = 1970-01-01），避开无 `time` 依赖的换算。
    fn day(days: i64) -> Timestamp {
        Timestamp::from_unix_nanos(i128::from(days) * 86_400_000_000_000).unwrap()
    }

    fn past() -> Timestamp {
        Timestamp::from_unix_nanos(0).unwrap()
    }

    fn future() -> Timestamp {
        Timestamp::from_unix_nanos(Timestamp::now_utc().unix_nanos() + 86_400_000_000_000).unwrap()
    }

    #[test]
    fn expired_and_out_of_scope_grants_do_not_pass() {
        let publish = CapabilityId::parse("model.publish").unwrap();
        let subject = ActorId::new(EntityId::now_v7());
        // 过期授权。
        let gate = PolicyGate::with_grants([grant(
            subject,
            "model:publish",
            vec!["*".to_string()],
            Some(legacy_approval()),
            Some(past()),
        )]);
        let mut req = request(
            &publish,
            RiskLevel::R2,
            SideEffect::ModelMutation,
            ActorType::User,
        );
        req.actor_id = subject;
        assert!(!gate.check(&req).is_granted(), "过期授权不得放行");

        // 资源范围不符：给了别的工作区。
        let gate = PolicyGate::with_grants([grant(
            subject,
            "model:publish",
            vec![format!("workspace:{}", workspace())],
            None,
            None,
        )]);
        let mut other = req.clone();
        other.workspace_id = workspace();
        assert!(!gate.check(&other).is_granted(), "跨工作区不得复用授权");
        // 主体不符。
        let mut stranger = req.clone();
        stranger.actor_id = ActorId::new(EntityId::now_v7());
        assert!(!gate.check(&stranger).is_granted());
        // 权限名不符（读权限不能顶替发布权限）。
        let gate = PolicyGate::with_grants([grant(
            subject,
            "model:read",
            vec!["*".to_string()],
            None,
            None,
        )]);
        assert!(!gate.check(&req).is_granted());
    }

    #[test]
    fn delegated_subjects_are_refused_without_and_beyond_their_scope() {
        // §16 安全测试三项逐条落：无委托 / 超出范围 / 超出风险上限。
        let publish = CapabilityId::parse("model.publish").unwrap();
        let user_actor = ActorId::new(EntityId::now_v7());
        let agent = ActorId::new(EntityId::now_v7());
        let gate = PolicyGate::new();
        let live = future();

        // (1) Agent 无 Delegation → 拒。
        let mut req = request(
            &publish,
            RiskLevel::R0,
            SideEffect::ReadOnly,
            ActorType::Agent,
        );
        req.actor_id = agent;
        let denied = gate.check(&req);
        let AuthorizationDecision::Denied { reason, .. } = &denied else {
            panic!("无委托的 Agent 必须被拒");
        };
        assert!(reason.contains("Delegation"), "{reason}");
        assert_eq!(
            denied.into_error().kind(),
            crate::error::CapabilityErrorKind::AuthorizationDenied
        );

        // MCP 客户端同样属受委托主体。
        let via_mcp = request(
            &publish,
            RiskLevel::R0,
            SideEffect::ReadOnly,
            ActorType::McpClient,
        );
        assert!(
            !gate.check(&via_mcp).is_granted(),
            "MCP 客户端无委托必须被拒"
        );

        // (2) Delegation 超出能力范围 → 拒。
        let narrow = Delegation {
            delegation_id: "dlg-1".to_string(),
            delegator: user_actor,
            agent,
            capability_scope: vec!["model.read".to_string()],
            resource_scope: vec!["*".to_string()],
            expires_at: live,
            risk_ceiling: RiskLevel::R3,
            approval: None,
        };
        let mut scoped = req.clone();
        scoped.delegation = Some(&narrow);
        assert!(
            !gate.check(&scoped).is_granted(),
            "只授 model.read 的委托不能跑 model.publish"
        );

        // (3) 风险上限不足 → 拒（即便能力范围给了通配）。
        let low_ceiling = Delegation {
            delegation_id: "dlg-2".to_string(),
            delegator: user_actor,
            agent,
            capability_scope: vec!["model.*".to_string()],
            resource_scope: vec!["*".to_string()],
            expires_at: live,
            risk_ceiling: RiskLevel::R1,
            approval: None,
        };
        let mut risky = request(
            &publish,
            RiskLevel::R2,
            SideEffect::ModelMutation,
            ActorType::Agent,
        );
        risky.actor_id = agent;
        risky.delegation = Some(&low_ceiling);
        let denied = gate.check(&risky);
        let AuthorizationDecision::Denied {
            reason,
            requires_approval,
        } = &denied
        else {
            panic!("超出风险上限的委托必须被拒");
        };
        assert!(reason.contains("风险上限"), "{reason}");
        assert!(*requires_approval);

        // (4) 过期委托 → 拒。
        let expired = Delegation {
            delegation_id: "dlg-4".to_string(),
            expires_at: past(),
            ..narrow.clone()
        };
        let mut stale = req.clone();
        stale.delegation = Some(&expired);
        assert!(!gate.check(&stale).is_granted(), "过期委托不得放行");

        // (5) 冒用他人委托（能力/资源/风险全宽松，只身份不符）→ 拒。
        let someone_else = Delegation {
            delegation_id: "dlg-3".to_string(),
            agent: ActorId::new(EntityId::now_v7()),
            capability_scope: vec!["*".to_string()],
            ..low_ceiling.clone()
        };
        let mut stolen = req.clone();
        stolen.delegation = Some(&someone_else);
        assert!(!gate.check(&stolen).is_granted(), "冒用他人委托必须被拒");

        // 正例：范围内 + 低风险 + 有效期的只读委托，走 R0 放行区间。
        let ok = Delegation {
            delegation_id: "dlg-ok".to_string(),
            delegator: user_actor,
            agent,
            capability_scope: vec!["model.*".to_string()],
            resource_scope: vec!["*".to_string()],
            expires_at: live,
            risk_ceiling: RiskLevel::R1,
            approval: None,
        };
        let mut read = request(
            &publish,
            RiskLevel::R0,
            SideEffect::ReadOnly,
            ActorType::Agent,
        );
        read.actor_id = agent;
        read.delegation = Some(&ok);
        let granted = gate.check(&read);
        assert!(granted.is_granted(), "{granted:?}");
        let AuthorizationDecision::Granted { delegation_id, .. } = granted else {
            unreachable!()
        };
        assert_eq!(
            delegation_id.as_deref(),
            Some("dlg-ok"),
            "放行依据必须可回溯到委托"
        );
    }

    #[test]
    fn external_side_effects_never_take_the_low_risk_shortcut() {
        // §8.2：外部副作用即便申报 R1 也要显式授权。
        let publish = CapabilityId::parse("model.publish").unwrap();
        let gate = PolicyGate::new();
        let denied = gate.check(&request(
            &publish,
            RiskLevel::R1,
            SideEffect::ExternalExecution,
            ActorType::Service,
        ));
        assert!(!denied.is_granted());
        let AuthorizationDecision::Denied {
            reason,
            requires_approval,
        } = &denied
        else {
            unreachable!()
        };
        assert!(reason.contains("外部副作用"), "{reason}");
        assert!(*requires_approval);
    }

    #[test]
    fn deny_all_placeholder_never_default_passes() {
        let publish = CapabilityId::parse("model.publish").unwrap();
        for risk in RiskLevel::ALL {
            let decision = DenyAll.check(&request(
                &publish,
                risk,
                SideEffect::ReadOnly,
                ActorType::User,
            ));
            assert!(!decision.is_granted(), "{} 被默认放行", risk.as_str());
        }
        assert_eq!(DenyAll.name(), "capability:deny-all");
        assert_eq!(PolicyGate::new().name(), "capability:policy-gate(phase-1)");
    }

    #[test]
    fn grant_matching_is_deliberately_minimal() {
        let subject = ActorId::new(EntityId::now_v7());
        let any = grant(subject, "model:*", vec!["*".to_string()], None, None);
        assert!(any.covers_permission("model:publish"));
        assert!(
            !any.covers_permission("project:publish"),
            "跨域通配不被支持"
        );
        let exact = grant(subject, "model:publish", vec!["*".to_string()], None, None);
        assert!(exact.covers_permission("model:publish"));
        assert!(!exact.covers_permission("model:read"));
        // 阶段 1 允许无期限授权（`expires_at = None`）：它不受判定时刻影响，
        // 到期比较只对显式写了 `expires_at` 的记录生效。
        assert!(exact.is_live_at(Timestamp::now_utc()));
        assert!(exact.is_live_at(day(1)), "无期限授权不应因时间推进而失效");
        // 到期判定用的是请求携带的时刻，不是隐藏的当前时间。
        let timed = grant(
            subject,
            "model:publish",
            vec!["*".to_string()],
            None,
            Some(day(1)),
        );
        assert!(timed.is_live_at(day(0)), "未到期应判为有效");
        assert!(
            !timed.is_live_at(day(1)),
            "到期时刻本身不再有效（严格大于，不留临界歧义）"
        );
        assert!(!timed.is_live_at(day(2)), "越过到期时刻必须改判");
    }
}
