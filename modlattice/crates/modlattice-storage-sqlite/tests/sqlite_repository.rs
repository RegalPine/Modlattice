//! SQLite Adapter 集成验证：MLT-IMPL-06 §15 第 1–8 项（真实库，无 Mock）。
//!
//! 每个 `#[test]` 的文档注释都标出它对应 §15 的哪一条，便于逐条对账。
//! 断言一律落在**可观察事实**上（读回的对象、返回的错误类别与稳定码、巡检条目、
//! 受影响行数），不看日志、不做「没报错就算过」。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::sync::Barrier;

use modlattice_kernel::{ErrorCategory, ModelId, RevisionId};
use modlattice_model::ModelStatus;
use modlattice_repository::{
    AssetKind, BaselineRepository, ConflictKind, InconsistencyKind, ModelFilter, ModelRepository,
    ModelSort, PendingRevision, RepositoryError, RevisionState, SchemaRepository, TraceEdge,
    TraceKind, TraceRepository, ValidationResultRepository, VersionRepository,
};
use modlattice_storage_sqlite::SqliteStore;
use support::{
    TempDir, all_pages, baseline_of, commit, content, fresh_model, open, revise, schema, seeded,
    stamp, trace_edge, validation, version_of,
};

/// §15 第 1 项 + §5.2 唯一索引：创建、读取、按名称与类型检索。
///
/// 与 conformance 用例的分工：那边证明「端口承诺成立」，这里额外证明 SQLite 侧
/// 的检索面（`find` 的过滤组合与显式排序）真的走通了列，而不是返回空页蒙混。
#[test]
fn crud_round_trip_and_filtered_query() {
    let (_dir, store) = open("crud");
    let (model, first) = seeded(&store);

    let read = ModelRepository::get(&store, model.model_id())
        .unwrap()
        .expect("刚写入必须可读");
    assert_eq!(read.model.status(), ModelStatus::Draft);
    assert_eq!(read.row_version, 1);

    let by_name = store
        .find(
            &ModelFilter {
                name: Some(model.metadata().name().as_str().to_string()),
                ..Default::default()
            },
            ModelSort::NameAsc,
            all_pages(),
        )
        .unwrap();
    assert_eq!(by_name.items.len(), 1);
    assert_eq!(by_name.items[0].model_id, model.model_id());
    assert_eq!(by_name.items[0].revision_count, 1);
    assert_eq!(by_name.items[0].status, ModelStatus::Draft.as_str());

    // 过滤不命中时必须是空页，而不是错误。
    let miss = store
        .find(
            &ModelFilter {
                name: Some("不存在的名".to_string()),
                ..Default::default()
            },
            ModelSort::NameAsc,
            all_pages(),
        )
        .unwrap();
    assert!(miss.is_empty());

    // 重复身份写入必须撞唯一约束并被判为「资产已存在」。
    let dup = store.insert(&model, &first);
    match dup {
        Err(RepositoryError::AlreadyExists { asset, .. }) => assert_eq!(asset, AssetKind::Model),
        other => panic!("重复模型身份必须 AlreadyExists，实得 {other:?}"),
    }
}

/// §15 第 2 项：Revision 原子创建 —— 半程停住时不留可见修订。
#[test]
fn revision_creation_leaves_no_half_done_asset() {
    let (_dir, store) = open("atomic");
    let (mut model, first) = seeded(&store);
    let second = revise(&mut model, &first, serde_json::json!({ "title": "半程" }));
    let pending = PendingRevision {
        revision: second.clone(),
        expected_current: Some(first.revision_id()),
    };

    // 只 prepare：内容对象不得已经存在（内容落地是第 2 步的职责）。
    assert_eq!(store.prepare(&pending).unwrap(), RevisionState::Prepared);
    assert!(
        !store.content_dir().exists(&second.content_digest()),
        "prepare 阶段不得提前落地内容对象"
    );
    assert_eq!(
        store.revision_state(second.revision_id()).unwrap(),
        Some(RevisionState::Prepared)
    );
    assert_eq!(
        store.current_revision(model.model_id()).unwrap(),
        Some(first.revision_id())
    );

    // 顺序不可颠倒：未 prepare 的身份直接 write_content 必须报「前提未满足」。
    let ghost = revise(&mut model, &second, serde_json::json!({ "title": "越序" }));
    let skipped = PendingRevision {
        revision: ghost.clone(),
        expected_current: Some(second.revision_id()),
    };
    match store.write_content(&skipped) {
        Err(RepositoryError::NotFound { asset, .. }) => assert_eq!(asset, AssetKind::Revision),
        other => panic!("未 prepare 就写内容必须 NotFound，实得 {other:?}"),
    }

    store.write_content(&pending).unwrap();
    assert!(store.content_dir().exists(&second.content_digest()));
    let receipt = store.commit(&pending).unwrap();
    assert_eq!(receipt.current_revision, second.revision_id());
    assert_eq!(receipt.model_id, model.model_id());
    assert_eq!(
        store.current_revision(model.model_id()).unwrap(),
        Some(second.revision_id())
    );
    assert_eq!(store.detect_inconsistency().unwrap().len(), 0);
}

