//! §十一 A3 第 2 项：业务满负载下控制路径（查询／取消）仍可用的真实取证。
//!
//! B08 的 `admission_limits.rs` 只在**纯函数** `admit()` 上锁住「控制请求有独立保留容量」
//! 这一判定（见其 `control_admits_under_business_saturation`）。那不足以证明出口判据
//! 「业务满负载时查询／取消仍可用」——判定绿灯不等于真实派发器在饱和状态下仍能把
//! 一次状态回读和一次取消落库。本套件因此走**真实 SQLite ＋ 真实 [`Dispatcher`]**：
//!
//! 1. 先用真实受理把业务额度占满（并断言快照确实饱和，不接受"假装满了"）；
//! 2. 在饱和态下回读状态、列表、单条记录，断言控制读路径全部成功且**不占业务额度**；
//! 3. 在饱和态下取消，断言按合法迁移落 `REJECTED`（携「执行前取消」稳定码）、队列位被退休，
//!    且释放出的额度确实能被后续受理复用（许可随真实任务结束而释放）；
//! 4. 运行中的取消只到 `CANCEL_REQUESTED`——**不得**在没有 B09 进程树确认时谎称 `CANCELLED`；
//! 5. 被拒的过载请求不得留下任何队列位或伪 `ACCEPTED` 执行。
//!
//! 依赖方向：runtime 测试可见 adapter-common 与 storage-sqlite（IMPL-02 §5.2 末行）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier};

use modlattice_adapter_common::execution_bridge::{BudgetLimits, ExecutionAdmission};
use modlattice_capability::ExecutionStatus;
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionId, TenantId, WorkspaceId,
};
use modlattice_repository::{
    ContentStore, DispatchRepository, ExecutionRepository, ExecutionType, Page,
};
use modlattice_runtime::dispatch::{
    AcceptCommand, CANCEL_BEFORE_EXECUTION_CODE, Dispatcher, DispatcherAdmission,
};
use modlattice_storage_sqlite::SqliteStore;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "modlattice-a3-control-{}-{tag}-{seq}",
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

/// 业务额度极小的预算：2 条业务在飞即饱和，租户桶同样 2，队列深度 2。
///
/// 注意 `admit()` 对普通执行只给「业务上界减去控制保留」的余量
/// （`business_headroom = max_in_flight_business - reserved_control_slots`），
/// 因此这里必须取 4−2=2 才能真正放进两条：写成 2−2 会让「饱和」根本没能形成。
fn tight_limits() -> BudgetLimits {
    BudgetLimits {
        max_in_flight_business: 4,
        max_in_flight_per_tenant: 2,
        max_payload_bytes: 1024,
        max_queue_depth: 2,
        reserved_control_slots: 2,
    }
}

fn command(tenant: &str) -> AcceptCommand {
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
        input: serde_json::json!({"small": true}),
    }
}

fn dispatcher(store: Arc<SqliteStore>, limits: BudgetLimits) -> Dispatcher {
    Dispatcher::new(
        Arc::clone(&store) as Arc<dyn ExecutionRepository>,
        Arc::clone(&store) as Arc<dyn DispatchRepository>,
        Arc::clone(&store) as Arc<dyn ContentStore>,
        limits,
    )
}

fn acme() -> TenantId {
    TenantId::parse("acme").unwrap()
}

/// 受理两条并断言快照确实饱和（后续用例的前提必须是被证明的，不是假设的）。
fn saturate(dispatcher: &Dispatcher) -> Vec<ExecutionId> {
    let ids = vec![
        ExecutionId::parse(&dispatcher.accept(&command("acme")).unwrap().execution_id).unwrap(),
        ExecutionId::parse(&dispatcher.accept(&command("acme")).unwrap().execution_id).unwrap(),
    ];
    let usage = dispatcher.usage_snapshot(&acme()).unwrap();
    assert_eq!(
        usage.in_flight_business, 2,
        "前提：业务额度必须真的占满，否则本套件什么也没证明"
    );
    assert_eq!(usage.in_flight_for_tenant, 2, "前提：租户桶必须真的占满");
    assert_eq!(usage.queue_depth, 2, "前提：队列深度必须真的占满");
    ids
}

