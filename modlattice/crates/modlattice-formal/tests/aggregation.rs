//! FVP3-04 聚合引擎真断言测试。
//!
//! 规范来源：MLT-PLAN-FV-001 §6 FVP3-04「§10.3 九场景各一条；确定性 §10.4 乱序两次摘要
//! 相等；禁止项负例（多数投票产 PROVED、不完整分解产 PROVED）」。判据母源
//! MLT-FV-CORE-IMPL-001 §10.1~§10.4、MLT-FV-CORE-002 §6.1/§6.2/§13.3、C-021（禁多数投票）。
//! 结论与轨迹取自契约 `aggregation-*.yaml`（单一真源），本测试只驱动 `AggregationInput`。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};

use modlattice_formal::aggregation::{AggregationEngine, AggregationInput};

/// 构造输入（target 类型 + 子结果集）。
fn input<'a>(target: &'a str, children: &[(&str, &str)]) -> AggregationInput<'a> {
    let mut child_results = BTreeMap::new();
    for (id, r) in children {
        child_results.insert((*id).to_string(), (*r).to_string());
    }
    AggregationInput {
        target_type: target,
        child_results,
        ..AggregationInput::default()
    }
}

/// 追加标志位。
fn with_flags<'a>(mut inp: AggregationInput<'a>, flags: &[&str]) -> AggregationInput<'a> {
    inp.flags = flags
        .iter()
        .map(|s| (*s).to_string())
        .collect::<BTreeSet<_>>();
    inp
}

fn engine() -> AggregationEngine {
    AggregationEngine::load().expect("2 份聚合策略应可加载")
}

fn result_of(inp: &AggregationInput<'_>) -> String {
    engine().aggregate(inp).expect("聚合应成功").logical_result
}

#[test]
fn loads_two_policies() {
    assert_eq!(engine().policy_count(), 2, "应加载 2 份聚合策略");
}

#[test]
fn scenario1_all_discharged_proved() {
    // 场景 1：全部必要子义务已证明 + 分解完整 → PROVED。
    let inp = with_flags(
        input("ProofObligation", &[("a", "PROVED"), ("b", "PROVED")]),
        &["decomposition_complete"],
    );
    assert_eq!(result_of(&inp), "PROVED");
}

#[test]
fn scenario2_one_refuted_disproved() {
    // 场景 2：至少一个必要子义务被反驳 → DISPROVED。
    let inp = input("ProofObligation", &[("a", "PROVED"), ("b", "DISPROVED")]);
    assert_eq!(result_of(&inp), "DISPROVED");
}

#[test]
fn scenario3_unknown_child() {
    // 场景 3：存在 UNKNOWN 子义务（已处理完）→ UNKNOWN。
    let inp = with_flags(
        input("ProofObligation", &[("a", "PROVED"), ("b", "UNKNOWN")]),
        &["all_required_children_processed"],
    );
    assert_eq!(result_of(&inp), "UNKNOWN");
}

#[test]
fn scenario4_blocked_child() {
    // 场景 4：存在 BLOCKED 子义务 → BLOCKED（不得并入 UNKNOWN，见 prohibitions）。
    let inp = input("ProofObligation", &[("a", "PROVED"), ("b", "BLOCKED")]);
    assert_eq!(result_of(&inp), "BLOCKED");
}

#[test]
fn scenario5_unsupported_child() {
    // 场景 5：存在 UNSUPPORTED 子义务 → UNSUPPORTED。
    let inp = input("ProofObligation", &[("a", "PROVED"), ("b", "UNSUPPORTED")]);
    assert_eq!(result_of(&inp), "UNSUPPORTED");
}

#[test]
fn scenario6_incomplete_children() {
    // 场景 6：存在未完成子义务 → PARTIALLY_PROVED（未满足 all-PROVED+分解完整）。
    let inp = with_flags(
        input("ProofObligation", &[("a", "PROVED")]),
        &["required_children_incomplete"],
    );
    assert_eq!(result_of(&inp), "PARTIALLY_PROVED");
}

#[test]
fn scenario7_dependency_cycle_is_conflict() {
    // 场景 7：依赖图有环 → CONFLICT。
    let mut inp = input(
        "FormalProperty",
        &[("a", "DISCHARGED"), ("b", "DISCHARGED")],
    );
    let mut deps = BTreeMap::new();
    deps.insert("a".to_string(), vec!["b".to_string()]);
    deps.insert("b".to_string(), vec!["a".to_string()]);
    inp.dependencies = deps;
    assert_eq!(result_of(&inp), "CONFLICT");
}

#[test]
fn scenario8_version_stale() {
    // 场景 8：子义务版本失效 → UNKNOWN（不得沿用过期结论）。
    let mut inp = input("ProofObligation", &[("a", "PROVED")]);
    inp.version_stale = true;
    assert_eq!(result_of(&inp), "UNKNOWN");
}

#[test]
fn scenario9_multi_engine_conflict_is_not_majority_vote() {
    // 场景 9 / C-021：多引擎冲突 → CONFLICT，即便多数为 PROVED 也不得判 PROVED。
    let mut inp = with_flags(
        input(
            "ProofObligation",
            &[
                ("a", "PROVED"),
                ("b", "PROVED"),
                ("c", "PROVED"),
                ("d", "DISPROVED"),
            ],
        ),
        &["decomposition_complete"],
    );
    inp.engine_conflict = true;
    assert_eq!(result_of(&inp), "CONFLICT");
}

#[test]
fn property_all_obligations_discharged_proved() {
    // 形式属性：分解完整 + 全部必要义务已消除 → PROVED。
    let inp = with_flags(
        input("FormalProperty", &[]),
        &[
            "decomposition_complete",
            "all_required_obligations_discharged",
        ],
    );
    assert_eq!(result_of(&inp), "PROVED");
}

#[test]
fn property_valid_counterexample_disproved() {
    let inp = with_flags(
        input("FormalProperty", &[]),
        &["valid_counterexample_exists"],
    );
    assert_eq!(result_of(&inp), "DISPROVED");
}

#[test]
fn incomplete_decomposition_is_not_proved() {
    // 禁止项负例：分解不完整（缺 decomposition_complete）→ 不得 PROVED。
    let inp = with_flags(
        input("FormalProperty", &[]),
        &["all_required_obligations_discharged"],
    );
    assert_ne!(result_of(&inp), "PROVED", "不完整分解被判 PROVED（假通过）");
}

#[test]
fn determinism_same_input_equal_digest() {
    // §10.4：乱序插入同一子集合，两次聚合结论/轨迹/摘要完全相等。
    let children_a = [("o3", "PROVED"), ("o1", "PROVED"), ("o2", "UNKNOWN")];
    let children_b = [("o2", "UNKNOWN"), ("o3", "PROVED"), ("o1", "PROVED")];
    let inp_a = with_flags(
        input("ProofObligation", &children_a),
        &["all_required_children_processed"],
    );
    let inp_b = with_flags(
        input("ProofObligation", &children_b),
        &["all_required_children_processed"],
    );
    let d1 = engine().aggregate(&inp_a).expect("聚合应成功");
    let d2 = engine().aggregate(&inp_b).expect("聚合应成功");
    assert_eq!(d1, d2, "乱序输入产出不同决策（击穿确定性）");
    assert_eq!(
        d1.decision_digest(),
        d2.decision_digest(),
        "同输入两次 ContentDigest 摘要不等"
    );
    // 稳定 input_result_ids（按 object_id 排序）。
    assert_eq!(d1.input_result_ids, vec!["o1", "o2", "o3"]);
}
