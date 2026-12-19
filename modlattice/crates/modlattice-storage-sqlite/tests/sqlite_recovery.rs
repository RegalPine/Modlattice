//! SQLite Adapter 集成验证：MLT-IMPL-06 §15 第 9–11 项 + ADR-014 备份 + ADR-010 执行/证据。
//!
//! 这三项**无法经端口表达**：它们要直接触碰库文件、内容目录与连接本身，因此留在
//! Adapter 侧用真实 SQLite 断言（§15 末段「不能只通过 Mock Repository 证明」）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/mod.rs"]
mod support;

use modlattice_capability::ExecutionStatus;
use modlattice_kernel::{ErrorCategory, Timestamp};
use modlattice_repository::{
    AssetKind, BackupReceipt, BackupRepository, ConflictKind, EvidenceRepository,
    ExecutionRepository, InconsistencyKind, ModelRepository, RecoveryOutcome, RepositoryError,
    RevisionState, SchemaRepository,
};
use modlattice_storage_sqlite::{SqliteStore, content::ContentDir, migrations};
use support::{
    TempDir, all_pages, commit, evidence, evidence_payload, execution, open, revise, schema, seeded,
};

/// 内容目录名（与 `SqliteStore` 落盘布局同名，快照目录沿用同一布局）。
const CONTENT_DIR: &str = "content";

/// §15 第 9 项：Migration —— 顺序执行、重复执行幂等、账本摘要可比对。
///
/// 额外断言「数据库结构版本 ≠ 业务 Schema 版本」（§11 末条）：登记一个业务版本
/// `9.9.9` 的 Schema 不得让结构版本数字发生任何变化。
#[test]
fn migration_ledger_is_idempotent_and_separated_from_business_versions() {
    let (_dir, store) = open("migration");
    let structural = store.schema_version().unwrap();
    assert_eq!(
        structural,
        migrations::MIGRATIONS
            .last()
            .expect("至少有一条迁移")
            .version,
        "新建库的结构版本必须等于最新脚本版本，而不是 0"
    );

    // 直接在裸连接上复跑：已记录的版本必须被跳过，且不得产生任何结构变更。
    let conn = rusqlite::Connection::open(store.database_path()).unwrap();
    let report = migrations::apply(&conn, &stamp_text()).unwrap();
    assert!(report.is_noop(), "重复执行必须幂等，实得 {report:?}");
    assert_eq!((report.from, report.to), (structural, structural));
    let skipped: Vec<u32> = migrations::MIGRATIONS.iter().map(|m| m.version).collect();
    assert_eq!(
        report.skipped, skipped,
        "跳过的版本清单必须与脚本清单逐一对应"
    );

    // 账本行必须记下每条迁移的脚本摘要，供「已发布脚本被改过」判定使用。
    let ledger = migrations::ledger(&conn).unwrap();
    assert_eq!(ledger.len(), migrations::MIGRATIONS.len());
    for (row, migration) in ledger.iter().zip(migrations::MIGRATIONS) {
        assert_eq!(row.version, migration.version);
        assert_eq!(
            row.checksum,
            migration.checksum(),
            "账本摘要必须与内嵌脚本同源"
        );
        assert!(!row.applied_at.is_empty(), "applied_at 必须留痕");
    }
    assert!(
        ledger
            .windows(2)
            .all(|pair| pair[0].version < pair[1].version),
        "账本必须升序"
    );

    // 篡改已应用脚本的摘要必须被拦下（这里用等价手段：直接改写账本里的摘要列）。
    conn.execute(
        "UPDATE schema_migrations SET checksum = 'tampered' WHERE version = ?1",
        rusqlite::params![structural],
    )
    .unwrap();
    match migrations::apply(&conn, &stamp_text()) {
        Err(RepositoryError::MigrationFailure { .. }) => {}
        other => panic!("已应用迁移脚本被改写必须 MigrationFailure，实得 {other:?}"),
    }
    drop(conn);

    // 结构版本与业务版本互不干扰（§11 末条）。
    let definition = schema("probe.type", "9.9.9");
    store.save(&definition).unwrap();
    assert_eq!(
        store.versions(definition.schema_id()).unwrap(),
        vec!["9.9.9".to_string()]
    );
    assert_eq!(
        store.schema_version().unwrap(),
        structural,
        "业务 Schema 版本不得推进结构版本"
    );
}

