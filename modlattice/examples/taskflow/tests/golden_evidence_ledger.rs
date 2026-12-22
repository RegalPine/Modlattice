//! 阶段 8 C1：GP 证据入平台 `execution_evidence` 表的真实副作用回读。
//!
//! ## 这里验的是「证据真的落进了平台表，而不是只写了磁盘交付件」
//!
//! golden E2E 的 `EvidenceCollector` 历史上只做 `fs::write`（交付件），平台
//! `execution_evidence` 表里没有任何一行——「证据已入台账」在平台上是空头支票。
//! C1 补上 [`GoldenProjectE2E::persist_evidence_ledger`]：先建真实 `executions` 行，
//! 再把每份磁盘证据按 `ContentDigest::of_bytes` 求摘要登记进 `execution_evidence`。
//!
//! 本用例的可证伪判据（只认外部真实副作用，§14）：
//! 1. **另开一个 `SqliteStore`**（宿主句柄已释放，数据必须来自磁盘上的 `repo.db`）；
//! 2. `executions` 表里那条 golden 执行行确实存在（FK 目标为真）；
//! 3. `list_for_execution` 回读条数 == 磁盘 `GP-Exx.json` 份数（默认 15，真构建 18）；
//! 4. 每条回读行的 `content_digest` 与**重读磁盘原文**求得的摘要逐一相等——
//!    篡改即不符，证明登记的是真实字节而非自返回字段；
//! 5. 负控：把一个未登记的 execution_id 拿去查，回读必为空——
//!    否则「条数对得上」可能只是全表都算数。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use modlattice_kernel::{ContentDigest, ExecutionId};
use modlattice_repository::{EvidenceRepository, ExecutionRepository};
use modlattice_storage_sqlite::SqliteStore;
use taskflow::e2e::GoldenProjectE2E;

/// 磁盘上已产出的 `GP-Exx.json` 证据 ID（升序）。
fn disk_evidence_ids(evidence_dir: &std::path::Path) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for index in 1..=18 {
        let id = format!("GP-E{index:02}");
        if evidence_dir.join(format!("{id}.json")).exists() {
            ids.insert(id);
        }
    }
    ids
}

#[test]
fn golden_evidence_lands_in_platform_execution_evidence_table() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().to_path_buf();

    // 1) 真跑 golden（默认口径产 15 份证据），再把证据登记进平台表。
    let outcome = {
        let mut e2e = GoldenProjectE2E::new(&data_dir);
        let result = e2e.run();
        assert!(
            result.evidence_count >= 15,
            "默认 golden 至少应产出 15 份证据，实得 {}",
            result.evidence_count
        );
        e2e.persist_evidence_ledger()
            .expect("宿主已装配，证据台账登记不应失败")
    };
    // 离开作用域后宿主 store 句柄释放，后续回读只能命中磁盘 `repo.db`。

    let evidence_dir = data_dir.join("evidence");
    let disk_ids = disk_evidence_ids(&evidence_dir);
    assert!(
        !disk_ids.is_empty(),
        "证据目录应已落盘 GP-Exx.json，实得目录：{}",
        evidence_dir.display()
    );

    // 台账登记条数必须与磁盘份数 1:1。
    assert_eq!(
        outcome.registered,
        disk_ids.len(),
        "登记条数应与磁盘证据份数一致"
    );
    assert_eq!(
        outcome
            .evidence_types
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>(),
        disk_ids,
        "登记的证据类型集合应与磁盘 GP-Exx.json 集合一致"
    );

    // 2) 另开一个仓储实例（真实只读回读：数据来自 repo.db，而非被测进程内存）。
    let store = SqliteStore::open(&data_dir).expect("回读应能重开同一 SQLite 实例");
    let execution_id =
        ExecutionId::parse(&outcome.execution_id).expect("台账返回的应为合法 UUID 执行身份");

    // 3) golden 执行行必须真实存在（execution_evidence 的 FK 目标为真）。
    assert!(
        ExecutionRepository::get(&store, execution_id)
            .expect("执行行读取不应报错")
            .is_some(),
        "golden 执行行必须已落 executions 表，否则证据无处挂靠"
    );

    // 4) 回读全部证据行，逐条比对摘要与磁盘原文。
    let rows = EvidenceRepository::list_for_execution(&store, execution_id)
        .expect("按执行身份回读证据不应报错");
    assert_eq!(
        rows.len(),
        disk_ids.len(),
        "回读证据条数应与磁盘份数一致（FK 已满足，无跨执行泄漏）"
    );

    let mut seen = BTreeSet::new();
    for row in &rows {
        assert_eq!(row.execution_id, execution_id, "回读行必须同属 golden 执行");
        let file = evidence_dir.join(format!("{}.json", row.evidence_id));
        let bytes = std::fs::read(&file)
            .unwrap_or_else(|error| panic!("读取证据原文失败 {}：{error}", file.display()));
        assert_eq!(
            row.content_digest,
            ContentDigest::of_bytes(&bytes),
            "{} 的登记摘要必须与磁盘原文重算一致（否则登记的不是真实字节）",
            row.evidence_id
        );
        assert!(
            row.artifact_reference.starts_with("evidence/")
                && !row
                    .artifact_reference
                    .contains(&data_dir.display().to_string()),
            "产物引用应为受控相对引用，不得含服务器绝对路径，实得 {}",
            row.artifact_reference
        );
        assert!(seen.insert(row.evidence_id.clone()), "证据 ID 不应重复");
    }
    assert_eq!(seen, disk_ids, "回读命中的证据集合应恰为磁盘集合");
}

#[test]
fn querying_an_unregistered_execution_returns_no_evidence() {
    // 负控：证明「条数对得上」不是因为把整表都算了进来——陌生执行身份必须查不到任何证据。
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().to_path_buf();

    let outcome = {
        let mut e2e = GoldenProjectE2E::new(&data_dir);
        e2e.run();
        e2e.persist_evidence_ledger()
            .expect("宿主已装配，证据台账登记不应失败")
    };

    let store = SqliteStore::open(&data_dir).expect("回读应能重开同一 SQLite 实例");
    let registered =
        ExecutionId::parse(&outcome.execution_id).expect("台账返回的应为合法 UUID 执行身份");
    let stranger = ExecutionId::new(modlattice_kernel::EntityId::now_v7());

    assert!(
        !EvidenceRepository::list_for_execution(&store, registered)
            .expect("已登记执行回读不应报错")
            .is_empty(),
        "对照组：golden 执行必须查得到证据"
    );
    assert!(
        EvidenceRepository::list_for_execution(&store, stranger)
            .expect("陌生执行回读不应报错")
            .is_empty(),
        "未登记的执行身份必须查不到任何证据（回读按 execution_id 严格过滤）"
    );
}
