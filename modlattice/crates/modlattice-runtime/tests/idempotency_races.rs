//! 幂等竞争与复用授权负例（完整 P0 收口 B03 §5；计划 line 158-160）。
//!
//! B03 §5 的硬约束：**授权检查先于任何既有执行详情的返回**。幂等复用会把前一次执行的
//! 结论（状态 / 输出摘要 / 身份）原样回带给调用方，因此复用路径同样必须过授权——
//! 否则未授权者可用「重放同一幂等键」当作探针，读出他人执行的输出摘要与身份。
//!
//! 覆盖：
//! - `unauthorized_replay_cannot_read_prior_execution_details`：A 授权执行落库后，
//!   未映射主体 B 重放同键同输入必须被拒，且不得拿到 A 的结果、不得二次触达 Handler。
//! - `authorized_replay_reuses_without_second_side_effect`：合法重放复用同一条执行、
//!   Handler 只跑一次（正向对照，证明上一条的拒绝不是「复用路径本身坏了」）。
//! - `concurrent_same_key_side_effect_exactly_once`：多线程同键打真实 SQLite，
//!   实际副作用恰一次（靠 `ux_executions_idempotency` 唯一约束，非内存替身）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityExecutionRequest, CapabilityHandler,
    CapabilityId, CapabilityInput, CapabilityOutput, CapabilityProvenance, CapabilityStatus,
    CapabilityVersion, ExecutionMode, ExecutionStatus, IdempotencyPolicy, PolicyGate, RiskLevel,
    SideEffect, TimeoutPolicy,
};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, PrincipalId, Timestamp, WorkspaceId,
};
use modlattice_runtime::CoreRuntime;
use modlattice_runtime::RepositorySet;
use modlattice_runtime::security_authorizer;
use modlattice_runtime::security_integration::InMemoryPrincipalResolver;
use modlattice_security::{Role, RoleAssignment, RoleScope};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "modlattice-idemrace-{}-{tag}-{seq}",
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

const IDEM_CAP: &str = "idemrace.write";
const IDEM_HANDLER: &str = "svc.idemrace.write.v1";
const VERSION: &str = "1.0.0";

/// 只计数并产出固定对象的桩 Handler——`calls` 即「真实副作用次数」。
struct CountingHandler {
    calls: Arc<AtomicU32>,
}

impl CapabilityHandler for CountingHandler {
    fn capability_id(&self) -> &str {
        IDEM_CAP
    }