/// §15 第 3 项：Revision 不可变性 —— 同身份重放只回读，不产生第二行。
#[test]
fn committed_revision_cannot_be_rewritten() {
    let (_dir, store) = open("immutable");
    let (mut model, first) = seeded(&store);

    // 修订在领域侧创建即定形（无公开 setter），所以下列三步逐一封住可能的改写入口。
    // 同身份重复 prepare → 幂等返回既有状态，不更新 `model_revisions` 行。
    let replay = PendingRevision {
        revision: first.clone(),
        expected_current: None,
    };
    assert_eq!(store.prepare(&replay).unwrap(), RevisionState::Committed);
    // 已提交修订再走一次 write_content → 终态修订不接受第二次内容落地。
    match store.write_content(&replay) {
        Err(RepositoryError::Conflict { kind, actual, .. }) => {
            assert_eq!(kind, ConflictKind::RevisionPointer);
            assert_eq!(actual, Some(first.revision_id()));
        }
        other => panic!("已提交修订被再次写内容必须 Conflict(RevisionPointer)，实得 {other:?}"),
    }
    // 指针未动，历史仍只有一行。
    assert_eq!(
        store.current_revision(model.model_id()).unwrap(),
        Some(first.revision_id())
    );
    let history = ModelRepository::history(
        &store,
        model.model_id(),
        modlattice_repository::HistorySort::NumberAsc,
        all_pages(),
    )
    .unwrap();
    assert_eq!(history.items.len(), 1, "重放不得留下第二条修订行");
    assert_eq!(
        history.items[0].content_digest,
        first.content_digest().to_hex()
    );

    // 另一条修订正常追加后，指针前进；再用过期凭据 prepare 必须被 CAS 挡下。
    let rival = revise(&mut model, &first, serde_json::json!({ "title": "rival" }));
    commit(&store, Some(first.revision_id()), &rival);
    assert_eq!(
        store.current_revision(model.model_id()).unwrap(),
        Some(rival.revision_id())
    );
    let second = revise(&mut model, &rival, serde_json::json!({ "title": "again" }));
    let stale = PendingRevision {
        revision: second,
        expected_current: Some(first.revision_id()),
    };
    match store.prepare(&stale) {
        Err(RepositoryError::Conflict {
            kind,
            expected,
            actual,
            ..
        }) => {
            assert_eq!(kind, ConflictKind::RevisionPointer);
            assert_eq!(expected, Some(first.revision_id()));
            assert_eq!(actual, Some(rival.revision_id()));
        }
        other => panic!("指针已前进必须报 RevisionPointer 冲突，实得 {other:?}"),
    }
}

