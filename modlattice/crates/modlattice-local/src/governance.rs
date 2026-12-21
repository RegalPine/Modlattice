//! 宿主侧中立端口实现（B08 §291／§6）。
//!
//! REST／CLI／MCP 受依赖门禁约束不得直接引用 `traceability`／`security`，
//! 但 Local Edition 又要把真实的追溯查询与短期会话工作流暴露出去。此处由**宿主**
//! （HOSTS 层，可依赖二者）实现 [`TracePort`]／[`AuthPort`]，内部转调
//! `modlattice-traceability::TraceQueryEngine`／`CoverageAnalyzer`（B07 §3 真实边）
//! 与 `modlattice-security::Authenticator`（B03 短期可撤销会话）。
//! 协议层拿不到领域类型、也复制不了业务规则——「同一操作三协议同一事实」由端口契约保证。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use modlattice_adapter_common::ports::{
    AuthPort, CoverageView, IdentityView, SessionRequest, SessionView, TraceChainView,
    TraceEdge as PortTraceEdge, TraceNode, TracePort,
};
use modlattice_capability::{CapabilityError, CapabilityErrorKind};
use modlattice_kernel::{ActorId, PrincipalId, TenantId, Timestamp};
use modlattice_repository::TraceRepository;
use modlattice_security::{
    AuthenticationMethod, Authenticator, BearerToken, Role, SessionId, SessionSpec,
};
use modlattice_traceability::{CompletenessStatus, CoverageAnalyzer, TraceQueryEngine};

/// 把领域侧可诊断错误统一收敛为能力依赖错误（端口边界不泄漏内部类型）。
fn dependency(msg: impl std::fmt::Display) -> CapabilityError {
    CapabilityError::new(CapabilityErrorKind::DependencyUnavailable, msg.to_string())
}

/// 完整性状态文本投影。
fn completeness_str(status: CompletenessStatus) -> &'static str {
    status.as_str()
}

/// 追溯查询端口实现：转调真实 [`TraceQueryEngine`]／[`CoverageAnalyzer`]。
pub struct RuntimeTracePort {
    engine: TraceQueryEngine,
    analyzer: CoverageAnalyzer,
}

impl RuntimeTracePort {
    /// 以共享追踪仓储构造（与执行链同源，B08 §6）。
    #[must_use]
    pub fn new(traces: Arc<dyn TraceRepository>) -> Self {
        Self {
            engine: TraceQueryEngine::with_traces(Arc::clone(&traces)),
            analyzer: CoverageAnalyzer::new(traces),
        }
    }
}

impl TracePort for RuntimeTracePort {
    fn trace_requirement_to_artifact(
        &self,
        requirement_ref: &str,
        _tenant: &str,
        _project: &str,
        _max_depth: usize,
    ) -> Result<TraceChainView, CapabilityError> {
        let result = self
            .engine
            .trace_requirement_to_artifact(requirement_ref)
            .map_err(dependency)?;
        let mut nodes: Vec<TraceNode> = Vec::new();
        let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut push = |reference: &str, kind: &str, nodes: &mut Vec<TraceNode>| {
            if seen.insert(reference.to_string()) {
                nodes.push(TraceNode {
                    reference: reference.to_string(),
                    kind: kind.to_string(),
                });
            }
        };
        push(&result.root_asset_ref, "requirement", &mut nodes);
        for asset in &result.related_assets {
            push(asset, "artifact", &mut nodes);
        }
        let edges = result
            .relationships
            .iter()
            .map(|edge| PortTraceEdge {
                from: edge.from_id.clone(),
                to: edge.to_id.clone(),
                relation: edge.kind.as_str().to_string(),
            })
            .collect();
        Ok(TraceChainView {
            origin: result.root_asset_ref,
            nodes,
            edges,
            complete: result.completeness_status == CompletenessStatus::Complete,
            completeness: completeness_str(result.completeness_status).to_string(),
        })
    }

    fn coverage(&self, _tenant: &str, _project: &str) -> Result<CoverageView, CapabilityError> {
        // 覆盖率真算：Local Edition 尚无跨项目需求索引来源，故对空需求集进行真实分析
        // （分母 0 → 覆盖 0），不以常量伪造覆盖率（B07 §3／B08 纪律）。
        let coverage = self
            .analyzer
            .analyze_project(&[], &[])
            .map_err(dependency)?;
        let untraced = coverage
            .requirements
            .iter()
            .filter(|req| req.status == modlattice_traceability::CoverageStatus::Unmapped)
            .map(|req| req.requirement_ref.clone())
            .collect();
        Ok(CoverageView {
            traced: coverage.covered,
            total: coverage.total_requirements,
            ratio: coverage.coverage_rate_percent / 100.0,
            untraced,
        })
    }
}

