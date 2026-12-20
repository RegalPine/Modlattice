//! 安全 × 执行 端到端负例（完整 P0 收口 B03 验收；计划 line 158-160）。
//!
//! 证明的是**接线后的信任边界**：真实 SQLite + 生产 `SecurityAuthorizationPort` 装进
//! [`CoreRuntime`]，执行经统一入口进入执行器，负例一律在触达 Handler 之前被拒。
//!
//! 覆盖（B03 验收逐条对应）：
//! - 无凭据：未映射主体 → `REJECTED`，不进 Handler，不留成功记录。
//! - 伪造角色：可信存储只给 Viewer，请求想写 → 拒（角色只来自可信解析器，非请求自报）。
//! - 越权查询／越域：编辑者仅授权到工作区 A，在 B 下执行 → 拒。
//! - 过期授权：范围相符但已过期的分配 → 有效角色为空 → 拒。
//!
//! 依赖方向同 `integration.rs`：runtime 测试允许同时看见 capability/kernel/security/
//! storage-sqlite，被测生产 crate 之间不因此新增边（`architecture.rs` + deps-check 守）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityExecutionRequest, CapabilityHandler,
    CapabilityId, CapabilityInput, CapabilityOutput, CapabilityProvenance, CapabilityStatus,
    CapabilityVersion, ExecutionMode, ExecutionStatus, IdempotencyPolicy, RiskLevel, SideEffect,
    TimeoutPolicy,
};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, PrincipalId, Timestamp, WorkspaceId,
};
use modlattice_runtime::security_integration::InMemoryPrincipalResolver;
use modlattice_runtime::{CoreRuntime, RepositorySet, security_authorizer};
use modlattice_security::{Role, RoleAssignment, RoleScope};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// 一次性数据目录（不为测试引入 `tempfile`，与既有运行测试同口径）。
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "modlattice-secexec-{}-{tag}-{seq}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path)
            .unwrap_or_else(|error| panic!("临时目录不可建 {}：{error}", path.display()));
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

const READ_CAP: &str = "secexec.read";
const READ_HANDLER: &str = "svc.secexec.read.v1";
const WRITE_CAP: &str = "secexec.write";
const WRITE_HANDLER: &str = "svc.secexec.write.v1";
const VERSION: &str = "1.0.0";

/// 只计数并产出固定对象的桩 Handler，不参与任何安全判定。
struct CountingHandler {
    capability: &'static str,
    handler: &'static str,
    calls: Arc<AtomicU32>,
}

impl CapabilityHandler for CountingHandler {
    fn capability_id(&self) -> &str {
        self.capability
    }

    fn handler_id(&self) -> &str {
        self.handler
    }

    fn execute(
        &self,
        _context: &modlattice_kernel::ExecutionContext,
        input: CapabilityInput,
    ) -> modlattice_capability::CapabilityResult<CapabilityOutput> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        CapabilityOutput::object(serde_json::json!({ "echo": input.as_value().clone() }))
    }
}

/// 只读 R0 查询契约：结构闸放行，最终由 RBAC 裁决（`model:read`）。
fn read_definition() -> CapabilityDefinition {
    definition(READ_CAP, "model:read", RiskLevel::R0, SideEffect::ReadOnly)
}

/// 变更 R1 契约：结构闸放行，`model:write` 由 RBAC 裁决（Viewer 无此权限）。
fn write_definition() -> CapabilityDefinition {
    definition(
        WRITE_CAP,
        "model:write",
        RiskLevel::R1,
        SideEffect::ModelMutation,
    )
}