/// §15 第 4 项：Version 发布规则 —— 只允许发布已提交修订，同标签不重用。
#[test]
fn version_publish_rules_hold() {
    let (_dir, store) = open("version");
    let (mut model, first) = seeded(&store);

    // 未提交的修订不得被发布。
    let pending = revise(&mut model, &first, serde_json::json!({ "title": "草稿" }));
    let uncommitted = version_of(&pending, "2.0.0");
    match store.publish(&uncommitted) {
        Err(RepositoryError::NotFound { .. }) | Err(RepositoryError::IntegrityViolation { .. }) => {
        }
        other => panic!("发布未提交修订必须被拒，实得 {other:?}"),
    }
    assert!(
        !store
            .is_source_revision_published(pending.revision_id())
            .unwrap()
    );

    // 已提交修订可发布，且读回的对象三要素（身份 / 标签 / 源修订）逐一相符。
    commit(&store, Some(first.revision_id()), &pending);
    let published = version_of(&pending, "2.0.0");
    store.publish(&published).unwrap();
    let read = VersionRepository::get(&store, published.version_id())
        .unwrap()
        .expect("已发布版本必须可读回");
    assert_eq!(read.label().as_str(), "2.0.0");
    assert_eq!(read.source_revision_id(), pending.revision_id());
    assert_eq!(read.content_digest(), pending.content_digest());
    assert!(
        store
            .is_source_revision_published(pending.revision_id())
            .unwrap()
    );
    assert!(
        !store
            .is_source_revision_published(first.revision_id())
            .unwrap()
    );

    // 同标签二次发布（不同版本身份）必须被唯一索引挡下并判为标签冲突。
    let other = version_of(&pending, "2.0.0");
    match store.publish(&other) {
        Err(RepositoryError::Conflict { kind, .. }) => assert_eq!(kind, ConflictKind::VersionLabel),
        result => panic!("同标签重复发布必须 Conflict(VersionLabel)，实得 {result:?}"),
    }

    // find_by_label 与 list 一致。
    let by_label = store
        .find_by_label(model.model_id(), "2.0.0")
        .unwrap()
        .expect("标签必须可查");
    assert_eq!(by_label.version_id(), published.version_id());
    let listed = VersionRepository::list(&store, model.model_id(), all_pages()).unwrap();
    assert_eq!(listed.items.len(), 1);
}

/// §15 第 5 项：Baseline 完整性 —— 成员按确定修订冻结，集合不可静默改。
#[test]
fn baseline_freezes_member_revisions() {
    let (_dir, store) = open("baseline");
    // 基线成员按模型冻结：同一模型在一次基线里只能占一个状态（IMPL-04 领域不变量），
    // 因此这里用两个模型各出一条修订。
    let (model, first) = seeded(&store);
    let (_, second) = seeded(&store);

    let baseline = baseline_of(&[first.clone(), second.clone()]);
    store.create(&baseline).unwrap();

    let read = BaselineRepository::get(&store, baseline.baseline_id())
        .unwrap()
        .expect("基线必须可读回");
    assert_eq!(read.members().len(), 2);
    // 成员引用的是确定修订身份 + 摘要，而不是版本号文本。
    let ids: Vec<RevisionId> = read.members().iter().map(|m| m.revision_id()).collect();
    assert!(ids.contains(&first.revision_id()) && ids.contains(&second.revision_id()));
    assert_eq!(read.digest(), baseline.digest());
    let members = store.members(baseline.baseline_id()).unwrap();
    assert_eq!(members.len(), 2);
    assert_eq!(
        members
            .iter()
            .map(|m| m.content_digest())
            .collect::<Vec<_>>(),
        read.members()
            .iter()
            .map(|m| m.content_digest())
            .collect::<Vec<_>>()
    );

    // 反查：包含某模型的基线清单可枚举，且不重复。
    let containing = store.baselines_containing(model.model_id()).unwrap();
    assert_eq!(containing, vec![baseline.baseline_id()]);
    let listed = BaselineRepository::list(&store, all_pages()).unwrap();
    assert_eq!(listed.items.len(), 1);
    assert_eq!(listed.items[0].member_count, 2);

    // 同一基线身份重复创建：不得静默改成员集合。
    match store.create(&baseline) {
        Err(RepositoryError::AlreadyExists { .. }) => {}
        other => panic!("重复基线身份必须 AlreadyExists，实得 {other:?}"),
    }
    assert_eq!(store.members(baseline.baseline_id()).unwrap().len(), 2);
}

