//! 原子执行事实的可回读性（完整 P0 收口 B03 §7/§8；计划 line 158-160）。
//!
//! 与 `integration.rs` 的分工：那里证明的是**旧夹具装配**下的证据链与终态锁定；本文件
//! 专门证明 B03 新增的**共享装配 [`CoreRuntime`]** 同样产出「真实资产变化 → 执行/证据
//! 落库 → 回读」这条主成功标准的原子事实，且历史终态不被重放覆盖。
//!
//! 断言的原子性不变量（§7「同一事务提交终态与全部 Evidence」、§8「不留 SUCCEEDED 但证据缺失」）：
//! - 一次成功执行 → `executions` 有终态记录（含输出摘要）**且** `execution_evidence` 可按
//!   执行身份回读到 ≥1 条证据；两者要么都在、要么都不在。
//! - 同键重放复用同一条执行，不新增记录、不改写历史终态。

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
use modlattice_kernel::{ActorId, ActorType, CorrelationId, EntityId, ModelId, WorkspaceId};
use modlattice_repository::{EvidenceRepository, ExecutionRepository, Page};
use modlattice_runtime::{CoreRuntime, RepositorySet};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "modlattice-atomicity-{}-{tag}-{seq}",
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

const ATOMIC_CAP: &str = "atomicity.write";
const ATOMIC_HANDLER: &str = "svc.atomicity.write.v1";
const VERSION: &str = "1.0.0";

/// 变更真实资产并附带产物引用；`calls` 记录副作用次数。
struct CountingHandler {
    calls: Arc<AtomicU32>,
    subject: ModelId,
}

impl CapabilityHandler for CountingHandler {
    fn capability_id(&self) -> &str {
        ATOMIC_CAP
    }

    fn handler_id(&self) -> &str {
        ATOMIC_HANDLER
    }

    fn execute(
        &self,
        _context: &modlattice_kernel::ExecutionContext,
        input: CapabilityInput,
    ) -> modlattice_capability::CapabilityResult<CapabilityOutput> {
        let seq = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        let revision = format!("{}-r{seq}", self.subject.to_text());
        let output = CapabilityOutput::object(serde_json::json!({
            "revision_id": revision,
            "model_type": input.as_value()["model_type"],
        }))?
        .with_artifact(format!("content://{revision}"), self.subject.to_text());
        Ok(output)
    }
}

/// R1 变更 + `REQUEST_KEY`：策略闸放行（R0/R1 结构通过、无委托的普通用户），幂等键驱动复用。
fn atomic_definition() -> CapabilityDefinition {
    CapabilityDefinition::builder(
        CapabilityId::parse(ATOMIC_CAP).unwrap(),
        "原子执行事实",
        "B03 §7/§8 回读用例用最小契约",
        CapabilityCategory::Model,
    )
    .version(CapabilityVersion::new(1, 0, 0))
    .input_schema(serde_json::json!({"type": "object"}))
    .output_schema(serde_json::json!({"type": "object"}))
    .risk_level(RiskLevel::R1)
    .permission_requirement("model:write")
    .execution_mode(ExecutionMode::Synchronous)
    .idempotency(IdempotencyPolicy::RequestKey)
    .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
    .status(CapabilityStatus::Active)
    .side_effect(SideEffect::ModelMutation)
    .provenance(CapabilityProvenance::ImplementationOnly)
    .build()
    .unwrap()
}

fn runtime(dir: &Path, calls: Arc<AtomicU32>, subject: ModelId) -> CoreRuntime {
    let store = RepositorySet::open_local(dir).unwrap();
    let runtime = CoreRuntime::assemble(store, Arc::new(PolicyGate::new())).unwrap();
    let handler = Arc::new(CountingHandler {
        calls: Arc::clone(&calls),
        subject,
    });
    runtime
        .publish(&atomic_definition(), handler as Arc<dyn CapabilityHandler>)
        .unwrap();
    runtime
}