/// §15 第 10 项：重启恢复 —— 关闭连接后重开同一数据目录，已提交事实全部读回。
#[test]
fn reopen_reads_back_committed_facts() {
    let dir = TempDir::new("reopen");
    let (model_id, first_digest, second_id, event_id) = {
        let store = SqliteStore::open(dir.path()).unwrap();
        let (mut model, first) = seeded(&store);
        let second = revise(
            &mut model,
            &first,
            serde_json::json!({ "title": "重启后还在" }),
        );
        commit(&store, Some(first.revision_id()), &second);
        // 顺手把一条 Outbox 事件标记为已投递，验证投递状态同样持久。
        let pending = store.outbox(true, all_pages()).unwrap();
        let event = pending
            .items
            .iter()
            .find(|entry| entry.revision_id == second.revision_id())
            .expect("提交必须留下事件");
        let event_id = event.event_id;
        assert_eq!(store.mark_delivered(event_id).unwrap(), 1);
        (
            model.model_id(),
            second.content_digest(),
            second.revision_id(),
            event_id,
        )
    }; // store 在此析构，连接真正关闭；WAL 由 SQLite 自行回收。

    let store = SqliteStore::open(dir.path()).unwrap();
    let record = ModelRepository::get(&store, model_id)
        .unwrap()
        .expect("重启后已提交模型必须仍可读");
    assert_eq!(store.current_revision(model_id).unwrap(), Some(second_id));
    assert_eq!(
        record.row_version, 2,
        "两次写入（insert + commit）的行版本必须保留"
    );

    let loaded = ModelRepository::load_committed(&store, model_id)
        .unwrap()
        .expect("已提交修订必须可装载");
    assert_eq!(loaded.revision_id(), second_id);
    assert_eq!(
        loaded.content_digest(),
        first_digest,
        "内容对象必须仍在工作"
    );

    let history = ModelRepository::history(
        &store,
        model_id,
        modlattice_repository::HistorySort::NumberAsc,
        all_pages(),
    )
    .unwrap();
    assert_eq!(history.items.len(), 2);
    assert!(
        history
            .items
            .iter()
            .all(|meta| meta.state == RevisionState::Committed),
        "重启后不得出现 PREPARED/FAILED 残留，实得 {history:?}"
    );

    // 投递状态同样跨重启可见。
    let pending = store.outbox(true, all_pages()).unwrap();
    assert!(pending.items.iter().all(|entry| entry.event_id != event_id));
    let all = store.outbox(false, all_pages()).unwrap();
    let delivered = all
        .items
        .iter()
        .find(|entry| entry.event_id == event_id)
        .expect("已投递事件仍须可查（审计链不得因投递而消失）");
    assert!(delivered.delivered);

    assert_eq!(store.detect_inconsistency().unwrap().len(), 0);
    assert!(store.recover().unwrap().is_clean());
}

