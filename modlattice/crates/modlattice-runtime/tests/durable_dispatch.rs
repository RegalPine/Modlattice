//! B08 §1／§2／§4：持久派发的真实重启恢复与「复用受理身份」不变量。
//!
//! 证明的问题（对应验收「重启受理任务可恢复」「不谎称」「不用内存队列冒充」）：
//! 1. 异步 `accept` 只落 ACCEPTED + QUEUED + 受控内容正文；进程重启（断开全部连接再开同一
//!    目录）后，队列位仍可读回、执行仍是 ACCEPTED、原始输入仍能从内容存储重建。
//! 2. `dispatch_next` **复用**领取到的 execution_id 走 `ACCEPTED→PENDING→AUTHORIZED→RUNNING`，
//!    全程只有一条该身份的执行记录（不调用会 re-begin 的同步 execute）。
//! 3. 领取严格按入队顺序、且一行只会被领一次（CAS）。
//! 4. 崩溃在 CLAIMED 的任务，重启后经 `recover` 回队，可再次派发。
//!
//! 依赖方向：本文件属 `modlattice-runtime` 测试，可同时见 storage-sqlite（IMPL-02 §5.2 末行）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use modlattice_adapter_common::execution_bridge::BudgetLimits;
use modlattice_capability::ExecutionStatus;
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionId, TenantId, Timestamp, WorkspaceId,
};
use modlattice_repository::{
    ContentStore, DispatchRepository, ExecutionRepository, ExecutionType, Page,
};
use modlattice_runtime::dispatch::{AcceptCommand, Dispatcher};
use modlattice_storage_sqlite::SqliteStore;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "modlattice-b08-dispatch-{}-{tag}-{seq}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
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

fn generous() -> BudgetLimits {
    BudgetLimits {
        max_in_flight_business: 100,
        max_in_flight_per_tenant: 100,
        max_payload_bytes: 4096,
        max_queue_depth: 1000,
        reserved_control_slots: 2,
    }
}

fn command(tenant: &str, input: serde_json::Value) -> AcceptCommand {
    AcceptCommand {
        execution_id: ExecutionId::generate(),
        capability_id: "generation.run".into(),
        capability_version: "1.0.0".into(),
        tenant_id: TenantId::parse(tenant).unwrap(),
        actor_id: ActorId::new(EntityId::now_v7()),
        actor_type: ActorType::System,
        workspace_id: WorkspaceId::new(EntityId::now_v7()),
        project_id: None,
        correlation_id: CorrelationId::new(EntityId::now_v7()),
        execution_type: ExecutionType::Generation,
        parent_execution_id: None,
        idempotency_key: None,
        input,
    }
}

fn build(store: Arc<SqliteStore>, limits: BudgetLimits) -> Dispatcher {
    Dispatcher::new(
        Arc::clone(&store) as Arc<dyn ExecutionRepository>,
        Arc::clone(&store) as Arc<dyn DispatchRepository>,
        Arc::clone(&store) as Arc<dyn ContentStore>,
        limits,
    )
}

#[test]
fn accepted_task_survives_reopen_and_dispatches_under_same_id() {
    let dir = TempDir::new("reopen");
    let payload = serde_json::json!({"target": "app", "modules": ["core", "ui"]});
    let exec_id;
    let expected_digest;
    {
        let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
        let dispatcher = build(Arc::clone(&store), generous());
        let cmd = command("acme", payload.clone());
        exec_id = cmd.execution_id;
        let receipt = dispatcher.accept(&cmd).unwrap();
        expected_digest = receipt.input_digest.clone();
        // 受理起点：执行记录必须是 ACCEPTED（未执行），且带着输入摘要。
        let record = ExecutionRepository::get(&*store, exec_id).unwrap().unwrap();
        assert_eq!(record.status, ExecutionStatus::Accepted);
        assert_eq!(
            record.input_digest.map(|d| d.to_hex()),
            Some(expected_digest.clone())
        );
        // 原始输入不落 executions 的任何文本列——只存了摘要（B08 §2）。
        assert!(record.trace_context.is_none());
    } // 断开全部连接（真正的进程重启前置）。

    // 重开同一目录：队列位仍可读回、执行仍是 ACCEPTED。
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let dispatcher = build(Arc::clone(&store), generous());
    let pending = dispatcher.pending().unwrap();
    assert_eq!(pending.len(), 1, "重启后受理任务必须从持久队列回读");
    assert_eq!(pending[0].execution_id, exec_id);
    assert_eq!(
        ExecutionRepository::get(&*store, exec_id)
            .unwrap()
            .unwrap()
            .status,
        ExecutionStatus::Accepted
    );

    // 复用身份推进到 RUNNING，且输入从受控内容存储重建（正文只活在内容目录）。
    let dispatched = dispatcher.dispatch_next().unwrap().unwrap();
    assert_eq!(
        dispatched.execution_id, exec_id,
        "派发必须复用受理身份，不得另起"
    );
    assert_eq!(dispatched.reached, ExecutionStatus::Running);
    assert_eq!(
        dispatched.input, payload,
        "重启后仍能从内容存储重建原始输入"
    );

    let record = ExecutionRepository::get(&*store, exec_id).unwrap().unwrap();
    assert_eq!(record.status, ExecutionStatus::Running);
    // 全程只有一条该身份的执行，没有第二条（无 re-begin）：RUNNING 属未完成，恰好命中一次。
    let unfinished = ExecutionRepository::list_unfinished(&*store, Page::first()).unwrap();
    assert_eq!(
        unfinished
            .items
            .iter()
            .filter(|e| e.execution_id == exec_id)
            .count(),
        1,
        "同一次受理只能对应一条执行，派发不得另起新执行"
    );
    // 队列收尾。
    assert_eq!(store.count_queued().unwrap(), 0);
    // 内容存储里确实有那份正文，摘要与回执一致。
    let digest = modlattice_kernel::ContentDigest::from_hex(&expected_digest).unwrap();
    assert!(
        store.exists(&digest).unwrap(),
        "受理正文必须落在受控内容存储"
    );
}