fn request(key: &str) -> CapabilityExecutionRequest {
    CapabilityExecutionRequest::new(
        ATOMIC_CAP,
        VERSION,
        serde_json::json!({ "model_type": "task" }),
        Some(key.to_string()),
    )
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

/// 成功执行必须同时留下「可回读的执行终态 + 输出摘要」与「关联证据」——不留半提交。
#[test]
fn successful_execution_is_atomically_readable_as_execution_plus_evidence() {
    let dir = TempDir::new("readback");
    let calls = Arc::new(AtomicU32::new(0));
    let subject = ModelId::new(EntityId::now_v7());
    let runtime = runtime(dir.path(), Arc::clone(&calls), subject);
    let actor = ActorId::new(EntityId::now_v7());
    let workspace = WorkspaceId::new(EntityId::now_v7());

    let result = runtime
        .execute(&context(actor, workspace), &request("atomic-1"))
        .expect("执行应有结论");
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "{:?}",
        result.error
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    let store = runtime.store();
    // 执行终态可回读，且携带输出摘要。
    let record = ExecutionRepository::get(&**store, result.execution_id)
        .expect("执行记录可查")
        .expect("成功执行必须落库一条终态记录");
    assert_eq!(record.status, ExecutionStatus::Succeeded);
    assert!(record.output_digest.is_some(), "SUCCEEDED 必须留下输出摘要");
    assert_eq!(record.execution_id, result.execution_id);

    // 证据按执行身份可回读，且不为空——执行与证据要么同在，兑现「原子提交终态与全部 Evidence」。
    let evidence = EvidenceRepository::list_for_execution(&**store, result.execution_id)
        .expect("证据查询不应失败");
    assert!(!evidence.is_empty(), "SUCCEEDED 却无证据 = 半提交，违反 §8");
    assert!(
        evidence
            .iter()
            .all(|item| item.execution_id == result.execution_id),
        "回读到的证据必须都关联本次执行"
    );
}

/// 同键重放复用同一条执行：不新增记录、不改写历史终态（§7 历史终态不可覆盖）。
#[test]
fn replay_reuses_terminal_without_new_record() {
    let dir = TempDir::new("terminal");
    let calls = Arc::new(AtomicU32::new(0));
    let subject = ModelId::new(EntityId::now_v7());
    let runtime = runtime(dir.path(), Arc::clone(&calls), subject);
    let actor = ActorId::new(EntityId::now_v7());
    let workspace = WorkspaceId::new(EntityId::now_v7());

    let first = runtime
        .execute(&context(actor, workspace), &request("replay-key"))
        .expect("首次执行应有结论");
    assert_eq!(first.status, ExecutionStatus::Succeeded);
    // 幂等键已绑定到首条执行。
    let by_key = ExecutionRepository::find_by_idempotency_key(&**runtime.store(), "replay-key")
        .expect("按键查询不应失败")
        .expect("幂等键必须指向既有执行");
    assert_eq!(by_key.execution_id, first.execution_id);

    let replay = runtime
        .execute(&context(actor, workspace), &request("replay-key"))
        .expect("重放应有结论");
    assert!(replay.reused, "同键同输入必须复用既有结论");
    assert_eq!(
        replay.execution_id, first.execution_id,
        "复用指认同一条执行，不产生新终态"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1, "复用不得再产生副作用");

    // 库里始终只有一条该能力的执行记录——历史终态没有被改写或追加。
    let rows =
        ExecutionRepository::list_by_capability(&**runtime.store(), ATOMIC_CAP, Page::first())
            .expect("列表查询不应失败");
    assert_eq!(rows.items.len(), 1, "重放不得留下第二条执行记录");
    // 时间戳核对：读取的终态仍是首次那一条。
    let record = ExecutionRepository::get(&**runtime.store(), first.execution_id)
        .unwrap()
        .unwrap();
    assert_eq!(record.completed_at, by_key.completed_at);
}
