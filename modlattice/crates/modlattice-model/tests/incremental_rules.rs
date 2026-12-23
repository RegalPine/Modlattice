//! MDP7-02（A14）增量失效纯规则测试（MLT-MODEL-POC-17 §8.3）。
//!
//! **判据**：
//! - **变更必触发**：任一变更类别（影响确定时）都产出可执行处置，绝不静默 UNCHANGED；
//! - **不确定影响显式标记**：`uncertain=true` 一律落 `Indeterminate`，优先于一切；
//! - **有界护栏**：受影响引用超 `MAX_IMPACT_REFS` → truncated 为真（runtime 侧据此 BLOCKED 非 OOM）；
//! - **可复现**：同输入同输出；
//! - **词表避让**：失效处置不含 FV 结论词，`Indeterminate` 带 `IMP_` 前缀区别诊断侧。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_model::{
    ChangeClass, InvalidationDecision, MAX_IMPACT_REFS, impact_refs_truncated, invalidation_rule,
};

#[test]
fn every_change_class_triggers_a_decision_never_silent_unchanged() {
    // 影响确定（uncertain=false）下，任何变更类别都产出触发失效或显式标注的处置，
    // 绝不返回静默 Unchanged（坐实「变更必触发影响分析」）。
    for change in ChangeClass::ALL {
        let decision = invalidation_rule(change, 0, false);
        assert_ne!(
            decision,
            InvalidationDecision::Unchanged,
            "{:?} 浅层变更被静默判为无影响",
            change
        );
        // 要么真触发失效动作，要么显式标不确定（二者必居其一）。
        assert!(decision.triggers_invalidation());
    }
}

#[test]
fn uncertain_impact_is_flagged_indeterminate_for_all_classes() {
    // 不确定影响优先：无论变更类别/深度，一律 Indeterminate（禁默认静默）。
    for change in ChangeClass::ALL {
        for depth in [0usize, 1, 5, 100] {
            assert_eq!(
                invalidation_rule(change, depth, true),
                InvalidationDecision::Indeterminate
            );
        }
    }
    // Indeterminate 不触发失效动作（仅显式标注，不擅自作废）。
    assert!(!InvalidationDecision::Indeterminate.triggers_invalidation());
}

#[test]
fn foundation_changes_force_full_revalidation() {
    // 假设/抽象是 soundness/保真根基，无论深浅一律全量重验。
    for change in [
        ChangeClass::AssumptionChanged,
        ChangeClass::AbstractionChanged,
    ] {
        for depth in [0usize, 2, 10] {
            assert_eq!(
                invalidation_rule(change, depth, false),
                InvalidationDecision::FullRevalidate,
                "{:?} 未升级为全量重验",
                change
            );
        }
    }
}

#[test]
fn constraint_change_reruns_only_affected_obligations() {
    // 约束变动仅触发受影响义务重跑，不级联结构（深度不改变这一处置）。
    for depth in [0usize, 2, 9] {
        assert_eq!(
            invalidation_rule(ChangeClass::ConstraintChanged, depth, false),
            InvalidationDecision::ObligationRerun
        );
    }
}

#[test]
fn deep_structural_impact_escalates_conservatively() {
    // 类型/依赖：浅层义务重跑，深层（>= 阈）保守升级为全量重验。
    assert_eq!(
        invalidation_rule(ChangeClass::TypeChanged, 0, false),
        InvalidationDecision::ObligationRerun
    );
    assert_eq!(
        invalidation_rule(ChangeClass::TypeChanged, MAX_IMPACT_DEPTH, false),
        InvalidationDecision::FullRevalidate
    );
    // 映射：浅层仅证据过期，深层升级全量。
    assert_eq!(
        invalidation_rule(ChangeClass::MappingChanged, 1, false),
        InvalidationDecision::ProofStale
    );
    assert_eq!(
        invalidation_rule(ChangeClass::MappingChanged, MAX_IMPACT_DEPTH, false),
        InvalidationDecision::FullRevalidate
    );
}

/// 与源码 `DEEP_IMPACT_DEPTH` 对齐的测试侧阈（深层升级边界）。
const MAX_IMPACT_DEPTH: usize = 3;

#[test]
fn bounded_guard_triggers_only_above_limit() {
    // 有界护栏：恰等于上界不截断，超过上界才截断（超限→runtime BLOCKED 非 OOM）。
    assert_eq!(MAX_IMPACT_REFS, 1_000);
    assert!(!impact_refs_truncated(MAX_IMPACT_REFS));
    assert!(impact_refs_truncated(MAX_IMPACT_REFS + 1));
    assert!(!impact_refs_truncated(0));
}

#[test]
fn rule_is_deterministic() {
    // 同输入两次同输出（可复现）。
    for change in ChangeClass::ALL {
        for depth in [0usize, 3, 7] {
            for uncertain in [true, false] {
                let a = invalidation_rule(change, depth, uncertain);
                let b = invalidation_rule(change, depth, uncertain);
                assert_eq!(a, b);
            }
        }
    }
}

#[test]
fn invalidation_vocabulary_lock_five_values_prefixed_indeterminate() {
    // 词表快照：InvalidationDecision 恰 5 值，全大写/下划线；Indeterminate 带 IMP_ 前缀
    // 以区别诊断侧 INDETERMINATE；触发失效的恰为 stale/rerun/full 三值。
    assert_eq!(InvalidationDecision::ALL.len(), 5);
    let labels: std::collections::BTreeSet<&str> = InvalidationDecision::ALL
        .iter()
        .map(|d| d.as_str())
        .collect();
    assert_eq!(labels.len(), 5, "as_str 存在重复");
    assert_eq!(
        InvalidationDecision::Indeterminate.as_str(),
        "IMP_INDETERMINATE"
    );
    for label in &labels {
        assert!(
            label.chars().all(|c| c.is_uppercase() || c == '_'),
            "{label} 词形不合规"
        );
    }
    let triggering: Vec<&str> = InvalidationDecision::ALL
        .iter()
        .filter(|d| d.triggers_invalidation())
        .map(|d| d.as_str())
        .collect();
    assert_eq!(
        triggering,
        vec!["PROOF_STALE", "OBLIGATION_RERUN", "FULL_REVALIDATE"]
    );
}

#[test]
fn change_class_vocabulary_lock_six_values() {
    assert_eq!(ChangeClass::ALL.len(), 6);
    let labels: std::collections::BTreeSet<&str> =
        ChangeClass::ALL.iter().map(|c| c.as_str()).collect();
    assert_eq!(labels.len(), 6, "as_str 存在重复");
    for label in &labels {
        assert!(
            label.ends_with("_CHANGED"),
            "{label} 应为 *_CHANGED 语义标签"
        );
    }
}