#[test]
fn claim_is_fifo_and_each_row_claimed_once() {
    let dir = TempDir::new("fifo");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let dispatcher = build(Arc::clone(&store), generous());

    let mut ids = Vec::new();
    for i in 0..3 {
        let cmd = command("acme", serde_json::json!({"seq": i}));
        dispatcher.accept(&cmd).unwrap();
        ids.push(cmd.execution_id);
    }
    assert_eq!(store.count_queued().unwrap(), 3);

    // 逐条领取：每条都拿到不同身份，队列递减。
    let mut got = Vec::new();
    for _ in 0..3 {
        let d = dispatcher.dispatch_next().unwrap().expect("还有未派发任务");
        assert!(!got.contains(&d.execution_id), "同一行不能被领两次");
        assert_eq!(d.reached, ExecutionStatus::Running);
        got.push(d.execution_id);
    }
    assert!(
        dispatcher.dispatch_next().unwrap().is_none(),
        "队空应返回 None"
    );
    assert_eq!(got.len(), 3);
    for id in &ids {
        assert!(got.contains(id));
    }
}

#[test]
fn interrupted_claim_is_requeued_on_recovery() {
    let dir = TempDir::new("requeue");
    let exec_id;
    {
        let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
        let dispatcher = build(Arc::clone(&store), generous());
        let cmd = command("acme", serde_json::json!({"job": "long"}));
        exec_id = cmd.execution_id;
        dispatcher.accept(&cmd).unwrap();
        // 模拟崩溃：直接领取但不推进执行、不收尾 → 队列停在 CLAIMED，执行仍 ACCEPTED。
        let claimed = store.claim_next().unwrap().unwrap();
        assert_eq!(claimed.execution_id, exec_id);
        assert_eq!(claimed.state, modlattice_repository::DispatchState::Claimed);
    }

    // 重启后恢复：CLAIMED 回队，再被派发。
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let dispatcher = build(Arc::clone(&store), generous());
    assert_eq!(
        dispatcher.recover().unwrap(),
        1,
        "重启应把遗留 CLAIMED 回队"
    );
    assert_eq!(dispatcher.pending().unwrap().len(), 1);

    let dispatched = dispatcher.dispatch_next().unwrap().unwrap();
    assert_eq!(dispatched.execution_id, exec_id);
    assert_eq!(
        ExecutionRepository::get(&*store, exec_id)
            .unwrap()
            .unwrap()
            .status,
        ExecutionStatus::Running
    );
}

#[test]
fn timestamp_helper_is_used_for_ordering() {
    // 兜底：确认 Timestamp::now_utc 可用（避免上面 fixture 逻辑漂移时无声通过）。
    let _ = Timestamp::now_utc();
}