/// §15 第 11 项 + ADR-004 §5：崩溃窗口三分支判定。
///
/// 三种窗口分别落在三个库上，避免互相污染计数：
/// 内容缺失 → `ContentMissing`（且不得被误判为已提交）；
/// 基线已变 → `BaseMismatch` + 立即置 FAILED + 后续 commit 被拒；
/// 内容齐全 → `IdempotentCommit`（指针推进到该修订）。
#[test]
fn recover_classifies_the_three_crash_windows() {
    // ① 内容缺失：write_content 已完成、文件随后丢失。
    let (_dir_a, store) = open("recover-missing");
    let (mut model, first) = seeded(&store);
    let lost = revise(
        &mut model,
        &first,
        serde_json::json!({ "title": "内容丢了" }),
    );
    let pending_a = modlattice_repository::PendingRevision {
        revision: lost.clone(),
        expected_current: Some(first.revision_id()),
    };
    store.prepare(&pending_a).unwrap();
    store.write_content(&pending_a).unwrap();
    std::fs::remove_file(store.content_dir().path_for(&lost.content_digest())).unwrap();

    let report = store.recover().unwrap();
    assert_eq!(
        report.pending_recovery, 1,
        "内容缺失必须留在待恢复计数里，实得 {report:?}"
    );
    assert_eq!(report.committed, 0, "内容缺失绝不得被算作续提交成功");
    assert_eq!(report.entries.len(), 1);
    assert_eq!(report.entries[0].outcome, RecoveryOutcome::ContentMissing);
    assert_eq!(report.entries[0].revision_id, lost.revision_id());
    assert!(!report.is_clean());
    assert_eq!(
        store.revision_state(lost.revision_id()).unwrap(),
        Some(RevisionState::Prepared),
        "内容缺失只登记待恢复，不得擅自改写修订状态"
    );
    assert_eq!(
        store.current_revision(model.model_id()).unwrap(),
        Some(first.revision_id())
    );
    // 巡检口径与 ADR-004 §7 严格对齐：`PREPARED` 是 prepare → write_content → commit 之间的
    // 正常在途状态，此时内容对象缺失**不是损坏**（否则任何并发写入都会被巡检误报）。
    let in_flight = store.detect_inconsistency().unwrap();
    assert_eq!(
        in_flight.len(),
        0,
        "在途 PREPARED 的内容缺失属恢复范畴、不属损坏范畴，实得 {in_flight:?}"
    );
    // 内容仍缺失时 commit 必须被拒（指针不得推进到读不出的修订）。
    match store.commit(&pending_a) {
        Err(RepositoryError::IntegrityViolation { .. }) => {}
        other => panic!("内容缺失仍提交必须 IntegrityViolation，实得 {other:?}"),
    }

    // 而「元数据已提交、内容对象丢失」正是巡检必须指出的损坏（§15 第 11 项的「缺失」半边，
    // 与 `sqlite_repository.rs` 里的「被改写」半边分列）。
    // 用同一库上的**另一个模型**制造：上面 `lost` 那条 PREPARED 行仍占着原模型的序号 2，
    // 同链再建序号 2 会被 RevisionNumber 冲突挡下——而那正是 §15 第 2 项要证的语义。
    let (mut rotting, base) = seeded(&store);
    let rotted = revise(
        &mut rotting,
        &base,
        serde_json::json!({ "title": "提交后内容丢失" }),
    );
    commit(&store, Some(base.revision_id()), &rotted);
    std::fs::remove_file(store.content_dir().path_for(&rotted.content_digest())).unwrap();
    let found = store.detect_inconsistency().unwrap();
    assert_eq!(
        found.len(),
        1,
        "已提交修订缺失内容必须恰好报一条，实得 {found:?}"
    );
    assert_eq!(found[0].kind, InconsistencyKind::ContentMissing);
    assert_eq!(found[0].revision_id, rotted.revision_id());
    assert_eq!(found[0].model_id, rotting.model_id());
    // 读路径同样必须暴露缺失，不得返回半截事实、也不得装作「没有当前修订」。
    match ModelRepository::load_committed(&store, rotting.model_id()) {
        Err(RepositoryError::IntegrityViolation { .. }) => {}
        other => panic!("内容缺失的当前修订不得被静默返回，实得 {other:?}"),
    }
    // 巡检与恢复是两个独立判定：恢复只登记待恢复，不会把缺失伪造为成功。
    let again = store.recover().unwrap();
    assert_eq!(
        again.committed, 0,
        "内容缺失的修订绝不得被续提交，实得 {again:?}"
    );
    assert!(
        !again.is_clean(),
        "缺失内容必须仍留在待恢复清单，实得 {again:?}"
    );

    // ② 基线已变：PREPARED 修订的 base 不再是当前指针。
    // 该窗口**无法用合法调用序列复现**：`prepare` 强制 base == expected_current，
    // 且 `(model_id, revision_number)` 唯一索引会拦住同基线的竞争者（正是
    // `sqlite_repository.rs::stale_writer_loses_under_contention` 所证的语义）。
    // 真实成因是崩溃与并发交织后留下的落盘状态，因此这里直接改写库复现该状态，
    // 再验 `recover()` 的第二分支判定——这是崩溃测试的正常手法，不是绕约束。
    let (_dir_b, store) = open("recover-base");
    let (mut model, first) = seeded(&store);
    let second = revise(
        &mut model,
        &first,
        serde_json::json!({ "title": "指针已前进" }),
    );
    commit(&store, Some(first.revision_id()), &second);
    let stalled = revise(
        &mut model,
        &second,
        serde_json::json!({ "title": "被抢先" }),
    );
    let pending_b = modlattice_repository::PendingRevision {
        revision: stalled.clone(),
        expected_current: Some(second.revision_id()),
    };
    store.prepare(&pending_b).unwrap();
    store.write_content(&pending_b).unwrap();
    // 复现落盘现场：本修订实际是在指针仍为 `first` 时挂上的，随后另一条完成了提交。
    {
        let conn = rusqlite::Connection::open(store.database_path()).unwrap();
        conn.execute(
            "UPDATE model_revisions SET base_revision = ?1 WHERE revision_id = ?2",
            rusqlite::params![
                first.revision_id().to_text(),
                stalled.revision_id().to_text()
            ],
        )
        .unwrap();
    }

    let report = store.recover().unwrap();
    assert_eq!(
        report.marked_failed, 1,
        "基线不符必须判死一条，实得 {report:?}"
    );
    assert_eq!(report.entries[0].outcome, RecoveryOutcome::BaseMismatch);
    assert_eq!(
        store.revision_state(stalled.revision_id()).unwrap(),
        Some(RevisionState::Failed),
        "被拒修订必须立即进入 FAILED"
    );
    assert_eq!(
        store.current_revision(model.model_id()).unwrap(),
        Some(second.revision_id()),
        "判死一条不得连带推动或回退当前指针"
    );
    // FAILED 是终态：既不得被 recover 复活，也不得被 commit 改写。
    match store.commit(&pending_b) {
        Err(RepositoryError::Conflict { kind, .. }) => {
            assert_eq!(kind, ConflictKind::RevisionPointer)
        }
        other => panic!("FAILED 修订再提交必须 Conflict，实得 {other:?}"),
    }
    let again = store.recover().unwrap();
    assert_eq!(
        again.marked_failed, 0,
        "已判死的修订不得被第二次 recover 重复处置"
    );
    assert!(again.is_clean(), "恢复必须收敛，实得 {again:?}");
    assert_eq!(store.detect_inconsistency().unwrap().len(), 0);

    // ③ 内容齐全：按 (revision_id, content_digest) 幂等续提交。
    let (_dir_c, store) = open("recover-commit");
    let (mut model, first) = seeded(&store);
    let hanging = revise(
        &mut model,
        &first,
        serde_json::json!({ "title": "只差提交" }),
    );
    let pending_c = modlattice_repository::PendingRevision {
        revision: hanging.clone(),
        expected_current: Some(first.revision_id()),
    };
    store.prepare(&pending_c).unwrap();
    store.write_content(&pending_c).unwrap();

    let report = store.recover().unwrap();
    assert_eq!(
        report.committed, 1,
        "内容齐全的悬挂修订必须被续提交，实得 {report:?}"
    );
    assert_eq!(report.entries[0].outcome, RecoveryOutcome::IdempotentCommit);
    assert!(report.is_clean());
    assert_eq!(
        store.current_revision(model.model_id()).unwrap(),
        Some(hanging.revision_id())
    );
    assert_eq!(
        store.revision_state(hanging.revision_id()).unwrap(),
        Some(RevisionState::Committed)
    );
    // 续提交同样要留下事件，否则下游会漏掉这一次修订。
    assert!(
        store
            .outbox(true, all_pages())
            .unwrap()
            .items
            .iter()
            .any(|entry| entry.revision_id == hanging.revision_id()),
        "恢复路径必须经同一 Outbox 机制留痕（ADR-005）"
    );
    // 第二次 recover 不得重复提交或重复产事件。
    let events = store.outbox(false, all_pages()).unwrap().items.len();
    assert!(store.recover().unwrap().is_clean());
    assert_eq!(
        store.outbox(false, all_pages()).unwrap().items.len(),
        events
    );
}

