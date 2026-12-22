//! 规范来源：MLT-FV-005 §12.3/§12.4（多引擎结果组合 + 语义一致性）+ MLT-FV-012
//! §12.3:845 / §12.4:867 / §12.5:871（三禁令）+ C-021（禁多数投票）。
//!
//! 证明 [`modlattice_formal::multi_engine::combine`] 复用既有聚合真源（不新建聚合器）：
//! ① 2:1 分歧仍 `CONFLICT`（不升 PASSED）；② `UNKNOWN` 不被其它 `PROVED` 抵消
//! （FV-005:778）；③ §12.4 语义不齐 → 拒绝合并、不产统一结论（FV-005:790）；
//! ④ 三禁令各一负向：:845 超时/资源耗尽（引擎 UNKNOWN）≠ 通过、:867 全未跑 →
//! `NOT_EVALUATED`（预期 ≠ 已实现）、:871 少数派 `DISPROVED` 不被吞没 / 有未跑引擎不升
//! `PROVED`；⑤ 一致同意 + 无缺跑 → 统一结论（happy 路径亦经聚合真源）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_formal::aggregation::AggregationEngine;
use modlattice_formal::multi_engine::{
    CombinedOutcome, EngineVerdictRow, SemanticDimension, combine, is_majority_vote_violation,
};

/// 语义一致（§12.4 三维齐）地构造一行引擎结论。
fn row(engine: &str, result: &str) -> EngineVerdictRow {
    EngineVerdictRow {
        engine: engine.to_string(),
        obligation_id: "obl-1".to_string(),
        query_semantics: "MODEL_SATISFIABILITY".to_string(),
        completeness: "COMPLETE".to_string(),
        semantic_translation: "reg:smt2-v1".to_string(),
        logical_result: result.to_string(),
    }
}

fn engine() -> AggregationEngine {
    AggregationEngine::load().expect("聚合策略应可加载")
}

/// 取 `Decided` 的逻辑结论（非 `Decided` 直接 panic，测试意图明确）。
fn decided_result(outcome: &CombinedOutcome) -> String {
    match outcome {
        CombinedOutcome::Decided { decision, .. } => decision.logical_result.clone(),
        other => panic!("期望 Decided，实得 {other:?}"),
    }
}

// ─────────────── 红线②：任一分歧即 CONFLICT（绝不多数升级） ───────────────

#[test]
fn divergence_two_to_one_stays_conflict_never_upgraded_to_passed() {
    let agg = engine();
    // 3 引擎 2:1（两 PROVED 一 DISPROVED）→ 仍 CONFLICT，且确为多数投票违例。
    let rows = [
        row("z3", "PROVED"),
        row("alloy", "PROVED"),
        row("lean", "DISPROVED"),
    ];
    assert!(
        is_majority_vote_violation(&rows),
        "证明向与反驳向共存应判多数投票违例"
    );
    let out = combine(&agg, &rows);
    assert_eq!(
        decided_result(&out),
        "CONFLICT",
        "2:1 分歧不得升级为 PASSED：{out:?}"
    );
    // 结论必须经聚合真源带出 conflict 计数。
    let CombinedOutcome::Decided { decision, .. } = &out else {
        unreachable!()
    };
    assert_eq!(
        decision.conflict_count, 1,
        "CONFLICT 应带冲突计数（复用 aggregation）"
    );
}

#[test]
fn unknown_is_not_cancelled_out_by_proved() {
    let agg = engine();
    // 一 PROVED 一 UNKNOWN → UNKNOWN 不被抵消（FV-005:778）→ CONFLICT，绝不 PROVED。
    let out = combine(&agg, &[row("z3", "PROVED"), row("alloy", "UNKNOWN")]);
    let r = decided_result(&out);
    assert_eq!(
        r, "CONFLICT",
        "UNKNOWN 与 PROVED 分歧必为 CONFLICT：{out:?}"
    );
    assert_ne!(r, "PROVED", "红线：UNKNOWN 不得被其它 PROVED 抵消成结论");
}

// ─────────────── 红线①：§12.4 语义不齐 → 拒绝合并，不产统一结论 ───────────────

#[test]
fn semantic_mismatch_refuses_merge_and_produces_no_unified_conclusion() {
    let agg = engine();
    let mut alloy = row("alloy", "PROVED");
    alloy.query_semantics = "PROPERTY_SATISFIABILITY".to_string(); // 与 z3 不齐
    let out = combine(&agg, &[row("z3", "PROVED"), alloy]);
    match out {
        CombinedOutcome::Refused { dimension, .. } => {
            assert_eq!(dimension, SemanticDimension::QuerySemantics);
        }
        other => panic!("语义不齐应拒绝合并，实得 {other:?}"),
    }
    // completeness 不齐同样拒绝。
    let mut lean = row("lean", "PROVED");
    lean.completeness = "BOUNDED".to_string();
    let out2 = combine(&agg, &[row("z3", "PROVED"), lean]);
    assert!(matches!(
        out2,
        CombinedOutcome::Refused {
            dimension: SemanticDimension::Completeness,
            ..
        }
    ));
}