/// 认证端口实现：转调 [`Authenticator`]，并保存已签发令牌明文→句柄映射以支持回传校验。
///
/// `BearerToken` 是不可透明文（无公开构造器），故宿主在签发时留存 `Authenticator`
/// 返回的 `BearerToken`，校验时按明文取回再交 `Authenticator::verify` 做摘要比对——
/// 撤销／过期判定仍完全在 security 内，宿主不复述认证规则。
#[derive(Default)]
pub struct RuntimeAuthPort {
    authenticator: Mutex<Authenticator>,
    issued: Mutex<HashMap<String, BearerToken>>,
}

impl RuntimeAuthPort {
    /// 构造（使用 `Authenticator::new()` 取默认 TTL 上界，而非 `Default` 的 0）。
    #[must_use]
    pub fn new() -> Self {
        Self {
            authenticator: Mutex::new(Authenticator::new()),
            issued: Mutex::new(HashMap::new()),
        }
    }
}

impl AuthPort for RuntimeAuthPort {
    fn create_session(&self, request: SessionRequest) -> Result<SessionView, CapabilityError> {
        let principal_id = PrincipalId::parse(&request.principal_id).map_err(dependency)?;
        let actor_id = ActorId::parse(&request.actor_id).map_err(dependency)?;
        let tenant_id =
            TenantId::parse(&request.tenant).ok_or_else(|| dependency("非法租户标识"))?;
        let roles: Vec<Role> = request
            .roles
            .iter()
            .filter_map(|role| Role::from_storage(role))
            .collect();
        let spec = SessionSpec {
            principal_id,
            actor_id,
            tenant_id,
            roles,
            authentication_method: AuthenticationMethod::LocalPassword,
            ttl_secs: request.ttl_secs,
        };
        let now = Timestamp::now_utc();
        let issued = self
            .authenticator
            .lock()
            .map_err(|_| dependency("认证器锁中毒"))?
            .issue(&spec, now)
            .map_err(dependency)?;
        let token_text = issued.token.expose().to_string();
        let expires_at = issued.identity.expires_at().to_canonical_text();
        let session_id = issued.session_id.to_text();
        self.issued
            .lock()
            .map_err(|_| dependency("令牌表锁中毒"))?
            .insert(token_text.clone(), issued.token);
        Ok(SessionView {
            session_id,
            token: token_text,
            expires_at,
        })
    }

    fn verify(&self, token: &str) -> Result<IdentityView, CapabilityError> {
        let bearer = self
            .issued
            .lock()
            .map_err(|_| dependency("令牌表锁中毒"))?
            .get(token)
            .cloned()
            .ok_or_else(|| {
                CapabilityError::new(
                    CapabilityErrorKind::AuthorizationDenied,
                    "令牌未对应任何已签发会话",
                )
            })?;
        let identity = self
            .authenticator
            .lock()
            .map_err(|_| dependency("认证器锁中毒"))?
            .verify(&bearer, Timestamp::now_utc())
            .map_err(|err| {
                CapabilityError::new(CapabilityErrorKind::AuthorizationDenied, err.to_string())
            })?;
        Ok(IdentityView {
            principal_id: identity.principal_id().to_text(),
            actor_id: identity.actor_id().to_text(),
            tenant: identity.tenant_id().to_string(),
            roles: identity
                .roles()
                .iter()
                .map(|role| role.as_str().to_string())
                .collect(),
            session_id: identity.session_id().to_text(),
        })
    }

    fn revoke(&self, session_id: &str) -> Result<(), CapabilityError> {
        let parsed = SessionId::parse(session_id).map_err(dependency)?;
        let hit = self
            .authenticator
            .lock()
            .map_err(|_| dependency("认证器锁中毒"))?
            .revoke_session(&parsed);
        if hit {
            Ok(())
        } else {
            Err(CapabilityError::new(
                CapabilityErrorKind::CapabilityNotFound,
                format!("会话 {session_id} 不存在或已撤销"),
            ))
        }
    }
}

// 说明：审批端口 `modlattice_adapter_common::ports::ApprovalPort` 由
// `modlattice_runtime::queries::RuntimeApprovalPort` 实现（数据源是单库 `approvals`
// 表，B10 作废后不再依赖其它进程的审批来源），故本模块只留 TracePort／AuthPort 两个
// 持有宿主生命周期对象的端口。曾经“不注入、回 503”的写法已随 B11 剩余 §1 接线作废。
