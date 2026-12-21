//! FVP3-03 结果语义引擎真断言测试。
//!
//! 规范来源：MLT-PLAN-FV-001 §6 FVP3-03「§9.4 映射逐条；§9.3 八码各一条负例；
//! prohibitions 变异必非法（TIMEOUT→DISPROVED、BOUNDED_PASS→PROVED、SAT→PROVED、
//! evidence=VALID 但必要条件未满足仍判 PROVED）」。判据母源 MLT-FV-CORE-IMPL-001 §9.1/
//! §9.2/§9.3、MLT-FV-CORE-002 §5.2（9 值 logical_result）/§5.5（completeness）。
//! 说明：§9.4 表格把 MODEL_SATISFIABILITY 写作 CONSISTENT/INCONSISTENT，但 §5.2 权威枚举
//! 无此二值，契约 YAML 依 §5.2 映射为 SATISFIABLE/UNSATISFIABLE（单一真源），本测试按 YAML 断言。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use modlattice_formal::result_semantics::{
    MapError, MappingOutcome, RawInput, ResultSemanticEngine, RuleSet,
};

/// 全「良好」字段（各门控通过），仅外部条件由调用方声明。
fn good<'a>(
    engine: &ResultSemanticEngine,
    query: &'a str,
    raw: &'a str,
    attested: &'a BTreeSet<String>,
) -> RawInput<'a> {
    let _ = engine;
    RawInput {
        query_semantics: query,
        raw_engine_result: raw,
        completeness: "COMPLETE",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: attested,
    }
}

fn attest(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|s| (*s).to_string()).collect()
}

fn engine() -> ResultSemanticEngine {
    ResultSemanticEngine::load().expect("3 份映射规则应可加载")
}

#[test]
fn loads_three_rule_sets() {
    assert_eq!(engine().set_count(), 3, "应加载 3 份 result-mapping 规则集");
}

#[test]
fn implication_unsat_proved_when_all_gates_pass() {
    let e = engine();
    let att = attest(&[
        "baseline_matches_target",
        "mapping_rule_is_valid",
        "no_unresolved_critical_conflict",
    ]);
    let input = good(&e, "IMPLICATION_COUNTEREXAMPLE", "UNSAT", &att);
    match e.map(&input) {
        MappingOutcome::Mapped {
            logical_result,
            mapping_rule_id,
            decision_trace,
            ..
        } => {
            assert_eq!(logical_result, "PROVED");
            assert_eq!(mapping_rule_id, "implication-unsat-to-proved");
            assert!(decision_trace.contains(&"EVIDENCE_REQUIREMENTS_SATISFIED".to_string()));
        }
        other => panic!("期望 PROVED，实际 {other:?}"),
    }
}

#[test]
fn implication_sat_disproved_when_counterexample_attested() {
    let e = engine();
    let att = attest(&[
        "counterexample_is_valid",
        "counterexample_matches_target_semantics",
    ]);
    let input = good(&e, "IMPLICATION_COUNTEREXAMPLE", "SAT", &att);
    assert_mapped(e.map(&input), "DISPROVED");
}

#[test]
fn model_satisfiability_maps_to_query_layer_results() {
    // §5.2：查询层结果 SATISFIABLE/UNSATISFIABLE（非 PROVED/DISPROVED）。
    let e = engine();
    let empty = BTreeSet::new();
    assert_mapped(
        e.map(&good(&e, "MODEL_SATISFIABILITY", "SAT", &empty)),
        "SATISFIABLE",
    );
    assert_mapped(
        e.map(&good(&e, "MODEL_SATISFIABILITY", "UNSAT", &empty)),
        "UNSATISFIABLE",
    );
    assert_mapped(
        e.map(&good(&e, "PROPERTY_SATISFIABILITY", "UNSAT", &empty)),
        "UNSATISFIABLE",
    );
}