/// ADR-014：`VACUUM INTO` 在线快照自洽，且拒绝覆盖既有备份。
#[test]
fn backup_snapshot_is_self_consistent_and_refuses_overwrite() {
    let (_dir, store) = open("backup");
    let (mut model, first) = seeded(&store);
    let second = revise(&mut model, &first, serde_json::json!({ "title": "进快照" }));
    commit(&store, Some(first.revision_id()), &second);

    let dest = TempDir::new("backup-dest");
    // TempDir 已建好目录，这里再套一层子目录以覆盖「目标目录不存在时自动创建」分支。
    let target = dest.path().join("snap-1");
    let receipt: BackupReceipt = store.snapshot(&target).unwrap();
    assert!(
        receipt.is_recoverable(),
        "健康库的快照必须可直接恢复，实得 {receipt:?}"
    );
    assert_eq!(receipt.integrity_check, "ok");
    assert_eq!(receipt.inconsistencies, 0);
    assert_eq!(receipt.directory, target);
    let snapshot_db = target.join(&receipt.database);
    assert!(snapshot_db.exists(), "快照库文件必须落在目标目录内");
    assert!(
        target.join("content").exists(),
        "内容对象必须随快照一并带走，否则快照读不出修订"
    );

    // 同名快照一律拒绝覆盖。
    match store.snapshot(&target) {
        Err(RepositoryError::AlreadyExists { asset, .. }) => assert_eq!(asset, AssetKind::Backup),
        other => panic!("覆盖既有备份必须 AlreadyExists(Backup)，实得 {other:?}"),
    }

    // 独立校验一份既有快照。
    let verification = store.verify_backup(&snapshot_db).unwrap();
    assert!(
        verification.is_ok(),
        "快照校验必须通过，实得 {verification:?}"
    );
    assert_eq!(verification.database, snapshot_db);

    // 快照内容被改坏 → 校验必须指出，而不是回一句 ok。
    // 路径必须经 `ContentDir::path_for` 算出：对象名是摘要去掉两位前缀后的余串，
    // 直接拼完整 hex 会写到一个无关文件上，测不到篡改。
    let digest = second.content_digest();
    let object = ContentDir::new(target.join(CONTENT_DIR)).path_for(&digest);
    assert!(
        object.exists(),
        "快照必须带下该修订的内容对象（{}），否则后面的篡改没有对象可改",
        object.display()
    );
    std::fs::write(&object, b"snapshot rot").unwrap();
    let verification = store.verify_backup(&snapshot_db).unwrap();
    assert!(!verification.is_ok(), "坏内容必须被校验发现");
    assert_eq!(
        verification.inconsistencies.len(),
        1,
        "实得 {:?}",
        verification.inconsistencies
    );
    assert_eq!(
        verification.inconsistencies[0].kind,
        InconsistencyKind::DigestMismatch
    );
    assert_eq!(
        verification.inconsistencies[0].revision_id,
        second.revision_id()
    );
    // 原库不受影响：快照与生产库是两份独立对象。
    assert_eq!(store.detect_inconsistency().unwrap().len(), 0);
}