fn definition(
    cap: &str,
    permission: &str,
    risk: RiskLevel,
    side_effect: SideEffect,
) -> CapabilityDefinition {
    CapabilityDefinition::builder(
        CapabilityId::parse(cap).unwrap(),
        "安全执行负例",
        "B03 端到端负例用最小契约",
        CapabilityCategory::Model,
    )
    .version(CapabilityVersion::new(1, 0, 0))
    .input_schema(serde_json::json!({"type": "object"}))
    .output_schema(serde_json::json!({"type": "object"}))
    .risk_level(risk)
    .permission_requirement(permission)
    .execution_mode(ExecutionMode::Synchronous)
    .idempotency(IdempotencyPolicy::None)
    .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
    .status(CapabilityStatus::Active)
    .side_effect(side_effect)
    .provenance(CapabilityProvenance::ImplementationOnly)
    .build()
    .unwrap()
}

fn context(actor: ActorId, workspace: WorkspaceId) -> modlattice_kernel::ExecutionContext {
    modlattice_kernel::ExecutionContext::start(
        actor,
        ActorType::User,
        workspace,
        CorrelationId::new(EntityId::now_v7()),
    )
}

fn editor_assignment(principal: PrincipalId, workspace: WorkspaceId, role: Role) -> RoleAssignment {
    RoleAssignment {
        assignment_id: format!("ra-{principal}-{workspace}"),
        principal_id: principal,
        role,
        scope: RoleScope::Workspace(workspace),
        granted_at: Timestamp::from_unix_nanos(0).unwrap(),
        expires_at: None,
    }
}

fn request_json() -> serde_json::Value {
    serde_json::json!({ "q": 1 })
}

// ────────────────────────────── 无凭据 ──────────────────────────────

#[test]
fn unauthenticated_actor_is_rejected_before_handler() {
    let dir = TempDir::new("nocred");
    // 空解析器：任何主体都解析不到已认证授权身份 → Default Deny。
    let resolver = Arc::new(InMemoryPrincipalResolver::new());
    let runtime = CoreRuntime::assemble(
        RepositorySet::open_local(dir.path()).unwrap(),
        security_authorizer(resolver),
    )
    .unwrap();
    let calls = Arc::new(AtomicU32::new(0));
    let handler = Arc::new(CountingHandler {
        capability: READ_CAP,
        handler: READ_HANDLER,
        calls: Arc::clone(&calls),
    });
    runtime
        .publish(&read_definition(), handler as Arc<dyn CapabilityHandler>)
        .unwrap();

    let stranger = ActorId::new(EntityId::now_v7());
    let request = CapabilityExecutionRequest::new(READ_CAP, VERSION, request_json(), None).unwrap();
    let result = runtime
        .execute(
            &context(stranger, WorkspaceId::new(EntityId::now_v7())),
            &request,
        )
        .expect("执行应有结论");
    assert_eq!(result.status, ExecutionStatus::Rejected, "无凭据必须被拒");
    assert_eq!(calls.load(Ordering::SeqCst), 0, "拒绝不得触达 Handler");
}

// ────────────────────────────── 伪造角色 ──────────────────────────────

