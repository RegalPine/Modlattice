//! Repository 端口一致性用例库（MLT-IMPL-06 §15 第 12 项）。
//!
//! ## 为什么放在 Port 侧而不是 Adapter 侧
//!
//! §15 第 12 项要求「Repository 接口一致性」：任何实现 `ModelRepository` 的对象都必须
//! 兑现端口文档承诺的语义，而不是「SQLite 版恰好如此、换一版就变」。用例写在 Port crate
//! 里、由 Adapter 的测试以 `#[path]` 方式挂载复用，可保证**同一套断言**跑在每个实现上。
//!
//! ## 本文件不是测试
//!
//! 这里没有 `#[test]`：`modlattice-repository` 不能依赖任何 Adapter（禁令 6），因此
//! 它自己无法运行这些用例。作为本 crate 的 test target 编译时它产生 0 个测试项，
//! 属预期空跑。真正的执行证据在
//! `crates/modlattice-storage-sqlite/tests/conformance.rs`。
//!
//! ## 覆盖边界（不含 Mock 替代）
//!
//! 只有 §15 第 9/10/11 项（Migration、进程重启恢复、损坏内容识别）无法经端口表达——
//! 它们要触碰文件与连接本身，因此留在 `sqlite_repository.rs` 里用真实 SQLite 断言。
//! 本文件刻意不使用任何 Mock：端口语义只能由真实持久化证明（§15 末段）。

// 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::{ActorId, EntityId, Timestamp};
use modlattice_model::{
    AuditStamp, Model, ModelContent, ModelIdentity, ModelName, ModelRevision, ModelTypeKey,
    SchemaReference, SchemaVersion,
};
use modlattice_repository::{
    ConflictKind, ModelRepository, ModelUpdate, Page, PendingRevision, RepositoryError,
    RevisionState,
};

/// 造一个可编辑模型及其首条修订。
///
/// 每次调用返回全新的 `ModelId`（UUIDv7 本身已唯一），因此多个用例可共享同一个
/// store 而互不干扰。
pub fn fresh_model() -> (Model, ModelRevision) {
    let stamp = AuditStamp::new(ActorId::new(EntityId::now_v7()), Timestamp::now_utc());
    let reference = SchemaReference::new(
        modlattice_kernel::SchemaId::new(EntityId::now_v7()),
        SchemaVersion::new("1.0.0").expect("固定字面量版本必然合法"),
    );
    let content = ModelContent::new(reference, serde_json::json!({ "title": "conformance" }))
        .expect("内容契约必然合法");
    let model = Model::establish(
        ModelIdentity::from_model_id(modlattice_kernel::ModelId::new(EntityId::now_v7())),
        ModelName::new("conformance-probe").expect("名称字面量必然合法"),
        ModelTypeKey::new("probe.type").expect("类型键字面量必然合法"),
        content,
        stamp,
    )
    .expect("新建模型必然满足不变量");
    let first = model
        .revise(None, "首次修订", stamp)
        .expect("首条修订必然可建立");
    (model, first)
}

/// 在当前内容上追加一条修订（内容随序号变化，摘要才会不同）。
pub fn next_revision(
    model: &mut Model,
    previous: &ModelRevision,
    payload: serde_json::Value,
) -> ModelRevision {
    let stamp = AuditStamp::new(ActorId::new(EntityId::now_v7()), Timestamp::now_utc());
    let reference = previous.schema_reference().clone();
    let content = ModelContent::new(reference, payload).expect("内容契约必然合法");
    model
        .replace_content(content, stamp)
        .expect("可编辑模型换内容必然成功");
    model
        .revise(Some(previous), "追加修订", stamp)
        .expect("前驱属于本模型，追加必然成功")
}

/// 走完两阶段写入协议（prepare → write_content → commit）。
pub fn commit_all(
    repo: &dyn ModelRepository,
    expected_current: Option<modlattice_kernel::RevisionId>,
    revision: &ModelRevision,
) -> Result<(), RepositoryError> {
    let pending = PendingRevision {
        revision: revision.clone(),
        expected_current,
    };
    repo.prepare(&pending)?;
    repo.write_content(&pending)?;
    repo.commit(&pending)?;
    Ok(())
}