/// ADR-010：执行状态机受端口强制，终态改写被拒且稳定码可辨。
#[test]
fn execution_records_lock_after_terminal() {
    let (_dir, store) = open("execution");
    let accepted = execution(ExecutionStatus::Accepted);
    ExecutionRepository::insert(&store, &accepted).unwrap();
    // 同一身份重复登记必须被拒（§11.1 身份唯一）。
    match ExecutionRepository::insert(&store, &accepted) {
        Err(RepositoryError::AlreadyExists { asset, .. }) => {
            assert_eq!(asset, AssetKind::Execution)
        }
        other => panic!("重复执行身份必须 AlreadyExists，实得 {other:?}"),
    }
    assert_eq!(
        ExecutionRepository::get(&store, accepted.execution_id)
            .unwrap()
            .expect("执行记录必须可读回")
            .status,
        ExecutionStatus::Accepted
    );
    assert_eq!(
        ExecutionRepository::list_unfinished(&store, all_pages())
            .unwrap()
            .items
            .len(),
        1,
        "未进入终态的执行必须出现在待恢复清单"
    );

    // 合法路径：Accepted → PENDING → AUTHORIZED → RUNNING → SUCCEEDED。
    store
        .update_status(accepted.execution_id, ExecutionStatus::Pending, None, None)
        .unwrap();
    store
        .update_status(
            accepted.execution_id,
            ExecutionStatus::Authorized,
            None,
            None,
        )
        .unwrap();
    store
        .update_status(accepted.execution_id, ExecutionStatus::Running, None, None)
        .unwrap();
    store
        .update_status(
            accepted.execution_id,
            ExecutionStatus::Succeeded,
            None,
            Some(Timestamp::now_utc()),
        )
        .unwrap();
    let done = ExecutionRepository::get(&store, accepted.execution_id)
        .unwrap()
        .unwrap();
    assert_eq!(done.status, ExecutionStatus::Succeeded);
    assert!(done.completed_at.is_some(), "终态必须带完成时间");
    assert_eq!(
        ExecutionRepository::list_unfinished(&store, all_pages())
            .unwrap()
            .items
            .len(),
        0,
        "终态执行不得再出现在待恢复清单"
    );

    // 终态锁定：改写 → Conflict + EXECUTION_TERMINAL_LOCKED。
    let error = store
        .update_status(
            accepted.execution_id,
            ExecutionStatus::Failed,
            Some("E"),
            None,
        )
        .expect_err("终态不得被改写");
    match &error {
        RepositoryError::Conflict { kind, .. } => assert_eq!(*kind, ConflictKind::ExecutionState),
        other => panic!("终态改写必须表达为 Conflict(ExecutionState)，实得 {other:?}"),
    }
    assert_eq!(
        error.code(),
        modlattice_kernel::code::EXECUTION_TERMINAL_LOCKED
    );
    assert_eq!(error.category(), ErrorCategory::Conflict);

    // 非法跳迁（Accepted → RUNNING）同样被状态机挡下。
    let skip = execution(ExecutionStatus::Accepted);
    ExecutionRepository::insert(&store, &skip).unwrap();
    match store.update_status(skip.execution_id, ExecutionStatus::Running, None, None) {
        Err(RepositoryError::Conflict { .. }) => {}
        other => panic!("非法跳迁必须 Conflict，实得 {other:?}"),
    }
    // 缺 completed_at 的终态写入属完整性问题，不得静默补时间。
    let missing = execution(ExecutionStatus::Running);
    ExecutionRepository::insert(&store, &missing).unwrap();
    match store.update_status(missing.execution_id, ExecutionStatus::Succeeded, None, None) {
        Err(RepositoryError::IntegrityViolation { .. }) => {}
        other => panic!("无完成时间的终态必须 IntegrityViolation，实得 {other:?}"),
    }
}