#[test]
fn forged_role_cannot_override_trusted_viewer_denial() {
    let dir = TempDir::new("forged");
    let actor = ActorId::new(EntityId::now_v7());
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let principal = PrincipalId::generate();
    // 可信存储只给 Viewer：请求体即便自称 editor 也无从注入角色（桥只认 actor_id→resolver）。
    let resolver = Arc::new(InMemoryPrincipalResolver::new().with_principal(
        actor,
        principal,
        vec![Role::ProjectViewer],
        vec![editor_assignment(principal, workspace, Role::ProjectViewer)],
    ));
    let runtime = CoreRuntime::assemble(
        RepositorySet::open_local(dir.path()).unwrap(),
        security_authorizer(resolver),
    )
    .unwrap();
    let calls = Arc::new(AtomicU32::new(0));
    let handler = Arc::new(CountingHandler {
        capability: WRITE_CAP,
        handler: WRITE_HANDLER,
        calls: Arc::clone(&calls),
    });
    runtime
        .publish(&write_definition(), handler as Arc<dyn CapabilityHandler>)
        .unwrap();

    let request =
        CapabilityExecutionRequest::new(WRITE_CAP, VERSION, request_json(), None).unwrap();
    let result = runtime
        .execute(&context(actor, workspace), &request)
        .expect("执行应有结论");
    assert_eq!(
        result.status,
        ExecutionStatus::Rejected,
        "Viewer 不得被授予写权限：{:?}",
        result.error
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

// ────────────────────────────── 越权查询 / 越域 ──────────────────────────────

#[test]
fn editor_scope_does_not_leak_across_workspaces() {
    let dir = TempDir::new("crossws");
    let actor = ActorId::new(EntityId::now_v7());
    let home = WorkspaceId::new(EntityId::now_v7());
    let foreign = WorkspaceId::new(EntityId::now_v7());
    let principal = PrincipalId::generate();
    // 仅授予 home 工作区的编辑者（无直接角色，全靠范围分配）。
    let resolver = Arc::new(InMemoryPrincipalResolver::new().with_principal(
        actor,
        principal,
        vec![],
        vec![editor_assignment(principal, home, Role::ProjectEditor)],
    ));
    let runtime = CoreRuntime::assemble(
        RepositorySet::open_local(dir.path()).unwrap(),
        security_authorizer(resolver),
    )
    .unwrap();
    let calls = Arc::new(AtomicU32::new(0));
    let handler = Arc::new(CountingHandler {
        capability: READ_CAP,
        handler: READ_HANDLER,
        calls: Arc::clone(&calls),
    });
    runtime
        .publish(&read_definition(), handler as Arc<dyn CapabilityHandler>)
        .unwrap();

    // 先证明在授权范围内可放行（对照），再证明跨工作区被拒。
    let inside = CapabilityExecutionRequest::new(READ_CAP, VERSION, request_json(), None).unwrap();
    let ok = runtime
        .execute(&context(actor, home), &inside)
        .expect("执行应有结论");
    assert_eq!(ok.status, ExecutionStatus::Succeeded, "home 范围内应放行");

    let outside = CapabilityExecutionRequest::new(READ_CAP, VERSION, request_json(), None).unwrap();
    let denied = runtime
        .execute(&context(actor, foreign), &outside)
        .expect("执行应有结论");
    assert_eq!(
        denied.status,
        ExecutionStatus::Rejected,
        "跨工作区不得复用 home 的授权"
    );
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "越域请求不得二次触达 Handler"
    );
}

// ────────────────────────────── 过期授权 ──────────────────────────────

#[test]
fn expired_assignment_is_denied() {
    let dir = TempDir::new("expired");
    let actor = ActorId::new(EntityId::now_v7());
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let principal = PrincipalId::generate();
    let past = Timestamp::from_unix_nanos(0).unwrap();
    let mut assignment = editor_assignment(principal, workspace, Role::ProjectEditor);
    assignment.expires_at = Some(past); // 已过期
    let resolver = Arc::new(InMemoryPrincipalResolver::new().with_principal(
        actor,
        principal,
        vec![],
        vec![assignment],
    ));
    let runtime = CoreRuntime::assemble(
        RepositorySet::open_local(dir.path()).unwrap(),
        security_authorizer(resolver),
    )
    .unwrap();
    let calls = Arc::new(AtomicU32::new(0));
    let handler = Arc::new(CountingHandler {
        capability: READ_CAP,
        handler: READ_HANDLER,
        calls: Arc::clone(&calls),
    });
    runtime
        .publish(&read_definition(), handler as Arc<dyn CapabilityHandler>)
        .unwrap();

    let request = CapabilityExecutionRequest::new(READ_CAP, VERSION, request_json(), None).unwrap();
    let result = runtime
        .execute(&context(actor, workspace), &request)
        .expect("执行应有结论");
    assert_eq!(
        result.status,
        ExecutionStatus::Rejected,
        "过期分配不得授予权限"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
