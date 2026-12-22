//! 阶段 8 C6：逐条 GT 判定事件入平台 `execution_evidence` 表的真实副作用回读。
//!
//! ## 这里验的是「GT 判定真的进了平台链，而不是只停在解析层」
//!
//! `gt_report.rs` 历史上把生成工程跑出的 JSONL 解析成 verdict 后就止步了——平台
//! `execution_evidence` 表里没有任何一条 GT 事件（对表实施项 3 残余：逐条 GT 事件未入平台链）。
//! C6 补 [`GoldenProjectE2E::persist_gt_verdicts`]：先建真实 GT 台账执行行，再把每条 verdict
//! 的 canonical 载荷求摘要登记，供平台侧按执行身份回读。
//!
//! ## 本用例是 hermetic 的（不等生成工程真跑）
//!
//! GT **观测**的权威来源是生成工程真跑（`MODLATTICE_TASKFLOW_REAL_BUILD`，属 C2 环境门控）；
//! 本用例只证明「判定 → 平台链登记 → 回读保真」这段管道是真的：观测报告由 `gt_matrix()` 的
//! 期望值数据驱动合成，因此每条判为 PASSED，且随矩阵变动自动跟随，不硬编码 12 组业务值。
//! 判据（§14 可证伪，只认真实副作用）：
//! 1. 另开 `SqliteStore`（宿主句柄已释放，数据来自 `repo.db`）回读条数 == 矩阵条目数；
//! 2. 每条 `evidence_type == GOLDEN_TEST::<gt>`，集合恰等于矩阵 gt 集合；
//! 3. `verify(evidence_id, canonical_payload_bytes)` 逐条为真——证明摘要绑定的是 verdict 内容；
//! 4. 负控：篡改载荷（改 status）后 `verify` 必为假，否则第 3 步的「真」只是恒真。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use modlattice_kernel::ExecutionId;
use modlattice_repository::{EvidenceRepository, ExecutionRepository};
use modlattice_storage_sqlite::SqliteStore;
use serde_json::json;
use taskflow::e2e::gt_report::{
    GtVerdict, adjudicate, gt_matrix, parse_report, verdict_payload,
};
use taskflow::e2e::GoldenProjectE2E;

/// 用矩阵期望值反向合成一份「全部命中」的 GT 观测报告 JSONL。
///
/// 数据来自 `gt_matrix()` 本身，因此用例与矩阵同源、随矩阵演进而不变脆；它构造的是
/// 「观测==期望」的 PASSED 场景，专门喂给判定与登记管道。
fn synthesized_all_passed_report() -> String {
    gt_matrix()
        .into_iter()
        .map(|expectation| {
            let mut observed = serde_json::Map::new();
            for (key, value) in &expectation.expects {
                observed.insert((*key).to_string(), value.clone());
            }
            json!({
                "gt": expectation.gt,
                "test": expectation.test,
                "observed": serde_json::Value::Object(observed),
            })
            .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn payload_bytes(verdict: &GtVerdict) -> Vec<u8> {
    serde_json::to_string(&verdict_payload(verdict))
        .unwrap()
        .into_bytes()
}

#[test]
fn every_gt_verdict_lands_in_platform_execution_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().to_path_buf();

    let observed = parse_report(&synthesized_all_passed_report()).expect("合成报告应可解析");
    let verdicts = adjudicate(&observed);
    let matrix_len = gt_matrix().len();
    assert_eq!(
        verdicts.len(),
        matrix_len,
        "判定矩阵每条都应产出一条 verdict"
    );

    let outcome = {
        let e2e = GoldenProjectE2E::new(&data_dir);
        e2e.persist_gt_verdicts("EXEC-GT-LEDGER", &verdicts)
            .expect("宿主已装配，GT 台账登记不应失败")
    };
    assert_eq!(outcome.registered, matrix_len, "登记条数应等于矩阵条目数");

    // 另开仓储实例做只读回读（数据必来自磁盘 repo.db，而非被测进程内存）。
    let store = SqliteStore::open(&data_dir).expect("应能重开同一 SQLite 实例");
    let execution_id =
        ExecutionId::parse(&outcome.execution_id).expect("台账应返回合法 UUID 执行身份");

    assert!(
        ExecutionRepository::get(&store, execution_id)
            .expect("执行行读取不应报错")
            .is_some(),
        "GT 台账执行行必须已落 executions 表（FK 目标为真）"
    );

    let rows = EvidenceRepository::list_for_execution(&store, execution_id)
        .expect("按执行身份回读不应报错");
    assert_eq!(
        rows.len(),
        matrix_len,
        "回读 GT 事件条数应与判定条数一致"
    );

    let expected_types: BTreeSet<String> = gt_matrix()
        .into_iter()
        .map(|e| format!("GOLDEN_TEST::{}", e.gt))
        .collect();
    let got_types: BTreeSet<String> = rows.iter().map(|r| r.evidence_type.clone()).collect();
    assert_eq!(
        got_types, expected_types,
        "回读的 evidence_type 集合应恰为逐条 GT 类型集合"
    );

    // 每条 verify 往返为真：证明登记摘要绑定的是 verdict canonical 载荷。
    for verdict in &verdicts {
        let evidence_id = format!("GT-EV-{}", verdict.gt);
        assert!(
            EvidenceRepository::verify(&store, &evidence_id, &payload_bytes(verdict))
                .expect("verify 不应报错"),
            "{evidence_id} 的登记摘要必须与 verdict canonical 载荷一致"
        );
    }
}

#[test]
fn tampered_gt_payload_fails_verification() {
    // 负控：篡改载荷（改 status）后 verify 必须为假，否则上一用例的「真」只是恒真。
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().to_path_buf();

    let observed = parse_report(&synthesized_all_passed_report()).unwrap();
    let verdicts = adjudicate(&observed);
    let outcome = {
        let e2e = GoldenProjectE2E::new(&data_dir);
        e2e.persist_gt_verdicts("EXEC-GT-NEG", &verdicts)
            .expect("登记不应失败")
    };

    let store = SqliteStore::open(&data_dir).unwrap();
    let execution_id = ExecutionId::parse(&outcome.execution_id).unwrap();
    let first = EvidenceRepository::list_for_execution(&store, execution_id)
        .unwrap()
        .into_iter()
        .next()
        .expect("至少应有一条 GT 证据");

    // 定位回读行对应的 verdict，重建 canonical 载荷后把 status 改成 TAMPERED 再去 verify，必须判假。
    let matching = verdicts
        .iter()
        .find(|v| format!("GT-EV-{}", v.gt) == first.evidence_id)
        .expect("回读行应能对应到一条 verdict");
    let mut tampered_payload = verdict_payload(matching);
    tampered_payload["status"] = json!("TAMPERED");
    let tampered_bytes = serde_json::to_string(&tampered_payload).unwrap().into_bytes();

    assert!(
        !EvidenceRepository::verify(&store, &first.evidence_id, &tampered_bytes)
            .expect("verify 不应报错"),
        "篡改 status 后 verify 必须判假（否则完整性校验形同虚设）"
    );
}