/// 执行记录的检索面：幂等键、关联链、能力维度、输出摘要补齐。
#[test]
fn execution_records_are_queryable_by_key_correlation_and_capability() {
    let (_dir, store) = open("execution-query");
    let mut record = execution(ExecutionStatus::Accepted);
    let key = format!("idem-{}", record.execution_id.to_text());
    record.idempotency_key = Some(key.clone());
    ExecutionRepository::insert(&store, &record).unwrap();

    assert_eq!(
        ExecutionRepository::find_by_idempotency_key(&store, &key)
            .unwrap()
            .expect("幂等键必须可反查")
            .execution_id,
        record.execution_id
    );
    assert!(
        ExecutionRepository::find_by_idempotency_key(&store, "unused-key")
            .unwrap()
            .is_none()
    );

    let digest = modlattice_kernel::ContentDigest::of_bytes(b"fixture-output");
    store.attach_output(record.execution_id, digest).unwrap();
    assert_eq!(
        ExecutionRepository::get(&store, record.execution_id)
            .unwrap()
            .expect("记录必须还在")
            .output_digest,
        Some(digest),
        "补齐输出摘要不得改变状态（终态锁定只约束状态改写）"
    );

    // 同 correlation 的第二条执行：按关联可一并查出，按能力可枚举。
    let mut sibling = execution(ExecutionStatus::Accepted);
    sibling.correlation_id = record.correlation_id;
    ExecutionRepository::insert(&store, &sibling).unwrap();
    let by_correlation =
        ExecutionRepository::list_by_correlation(&store, record.correlation_id, all_pages())
            .unwrap();
    assert_eq!(by_correlation.items.len(), 2);
    let by_capability =
        ExecutionRepository::list_by_capability(&store, &record.capability_id, all_pages())
            .unwrap();
    assert_eq!(by_capability.items.len(), 2);
    let unrelated =
        ExecutionRepository::list_by_capability(&store, "never.registered", all_pages()).unwrap();
    assert!(
        unrelated.items.is_empty(),
        "不存在的能力必须返回空页而非报错"
    );
}

