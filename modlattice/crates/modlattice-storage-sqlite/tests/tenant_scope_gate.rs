//! §十一 A3：SQLite 单库下执行读路径的跨租户越权门禁。
//!
//! ## 为什么门禁落在这里
//!
//! B10 作废后存储只剩 SQLite 单库，数据库层没有任何隔离兜底（无 RLS、无分库）。
//! 于是「租户作用域」只剩两种可能：要么在 SQL 条件里，要么根本不存在。本文件
//! 逐条把 `executions` 的读路径钉在第一种上——每个过滤维度都必须**与**租户条件
//! 同时生效，任何一次「忘记拼租户」都会让这里红，而不是等到线上读到别人的行。
//!
//! ## 断言口径（不是「没报错就算过」）
//!
//! - 跨租户读取回 `None`／空页，且与「不存在」同形（不泄露存在性）；
//! - 0015 之前落库的 `tenant_id IS NULL` 遗留行对任何租户都不可见；
//! - `tenant_id` 列值不合租户形状时 fail-closed 为完整性错误，不得降级成无主行；
//! - 分页窗口与总数随作用域收缩（`COUNT(*)` 与查询体共用同一组条件）；
//! - 每个维度都先证明「无作用域时该维度有命中」，否则读不到可能只是过滤器失效。
//!
//! 无作用域的 `get`／`list_by_*` 属控制面按身份直读：本文件如实记下这一分层，
//! 而「协议层不得调用它们」由 `modlattice-runtime/tests/architecture.rs` 锁住。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::BTreeSet;

use modlattice_capability::ExecutionStatus;
use modlattice_kernel::{TenantId, Timestamp};
use modlattice_repository::{
    ExecutionFilter, ExecutionRecord, ExecutionRepository, ExecutionType, Page, RepositoryError,
};
use support::{all_pages, execution, execution_for_tenant, open};

fn acme() -> TenantId {
    TenantId::parse("acme").expect("夹具租户合法")
}

fn globex() -> TenantId {
    TenantId::parse("globex").expect("夹具租户合法")
}

/// 造一条与 `base` **共享全部可过滤维度**、只归属不同的记录。
///
/// 这一步是整个门禁的前提：如果两条记录的工作区/能力/状态都不一样，那么
/// 「作用域读不到对方」可能只是因为过滤器本来就不命中，用例就成了假阳性。
fn twin_of(base: &ExecutionRecord, tenant: &str) -> ExecutionRecord {
    let mut twin = execution_for_tenant(base.status, tenant);
    twin.capability_id = base.capability_id.clone();
    twin.capability_version = base.capability_version.clone();
    twin.workspace_id = base.workspace_id;
    twin.project_id = base.project_id;
    twin.execution_type = base.execution_type;
    twin.parent_execution_id = base.parent_execution_id;
    twin
}

/// 终态版本（`completed_at` 必须同时给出，否则端口拒绝）。
fn twin_done(base: &ExecutionRecord, tenant: &str) -> ExecutionRecord {
    ExecutionRecord {
        status: ExecutionStatus::Succeeded,
        completed_at: Some(Timestamp::now_utc()),
        ..twin_of(base, tenant)
    }
}

fn ids<'a>(records: impl IntoIterator<Item = &'a ExecutionRecord>) -> BTreeSet<String> {
    records
        .into_iter()
        .map(|r| r.execution_id.to_text())
        .collect()
}

/// 单条记录的 id 集合（避免为了构造集合而 clone 整条记录）。
fn one(record: &ExecutionRecord) -> BTreeSet<String> {
    BTreeSet::from([record.execution_id.to_text()])
}