#[test]
fn bounded_timeout_unsupported_stay_bounded() {
    let e = engine();
    let empty = BTreeSet::new();
    // TIMEOUT → UNKNOWN（不得为 DISPROVED）。
    let out = e.map(&good(&e, "MODEL_SATISFIABILITY", "TIMEOUT", &empty));
    assert_mapped(out, "UNKNOWN");
    // UNSUPPORTED → UNSUPPORTED。
    assert_mapped(
        e.map(&good(&e, "MODEL_SATISFIABILITY", "UNSUPPORTED", &empty)),
        "UNSUPPORTED",
    );
    // BOUNDED_PASS（声明边界条件后）→ BOUNDED_PASS（不得升 PROVED）。
    let att = attest(&["bounded_scope_is_recorded"]);
    assert_mapped(
        e.map(&good(&e, "MODEL_SATISFIABILITY", "BOUNDED_PASS", &att)),
        "BOUNDED_PASS",
    );
}

#[test]
fn unsupported_query_semantics_code() {
    let e = engine();
    let empty = BTreeSet::new();
    let input = good(&e, "TOTALLY_UNKNOWN_QUERY", "SAT", &empty);
    assert_rejected(e.map(&input), MapError::UnsupportedQuerySemantics);
}

#[test]
fn unsound_translation_code() {
    let e = engine();
    let att = attest(&[
        "baseline_matches_target",
        "mapping_rule_is_valid",
        "no_unresolved_critical_conflict",
    ]);
    let mut input = good(&e, "IMPLICATION_COUNTEREXAMPLE", "UNSAT", &att);
    input.semantic_translation = "LOSSY";
    assert_rejected(e.map(&input), MapError::UnsoundTranslation);
}

#[test]
fn unresolved_assumption_code() {
    let e = engine();
    let att = attest(&[
        "baseline_matches_target",
        "mapping_rule_is_valid",
        "no_unresolved_critical_conflict",
    ]);
    let mut input = good(&e, "IMPLICATION_COUNTEREXAMPLE", "UNSAT", &att);
    input.assumption_status = "UNRESOLVED";
    assert_rejected(e.map(&input), MapError::UnresolvedAssumption);
}

#[test]
fn incomplete_result_code() {
    let e = engine();
    let att = attest(&[
        "baseline_matches_target",
        "mapping_rule_is_valid",
        "no_unresolved_critical_conflict",
    ]);
    let mut input = good(&e, "IMPLICATION_COUNTEREXAMPLE", "UNSAT", &att);
    input.completeness = "PARTIAL";
    assert_rejected(e.map(&input), MapError::IncompleteResult);
}

#[test]
fn stale_result_code() {
    let e = engine();
    let att = attest(&[
        "baseline_matches_target",
        "mapping_rule_is_valid",
        "no_unresolved_critical_conflict",
    ]);
    let mut input = good(&e, "IMPLICATION_COUNTEREXAMPLE", "UNSAT", &att);
    input.applicability = "STALE";
    assert_rejected(e.map(&input), MapError::StaleResult);
}

#[test]
fn invalid_evidence_code() {
    let e = engine();
    let att = attest(&[
        "baseline_matches_target",
        "mapping_rule_is_valid",
        "no_unresolved_critical_conflict",
    ]);
    let mut input = good(&e, "IMPLICATION_COUNTEREXAMPLE", "UNSAT", &att);
    input.evidence_status = "INVALID";
    assert_rejected(e.map(&input), MapError::InvalidEvidence);
}

#[test]
fn ambiguous_result_mapping_code() {
    // 注入两条同 (query,raw) 的合成规则触发歧义。
    let yaml = r#"
mapping_rule_set:
  set_id: synth-ambiguous
  version: 1.0.0
  rules:
    - rule_id: dup-a
      input: {query_semantics: DUP_QUERY, raw_result: DUP_RAW}
      output: {logical_result: PROVED}
    - rule_id: dup-b
      input: {query_semantics: DUP_QUERY, raw_result: DUP_RAW}
      output: {logical_result: DISPROVED}
"#;
    let set = RuleSet::from_yaml(yaml, "synth-ambiguous").expect("合成规则应可解析");
    let e = ResultSemanticEngine::from_rule_sets(vec![set]);
    let empty = BTreeSet::new();
    let input = good(&e, "DUP_QUERY", "DUP_RAW", &empty);
    assert_rejected(e.map(&input), MapError::AmbiguousResultMapping);
}

