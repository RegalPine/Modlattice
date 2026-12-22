//! 规范来源：MLT-PLAN-FV-001 §7 FVP4-03 + `modlattice-schema/src/validation/engine.rs:5-23`
//! （两条推导规则）/ `:569-607`（四段优先级 `into_layer`）。
//!
//! 反装饰性四向判据：① 全未执行必 `NOT_EXECUTED` 且义务行**不删**（行数==义务数）；
//! ② 有跳过绝不被读成 `PASSED`；③ ERROR 优先于 PARTIAL；④ 变异必翻转——同台账
//! 去掉跳过行应从 `PARTIAL` 翻为 `PASSED`，去掉执行数应从 `PARTIAL` 翻为 `NOT_EXECUTED`。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_formal::tally::{Tally, TallySeverity, TallyStatus};

/// ① 缺引擎/全定位不到：executed==0 → NotExecuted，且每个义务行都保留为一条 INFO 说明。
#[test]
fn all_unexecuted_is_not_executed_and_keeps_every_row() {
    let obligations = 5;
    let mut t = Tally::new();
    for i in 0..obligations {
        // 全部定位不到（缺 Z3 环境的形态）：一律记 skip，绝不记 executed。
        t.record_skip(
            format!("义务 {i} 无法定位 SMT2 目标"),
            Some(format!("obligation://{i}")),
        );
    }
    let (status, issues) = t.into_status();
    assert_eq!(status, TallyStatus::NotExecuted);
    assert_eq!(status.as_code(), "NOT_EXECUTED");
    // 保留行不删：INFO 行数 == 义务数。
    let info_rows = issues
        .iter()
        .filter(|i| i.severity == TallySeverity::Info)
        .count();
    assert_eq!(
        info_rows, obligations,
        "未执行的义务行必须逐条保留，不得合并或省略"
    );
    // 并追加一条 ERROR 说明（对齐 engine.rs:582-600 的哨兵行为）。
    assert!(
        issues.iter().any(|i| i.severity == TallySeverity::Error),
        "executed==0 须追加一条 ERROR 级说明，不得留空被误读为无问题"
    );
}

/// ② executed>0 && skipped>0 且无 ERROR → Partial，绝不为 Passed。
#[test]
fn partial_when_some_skipped_never_passed() {
    let mut t = Tally::new();
    t.record_executed();
    t.record_executed();
    t.record_skip(
        "非线性算术约束阶段 1 不可判定",
        Some("obligation://nonlinear".to_string()),
    );
    let (status, _) = t.into_status();
    assert_eq!(status, TallyStatus::Partial);
    assert_eq!(status.as_code(), "PARTIAL");
    assert_ne!(
        status,
        TallyStatus::Passed,
        "有跳过项时结构通过不得冒充整体通过"
    );
}

/// ③ 含 ERROR 优先于 PARTIAL（skipped 存在也判 Failed）。
#[test]
fn error_severity_wins_over_partial() {
    let mut t = Tally::new();
    t.record_executed();
    t.record_error("义务 7 判定为反例，结论 DISPROVED");
    t.record_skip("另一义务定位不到", None);
    let (status, issues) = t.into_status();
    assert_eq!(
        status,
        TallyStatus::Failed,
        "ERROR 优先级高于 skipped→PARTIAL"
    );
    assert!(issues.iter().any(|i| i.severity == TallySeverity::Error));
}

/// 全执行、无跳过、无 ERROR → Passed。
#[test]
fn fully_executed_no_skip_is_passed() {
    let mut t = Tally::new();
    t.record_executed_n(3);
    let (status, issues) = t.into_status();
    assert_eq!(status, TallyStatus::Passed);
    assert_eq!(status.as_code(), "PASSED");
    assert!(issues.is_empty(), "无跳过、无错误时不应产出任何说明行");
}

/// ④ 变异必翻转：同一「已执行 + 有跳过」台账，删掉跳过行应从 PARTIAL 翻为 PASSED。
#[test]
fn mutation_removing_skip_flips_partial_to_passed() {
    // 基线：有跳过 → PARTIAL。
    let mut with_skip = Tally::new();
    with_skip.record_executed();
    with_skip.record_skip("定位不到", None);
    assert_eq!(with_skip.into_status().0, TallyStatus::Partial);

    // 变异：同样 executed 数但不记跳过 → 必翻为 PASSED（证明 skipped 确实参与裁决）。
    let mut without_skip = Tally::new();
    without_skip.record_executed();
    assert_eq!(without_skip.into_status().0, TallyStatus::Passed);

    // 变异：把 executed 归零（保留 skip）→ 必翻为 NOT_EXECUTED（证明 executed 是主闸）。
    let mut zero_exec = Tally::new();
    zero_exec.record_skip("定位不到", None);
    assert_eq!(zero_exec.into_status().0, TallyStatus::NotExecuted);
}

/// 空台账（既无执行也无跳过）仍是 NotExecuted，而非 Passed——守住「未跑=未执行」红线。
#[test]
fn empty_tally_is_not_executed_not_passed() {
    let (status, issues) = Tally::new().into_status();
    assert_eq!(status, TallyStatus::NotExecuted);
    assert!(issues.iter().any(|i| i.severity == TallySeverity::Error));
}