#[test]
fn control_reads_and_cancel_succeed_while_business_is_saturated() {
    let dir = TempDir::new("read-cancel");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let dispatcher = dispatcher(Arc::clone(&store), tight_limits());
    let ids = saturate(&dispatcher);
    let target = ids[0];

    // 过载的第三条被拒（证明额度确实没有余量）。
    let third = dispatcher.accept(&command("acme"));
    assert!(
        third
            .as_ref()
            .err()
            .is_some_and(|error| error.is_overload_rejection()),
        "饱和时新受理必须拒，实得 {third:?}"
    );

    // 1. 控制读路径：饱和态下状态回读与列表都必须成功。
    let snapshot = dispatcher.status(target).unwrap();
    assert_eq!(snapshot.execution_id, target.to_text());
    assert_eq!(snapshot.status, "ACCEPTED", "尚未派发的受理态须如实回读");
    let unfinished = ExecutionRepository::list_unfinished(store.as_ref(), Page::first()).unwrap();
    assert_eq!(
        unfinished.items.len(),
        2,
        "饱和不得让控制查询瞎掉：列表仍须看到两条在飞执行"
    );
    // 该 SQLite 读路径走 `PageOf::from_window`，不附 `COUNT(*)`：如实断言「未计数」，
    // 反过来也锁住协议层纪律——`total` 为 `None` 时 REST 不得用 offset+len 冒充总数。
    assert_eq!(
        unfinished.total, None,
        "list_unfinished 不做总数统计，不得凭空期待计数"
    );

    // 2. 控制写路径：饱和态下取消必须真的落库，并按合法迁移记为「执行前取消」。
    let after = dispatcher.cancel(target).unwrap();
    assert_eq!(
        after,
        ExecutionStatus::Rejected,
        "ARCH-014 §8.1 无 ACCEPTED→CANCELLED 边，派发前取消只能落 REJECTED"
    );
    let readback = dispatcher.status(target).unwrap();
    assert_eq!(readback.status, "REJECTED", "取消结论必须能被回读复证");
    assert_eq!(
        DispatchRepository::count_queued(store.as_ref()).unwrap(),
        1,
        "被取消任务的 QUEUED 队列位必须退休，否则白占额度"
    );

    // 3. 额度随真实任务结束而释放：取消后新受理应当进得来（不是永久占死）。
    let released = dispatcher.accept(&command("acme"));
    assert!(
        released.is_ok(),
        "取消释放的额度必须可复用，实得 {released:?}"
    );

    // 4. 重复取消幂等：已落 REJECTED 的记录不得被改写成别的终态。
    let again = dispatcher.cancel(target).unwrap();
    assert_eq!(again, ExecutionStatus::Rejected);
    assert_eq!(dispatcher.status(target).unwrap().status, "REJECTED");
}

#[test]
fn cancel_records_the_stable_before_start_code() {
    // 取消不是「静默消失」：终态必须带可诊断的稳定码（三协议回读同一事实的根据）。
    let dir = TempDir::new("reason");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let dispatcher = dispatcher(Arc::clone(&store), tight_limits());
    let ids = saturate(&dispatcher);
    dispatcher.cancel(ids[1]).unwrap();
    let record = ExecutionRepository::get(store.as_ref(), ids[1])
        .unwrap()
        .expect("取消只改状态，不删事实");
    assert_eq!(record.status, ExecutionStatus::Rejected);
    assert_eq!(
        record.error_code.as_deref(),
        Some(CANCEL_BEFORE_EXECUTION_CODE),
        "取消原因须落稳定码，供 CLI／REST／MCP 一致投影"
    );
    assert!(
        record.completed_at.is_some(),
        "终态必须带完成时间，否则时间线不可对账"
    );
}