/// §15 第 6 项：并发更新冲突 —— 6 线程同预期，1 成功 5 冲突（POC-03 场景复刻）。
///
/// 冲突识别率必须是 100%：任何一条线程拿到 `Ok` 而指针又不是它提交的修订，
/// 就说明 CAS 语句写错了（`IS` 误成 `=`，或没带 `WHERE current_revision`）。
#[test]
fn stale_writer_loses_under_contention() {
    let dir = TempDir::new("contend");
    let store = Arc::new(SqliteStore::open(dir.path()).unwrap());
    let (model, first) = {
        use modlattice_repository::ModelRepository;
        let (m, f) = fresh_model();
        store.insert(&m, &f).unwrap();
        (m, f)
    };

    const WRITERS: usize = 6;
    let barrier = Arc::new(Barrier::new(WRITERS));
    let mut threads = Vec::new();
    for index in 0..WRITERS {
        let store = Arc::clone(&store);
        let barrier = Arc::clone(&barrier);
        // 每个线程拿同一份「模型 + 当前修订」快照，因此预期指针完全相同。
        let base = model.clone();
        let previous = first.clone();
        threads.push(std::thread::spawn(move || {
            let revision = {
                let mut m = base;
                let audit = stamp();
                let content = content(serde_json::json!({ "winner": index }));
                m.replace_content(content, audit).unwrap();
                m.revise(Some(&previous), "并发抢占", audit).unwrap()
            };
            let expected = revision
                .base_revision()
                .expect("并发抢占的修订必然声明了前驱作为预期指针");
            let pending = PendingRevision {
                revision,
                expected_current: Some(expected),
            };
            // 栅栏对齐到同一瞬间，把窗口压到最小（真并发不靠 sleep 制造）。
            barrier.wait();
            store.prepare(&pending)?;
            store.write_content(&pending)?;
            store.commit(&pending)
        }));
    }
    let mut succeeded = 0usize;
    let mut conflicts = 0usize;
    let mut winner = None::<RevisionId>;
    for thread in threads {
        match thread.join().expect("工作线程不得 panic") {
            Ok(receipt) => {
                succeeded += 1;
                assert_eq!(receipt.current_revision, receipt.revision_id);
                winner = Some(receipt.revision_id);
            }
            Err(RepositoryError::Conflict { kind, .. }) => {
                // 六路同时准备：要么被基线 CAS 挡下（指针已前进），
                // 要么被「同模型同序号」唯一约束挡下。两者都是冲突识别，不得静默通过。
                assert!(
                    matches!(
                        kind,
                        ConflictKind::RevisionPointer | ConflictKind::RevisionNumber
                    ),
                    "抢占失败的成因只能是修订指针或修订序号，实得 {kind:?}"
                );
                conflicts += 1;
            }
            Err(other) => panic!("并发场景只允许成功或指针冲突，实得 {other:?}"),
        }
    }
    assert_eq!(succeeded, 1, "六路抢占只能有一人提交成功");
    assert_eq!(conflicts, 5, "其余五路必须全部被判为冲突（识别率 100%）");
    assert_eq!(
        store.current_revision(model.model_id()).unwrap(),
        winner,
        "指针必须恰好停在胜者的修订上"
    );
    assert_eq!(
        store
            .history(
                model.model_id(),
                modlattice_repository::HistorySort::NumberDesc,
                all_pages()
            )
            .unwrap()
            .items
            .iter()
            .filter(|meta| meta.revision_number == 2 && meta.state == RevisionState::Committed)
            .count(),
        1,
        "只允许一条第 2 号修订胜出"
    );
    // 败者不得留下 PREPARED 残留：要么在 prepare 阶段就被挡下（行未写），
    // 要么在 commit 阶段 CAS 失败并被置 FAILED（ADR-004 §3）。
    assert_eq!(
        store
            .history(
                model.model_id(),
                modlattice_repository::HistorySort::NumberDesc,
                all_pages()
            )
            .unwrap()
            .items
            .iter()
            .filter(|meta| meta.revision_number == 2 && meta.state == RevisionState::Prepared)
            .count(),
        0,
        "并发失败方不得停留在 PREPARED（否则 recover 会误捞）"
    );
    assert_eq!(store.detect_inconsistency().unwrap().len(), 0);
    drop(store);
}