/// §15 第 1 项：Model 创建和读取。
///
/// 断言的不只是「能读回来」，而是**读回来的是同一个领域对象**：身份、名称、类型键、
/// 内容、当前指针、row_version 逐项一致。
pub fn case_create_and_read(repo: &dyn ModelRepository) {
    let (model, first) = fresh_model();
    let record = repo.insert(&model, &first).expect("首次创建必然成功");
    assert_eq!(record.model.model_id(), model.model_id());
    assert_eq!(record.current_revision, Some(first.revision_id()));
    assert_eq!(record.row_version, 1);

    let read = repo
        .get(model.model_id())
        .expect("读取不应失败")
        .expect("刚创建的模型必须可见");
    assert_eq!(read.model.model_id(), model.model_id());
    assert_eq!(read.model.metadata().name(), model.metadata().name());
    assert_eq!(read.model.content(), model.content());
    assert_eq!(
        repo.current_revision(model.model_id()).unwrap(),
        Some(first.revision_id())
    );
    assert_eq!(
        repo.revision_state(first.revision_id()).unwrap(),
        Some(RevisionState::Committed)
    );
    let loaded = repo
        .load_committed(model.model_id())
        .expect("读取已提交修订不应失败")
        .expect("已提交修订必须可装载");
    assert_eq!(loaded.revision_id(), first.revision_id());
    assert_eq!(loaded.content_digest(), first.content_digest());

    // 不存在的身份必须是 `None`，不是错误——端口把「查无此物」与「存储故障」分得很清。
    let ghost = modlattice_kernel::ModelId::new(EntityId::now_v7());
    assert_eq!(repo.get(ghost).unwrap(), None);
    assert_eq!(repo.current_revision(ghost).unwrap(), None);
}

/// §15 第 2 项：Revision 原子创建（一次 commit 之后指针、修订行、内容三者同时可见）。
///
/// 「原子」的可判定形式：任何时刻读取都看不到「指针已前进但修订还是 PREPARED」或
/// 「修订已 COMMITTED 但指针未动」这两种半完成态。
pub fn case_revision_creation_is_atomic(repo: &dyn ModelRepository) {
    let (mut model, first) = fresh_model();
    repo.insert(&model, &first).expect("insert 必然成功");

    let second = next_revision(&mut model, &first, serde_json::json!({ "title": "v2" }));
    // 只 prepare 不 commit：指针与可见性一律不动。
    let pending = PendingRevision {
        revision: second.clone(),
        expected_current: Some(first.revision_id()),
    };
    assert_eq!(repo.prepare(&pending).unwrap(), RevisionState::Prepared);
    assert_eq!(
        repo.current_revision(model.model_id()).unwrap(),
        Some(first.revision_id())
    );
    assert_eq!(
        repo.revision_state(second.revision_id()).unwrap(),
        Some(RevisionState::Prepared)
    );
    assert!(
        repo.load_committed(model.model_id())
            .unwrap()
            .map(|r| r.revision_id())
            == Some(first.revision_id()),
        "PREPARED 修订不得被当作已提交结果读出"
    );
    // 内容未落地前，已提交指针读不出坏资产。
    repo.write_content(&pending).expect("内容落地必然成功");
    repo.commit(&pending).expect("提交必然成功");

    // 提交后三处一致。
    assert_eq!(
        repo.current_revision(model.model_id()).unwrap(),
        Some(second.revision_id())
    );
    assert_eq!(
        repo.revision_state(second.revision_id()).unwrap(),
        Some(RevisionState::Committed)
    );
    let history = repo
        .history(
            model.model_id(),
            modlattice_repository::HistorySort::NumberDesc,
            Page::first(),
        )
        .expect("历史查询不应失败");
    assert_eq!(history.items.len(), 2);
    assert_eq!(history.items[0].revision_number, 2);
    assert_eq!(history.items[0].state, RevisionState::Committed);
    // 胜者（第 2 号）的基线必须是前驱；首号修订无前驱，`base_revision` 为 `None`。
    assert_eq!(history.items[0].base_revision, Some(first.revision_id()));
    assert_eq!(history.items[1].base_revision, None);
    assert_eq!(
        repo.detect_inconsistency().expect("巡检不应失败").len(),
        0,
        "健康库不得报不一致"
    );
}