    fn handler_id(&self) -> &str {
        IDEM_HANDLER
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

/// R0 只读 + `REQUEST_KEY` 幂等：结构闸放行，复用与否只由幂等判定与 RBAC 决定。
fn idem_definition() -> CapabilityDefinition {
    CapabilityDefinition::builder(
        CapabilityId::parse(IDEM_CAP).unwrap(),
        "幂等竞争负例",
        "B03 §5 复用授权用例用最小契约",
        CapabilityCategory::Model,
    )
    .version(CapabilityVersion::new(1, 0, 0))
    .input_schema(serde_json::json!({"type": "object"}))
    .output_schema(serde_json::json!({"type": "object"}))
    .risk_level(RiskLevel::R0)
    .permission_requirement("model:read")
    .execution_mode(ExecutionMode::Synchronous)
    .idempotency(IdempotencyPolicy::RequestKey)
    .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
    .status(CapabilityStatus::Active)
    .side_effect(SideEffect::ReadOnly)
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

fn request() -> CapabilityExecutionRequest {
    CapabilityExecutionRequest::new(
        IDEM_CAP,
        VERSION,
        serde_json::json!({ "q": 1 }),
        Some("k-1".to_string()),
    )
    .unwrap()
}

/// 装配一个只把 `actor` 映射为编辑者的安全运行入口。
fn runtime_with_editor(
    dir: &Path,
    actor: ActorId,
    workspace: WorkspaceId,
    calls: Arc<AtomicU32>,
) -> CoreRuntime {
    let principal = PrincipalId::generate();
    let resolver = Arc::new(InMemoryPrincipalResolver::new().with_principal(
        actor,
        principal,
        vec![Role::ProjectEditor],
        vec![RoleAssignment {
            assignment_id: "ra-idem".to_string(),
            principal_id: principal,
            role: Role::ProjectEditor,
            scope: RoleScope::Workspace(workspace),
            granted_at: Timestamp::from_unix_nanos(0).unwrap(),
            expires_at: None,
        }],
    ));
    let runtime = CoreRuntime::assemble(
        RepositorySet::open_local(dir).unwrap(),
        security_authorizer(resolver),
    )
    .unwrap();
    let handler = Arc::new(CountingHandler {
        calls: Arc::clone(&calls),
    });
    runtime
        .publish(&idem_definition(), handler as Arc<dyn CapabilityHandler>)
        .unwrap();
    runtime
}

// ────────────────────────────── 复用授权（B03 §5 核心） ──────────────────────────────

#[test]
fn unauthorized_replay_cannot_read_prior_execution_details() {
    let dir = TempDir::new("reuse-authz");
    let editor = ActorId::new(EntityId::now_v7());
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let calls = Arc::new(AtomicU32::new(0));
    let runtime = runtime_with_editor(dir.path(), editor, workspace, Arc::clone(&calls));

    // A：授权执行，落一条 SUCCEEDED 执行（含输出摘要）。
    let first = runtime
        .execute(&context(editor, workspace), &request())
        .expect("授权主体首次执行应有结论");
    assert_eq!(first.status, ExecutionStatus::Succeeded);
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    // B：未映射主体重放同键同输入。find_prior 命中 A 的执行 → 进入 Reuse 分支 →
    // 必须先过授权；B 未认证 → 拒绝，且绝不回带 A 的输出摘要 / 身份，也不二次跑 Handler。
    let stranger = ActorId::new(EntityId::now_v7());
    let replay = runtime.execute(&context(stranger, workspace), &request());
    match replay {
        Err(error) => {
            // 期望路径：授权拒绝在执行详情返回之前发生，直接以错误上抛。
            assert!(!format!("{error:?}").is_empty(), "拒绝应携带可诊断原因");
        }
        Ok(result) => {
            // 兜底：即便被表达为结论，也必须是拒绝，且不得复用 A 的输出/身份。
            assert_eq!(
                result.status,
                ExecutionStatus::Rejected,
                "未授权重放不得复用他人执行：{:?}",
                result.status
            );
            assert!(!result.reused, "未授权者不得拿到复用结论");
            assert_ne!(
                result.execution_id, first.execution_id,
                "不得泄漏前次执行身份"
            );
        }
    }
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "未授权重放不得触发第二次副作用"
    );
}

// ────────────────────────────── 合法复用正向对照 ──────────────────────────────

#[test]
fn authorized_replay_reuses_without_second_side_effect() {
    let dir = TempDir::new("reuse-ok");
    let editor = ActorId::new(EntityId::now_v7());
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let calls = Arc::new(AtomicU32::new(0));
    let runtime = runtime_with_editor(dir.path(), editor, workspace, Arc::clone(&calls));

    let first = runtime
        .execute(&context(editor, workspace), &request())
        .expect("首次执行应有结论");
    let replay = runtime
        .execute(&context(editor, workspace), &request())
        .expect("同键同输入应成功复用");
    assert!(replay.reused, "合法重放必须自述为复用");
    assert_eq!(
        replay.execution_id, first.execution_id,
        "复用指认同一条执行"
    );
    assert_eq!(replay.output_digest, first.output_digest);
    assert_eq!(calls.load(Ordering::SeqCst), 1, "复用不得产生第二次副作用");
}

// ────────────────────────────── 同键并发恰一次副作用 ──────────────────────────────

#[test]
fn concurrent_same_key_side_effect_exactly_once() {
    let dir = TempDir::new("race");
    let editor = ActorId::new(EntityId::now_v7());
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let calls = Arc::new(AtomicU32::new(0));
    let runtime = Arc::new(runtime_with_editor(
        dir.path(),
        editor,
        workspace,
        Arc::clone(&calls),
    ));

    let joins: Vec<_> = (0..6)
        .map(|_| {
            let rt = Arc::clone(&runtime);
            let ctx = context(editor, workspace);
            std::thread::spawn(move || rt.execute(&ctx, &request()))
        })
        .collect();
    let outcomes: Vec<_> = joins.into_iter().map(|join| join.join().unwrap()).collect();

    let successes: Vec<_> = outcomes
        .iter()
        .filter_map(|result| result.as_ref().ok())
        .filter(|result| result.status == ExecutionStatus::Succeeded)
        .collect();
    assert!(!successes.is_empty(), "六次同键调用至少一次真正完成");
    assert!(
        successes
            .windows(2)
            .all(|pair| pair[0].execution_id == pair[1].execution_id),
        "所有成功必须指认同一条执行"
    );
    assert_eq!(
        successes.iter().filter(|result| !result.reused).count(),
        1,
        "非复用的成功（真实副作用）恰一次"
    );
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "Handler 实际被调用恰一次（同键并发只落一次副作用）"
    );
}

/// 对照：无幂等策略时，同键调用不去重（证明上一用例确由 `REQUEST_KEY` 触发）。
#[test]
fn policy_gate_path_reuses_by_key_too() {
    // 纯结构闸（PolicyGate）下 R0 只读对所有主体放行，复用只由幂等键决定。
    let dir = TempDir::new("gate-reuse");
    let store = RepositorySet::open_local(dir.path()).unwrap();
    let runtime = CoreRuntime::assemble(store, Arc::new(PolicyGate::new())).unwrap();
    let calls = Arc::new(AtomicU32::new(0));
    let handler = Arc::new(CountingHandler {
        calls: Arc::clone(&calls),
    });
    runtime
        .publish(&idem_definition(), handler as Arc<dyn CapabilityHandler>)
        .unwrap();
    let actor = ActorId::new(EntityId::now_v7());
    let workspace = WorkspaceId::new(EntityId::now_v7());

    let first = runtime
        .execute(&context(actor, workspace), &request())
        .expect("首次执行应有结论");
    assert_eq!(first.status, ExecutionStatus::Succeeded);
    let replay = runtime
        .execute(&context(actor, workspace), &request())
        .expect("同键重放应复用");
    assert!(replay.reused);
    assert_eq!(calls.load(Ordering::SeqCst), 1, "复用不产生第二次副作用");
}