/// 归属相符才能按身份读到；任何其他租户一律 `None`（与不存在同形）。
#[test]
fn an_owned_row_is_invisible_to_every_other_tenant() {
    let (_dir, store) = open("tenant-scope-get");
    let owned = execution_for_tenant(ExecutionStatus::Running, "acme");
    let legacy = execution(ExecutionStatus::Running);
    ExecutionRepository::insert(&store, &owned).unwrap();
    ExecutionRepository::insert(&store, &legacy).unwrap();

    let found = ExecutionRepository::get_scoped(&store, &acme(), owned.execution_id).unwrap();
    assert_eq!(
        found.as_ref().map(|record| record.execution_id),
        Some(owned.execution_id),
        "归属租户必须能按身份读回自己的行"
    );
    assert!(
        ExecutionRepository::get_scoped(&store, &globex(), owned.execution_id)
            .unwrap()
            .is_none(),
        "他租按身份读取必须回 None，而不是回错误泄露「这行存在」"
    );
    // 无主遗留行（0015 前的形状）对任何租户的作用域读都拿不到——否则「加了归属列」
    // 会退化成「历史行谁都能翻」。
    for tenant in [acme(), globex()] {
        assert!(
            ExecutionRepository::get_scoped(&store, &tenant, legacy.execution_id)
                .unwrap()
                .is_none(),
            "tenant_id IS NULL 的历史行不得对 {tenant:?} 可见"
        );
    }

    // 对照：控制面按身份直读仍读得到，且归属信息如实为「无主」。
    let control = ExecutionRepository::get(&store, owned.execution_id).unwrap();
    assert_eq!(
        control.as_ref().and_then(|r| r.tenant_id.as_ref()),
        Some(&acme())
    );
    assert_eq!(
        ExecutionRepository::get(&store, legacy.execution_id)
            .unwrap()
            .and_then(|record| record.tenant_id),
        None,
        "遗留行读作无主，而不是被某次作用域写偷偷认领"
    );
}

/// 每个过滤维度都必须与租户条件同时生效（逐路径门禁的主体）。
///
/// 刻意逐维度单测而非只测组合：`query_executions` 是按分支拼 `WHERE` 的，
/// 只测全条件会让「某条分支漏拼作用域」继续通过。全 `None` 那条分支尤其危险——
/// 它唯一的约束就是租户。
#[test]
fn every_filter_dimension_still_carries_the_tenant_clause() {
    let (_dir, store) = open("tenant-scope-filters");
    // 同维度的成对行：一条归 acme、一条归 globex，状态各取一非终态与终态，
    // 这样 status / unfinished_only 两个维度都有本租户命中，也有他租对照。
    let base = execution_for_tenant(ExecutionStatus::Running, "acme");
    let rows = [
        base.clone(),
        twin_of(&base, "globex"),
        twin_done(&base, "acme"),
        twin_done(&base, "globex"),
    ];
    for row in &rows {
        ExecutionRepository::insert(&store, row).unwrap();
    }
    let all_ids = ids(&rows);
    // 归属集合从数据本身派生，而不是按下标拼——下标一旦与夹具不一致会默默失真。
    let acme_ids = ids(rows
        .iter()
        .filter(|r| r.tenant_id.as_ref() == Some(&acme())));
    let foreign_ids = ids(rows
        .iter()
        .filter(|r| r.tenant_id.as_ref() == Some(&globex())));
    assert_eq!(
        acme_ids.len() + foreign_ids.len(),
        all_ids.len(),
        "夹具必须正好两租户各半"
    );

    // 全 `None` 过滤器：唯一约束只剩租户。
    let scoped =
        ExecutionRepository::list_scoped(&store, &acme(), &ExecutionFilter::default(), all_pages())
            .unwrap();
    assert_eq!(
        ids(&scoped.items),
        acme_ids,
        "无过滤条件时也必须只返回本租户的行"
    );
    assert_eq!(
        scoped.total,
        Some(2),
        "总数同样受作用域收缩，不得数到对方的行"
    );

    let dimensions: [(&str, ExecutionFilter); 5] = [
        (
            "capability_id",
            ExecutionFilter {
                capability_id: Some(base.capability_id.clone()),
                ..Default::default()
            },
        ),
        (
            "status",
            ExecutionFilter {
                status: Some(ExecutionStatus::Running),
                ..Default::default()
            },
        ),
        (
            "workspace_id",
            ExecutionFilter {
                workspace_id: Some(base.workspace_id),
                ..Default::default()
            },
        ),
        (
            "project_id",
            ExecutionFilter {
                project_id: base.project_id,
                ..Default::default()
            },
        ),
        (
            "unfinished_only",
            ExecutionFilter {
                unfinished_only: true,
                ..Default::default()
            },
        ),
    ];
    for (name, filter) in &dimensions {
        // 先证明该维度在无作用域时确实有命中（否则本用例是假阳性）。
        let unscoped = ExecutionRepository::list(&store, filter, all_pages()).unwrap();
        assert!(
            !unscoped.items.is_empty(),
            "维度 {name} 在无作用域时应命中，否则下面的作用域断言没有对照"
        );
        assert!(
            ids(&unscoped.items) == all_ids || ids(&unscoped.items).is_subset(&all_ids),
            "维度 {name} 命中了夹具之外的行：{:?}",
            ids(&unscoped.items)
        );

        let scoped =
            ExecutionRepository::list_scoped(&store, &acme(), filter, all_pages()).unwrap();
        let scoped_ids = ids(&scoped.items);
        assert!(
            !scoped_ids.is_empty(),
            "维度 {name} 在本租户内应有命中，作用域不得把合法读取一并筛空"
        );
        assert!(
            scoped_ids.is_subset(&acme_ids),
            "维度 {name} 的作用域读混入了非本租户行：{scoped_ids:?}"
        );
        // 该维度下无作用域能看见、作用域看不见的行必须恰好是他租的行。
        let hidden: BTreeSet<String> = ids(&unscoped.items)
            .difference(&scoped_ids)
            .cloned()
            .collect();
        assert!(!hidden.is_empty(), "维度 {name}：作用域没有筛掉任何行");
        assert!(
            hidden.is_subset(&foreign_ids),
            "维度 {name} 被筛掉的行里有本租户的：{hidden:?}"
        );
        assert_eq!(
            scoped.total,
            Some(u64::try_from(scoped_ids.len()).unwrap_or_default()),
            "维度 {name} 的总数未随作用域收缩"
        );
    }
}