/// §15 第 3 项：Revision 不可变性。
///
/// 已提交修订不接受第二次写入：`prepare` 同身份是幂等读回，而不是改写窗口；
/// 而试图把同一 `revision_id` 作为「新内容」再次提交必须被拒。
pub fn case_committed_revision_is_immutable(repo: &dyn ModelRepository) {
    let (model, first) = fresh_model();
    repo.insert(&model, &first).expect("insert 必然成功");

    // 同身份重复 prepare：幂等返回既有状态，不产生第二行、也不给改写机会。
    let again = PendingRevision {
        revision: first.clone(),
        expected_current: None,
    };
    assert_eq!(repo.prepare(&again).unwrap(), RevisionState::Committed);
    // 已提交修订再次 commit 且指针仍指向它 → 幂等成功，但事件不得重复产生。
    let events_before = repo.outbox(false, Page::first()).unwrap().items.len();
    repo.commit(&again).expect("同事实的重复提交应幂等成功");
    let events_after = repo.outbox(false, Page::first()).unwrap().items.len();
    assert_eq!(
        events_before, events_after,
        "幂等重放不得追加第二条 Outbox 事件"
    );

    // 读回的修订摘要与库里登记的必须一致（改内容只会得到不同的 revision_id，不会覆盖原修订）。
    let loaded = repo
        .load_revision(first.revision_id())
        .expect("读取修订不应失败")
        .expect("已提交修订必须还在");
    assert_eq!(loaded.content_digest(), first.content_digest());
    assert_eq!(loaded.content(), first.content());
}

/// §15 第 6 项：并发更新冲突（CAS 凭据过期即被拒）。
///
/// 单线程即可判定 CAS 语义；真实多线程抢占见 Adapter 侧 `stale_writer_loses_under_contention`。
pub fn case_stale_expected_current_is_rejected(repo: &dyn ModelRepository) {
    let (mut model, first) = fresh_model();
    repo.insert(&model, &first).expect("insert 必然成功");
    let second = next_revision(&mut model, &first, serde_json::json!({ "title": "v2" }));
    commit_all(repo, Some(first.revision_id()), &second).expect("第一次追加修订必然成功");

    // 仍按「当前是 first」去提交第三条 → 指针已变，必须 Conflict 而不是静默覆盖。
    let third = next_revision(&mut model, &second, serde_json::json!({ "title": "v3" }));
    let stale = PendingRevision {
        revision: third.clone(),
        expected_current: Some(first.revision_id()),
    };
    let error = repo.prepare(&stale).expect_err("过期凭据不得被接受");
    match &error {
        RepositoryError::Conflict {
            kind,
            expected,
            actual,
            ..
        } => {
            assert_eq!(*kind, ConflictKind::RevisionPointer);
            assert_eq!(*expected, Some(first.revision_id()));
            assert_eq!(*actual, Some(second.revision_id()));
        }
        other => panic!("并发冲突必须表达为 Conflict，实得 {other:?}"),
    }
    assert_eq!(error.category(), modlattice_kernel::ErrorCategory::Conflict);
    // 被拒之后指针不动，第三条也不该留下一行可用修订。
    assert_eq!(
        repo.current_revision(model.model_id()).unwrap(),
        Some(second.revision_id())
    );
    assert_eq!(repo.revision_state(third.revision_id()).unwrap(), None);
}

/// §15 第 7 项：内容摘要校验（健康库读回即复检，坏字节在读路径暴露）。
pub fn case_digest_is_verified_on_read(repo: &dyn ModelRepository) {
    let (mut model, first) = fresh_model();
    repo.insert(&model, &first).expect("insert 必然成功");
    let second = next_revision(&mut model, &first, serde_json::json!({ "title": "digest" }));
    commit_all(repo, Some(first.revision_id()), &second).expect("提交必然成功");
    // 领域侧摘要与端口侧登记摘要必须同源。
    let loaded = repo
        .load_committed(model.model_id())
        .expect("读取不应失败")
        .expect("已提交修订必须可装载");
    assert_eq!(
        loaded.content_digest(),
        modlattice_kernel::ContentDigest::of_canonical(
            &modlattice_repository::canonical_content_text(loaded.content())
                .expect("规范化文本必然可产出")
        ),
        "摘要必须由规范化内容算出，否则跨实现无法比对"
    );
    assert_eq!(repo.detect_inconsistency().expect("巡检不应失败").len(), 0);
}

/// ADR-005：每次真实提交恰好产生一条 Outbox 事件，投递标记可复核。
pub fn case_outbox_one_event_per_commit(repo: &dyn ModelRepository) {
    let (mut model, first) = fresh_model();
    repo.insert(&model, &first).expect("insert 必然成功");
    let second = next_revision(&mut model, &first, serde_json::json!({ "title": "outbox" }));
    commit_all(repo, Some(first.revision_id()), &second).expect("提交必然成功");

    let pending = repo
        .outbox(true, Page::first())
        .expect("Outbox 查询不应失败");
    assert!(
        pending.items.iter().all(|entry| !entry.delivered),
        "only_pending=true 不得返回已投递事件"
    );
    let committed = pending
        .items
        .iter()
        .find(|entry| entry.revision_id == second.revision_id())
        .expect("提交必须留下事件");
    assert_eq!(committed.model_id, model.model_id());

    // 标记投递：第二次标记影响 0 行（幂等，不重复投递同一事实）。
    assert_eq!(repo.mark_delivered(committed.event_id).unwrap(), 1);
    assert_eq!(repo.mark_delivered(committed.event_id).unwrap(), 0);
    let remaining = repo
        .outbox(true, Page::first())
        .expect("Outbox 查询不应失败");
    assert!(
        remaining
            .items
            .iter()
            .all(|entry| entry.event_id != committed.event_id),
        "已投递事件必须从待投递清单消失"
    );
}