// ─────────────── 三禁令负向：:845 / :867 / :871 ───────────────

/// :845——超时/资源耗尽的引擎已归一为 `UNKNOWN`，组合绝不因此判通过。
#[test]
fn forbidden_845_timeout_or_resource_exhaustion_is_never_pass() {
    let agg = engine();
    // alloy 超时/OOM → UNKNOWN；与 z3 的 PROVED 并存 → 不得升级为 PROVED。
    let out = combine(&agg, &[row("z3", "PROVED"), row("alloy", "UNKNOWN")]);
    let r = decided_result(&out);
    assert_ne!(
        r, "PROVED",
        ":845 超时/资源耗尽（UNKNOWN）不得被解释为验证通过"
    );
    assert_ne!(r, "PASSED");
}

/// :867——全未跑（预期覆盖 ≠ 已实现）→ `NOT_EVALUATED`，不伪造任何统一结论。
#[test]
fn forbidden_867_expected_but_unexecuted_yields_not_evaluated() {
    let agg = engine();
    // 仅 tlc 且诚实未执行（缺 jar，逐义务 NOT_EVALUATED 保留行）。
    let out = combine(&agg, &[row("tlc", "NOT_EVALUATED")]);
    match out {
        CombinedOutcome::NotEvaluated { skipped } => {
            assert_eq!(skipped, 1, "未跑引擎计入 skipped");
        }
        other => panic!("全未跑应 NotEvaluated，不得伪造结论，实得 {other:?}"),
    }
}

/// :871——不得仅凭「多数/更快」裁剪少数 dissent；且存在未跑引擎时不得升 `PROVED`。
#[test]
fn forbidden_871_no_depth_reduction_by_speed_or_majority() {
    let agg = engine();
    // 少数派 DISPROVED 不得因另两引擎快/多而被吞没（同 2:1，语义强调不因快慢降深度）。
    let fast_dissent = combine(
        &agg,
        &[
            row("tlc", "DISPROVED"),
            row("z3", "PROVED"),
            row("alloy", "PROVED"),
        ],
    );
    assert_eq!(
        decided_result(&fast_dissent),
        "CONFLICT",
        ":871 少数派反证不得被多数/速度优势掩盖"
    );
    // 有未跑引擎（tlc NOT_EVALUATED）时，即便已跑的两台都 PROVED，也不得升 PROVED。
    let with_gap = combine(
        &agg,
        &[
            row("z3", "PROVED"),
            row("alloy", "PROVED"),
            row("tlc", "NOT_EVALUATED"),
        ],
    );
    let r = decided_result(&with_gap);
    assert_ne!(
        r, "PROVED",
        ":871/:867 缺跑引擎降低交叉核对完整度，不得径判 PROVED"
    );
}

// ─────────────── happy 路径：一致同意 + 无缺跑 → 统一结论（经聚合真源） ───────────────

#[test]
fn unanimous_engines_without_gap_yield_agreed_conclusion_via_aggregator() {
    let agg = engine();
    // 三引擎一致 PROVED 且无缺跑 → 经 aggregation 得 PROVED（证明走的是真源，非硬编码）。
    let out = combine(
        &agg,
        &[
            row("z3", "PROVED"),
            row("alloy", "PROVED"),
            row("lean", "PROVED"),
        ],
    );
    assert_eq!(
        decided_result(&out),
        "PROVED",
        "一致同意应得 PROVED：{out:?}"
    );
    // 一致 UNKNOWN → UNKNOWN（映射真源），不得凭空升为 PROVED。
    let all_unknown = combine(&agg, &[row("z3", "UNKNOWN"), row("alloy", "UNKNOWN")]);
    assert_eq!(decided_result(&all_unknown), "UNKNOWN");
    // 变异：把其中一台翻成 DISPROVED → 结论必变（证明真由行内容驱动，非硬编码）。
    let mutated = combine(
        &agg,
        &[
            row("z3", "PROVED"),
            row("alloy", "PROVED"),
            row("lean", "DISPROVED"),
        ],
    );
    assert_ne!(
        decided_result(&out),
        decided_result(&mutated),
        "变异翻转：一致 PROVED 与引入反证结论必不同"
    );
}