/// 分页窗口与总数随作用域收缩——否则第 2 页会「跳过别人的行」，页码失真。
#[test]
fn paging_window_and_total_shrink_with_the_tenant() {
    let (_dir, store) = open("tenant-scope-paging");
    let acme_ids: BTreeSet<String> = (0..3)
        .map(|_| execution_for_tenant(ExecutionStatus::Running, "acme"))
        .inspect(|record| ExecutionRepository::insert(&store, record).unwrap())
        .map(|record| record.execution_id.to_text())
        .collect();
    let foreign_ids: BTreeSet<String> = (0..2)
        .map(|_| execution_for_tenant(ExecutionStatus::Running, "globex"))
        .inspect(|record| ExecutionRepository::insert(&store, record).unwrap())
        .map(|record| record.execution_id.to_text())
        .collect();

    let first_page = ExecutionRepository::list_scoped(
        &store,
        &acme(),
        &ExecutionFilter::default(),
        Page::new(0, 2).unwrap(),
    )
    .unwrap();
    assert_eq!(first_page.items.len(), 2, "首页只应有本页大小的条数");
    assert_eq!(
        first_page.total,
        Some(3),
        "总数按本租户计，不得数进他租的 2 条"
    );
    assert!(first_page.has_more, "本租户还有第 2 页");

    let second_page = ExecutionRepository::list_scoped(
        &store,
        &acme(),
        &ExecutionFilter::default(),
        Page::new(2, 2).unwrap(),
    )
    .unwrap();
    assert_eq!(second_page.items.len(), 1, "offset 只应跳过本租户的行");
    assert!(!second_page.has_more);
    assert_eq!(second_page.total, Some(3));

    let paged: BTreeSet<String> = ids(&first_page.items)
        .union(&ids(&second_page.items))
        .cloned()
        .collect();
    assert_eq!(
        paged, acme_ids,
        "两页合起来应恰好覆盖本租户的 3 条，不重不漏"
    );
    assert!(paged.is_disjoint(&foreign_ids));

    let other = ExecutionRepository::list_scoped(
        &store,
        &globex(),
        &ExecutionFilter::default(),
        all_pages(),
    )
    .unwrap();
    assert_eq!(ids(&other.items), foreign_ids, "另一租户只看到自己的行");
    assert_eq!(other.total, Some(2), "另一租户看到的是它自己的总数");
}