/// §10：元数据更新走 row_version 乐观锁，过期凭据被拒且不改动数据。
pub fn case_metadata_update_requires_row_version(repo: &dyn ModelRepository) {
    let (mut model, first) = fresh_model();
    let record = repo.insert(&model, &first).expect("insert 必然成功");
    let stamp = AuditStamp::new(ActorId::new(EntityId::now_v7()), Timestamp::now_utc());
    model
        .edit_documentation(Some("端口一致性用例".to_string()), None, stamp)
        .expect("文档编辑必然可执行");

    // 故意给错的行版本。
    let wrong = ModelUpdate {
        model_id: model.model_id(),
        expected_row_version: Some(record.row_version + 7),
        model: model.clone(),
    };
    let error = repo
        .update_metadata(&wrong)
        .expect_err("过期行版本不得被接受");
    match error {
        RepositoryError::Conflict { kind, .. } => assert_eq!(kind, ConflictKind::RowVersion),
        other => panic!("行版本冲突必须表达为 Conflict(RowVersion)，实得 {other:?}"),
    }
    let untouched = repo
        .get(model.model_id())
        .expect("读取不应失败")
        .expect("模型必须还在");
    assert_eq!(
        untouched.row_version, record.row_version,
        "被拒的更新不得推进 row_version"
    );

    let right = ModelUpdate {
        model_id: model.model_id(),
        expected_row_version: Some(record.row_version),
        model: model.clone(),
    };
    let updated = repo.update_metadata(&right).expect("正确凭据必须可更新");
    assert_eq!(updated.row_version, record.row_version + 1);
    assert_eq!(
        updated.model.metadata().description(),
        Some("端口一致性用例")
    );
}

/// 恢复协议不凭空创造成功：无待恢复修订时报告必须全零。
pub fn case_recover_reports_nothing_when_clean(repo: &dyn ModelRepository) {
    let (mut model, first) = fresh_model();
    repo.insert(&model, &first).expect("insert 必然成功");
    let second = next_revision(
        &mut model,
        &first,
        serde_json::json!({ "title": "recover" }),
    );
    commit_all(repo, Some(first.revision_id()), &second).expect("提交必然成功");

    let report = repo.recover().expect("恢复不应失败");
    assert!(
        report.is_clean(),
        "全部已提交的库不该有恢复动作，实得 {report:?}"
    );
    assert_eq!(repo.detect_inconsistency().expect("巡检不应失败").len(), 0);
}

/// 分页语义：`has_more` 由探针行决定，且不把探针漏进结果。
pub fn case_pagination_does_not_leak_probe_row(repo: &dyn ModelRepository) {
    let (mut model, first) = fresh_model();
    repo.insert(&model, &first).expect("insert 必然成功");
    let mut previous = first.clone();
    for index in 0..4 {
        let next = next_revision(&mut model, &previous, serde_json::json!({ "seq": index }));
        commit_all(repo, Some(previous.revision_id()), &next).expect("提交必然成功");
        previous = next;
    }
    let page = Page {
        offset: 0,
        limit: 2,
    };
    let first_page = repo
        .history(
            model.model_id(),
            modlattice_repository::HistorySort::NumberDesc,
            page,
        )
        .expect("分页查询不应失败");
    assert_eq!(
        first_page.items.len(),
        2,
        "页大小必须恰好是 limit，探针行不得漏出"
    );
    assert!(first_page.has_more, "还有 4 条未读，has_more 必须为真");
    let last_page = repo
        .history(
            model.model_id(),
            modlattice_repository::HistorySort::NumberDesc,
            Page {
                offset: 4,
                limit: 2,
            },
        )
        .expect("尾页查询不应失败");
    assert_eq!(last_page.items.len(), 1);
    assert!(
        !last_page.has_more,
        "读到底了还报 has_more 会让调用方死循环"
    );
}