/// §15 第 7 项 + §15 第 11 项：内容摘要校验与坏内容识别。
///
/// 直接改写内容寻址目录里的对象字节（模拟静默腐化），端口侧必须：
/// 巡检报 `DigestMismatch`、读回路径拒绝、恢复不误判成功。
#[test]
fn tampered_content_is_detected_not_silently_accepted() {
    let (_dir, store) = open("tamper");
    let (mut model, first) = seeded(&store);
    let second = revise(
        &mut model,
        &first,
        serde_json::json!({ "title": "会被改坏" }),
    );
    commit(&store, Some(first.revision_id()), &second);
    assert_eq!(store.detect_inconsistency().unwrap().len(), 0);

    let path = store.content_dir().path_for(&second.content_digest());
    std::fs::write(&path, b"silently corrupted").unwrap();

    let found = store.detect_inconsistency().unwrap();
    assert_eq!(found.len(), 1, "一处坏内容必须恰好报一条，实得 {found:?}");
    assert_eq!(found[0].kind, InconsistencyKind::DigestMismatch);
    assert_eq!(found[0].revision_id, second.revision_id());
    assert_eq!(found[0].model_id, model.model_id());
    // 读回路径同样拒绝：不能让坏字节顺着 `load_committed` 流到上层。
    assert!(store.load_committed(model.model_id()).is_err());
    // 恢复不得把它当成「可幂等续提交」而误报成功。
    let report = store.recover().unwrap();
    assert_eq!(report.committed, 0, "无待恢复修订时不得声称提交了任何内容");
}

/// §15 第 8 项：事务回滚 —— 基线成员校验失败时整条写入不留痕迹。
#[test]
fn failed_transaction_rolls_back_completely() {
    let (_dir, store) = open("rollback");
    let (mut model, first) = seeded(&store);
    let second = revise(
        &mut model,
        &first,
        serde_json::json!({ "title": "回滚陪跑" }),
    );
    commit(&store, Some(first.revision_id()), &second);

    // 造一个「成员指向不存在的模型身份」的基线：领域侧允许（只校验自引用），
    // 端口侧必须逐成员验库并在失败时整体回滚。
    let ghost = ModelId::new(modlattice_kernel::EntityId::now_v7());
    let member = modlattice_model::BaselineMember::at_revision(
        ghost,
        second.revision_id(),
        second.content_digest(),
    )
    .expect("成员字段自洽，构造必然成立");
    let broken = modlattice_model::ModelBaseline::create(
        model.metadata().name().clone(),
        Some("成员指向不存在的模型"),
        vec![member],
        stamp(),
    )
    .unwrap();
    let before = BaselineRepository::list(&store, all_pages())
        .unwrap()
        .items
        .len();
    let error = store.create(&broken).expect_err("成员模型不存在必须被拒");
    // 引用不存在的资产 = NotFound（与「权限不足」不同语义，IMPL-05 §8）。
    assert_eq!(error.category(), ErrorCategory::NotFound);
    assert_eq!(
        BaselineRepository::list(&store, all_pages())
            .unwrap()
            .items
            .len(),
        before,
        "回滚后基线头行不得残留"
    );
    assert_eq!(
        BaselineRepository::get(&store, broken.baseline_id()).unwrap(),
        None
    );
    // 头行回滚了，成员行同样不得留下（同事务）。
    assert!(
        store.members(broken.baseline_id()).is_err()
            || store.members(broken.baseline_id()).unwrap().is_empty()
    );

    // 同一 store 仍可正常写入：回滚没有把连接留在事务里。
    let good = baseline_of(std::slice::from_ref(&second));
    store.create(&good).unwrap();
    assert_eq!(
        BaselineRepository::get(&store, good.baseline_id())
            .unwrap()
            .unwrap()
            .members()
            .len(),
        1
    );
}

/// PRAGMA 基线（ADR-004 §6）：WAL + NORMAL + 显式 busy_timeout 实测生效。
#[test]
fn pragma_baseline_is_applied_and_reported() {
    let (_dir, store) = open("pragma");
    let measured = store.pragmas().unwrap();
    assert_eq!(measured.journal_mode, Some("WAL"));
    assert_eq!(
        measured.busy_timeout_ms,
        Some(store.baseline().busy_timeout_ms)
    );
    assert!(
        store.integrity_check().unwrap().eq_ignore_ascii_case("ok"),
        "新建库的 integrity_check 必须是 ok"
    );
    // 基线声明与实测必须同源，否则「要求什么」与「拿到什么」无法对账。
    assert_eq!(
        measured.synchronous,
        Some(store.baseline().synchronous.pragma_value())
    );
}