/// 归属列写了不合租户形状的值时读侧 fail-closed，而不是降级成无主行。
///
/// 「解析失败就当没租户」会让一条**有归属**的记录变成任何作用域判定都参考不到、
/// 却仍被控制面读走的数据；本用例锁住错误类别，同时确认它不进任何租户视图。
#[test]
fn a_malformed_owner_column_fails_closed() {
    let (_dir, store) = open("tenant-scope-malformed");
    let victim = execution_for_tenant(ExecutionStatus::Running, "acme");
    ExecutionRepository::insert(&store, &victim).unwrap();
    // 绕过端口直接改列：模拟库里已存在一形状外的历史脏值。
    let conn = rusqlite::Connection::open(store.database_path()).unwrap();
    conn.execute(
        "UPDATE executions SET tenant_id = 'bad tenant' WHERE execution_id = ?1",
        rusqlite::params![victim.execution_id.to_text()],
    )
    .unwrap();
    drop(conn);

    let err = ExecutionRepository::get(&store, victim.execution_id).unwrap_err();
    assert!(
        matches!(err, RepositoryError::IntegrityViolation { .. }),
        "脏归属值必须 fail-closed 为完整性错误，实际: {err:?}"
    );
    // 控制面列表同样不得静默跳过脏行——它必须报错，否则损坏被藏起来了。
    assert!(matches!(
        ExecutionRepository::list(&store, &ExecutionFilter::default(), all_pages()),
        Err(RepositoryError::IntegrityViolation { .. })
    ));
    // 但它也绝不进任何租户的作用域视图（既不是「谁都能读」，也不是「有人能读」）。
    for tenant in [acme(), globex()] {
        assert!(
            ExecutionRepository::get_scoped(&store, &tenant, victim.execution_id)
                .unwrap()
                .is_none(),
            "归属值非法的行不得进入 {tenant:?} 的作用域视图"
        );
        let page = ExecutionRepository::list_scoped(
            &store,
            &tenant,
            &ExecutionFilter::default(),
            all_pages(),
        )
        .unwrap();
        assert!(page.items.is_empty(), "{tenant:?} 的作用域列表混入了脏行");
        assert_eq!(page.total, Some(0));
    }
}

/// 无主遗留行不进任何作用域列表，但控制面仍能看见（恢复检查需要它）。
///
/// 这条单独立着，是为了让「加归属列」不能靠把 NULL 归到某个默认租户蒙过去。
#[test]
fn ownerless_rows_stay_out_of_scoped_lists_but_remain_recoverable() {
    let (_dir, store) = open("tenant-scope-legacy");
    let legacy = execution(ExecutionStatus::Running);
    let owned = twin_of(&legacy, "acme");
    ExecutionRepository::insert(&store, &legacy).unwrap();
    ExecutionRepository::insert(&store, &owned).unwrap();

    let scoped =
        ExecutionRepository::list_scoped(&store, &acme(), &ExecutionFilter::default(), all_pages())
            .unwrap();
    assert_eq!(ids(&scoped.items), ids(std::slice::from_ref(&owned)));
    assert_eq!(scoped.total, Some(1), "总数不得把无主遗留行算进来");

    let control =
        ExecutionRepository::list(&store, &ExecutionFilter::default(), all_pages()).unwrap();
    assert_eq!(
        ids(&control.items),
        BTreeSet::from([legacy.execution_id.to_text(), owned.execution_id.to_text()]),
        "控制面（启动恢复／巡检）仍需看到遗留行，否则孤儿永远得不到处置"
    );
    assert_eq!(control.total, Some(2));
}