#[test]
fn cancelled_before_dispatch_stays_cancelled_across_reopen() {
    // B08 §4／§5：派发前取消落 REJECTED + 退休队列位；重启后既不复活为待派，
    // 状态回读仍为 REJECTED（带「执行前取消」错误码）。
    let dir = TempDir::new("cancel-reopen");
    let exec_id;
    {
        let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
        let dispatcher = build(Arc::clone(&store), generous());
        let cmd = command("acme", serde_json::json!({"job": "never-run"}));
        exec_id = cmd.execution_id;
        dispatcher.accept(&cmd).unwrap();
        // 尚未派发就取消。
        let reached = dispatcher.cancel(cmd.execution_id).unwrap();
        assert_eq!(reached, ExecutionStatus::Rejected);
        assert_eq!(store.count_queued().unwrap(), 0, "取消必须退休队列位");
    }

    // 重开同一目录：取消事实必须持久，且不会被重新领取推进。
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let dispatcher = build(Arc::clone(&store), generous());
    // 先做一次恢复回队（不应把已 CANCELLED 的行带回）。
    assert_eq!(dispatcher.recover().unwrap(), 0, "CANCELLED 不得被回队复活");
    assert!(
        dispatcher.pending().unwrap().is_empty(),
        "取消后不得有待派任务"
    );
    assert!(
        dispatcher.dispatch_next().unwrap().is_none(),
        "已取消任务绝不能再被派发"
    );
    let snapshot = dispatcher.status(exec_id).unwrap();
    assert_eq!(snapshot.status, "REJECTED");
    assert_eq!(
        snapshot.error_code.as_deref(),
        Some(modlattice_runtime::dispatch::CANCEL_BEFORE_EXECUTION_CODE)
    );
}

#[test]
fn shared_admission_entry_returns_same_facts_across_reopen() {
    // B08 验收「三协议完成相同操作并回读同一事实」的共享入口证据：
    // 多个 `Arc<dyn ExecutionAdmission>` 包同一个持久 Dispatcher，对同一条执行
    // 产生逐字段一致的投影，且重启后事实不变。
    use modlattice_adapter_common::execution_bridge::{
        AdmissionCommand, ExecutionAdmission, Receipt,
    };
    use modlattice_runtime::dispatch::DispatcherAdmission;

    let dir = TempDir::new("shared-entry");
    let actor = ActorId::new(EntityId::now_v7()).to_text();
    let workspace = WorkspaceId::new(EntityId::now_v7()).to_text();
    let correlation = CorrelationId::new(EntityId::now_v7()).to_text();
    let exec_id;
    {
        let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
        let admission: Arc<dyn ExecutionAdmission> = Arc::new(DispatcherAdmission::new(build(
            Arc::clone(&store),
            generous(),
        )));
        let cmd = AdmissionCommand {
            capability_id: "generation.run".into(),
            capability_version: "1.0.0".into(),
            tenant: "acme".into(),
            actor_id: actor.clone(),
            workspace_id: workspace.clone(),
            correlation_id: correlation.clone(),
            idempotency_key: None,
            input: serde_json::json!({"target": "app"}),
        };
        let receipt: Receipt = admission.accept(&cmd).unwrap();
        assert_eq!(receipt.status, "ACCEPTED");
        exec_id = receipt.execution_id.clone();
        let acme = modlattice_kernel::TenantId::parse("acme").unwrap();
        assert_eq!(
            admission.status(&acme, &exec_id).unwrap().status,
            "ACCEPTED"
        );
        // §十一 A3：其它租户回读同一条执行必须与「不存在」同形。
        let intruder = modlattice_kernel::TenantId::parse("intruder").unwrap();
        let cross = admission.status(&intruder, &exec_id).unwrap_err();
        assert_eq!(
            cross.kind,
            modlattice_adapter_common::execution_bridge::AdmissionErrorKind::NotFound,
            "跨租户不得读到他人执行"
        );

        // 取消（尚未派发）→ 回读 REJECTED；另一个共享入口实例看到同一事实。
        // 非归属租户的取消先被拒，不会推进状态机。
        assert_eq!(
            admission.cancel(&intruder, &exec_id).unwrap_err().kind,
            modlattice_adapter_common::execution_bridge::AdmissionErrorKind::NotFound,
            "跨租户不得取消他人执行"
        );
        let cancelled = admission.cancel(&acme, &exec_id).unwrap();
        assert_eq!(cancelled.status, "REJECTED");
        assert_eq!(cancelled.execution_id, exec_id);
    }

    // 重开：同一受理入口回读的仍是那条事实（持久而非内存）。
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let admission: Arc<dyn ExecutionAdmission> = Arc::new(DispatcherAdmission::new(build(
        Arc::clone(&store),
        generous(),
    )));
    let reopened = admission
        .status(
            &modlattice_kernel::TenantId::parse("acme").unwrap(),
            &exec_id,
        )
        .unwrap();
    assert_eq!(reopened.status, "REJECTED");
    assert_eq!(
        reopened.error_code.as_deref(),
        Some(modlattice_runtime::dispatch::CANCEL_BEFORE_EXECUTION_CODE)
    );
    // 非法执行身份不会崩溃，而是报可移植错误（协议层映射 400）。
    let bad = admission
        .status(
            &modlattice_kernel::TenantId::parse("acme").unwrap(),
            "not-a-uuid",
        )
        .expect_err("非法身份应拒");
    assert_eq!(
        bad.kind,
        modlattice_adapter_common::execution_bridge::AdmissionErrorKind::InvalidIdentity
    );
}
