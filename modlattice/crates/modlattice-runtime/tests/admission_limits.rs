//! B08 §3：四类预算（业务／租户／载荷／排队）全部有界 + 控制操作独立保留容量。
//!
//! 对应验收：「持续饱和下查询／取消可用」「过载不创建虚假 ACCEPTED」「掉线／等待超时后
//! 不超预算」。前四例走真实 `Dispatcher::accept`（证明持久副作用确实被预算闸门挡住），
//! 后两例走 `execution_bridge::admit` 纯函数（锁住控制保留容量与判定确定性）。
//!
//! 依赖方向：runtime 测试可见 adapter-common 与 storage-sqlite（IMPL-02 §5.2 末行）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use modlattice_adapter_common::execution_bridge::{
    AdmissionDecision, AdmissionRequest, BudgetLimits, BudgetUsage, Rejection, admit,
};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionId, TenantId, WorkspaceId,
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
            "modlattice-b08-admit-{}-{tag}-{seq}",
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

fn command(payload: serde_json::Value) -> AcceptCommand {
    AcceptCommand {
        execution_id: ExecutionId::generate(),
        capability_id: "generation.run".into(),
        capability_version: "1.0.0".into(),
        tenant_id: TenantId::parse("acme").unwrap(),
        actor_id: ActorId::new(EntityId::now_v7()),
        actor_type: ActorType::System,
        workspace_id: WorkspaceId::new(EntityId::now_v7()),
        project_id: None,
        correlation_id: CorrelationId::new(EntityId::now_v7()),
        execution_type: ExecutionType::Generation,
        parent_execution_id: None,
        idempotency_key: None,
        input: payload,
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

fn assert_no_accepted_landed(store: &SqliteStore) {
    assert_eq!(store.count_queued().unwrap(), 0, "拒绝不得留下队列位");
    assert!(
        ExecutionRepository::list_unfinished(store, Page::first())
            .unwrap()
            .items
            .is_empty(),
        "拒绝不得留下虚假 ACCEPTED 执行"
    );
}

#[test]
fn payload_budget_rejects_oversize_before_touching_storage() {
    let dir = TempDir::new("payload");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let limits = BudgetLimits {
        max_in_flight_business: 100,
        max_in_flight_per_tenant: 100,
        max_payload_bytes: 32,
        max_queue_depth: 1000,
        reserved_control_slots: 2,
    };
    let dispatcher = dispatcher(Arc::clone(&store), limits);
    let big = serde_json::json!({"blob": "x".repeat(4096)});
    let err = dispatcher.accept(&command(big)).expect_err("超载荷必须拒");
    assert!(err.is_overload_rejection());
    assert_no_accepted_landed(&store);
}

#[test]
fn business_headroom_bounds_admissions() {
    let dir = TempDir::new("business");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    // 业务上界 3 − 保留 2 = 1 个空额度：只应放一条。
    let limits = BudgetLimits {
        max_in_flight_business: 3,
        max_in_flight_per_tenant: 100,
        max_payload_bytes: 4096,
        max_queue_depth: 1000,
        reserved_control_slots: 2,
    };
    let dispatcher = dispatcher(Arc::clone(&store), limits);
    dispatcher
        .accept(&command(serde_json::json!({"n": 1})))
        .unwrap();
    let err = dispatcher
        .accept(&command(serde_json::json!({"n": 2})))
        .expect_err("业务额度用尽必须拒");
    assert!(err.is_overload_rejection());
    assert_eq!(store.count_queued().unwrap(), 1, "在飞严格不超过业务空额度");
}

#[test]
fn tenant_bucket_bounded_independently_of_global() {
    let dir = TempDir::new("tenant");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let limits = BudgetLimits {
        max_in_flight_business: 100,
        max_in_flight_per_tenant: 1,
        max_payload_bytes: 4096,
        max_queue_depth: 1000,
        reserved_control_slots: 2,
    };
    let dispatcher = dispatcher(Arc::clone(&store), limits);
    dispatcher
        .accept(&command(serde_json::json!({"n": 1})))
        .unwrap();
    // 同租户第二条：全局仍有大量空额度，但租户桶已满 → 必须按租户拒。
    let err = dispatcher
        .accept(&command(serde_json::json!({"n": 2})))
        .expect_err("租户桶独立有界");
    assert!(err.is_overload_rejection());
    assert_eq!(
        store
            .count_in_flight_for_tenant(&TenantId::parse("acme").unwrap())
            .unwrap(),
        1
    );
}

#[test]
fn queue_depth_bounded() {
    let dir = TempDir::new("queue");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let limits = BudgetLimits {
        max_in_flight_business: 100,
        max_in_flight_per_tenant: 100,
        max_payload_bytes: 4096,
        max_queue_depth: 2,
        reserved_control_slots: 2,
    };
    let dispatcher = dispatcher(Arc::clone(&store), limits);
    dispatcher
        .accept(&command(serde_json::json!({"n": 1})))
        .unwrap();
    dispatcher
        .accept(&command(serde_json::json!({"n": 2})))
        .unwrap();
    let err = dispatcher
        .accept(&command(serde_json::json!({"n": 3})))
        .expect_err("排队深度必须封顶");
    assert!(err.is_overload_rejection());
    assert_eq!(store.count_queued().unwrap(), 2);
}

#[test]
fn control_admits_under_business_saturation() {
    // 纯判定：业务/租户/排队全饱和时，控制请求仍应在保留容量内放行（否则过载时连取消都进不来）。
    let limits = BudgetLimits {
        max_in_flight_business: 10,
        max_in_flight_per_tenant: 3,
        max_payload_bytes: 1024,
        max_queue_depth: 100,
        reserved_control_slots: 2,
    };
    let saturated = BudgetUsage {
        in_flight_business: 8,
        in_flight_for_tenant: 3,
        queue_depth: 100,
        active_control: 0,
    };
    // 普通执行被拒（业务/租户/排队任一）。
    let exec = admit(
        &limits,
        &saturated,
        &AdmissionRequest::execution("acme", 10),
    );
    assert!(
        matches!(exec, AdmissionDecision::Rejected(_)),
        "饱和时普通执行必须拒"
    );
    // 控制请求放行。
    let ctrl = admit(&limits, &saturated, &AdmissionRequest::control("acme"));
    assert_eq!(ctrl, AdmissionDecision::Admitted, "查询／取消须能进得来");
}

#[test]
fn control_capacity_exhaustion_is_bounded_and_deterministic() {
    let limits = BudgetLimits {
        max_in_flight_business: 10,
        max_in_flight_per_tenant: 10,
        max_payload_bytes: 1024,
        max_queue_depth: 100,
        reserved_control_slots: 2,
    };
    // 保留容量用尽 → 控制也拒，且携带可读越界数值。
    let full = BudgetUsage {
        active_control: 2,
        ..BudgetUsage::default()
    };
    let decision = admit(&limits, &full, &AdmissionRequest::control("acme"));
    let rejected = match decision {
        AdmissionDecision::Rejected(rejection) => rejection,
        other => panic!("保留容量用尽应拒，实得 {other:?}"),
    };
    assert_eq!(
        rejected,
        Rejection {
            kind: modlattice_adapter_common::execution_bridge::BudgetKind::Business,
            limit: 2,
            requested: 2,
        }
    );
    // 同一输入重复判定结论一致（可被持续饱和测试反复核对）。
    let again = admit(&limits, &full, &AdmissionRequest::control("acme"));
    assert_eq!(again, AdmissionDecision::Rejected(rejected));
}