/// 幂等键当前跨租户唯一：这是本层**已知**的跨租户可观察信道，如实钉住。
///
/// 计划 §八 要求把残余写清楚，而不是宣称隔离已达成。作用域读已筛掉他租行，但
/// 同键占用仍会让后到者拿到 `AlreadyExists`（以及经 `find_prior` 的复用判定）。
/// 「幂等键命名空间是否应按租户隔离」属多租户宿主（B13）待决事项，因此这里锁定
/// 现状：改动它必须同步改本断言与 RISK-LEDGER。
#[test]
fn idempotency_key_namespace_currently_spans_tenants() {
    let (_dir, store) = open("tenant-scope-idempotency");
    let owner = ExecutionRecord {
        idempotency_key: Some("shared-key".to_string()),
        ..execution_for_tenant(ExecutionStatus::Running, "acme")
    };
    let intruder = ExecutionRecord {
        idempotency_key: owner.idempotency_key.clone(),
        ..twin_of(&owner, "globex")
    };
    ExecutionRepository::insert(&store, &owner).unwrap();
    let err = ExecutionRepository::insert(&store, &intruder).unwrap_err();
    assert!(
        matches!(err, RepositoryError::AlreadyExists { .. }),
        "同键跨租户当前必然撞全局唯一索引（残余信道），实际: {err:?}"
    );
    // 占用关系可见 ≠ 内容可见：他租仍读不到那一行。
    assert!(
        ExecutionRepository::get_scoped(&store, &globex(), owner.execution_id)
            .unwrap()
            .is_none()
    );
}

/// 控制面的 `list_by_*` 没有租户参数，跨租户是既定事实——所以协议层不得调它。
///
/// 本用例不是为了证明隔离，而是把「越权面确实存在且不止一处」记进可执行文档：
/// 只有在这些端口上继续加租户参数（或直接禁止协议侧引用）才算真收口。
#[test]
fn control_plane_listers_are_cross_tenant_by_design() {
    let (_dir, store) = open("tenant-scope-control-listers");
    let owner = execution_for_tenant(ExecutionStatus::Running, "acme");
    let foreign = twin_of(&owner, "globex");
    ExecutionRepository::insert(&store, &owner).unwrap();
    ExecutionRepository::insert(&store, &foreign).unwrap();

    let by_type =
        ExecutionRepository::list_by_type(&store, ExecutionType::Generation, all_pages()).unwrap();
    assert_eq!(
        ids(&by_type.items),
        BTreeSet::from([owner.execution_id.to_text(), foreign.execution_id.to_text()]),
        "控制面列表跨租户是设计事实（无作用域参数），它不得成为协议读路径"
    );
    // 同一条执行在两个维度上的控制面读都无作用域，用于对照 scoped 版本。
    let by_capability =
        ExecutionRepository::list_by_capability(&store, &owner.capability_id, all_pages()).unwrap();
    assert_eq!(by_capability.items.len(), 2);
    let by_workspace =
        ExecutionRepository::list_by_correlation(&store, owner.correlation_id, all_pages())
            .unwrap();
    // correlation 未被 twin_of 共享，故本维度只有 acme 一条命中（夹具自洽性检查）。
    assert_eq!(ids(&by_workspace.items), one(&owner));

    // 而作用域版本对同一维度严格收窄到本租户。
    let scoped = ExecutionRepository::list_scoped(
        &store,
        &acme(),
        &ExecutionFilter {
            workspace_id: Some(owner.workspace_id),
            ..Default::default()
        },
        all_pages(),
    )
    .unwrap();
    assert_eq!(ids(&scoped.items), one(&owner));
}