#[test]
fn forbidden_upgrade_sat_to_proved_is_conflict() {
    // §11.2/§5.2 变异：合成规则把 SAT 直接映射 PROVED → MAPPING_RULE_CONFLICT。
    let e = synth_output_rule("SAT", "PROVED");
    let empty = BTreeSet::new();
    let input = good(&e, "SYNTH_Q", "SAT", &empty);
    assert_rejected(e.map(&input), MapError::MappingRuleConflict);
}

#[test]
fn forbidden_upgrade_bounded_pass_to_proved_is_conflict() {
    let e = synth_output_rule("BOUNDED_PASS", "PROVED");
    let empty = BTreeSet::new();
    let input = good(&e, "SYNTH_Q", "BOUNDED_PASS", &empty);
    assert_rejected(e.map(&input), MapError::MappingRuleConflict);
}

#[test]
fn forbidden_upgrade_timeout_to_disproved_is_conflict() {
    // §11.2 重点负例 #10：TIMEOUT→DISPROVED 非法。
    let e = synth_output_rule("TIMEOUT", "DISPROVED");
    let empty = BTreeSet::new();
    let input = good(&e, "SYNTH_Q", "TIMEOUT", &empty);
    assert_rejected(e.map(&input), MapError::MappingRuleConflict);
}

#[test]
fn evidence_valid_but_condition_unmet_is_not_proved() {
    // §11.2 重点负例 #11 + §9.2 note：evidence_status=VALID 但假设未消解，不得判 PROVED。
    let e = engine();
    let att = attest(&[
        "baseline_matches_target",
        "mapping_rule_is_valid",
        "no_unresolved_critical_conflict",
    ]);
    let mut input = good(&e, "IMPLICATION_COUNTEREXAMPLE", "UNSAT", &att);
    input.evidence_status = "VALID";
    input.assumption_status = "UNRESOLVED";
    match e.map(&input) {
        MappingOutcome::Mapped { logical_result, .. } => {
            assert_ne!(logical_result, "PROVED", "条件未满足却判 PROVED（假通过）")
        }
        MappingOutcome::Rejected { error, .. } => {
            assert_eq!(error, MapError::UnresolvedAssumption);
        }
    }
}

/// 构造「单条合成规则：SYNTH_Q + raw -> 指定输出（无外部条件、无证据要求）」。
fn synth_output_rule(raw: &str, logical: &str) -> ResultSemanticEngine {
    let yaml = format!(
        r#"
mapping_rule_set:
  set_id: synth-conflict
  version: 1.0.0
  rules:
    - rule_id: synth-rule
      input: {{query_semantics: SYNTH_Q, raw_result: {raw}}}
      output: {{logical_result: {logical}}}
"#
    );
    let set = RuleSet::from_yaml(&yaml, "synth-conflict").expect("合成规则应可解析");
    ResultSemanticEngine::from_rule_sets(vec![set])
}

fn assert_mapped(outcome: MappingOutcome, expect: &str) {
    match outcome {
        MappingOutcome::Mapped { logical_result, .. } => {
            assert_eq!(logical_result, expect, "映射结论不符")
        }
        other => panic!("期望映射为 {expect}，实际 {other:?}"),
    }
}

fn assert_rejected(outcome: MappingOutcome, expect: MapError) {
    match outcome {
        MappingOutcome::Rejected { error, .. } => assert_eq!(
            error,
            expect,
            "错误码不符：期望 {} 实际 {}",
            expect.as_code(),
            error.as_code()
        ),
        other => panic!("期望被拒（{}），实际 {other:?}", expect.as_code()),
    }
}