#[test]
fn control_reads_do_not_consume_business_slots_under_concurrency() {
    // 并发控制读既要不失败，也不能被算成业务在飞（否则饱和后读一次少一格）。
    let dir = TempDir::new("concurrent");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let dispatcher = Arc::new(dispatcher(Arc::clone(&store), tight_limits()));
    let ids = saturate(&dispatcher);
    // `DispatcherAdmission::new` 吞掉 Dispatcher 所有权，跨线程共享须走 `shared`；
    // 额度快照本身只在 [`Dispatcher::usage_snapshot`] 上，故同时留一份 Arc<Dispatcher>。
    let admission = Arc::new(DispatcherAdmission::shared(Arc::clone(&dispatcher)));
    let threads = 4;
    let reads_per_thread = 25;
    let barrier = Arc::new(Barrier::new(threads));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let admission = Arc::clone(&admission);
            let id = ids[0].to_text();
            // §十一 A3 后受理入口的回读带租户作用域：饱和下的并发控制读
            // 仍须是归属租户，否则测到的是拒接而不是可用性。
            let tenant = acme();
            let barrier = Arc::clone(&barrier);
            std::thread::spawn(move || {
                barrier.wait();
                (0..reads_per_thread)
                    .map(|_| admission.status(&tenant, &id).map(|status| status.status))
                    .collect::<Vec<_>>()
            })
        })
        .collect();

    let mut results = Vec::new();
    for handle in handles {
        results.extend(handle.join().unwrap());
    }
    assert_eq!(results.len(), threads * reads_per_thread);
    for status in &results {
        assert_eq!(
            status.as_ref().unwrap(),
            "ACCEPTED",
            "饱和态下的控制读必须拿到真实状态，实得 {status:?}"
        );
    }

    // 读结束后业务额度仍是 2，没有被控制读蚕食（保留容量的存在才有意义）。
    //
    // 口径说明：`Dispatcher::usage_snapshot` 的 `active_control` 在 B08 装配下恒为 0
    // （控制操作不入持久派发队列，见其文档），因此本例证到的是「100 次并发控制读
    // 既不失败、也不消耗队列位／租户额度」，而不是「保留容量在派发层被计数」。
    let usage = dispatcher.usage_snapshot(&acme()).unwrap();
    assert_eq!(
        usage.in_flight_business, 2,
        "控制读不得占用业务额度：实得 {usage:?}"
    );
    assert_eq!(
        usage.in_flight_for_tenant, 2,
        "控制读不得占用租户额度：实得 {usage:?}"
    );
}

#[test]
fn running_cancel_stops_at_cancel_requested_and_does_not_claim_process_death() {
    // §十一 A3 与 B09 的接缝：只有 Worker 确认进程树消失才 CANCELLED。
    // 本机没有 Linux 隔离证据，故此处必须证明「不谎称已取消」而不是相反。
    let dir = TempDir::new("running");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let dispatcher = dispatcher(Arc::clone(&store), tight_limits());
    let ids = saturate(&dispatcher);
    let running = ids[0];

    // 把该执行推进到 RUNNING（ACCEPTED→PENDING→AUTHORIZED→RUNNING 全是既有合法边）。
    ExecutionRepository::advance_status(
        store.as_ref(),
        running,
        ExecutionStatus::Accepted,
        ExecutionStatus::Pending,
    )
    .unwrap();
    ExecutionRepository::advance_status(
        store.as_ref(),
        running,
        ExecutionStatus::Pending,
        ExecutionStatus::Authorized,
    )
    .unwrap();
    ExecutionRepository::advance_status(
        store.as_ref(),
        running,
        ExecutionStatus::Authorized,
        ExecutionStatus::Running,
    )
    .unwrap();

    let after = dispatcher.cancel(running).unwrap();
    assert_eq!(
        after,
        ExecutionStatus::CancelRequested,
        "运行中取消只能进 CANCEL_REQUESTED，进程树未确认消失前不得写 CANCELLED"
    );
    assert_eq!(
        dispatcher.status(running).unwrap().status,
        "CANCEL_REQUESTED"
    );
    assert!(
        !after.is_terminal(),
        "取消请求是非终态，终态由 Worker 回收后确认"
    );
}

#[test]
fn overloaded_admissions_leave_no_fake_accepted_rows() {
    // 与 B08「过载不创建虚假 ACCEPTED」对齐，但额外证明饱和态下控制读看到的是真数。
    let dir = TempDir::new("no-fake");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let dispatcher = dispatcher(Arc::clone(&store), tight_limits());
    let accepted = saturate(&dispatcher).len();

    for _ in 0..10 {
        assert!(dispatcher.accept(&command("acme")).is_err());
    }
    let unfinished = ExecutionRepository::list_unfinished(store.as_ref(), Page::first()).unwrap();
    let listed = unfinished.items.len();
    assert_eq!(
        listed, accepted,
        "控制查询列出的必须恰好是真实落库的在飞执行，被拒请求不得混入"
    );
    assert_eq!(
        DispatchRepository::count_queued(store.as_ref()).unwrap(),
        accepted,
        "被拒的 10 次不得留下队列位"
    );
    // 落库行数可被逐条复证：每条都是真实 ACCEPTED，不是占位行。
    for record in &unfinished.items {
        assert_eq!(record.status, ExecutionStatus::Accepted);
        assert!(
            record.completed_at.is_none(),
            "在飞执行不得带完成时间（那是终态事实）"
        );
    }
}