/// Schema 端口（IMPL-06 §5 的 `schemas` 表）：草稿可改、已发布不可静默覆盖。
#[test]
fn schema_repository_guards_published_versions() {
    let (_dir, store) = open("schema");
    let definition = schema("probe.type", "1.0.0");
    let schema_id = definition.schema_id();
    store.save(&definition).unwrap();
    assert_eq!(
        store
            .status_of(schema_id, "1.0.0")
            .unwrap()
            .map(|s| s.as_str()),
        Some("DRAFT")
    );

    // 草稿态可原地覆盖（同身份同版本仍是「尚未定形」的资产）。
    let mut revised = definition.clone();
    revised
        .begin_validation()
        .and_then(|()| revised.back_to_draft())
        .unwrap();
    store.save(&revised).unwrap();

    // 发布后同键改写不同内容必须被拒（DRAFT 内容不同于已发布的 PUBLISHED）。
    let mut published = revised.clone();
    published.begin_validation().unwrap();
    published.publish(true).unwrap();
    store.save(&published).unwrap();
    assert_eq!(
        store
            .status_of(schema_id, "1.0.0")
            .unwrap()
            .map(|s| s.as_str()),
        Some("PUBLISHED")
    );
    let mut mutand = published.clone();
    // 绕过生命周期直接换结构：模拟「同一个已发布键带另一套内容进来」的覆写企图。
    mutand.json_schema = serde_json::json!({ "type": "array" });
    match store.save(&mutand) {
        Err(RepositoryError::Conflict { kind, .. }) => {
            assert_eq!(kind, ConflictKind::SchemaPublished)
        }
        other => panic!("已发布 Schema 被改写必须 Conflict(SchemaPublished)，实得 {other:?}"),
    }
    // 同摘要重复登记幂等。
    store.save(&published).unwrap();

    // 版本列表升序可枚举，Resolver 的「不得自动选最新」才有可核对的依据。
    let mut v2 = published.revise("1.1.0", published.clone()).unwrap();
    v2.begin_validation().unwrap();
    v2.publish(true).unwrap();
    store.save(&v2).unwrap();
    assert_eq!(
        store.versions(schema_id).unwrap(),
        vec!["1.0.0".to_string(), "1.1.0".to_string()]
    );
    assert_eq!(
        SchemaRepository::get(&store, schema_id, "1.0.0")
            .unwrap()
            .map(|d| d.version().to_string()),
        Some("1.0.0".to_string())
    );
    // 指定不存在的版本 → None（不得回退到最新版本，IMPL-05 §6.2）。
    assert_eq!(
        SchemaRepository::get(&store, schema_id, "9.9.9").unwrap(),
        None
    );
    let by_type = store.find_by_model_type("probe.type", all_pages()).unwrap();
    assert_eq!(by_type.items.len(), 2);
}