/// ADR-010 / IMPL-08 §10：证据登记可按摘要校验，且绑定关系可反查。
#[test]
fn evidence_registry_verifies_digest_and_links_subject() {
    let (_dir, store) = open("evidence");
    let (mut model, first) = seeded(&store);
    let second = revise(&mut model, &first, serde_json::json!({ "title": "留证" }));
    commit(&store, Some(first.revision_id()), &second);

    let record = execution(ExecutionStatus::Succeeded);
    ExecutionRepository::insert(&store, &record).unwrap();
    let evidence = evidence(record.execution_id, model.model_id(), second.revision_id());
    EvidenceRepository::register(&store, &evidence).unwrap();

    let read = EvidenceRepository::get(&store, &evidence.evidence_id)
        .unwrap()
        .expect("证据必须可读回");
    assert_eq!(read.execution_id, record.execution_id);
    assert_eq!(read.subject_revision_id, Some(second.revision_id()));
    assert_eq!(read.content_digest, evidence.content_digest);

    // 校验口径：同一段字节 → 真；被改过一个字节 → 假（不得抛错，判定本身就是结论）。
    let bytes = evidence_payload(record.execution_id, second.revision_id());
    assert!(EvidenceRepository::verify(&store, &evidence.evidence_id, &bytes).unwrap());
    let mut rotated = bytes.clone();
    rotated[0] ^= 0x01;
    assert!(!EvidenceRepository::verify(&store, &evidence.evidence_id, &rotated).unwrap());
    // 未登记的证据是前提错误，不得与「校验不通过」混为一谈。
    match EvidenceRepository::verify(&store, "ev:never-registered", &bytes) {
        Err(RepositoryError::NotFound { asset, .. }) => assert_eq!(asset, AssetKind::Evidence),
        other => panic!("校验未登记的证据必须 NotFound，实得 {other:?}"),
    }

    // 反查两条维度。
    assert_eq!(
        EvidenceRepository::list_for_execution(&store, record.execution_id)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        EvidenceRepository::list_for_model(&store, model.model_id(), all_pages())
            .unwrap()
            .items
            .len(),
        1
    );

    // 同身份重放幂等；换内容改写必须被拒。
    EvidenceRepository::register(&store, &evidence).unwrap();
    let mut tampered = evidence.clone();
    tampered.content_digest = modlattice_kernel::ContentDigest::of_bytes(b"other bytes");
    match EvidenceRepository::register(&store, &tampered) {
        Err(RepositoryError::AlreadyExists { .. }) => {}
        other => panic!("证据被改写必须 AlreadyExists，实得 {other:?}"),
    }
    assert_eq!(
        EvidenceRepository::get(&store, &evidence.evidence_id)
            .unwrap()
            .expect("证据仍在")
            .content_digest,
        evidence.content_digest,
        "改写尝试不得动过既有证据"
    );
}

/// 时间文本走端口同一口径（供迁移账本的 `applied_at` 列使用）。
fn stamp_text() -> String {
    Timestamp::now_utc().to_canonical_text()
}