/// 验证结果端口：证据不可改写，且必须绑定到具体修订。
#[test]
fn validation_results_are_revision_bound_and_immutable() {
    let (_dir, store) = open("validation");
    let (mut model, first) = seeded(&store);
    let result = validation(
        model.model_id(),
        first.revision_id(),
        first.schema_reference(),
    );
    store.record(&result).unwrap();

    let read = ValidationResultRepository::get(&store, result.validation_id)
        .unwrap()
        .expect("验证结果必须可读回");
    assert_eq!(read.revision_id, first.revision_id());
    assert_eq!(read.model_id, model.model_id());
    assert_eq!(read.status, result.status);
    assert_eq!(
        store
            .latest_for_revision(model.model_id(), first.revision_id())
            .unwrap()
            .map(|r| r.validation_id),
        Some(result.validation_id)
    );
    let listed = store
        .list_for_revision(first.revision_id(), all_pages())
        .unwrap();
    assert_eq!(listed.items.len(), 1);
    assert_eq!(listed.items[0].status, result.status.as_str());
    let counted = store.count_by_status(model.model_id()).unwrap();
    assert_eq!(
        counted
            .iter()
            .map(|(status, n)| (status.as_str(), *n))
            .collect::<Vec<_>>(),
        vec![(result.status.as_str(), 1)]
    );

    // 第二次追加：最新一条按完成时间取，但同修订的历史仍在。
    let second = revise(&mut model, &first, serde_json::json!({ "title": "再验证" }));
    commit(&store, Some(first.revision_id()), &second);
    let later = validation(
        model.model_id(),
        second.revision_id(),
        second.schema_reference(),
    );
    store.record(&later).unwrap();
    assert_eq!(
        store
            .latest_for_revision(model.model_id(), second.revision_id())
            .unwrap()
            .map(|r| r.validation_id),
        Some(later.validation_id)
    );
    assert_eq!(
        store
            .count_by_status(model.model_id())
            .unwrap()
            .iter()
            .map(|(_, n)| n)
            .sum::<u64>(),
        2
    );

    // 同一验证身份声称覆盖另一个修订 → 证据不可改写。
    let mut tampered = result.clone();
    tampered.revision_id =
        modlattice_kernel::RevisionId::new(modlattice_kernel::EntityId::now_v7());
    match store.record(&tampered) {
        Err(RepositoryError::AlreadyExists { .. }) => {}
        other => panic!("验证证据被改写必须 AlreadyExists，实得 {other:?}"),
    }
    // 同内容重放幂等。
    store.record(&result).unwrap();
}

/// 追溯端口：边表旁证、幂等重放、二跳链路稳定可复现。
#[test]
fn trace_edges_are_idempotent_and_order_stable() {
    let (_dir, store) = open("trace");
    let (model, _) = seeded(&store);
    let requirement = modlattice_kernel::RequirementId::new(modlattice_kernel::EntityId::now_v7());
    let artifact = modlattice_kernel::EntityId::now_v7();

    let req_edge = trace_edge(
        &requirement.to_text(),
        model.model_id().as_entity_id(),
        TraceKind::DerivedFrom,
    );
    store.link(&req_edge).unwrap();
    // 幂等重放：同三元组第二次登记不报错、也不产生重复行。
    store.link(&req_edge).unwrap();
    assert_eq!(
        store
            .edges_from(
                &requirement.to_text(),
                Some(TraceKind::DerivedFrom),
                all_pages()
            )
            .unwrap()
            .items
            .len(),
        1
    );

    let artifact_edge = trace_edge(
        model.model_id().as_entity_id().to_text().as_str(),
        artifact,
        TraceKind::GeneratedBy,
    );
    store.link(&artifact_edge).unwrap();
    let chain = store.trace_from_requirement(requirement).unwrap();
    assert_eq!(chain.models, vec![model.model_id().to_text()]);
    assert_eq!(chain.artifacts, vec![artifact.to_text()]);
    // 同输入两次查询必须给出同一输出（可复现性）。
    assert_eq!(chain, store.trace_from_requirement(requirement).unwrap());

    assert_eq!(
        store
            .edges_to(model.model_id().to_text().as_str(), None, all_pages())
            .unwrap()
            .items
            .len(),
        1
    );
    assert_eq!(store.unlink(&artifact_edge).unwrap(), 1);
    assert_eq!(
        store
            .trace_from_requirement(requirement)
            .unwrap()
            .artifacts
            .len(),
        0
    );
    // 删不存在的边属前提错误，不得静默返回 0。
    match store.unlink(&artifact_edge) {
        Err(RepositoryError::NotFound { asset, .. }) => assert_eq!(asset, AssetKind::Trace),
        other => panic!("删除不存在的边必须 NotFound，实得 {other:?}"),
    }
    // 端点格式非法必须在写入前挡下。
    let bogus = TraceEdge {
        from_id: "not an identity".to_string(),
        to_id: model.model_id().to_text(),
        kind: TraceKind::RefinedFrom,
        created_at: modlattice_kernel::Timestamp::now_utc(),
        relationship_id: modlattice_kernel::EntityId::now_v7().to_text(),
        status: modlattice_repository::TraceRelationshipStatus::Active,
        origin: modlattice_repository::TraceOrigin::SystemGenerated,
        execution_id: None,
        version_ref: None,
    };
    assert!(store.link(&bogus).is_err());
}
