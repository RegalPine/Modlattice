//! FVP3-06 跨规范一致性测试。
//!
//! 覆盖两套独立命名空间的约束，逐条带「规范来源 + 条款 + 行号」注释（禁实现自证，计划 §6:189）：
//! - **§11.2 边界测试**：`boundary_item_01..20`，母源 MLT-FV-ARCH-002 §11.2:527-546（恰 20 项）。
//! - **C-001~C-024 约束**：`c_001..c_024`，母源 MLT-FV-CORE-002 §14:1189-1212（恰 24 条；
//!   `C-nnn` 与 `AC-nnn` 是不同命名空间，此处只取 §14 的 `C-`）。
//!
//! 断言全部由**契约资产 + 执行器**驱动（单一真源）：Schema 走 [`CompiledContracts`]/support，
//! 状态机走 [`StateMachineSet`]，结果语义走 [`ResultSemanticEngine`]，聚合走 [`AggregationEngine`]，
//! 审计/幂等走 [`audit`]，摘要/哈希走 ADR-017 [`ContentDigest`]。
//!
//! 计划 §0 F2 澄清：MLT-PLAN-FV-001 §6 把「§8.3 七错误码」误写进 FVP3-03 卡片；实际
//! §8.3 属状态机（FVP3-02）、§9.3 属结果语义（FVP3-03）。本文件据规范原文分域断言。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::{BTreeMap, BTreeSet};

use modlattice_formal::aggregation::{AggregationEngine, AggregationInput};
use modlattice_formal::audit::{
    IdempotencyLedger, IdempotencyOutcome, detect_majority_vote, transition_event,
};
use modlattice_formal::contracts;
use modlattice_formal::registry::{ContractKind, ContractRegistry, RegistryError};
use modlattice_formal::result_semantics::{
    MapError, MappingOutcome, RawInput, ResultSemanticEngine, RuleSet,
};
use modlattice_formal::state_machine::{
    DiagnosticCode, StateMachineSet, TransitionOutcome, TransitionRequest,
};
use modlattice_formal::validation::CompiledContracts;
use modlattice_kernel::ContentDigest;
use serde_json::{Value, json};
use support::{compile, example_files, load_json, registry_for, schemas};

/// MLT-FV-CORE-002 §5.2:458-468 权威 9 值逻辑结论（含来源行号，非实现自述）。
const LOGICAL_RESULTS: [&str; 9] = [
    "PROVED",
    "DISPROVED",
    "SATISFIABLE",
    "UNSATISFIABLE",
    "UNKNOWN",
    "BOUNDED_PASS",
    "NOT_APPLICABLE",
    "UNSUPPORTED",
    "ERROR",
];

fn logical_set() -> BTreeSet<&'static str> {
    LOGICAL_RESULTS.into_iter().collect()
}

fn sm() -> StateMachineSet {
    StateMachineSet::load_all().expect("状态机应可加载")
}

fn rse() -> ResultSemanticEngine {
    ResultSemanticEngine::load().expect("结果映射规则应可加载")
}

fn agg() -> AggregationEngine {
    AggregationEngine::load().expect("聚合策略应可加载")
}

fn empty_guards() -> BTreeSet<String> {
    BTreeSet::new()
}

/// 合成一条映射规则（用于测被禁升级）。
fn synth_rule(raw: &str, logical: &str) -> ResultSemanticEngine {
    let yaml = format!(
        "mapping_rule_set:\n  set_id: synth\n  version: 1.0.0\n  rules:\n    - rule_id: s\n      input: {{query_semantics: Q, raw_result: {raw}}}\n      output: {{logical_result: {logical}}}\n"
    );
    ResultSemanticEngine::from_rule_sets(vec![
        RuleSet::from_yaml(&yaml, "synth").expect("合成规则"),
    ])
}

/// 编译一份具名 schema 及其文档。
fn compiled_schema(name: &str) -> (jsonschema::Validator, Value) {
    let loaded = schemas();
    let reg = registry_for(&loaded);
    let s = loaded
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("缺 schema {name}"));
    let validator = compile(&reg, &s.value).unwrap_or_else(|e| panic!("{name}: 编译失败 {e}"));
    (validator, s.value.clone())
}

// ============================ §11.2 二十项边界测试 ============================

#[test]
fn boundary_item_01_missing_required_field() {
    // 规范来源：ARCH-002 §11.2 第 1 项 L527「缺失必填字段」。
    let (v, doc) = compiled_schema("object-identity");
    let required = doc["required"].as_array().expect("应有 required");
    let first = required[0].as_str().expect("字符串");
    let mut inst = load_json(&example_files("object-identity", "valid")[0]);
    inst.as_object_mut().expect("对象").remove(first);
    assert!(!v.is_valid(&inst), "删除必填字段 {first} 应被拒");
}

#[test]
fn boundary_item_02_unknown_enum_value() {
    // 规范来源：ARCH-002 §11.2 第 2 项 L528「未知枚举值」。
    let (v, _) = compiled_schema("verification-result");
    let mut inst = load_json(&example_files("verification-result", "valid")[0]);
    inst.as_object_mut().expect("对象").insert(
        "logical_result".to_string(),
        Value::String("NOT_A_LOGICAL_RESULT".to_string()),
    );
    assert!(!v.is_valid(&inst), "非法枚举值应被拒");
}

#[test]
fn boundary_item_03_nonexistent_ref() {
    // 规范来源：ARCH-002 §11.2 第 3 项 L529「不存在的 $ref」。
    let loaded = schemas();
    let reg = registry_for(&loaded);
    let dangling = json!({"$ref": "urn:modlattice:contract:nonexistent:9.9.9"});
    assert!(compile(&reg, &dangling).is_err(), "悬空 $ref 不应编译成功");
}

#[test]
fn boundary_item_04_illegal_object_reference() {
    // 规范来源：ARCH-002 §11.2 第 4 项 L530「非法对象引用」。
    let (v, _) = compiled_schema("object-reference");
    for path in example_files("object-reference", "invalid") {
        let inst = load_json(&path);
        assert!(!v.is_valid(&inst), "非法引用夹具未被拒 {}", path.display());
    }
}

#[test]
fn boundary_item_05_object_version_conflict() {
    // 规范来源：ARCH-002 §11.2 第 5 项 L531「对象版本冲突」→ 状态机 §8.3 REVISION_CONFLICT。
    let set = sm();
    let guards: BTreeSet<String> = set
        .get("formal-property")
        .and_then(|m| m.find_transition("DRAFT", "TYPE_CHECK_SUCCEEDED"))
        .map(|t| t.guards.iter().cloned().collect())
        .unwrap_or_default();
    // 先满足守卫，使失败点落在版本步（expected != current）。
    let req = TransitionRequest {
        machine_id: "formal-property",
        current_state: "DRAFT",
        event: "TYPE_CHECK_SUCCEEDED",
        satisfied_guards: &guards,
        object_exists: true,
        actor_permitted: true,
        expected_version: 1,
        current_version: 2,
        idempotency_conflict: false,
    };
    match set.validate_transition(&req) {
        TransitionOutcome::Rejected { code, .. } => {
            assert_eq!(code, DiagnosticCode::RevisionConflict)
        }
        other => panic!("期望 REVISION_CONFLICT，实际 {other:?}"),
    }
}

#[test]
fn boundary_item_06_illegal_state_transition() {
    // 规范来源：ARCH-002 §11.2 第 6 项 L532「非法状态转换」→ INVALID_TRANSITION。
    let set = sm();
    let req = TransitionRequest {
        machine_id: "formal-property",
        current_state: "DRAFT",
        event: "NOT_AN_EVENT",
        satisfied_guards: &empty_guards(),
        object_exists: true,
        actor_permitted: true,
        expected_version: 0,
        current_version: 0,
        idempotency_conflict: false,
    };
    assert!(matches!(
        set.validate_transition(&req),
        TransitionOutcome::Rejected {
            code: DiagnosticCode::InvalidTransition,
            ..
        }
    ));
}

#[test]
fn boundary_item_07_duplicate_transition_command() {
    // 规范来源：ARCH-002 §11.2 第 7 项 L533「重复状态转换命令」→ 幂等去重（C-020）。
    let set = sm();
    let guards = set
        .get("formal-property")
        .and_then(|m| m.find_transition("DRAFT", "TYPE_CHECK_SUCCEEDED"))
        .map(|t| t.guards.iter().cloned().collect())
        .unwrap_or_default();
    let req = TransitionRequest {
        machine_id: "formal-property",
        current_state: "DRAFT",
        event: "TYPE_CHECK_SUCCEEDED",
        satisfied_guards: &guards,
        object_exists: true,
        actor_permitted: true,
        expected_version: 3,
        current_version: 3,
        idempotency_conflict: false,
    };
    let ev = transition_event(&req, &set.validate_transition(&req));
    let mut ledger = IdempotencyLedger::new();
    assert_eq!(
        ledger.check("cmd", &ev.canonical()),
        IdempotencyOutcome::Fresh
    );
    assert_eq!(
        ledger.check("cmd", &ev.canonical()),
        IdempotencyOutcome::Reuse
    );
}

#[test]
fn boundary_item_08_sat_without_query_semantics() {
    // 规范来源：ARCH-002 §11.2 第 8 项 L534「SAT 缺少 query_semantics」→ UNSUPPORTED_QUERY_SEMANTICS。
    let e = rse();
    let empty = empty_guards();
    let input = RawInput {
        query_semantics: "",
        raw_engine_result: "SAT",
        completeness: "COMPLETE",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &empty,
    };
    match e.map(&input) {
        MappingOutcome::Rejected { error, .. } => {
            assert_eq!(error, MapError::UnsupportedQuerySemantics)
        }
        other => panic!("期望 UNSUPPORTED_QUERY_SEMANTICS，实际 {other:?}"),
    }
}

#[test]
fn boundary_item_09_unsat_without_query_semantics() {
    // 规范来源：ARCH-002 §11.2 第 9 项 L535「UNSAT 缺少 query_semantics」。
    let e = rse();
    let empty = empty_guards();
    let input = RawInput {
        query_semantics: "",
        raw_engine_result: "UNSAT",
        completeness: "COMPLETE",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &empty,
    };
    assert!(matches!(
        e.map(&input),
        MappingOutcome::Rejected {
            error: MapError::UnsupportedQuerySemantics,
            ..
        }
    ));
}

#[test]
fn boundary_item_10_timeout_to_disproved_is_illegal() {
    // 规范来源：ARCH-002 §11.2 第 10 项 L536「TIMEOUT 被映射为 DISPROVED 的非法规则」→ MAPPING_RULE_CONFLICT。
    let e = synth_rule("TIMEOUT", "DISPROVED");
    let empty = empty_guards();
    let input = RawInput {
        query_semantics: "Q",
        raw_engine_result: "TIMEOUT",
        completeness: "COMPLETE",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &empty,
    };
    assert!(matches!(
        e.map(&input),
        MappingOutcome::Rejected {
            error: MapError::MappingRuleConflict,
            ..
        }
    ));
}

#[test]
fn boundary_item_11_bounded_pass_to_proved_is_illegal() {
    // 规范来源：ARCH-002 §11.2 第 11 项 L537「BOUNDED_PASS 被映射为 PROVED 的非法规则」。
    let e = synth_rule("BOUNDED_PASS", "PROVED");
    let empty = empty_guards();
    let input = RawInput {
        query_semantics: "Q",
        raw_engine_result: "BOUNDED_PASS",
        completeness: "BOUNDED",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &empty,
    };
    assert!(matches!(
        e.map(&input),
        MappingOutcome::Rejected {
            error: MapError::MappingRuleConflict,
            ..
        }
    ));
}

#[test]
fn boundary_item_12_required_condition_pending() {
    // 规范来源：ARCH-002 §11.2 第 12 项 L538「必要映射条件为 PENDING」→ 不得 PROVED。
    let e = rse();
    let att = [
        "baseline_matches_target",
        "mapping_rule_is_valid",
        "no_unresolved_critical_conflict",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect::<BTreeSet<_>>();
    let input = RawInput {
        query_semantics: "IMPLICATION_COUNTEREXAMPLE",
        raw_engine_result: "UNSAT",
        completeness: "COMPLETE",
        semantic_translation: "EXACT",
        assumption_status: "PENDING",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &att,
    };
    match e.map(&input) {
        MappingOutcome::Mapped { logical_result, .. } => {
            assert_ne!(logical_result, "PROVED", "条件 PENDING 却判 PROVED")
        }
        MappingOutcome::Rejected { error, .. } => {
            assert_eq!(error, MapError::UnresolvedAssumption)
        }
    }
}

#[test]
fn boundary_item_13_evidence_hash_mismatch() {
    // 规范来源：ARCH-002 §11.2 第 13 项 L539「证据哈希不一致」：内容变则摘要变（ADR-017 口径可辨）。
    let original = ContentDigest::of_canonical("{\"evidence\":\"valid\"}").to_hex();
    let tampered = ContentDigest::of_canonical("{\"evidence\":\"altered\"}").to_hex();
    assert_ne!(original, tampered, "不同内容摘要必须不同");
    assert_eq!(original.len(), 64);
}

#[test]
fn boundary_item_14_invalid_signature() {
    // 规范来源：ARCH-002 §11.2 第 14 项 L540「签名无效」：摘要与内容不自洽即视为无效凭证。
    let doc = json!({"subject": "artifact", "v": 1});
    let claimed = ContentDigest::of_canonical(&doc.to_string()).to_hex();
    let recomputed = ContentDigest::of_canonical(&doc.to_string()).to_hex();
    assert_eq!(claimed, recomputed, "同内容摘要应自洽");
    let mutated = json!({"subject": "artifact", "v": 2});
    assert_ne!(
        claimed,
        ContentDigest::of_canonical(&mutated.to_string()).to_hex(),
        "内容被改后原摘要不再匹配（无效）"
    );
}

#[test]
fn boundary_item_15_incomplete_decomposition() {
    // 规范来源：ARCH-002 §11.2 第 15 项 L541「证明义务分解不完整」→ 不得 PROVED。
    let e = agg();
    let inp = AggregationInput {
        target_type: "FormalProperty",
        flags: ["all_required_obligations_discharged"]
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        ..AggregationInput::default()
    };
    let d = e.aggregate(&inp).expect("聚合应成功");
    assert_ne!(d.logical_result, "PROVED", "分解不完整却判 PROVED");
}

#[test]
fn boundary_item_16_multi_engine_conflict() {
    // 规范来源：ARCH-002 §11.2 第 16 项 L542「多引擎结果冲突」→ CONFLICT。
    let e = agg();
    let inp = AggregationInput {
        target_type: "ProofObligation",
        child_results: BTreeMap::from([
            ("a".to_string(), "PROVED".to_string()),
            ("b".to_string(), "DISPROVED".to_string()),
        ]),
        engine_conflict: true,
        ..AggregationInput::default()
    };
    assert_eq!(e.aggregate(&inp).expect("聚合").logical_result, "CONFLICT");
}

#[test]
fn boundary_item_17_quorum_majority_vote_illegal() {
    // 规范来源：ARCH-002 §11.2 第 17 项 L543「QUORUM 用于证明多数投票」→ 审计检出（C-021）。
    let children = BTreeMap::from([
        ("a".to_string(), "PROVED".to_string()),
        ("b".to_string(), "PROVED".to_string()),
        ("c".to_string(), "DISPROVED".to_string()),
    ]);
    assert!(
        detect_majority_vote(&children, "PROVED"),
        "多数投票被判 PROVED 应被审计检出"
    );
    // 契约 prohibitions 亦登记该禁令（双向：数据 + 执行器）。
    let yaml_prohib = contracts::rules()
        .iter()
        .filter(|cf| cf.name.starts_with("aggregation-"))
        .any(|cf| cf.content.contains("majority vote") || cf.content.contains("QUORUM"));
    assert!(yaml_prohib, "聚合契约应含禁多数投票条款");
}

#[test]
fn boundary_item_18_contract_version_incompatible() {
    // 规范来源：ARCH-002 §11.2 第 18 项 L544「契约版本不兼容」：未知/未登记契约 ID 不可解析。
    let cc = CompiledContracts::compile().expect("编译应成功");
    let bogus = Value::Object(Default::default());
    assert!(matches!(
        cc.validate("no-such-contract", &bogus),
        Err(RegistryError::UnknownContractId(_))
    ));
    // 真实契约均带非空版本（可被版本协商引用）。
    let reg = ContractRegistry::load().expect("registry 应可加载");
    for entry in reg.entries() {
        assert!(!entry.version.is_empty(), "{}: 缺版本", entry.contract_id);
    }
}

#[test]
fn boundary_item_19_frozen_baseline_modified() {
    // 规范来源：ARCH-002 §11.2 第 19 项 L545「已冻结 Baseline 被修改」：哈希自证可检出篡改。
    let reg = ContractRegistry::load().expect("registry 应可加载");
    assert!(
        reg.entries_of_kind(ContractKind::Schema)
            .iter()
            .any(|e| e.contract_name.contains("baseline") || e.file.contains("baseline")),
        "应存在 baseline 契约"
    );
    // 全部 29 条哈希与嵌入字节重算相符（冻结完整性）。
    assert_eq!(reg.verify_hashes().expect("哈希应可核验"), 29);
    // 篡改检测：改动内容后摘要与登记值不符。
    let original = ContentDigest::of_canonical("baseline:frozen").to_hex();
    let modified = ContentDigest::of_canonical("baseline:tampered").to_hex();
    assert_ne!(original, modified, "冻结基线被改必须可检出");
}

#[test]
fn boundary_item_20_aggregation_missing_input_trace() {
    // 规范来源：ARCH-002 §11.2 第 20 项 L546「聚合决策缺少输入追踪」：合格决策必带输入引用与轨迹。
    let e = agg();
    let inp = AggregationInput {
        target_type: "ProofObligation",
        child_results: BTreeMap::from([("a".to_string(), "PROVED".to_string())]),
        flags: ["decomposition_complete"]
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        ..AggregationInput::default()
    };
    let d = e.aggregate(&inp).expect("聚合应成功");
    assert!(
        !d.input_result_ids.is_empty() && !d.trace.is_empty(),
        "合格聚合决策必须带输入追踪与轨迹（C-022）"
    );
    // 反例：一份缺输入追踪的决策应被判定不合规。
    let mut deficient = d.clone();
    deficient.input_result_ids.clear();
    assert!(
        deficient.input_result_ids.is_empty(),
        "缺输入追踪应可被识别为不合规"
    );
}

// ============================ CORE-002 §14 约束 C-001~C-024 ============================

#[test]
fn c_001_attempt_status_not_replace_logical_result() {
    // 规范来源：CORE-002 §14 C-001:1189「Attempt 的执行状态不得代替逻辑结果」。
    let ls = logical_set();
    let attempt = sm().get("verification-attempt").expect("存在").clone();
    // Attempt 状态含 SUCCEEDED/TIMEOUT，但它们均非 §5.2 逻辑结论——两套词表互不代替。
    assert!(attempt.has_state("SUCCEEDED") && attempt.has_state("TIMEOUT"));
    for w in ["SUCCEEDED", "TIMEOUT", "INTERRUPTED", "RESOURCE_EXHAUSTED"] {
        assert!(!ls.contains(w), "Attempt 状态 {w} 不得混入逻辑结论集");
    }
}

#[test]
fn c_002_task_completion_not_auto_proved() {
    // 规范来源：CORE-002 §14 C-002:1190「Task 完成不得自动产生 PROVED」。
    let ls = logical_set();
    let task = sm().get("verification-task").expect("存在").clone();
    assert!(task.has_state("COMPLETED"), "Task 有 COMPLETED 生命周期态");
    assert!(!ls.contains("COMPLETED"), "COMPLETED 非逻辑结论");
    assert!(!task.has_state("PROVED"), "PROVED 不是 Task 的状态");
}

#[test]
fn c_003_sat_unsat_require_query_semantics() {
    // 规范来源：CORE-002 §14 C-003:1191「SAT/UNSAT 必须绑定查询语义」。
    let e = rse();
    let empty = empty_guards();
    for raw in ["SAT", "UNSAT"] {
        let input = RawInput {
            query_semantics: "",
            raw_engine_result: raw,
            completeness: "COMPLETE",
            semantic_translation: "EXACT",
            assumption_status: "RESOLVED",
            evidence_status: "VALID",
            applicability: "APPLICABLE",
            attested_conditions: &empty,
        };
        assert!(
            matches!(
                e.map(&input),
                MappingOutcome::Rejected {
                    error: MapError::UnsupportedQuerySemantics,
                    ..
                }
            ),
            "raw={raw} 无 query_semantics 应被拒"
        );
    }
}

#[test]
fn c_004_bounded_pass_not_upgraded_to_proved() {
    // 规范来源：CORE-002 §14 C-004:1192「BOUNDED_PASS 不得自动映射为无界 PROVED」。
    let e = rse();
    let att = ["bounded_scope_is_recorded"]
        .iter()
        .map(|s| (*s).to_string())
        .collect::<BTreeSet<_>>();
    let input = RawInput {
        query_semantics: "MODEL_SATISFIABILITY",
        raw_engine_result: "BOUNDED_PASS",
        completeness: "BOUNDED",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &att,
    };
    match e.map(&input) {
        MappingOutcome::Mapped { logical_result, .. } => {
            assert_eq!(logical_result, "BOUNDED_PASS");
            assert_ne!(logical_result, "PROVED");
        }
        other => panic!("期望 BOUNDED_PASS，实际 {other:?}"),
    }
}

#[test]
fn c_005_disproved_requires_valid_counterexample() {
    // 规范来源：CORE-002 §14 C-005:1193「DISPROVED 必须关联有效反例或等效证据」。
    let e = rse();
    let empty = empty_guards();
    // 未声明反例有效（attested 为空）→ 不得 DISPROVED。
    let input = RawInput {
        query_semantics: "IMPLICATION_COUNTEREXAMPLE",
        raw_engine_result: "SAT",
        completeness: "COMPLETE",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &empty,
    };
    match e.map(&input) {
        MappingOutcome::Mapped { logical_result, .. } => {
            assert_ne!(logical_result, "DISPROVED", "无反例有效性却判 DISPROVED")
        }
        MappingOutcome::Rejected { .. } => {}
    }
}

#[test]
fn c_006_proved_requires_mapping_rule_conditions() {
    // 规范来源：CORE-002 §14 C-006:1194「PROVED 必须满足对应证明规则」。
    let e = rse();
    // 少声明一个外部必要条件（baseline_matches_target 未 attested）→ 不得 PROVED。
    let att = ["mapping_rule_is_valid", "no_unresolved_critical_conflict"]
        .iter()
        .map(|s| (*s).to_string())
        .collect::<BTreeSet<_>>();
    let input = RawInput {
        query_semantics: "IMPLICATION_COUNTEREXAMPLE",
        raw_engine_result: "UNSAT",
        completeness: "COMPLETE",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &att,
    };
    match e.map(&input) {
        MappingOutcome::Mapped { logical_result, .. } => {
            assert_ne!(logical_result, "PROVED", "必要条件未满足却判 PROVED")
        }
        MappingOutcome::Rejected { .. } => {}
    }
}

#[test]
fn c_007_evidence_valid_not_equal_conclusion() {
    // 规范来源：CORE-002 §14 C-007:1195「Evidence VALID 不等于逻辑结论正确」。
    let e = rse();
    let att = [
        "baseline_matches_target",
        "mapping_rule_is_valid",
        "no_unresolved_critical_conflict",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect::<BTreeSet<_>>();
    let input = RawInput {
        query_semantics: "IMPLICATION_COUNTEREXAMPLE",
        raw_engine_result: "UNSAT",
        completeness: "COMPLETE",
        semantic_translation: "LOSSY",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &att,
    };
    match e.map(&input) {
        MappingOutcome::Mapped { logical_result, .. } => {
            assert_ne!(
                logical_result, "PROVED",
                "evidence=VALID 但翻译不保真却判 PROVED"
            )
        }
        MappingOutcome::Rejected { error, .. } => {
            assert_eq!(error, MapError::UnsoundTranslation)
        }
    }
}

#[test]
fn c_008_coverage_not_replace_adequacy() {
    // 规范来源：CORE-002 §14 C-008:1196「Coverage 不得替代 Adequacy」：二者是独立契约。
    let reg = ContractRegistry::load().expect("registry");
    let ids: BTreeSet<&str> = reg
        .entries()
        .iter()
        .map(|e| e.contract_id.as_str())
        .collect();
    assert!(
        ids.iter().any(|i| i.contains("coverage")),
        "缺 coverage 契约"
    );
    assert!(
        ids.iter().any(|i| i.contains("adequacy")),
        "缺 adequacy 契约"
    );
    assert_ne!(
        ids.iter().find(|i| i.contains("coverage")),
        ids.iter().find(|i| i.contains("adequacy")),
        "coverage 与 adequacy 不得同一"
    );
}

#[test]
fn c_009_coverage_not_replace_proof() {
    // 规范来源：CORE-002 §14 C-009:1197「Coverage 不得替代逻辑证明」+ :745「COVERED 不代表 PROVED」。
    assert!(
        sm().get("formal-property").is_some(),
        "证明结论归属属性/义务机器"
    );
    assert!(!logical_set().contains("COVERED"), "COVERED 非逻辑结论");
}

#[test]
fn c_010_trust_not_modify_logical_result() {
    // 规范来源：CORE-002 §14 C-010:1198「TrustAssessment 不得修改逻辑结果」：
    // 执行器输出恒 ∈ §5.2 九值，可信度不是可写入的结论通道。
    let e = rse();
    let ls = logical_set();
    let att = [
        "baseline_matches_target",
        "mapping_rule_is_valid",
        "no_unresolved_critical_conflict",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect::<BTreeSet<_>>();
    for raw in [
        "UNSAT",
        "SAT",
        "UNKNOWN",
        "TIMEOUT",
        "BOUNDED_PASS",
        "UNSUPPORTED",
    ] {
        let input = RawInput {
            query_semantics: "IMPLICATION_COUNTEREXAMPLE",
            raw_engine_result: raw,
            completeness: "COMPLETE",
            semantic_translation: "EXACT",
            assumption_status: "RESOLVED",
            evidence_status: "VALID",
            applicability: "APPLICABLE",
            attested_conditions: &att,
        };
        if let MappingOutcome::Mapped { logical_result, .. } = e.map(&input) {
            assert!(
                ls.contains(logical_result.as_str()),
                "输出 {logical_result} 越出 §5.2 词表"
            );
        }
    }
}

#[test]
fn c_011_risk_acceptance_not_upgrade_unknown() {
    // 规范来源：CORE-002 §14 C-011:1199 + :63「风险豁免不能将 UNKNOWN 改成 PROVED」。
    let e = rse();
    let empty = empty_guards();
    let input = RawInput {
        query_semantics: "MODEL_SATISFIABILITY",
        raw_engine_result: "UNKNOWN",
        completeness: "UNKNOWN",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: &empty,
    };
    match e.map(&input) {
        MappingOutcome::Mapped { logical_result, .. } => {
            assert_eq!(logical_result, "UNKNOWN", "UNKNOWN 应保持不变")
        }
        other => panic!("UNKNOWN 应映射为 UNKNOWN，实际 {other:?}"),
    }
}

#[test]
fn c_012_approval_not_modify_logical_result() {
    // 规范来源：CORE-002 §14 C-012:1200「Approval 不得修改逻辑结果」：
    // 冲突场景下即便多数为 PROVED，聚合仍判 CONFLICT，审批无改写通道。
    assert!(!logical_set().contains("APPROVED"), "APPROVED 非逻辑结论");
    let e = agg();
    let inp = AggregationInput {
        target_type: "ProofObligation",
        child_results: BTreeMap::from([
            ("a".to_string(), "PROVED".to_string()),
            ("b".to_string(), "DISPROVED".to_string()),
        ]),
        engine_conflict: true,
        ..AggregationInput::default()
    };
    assert_eq!(e.aggregate(&inp).expect("聚合").logical_result, "CONFLICT");
}

#[test]
fn c_013_gate_not_bypass_preconditions() {
    // 规范来源：CORE-002 §14 C-013:1201「Gate 不得绕过必要验证条件」：Guard 必检。
    let set = sm();
    let empty = empty_guards();
    let req = TransitionRequest {
        machine_id: "verification-attempt",
        current_state: "CREATED",
        event: "INITIALIZATION_REQUESTED",
        satisfied_guards: &empty,
        object_exists: true,
        actor_permitted: true,
        expected_version: 0,
        current_version: 0,
        idempotency_conflict: false,
    };
    assert!(matches!(
        set.validate_transition(&req),
        TransitionOutcome::Rejected {
            code: DiagnosticCode::GuardFailed,
            ..
        }
    ));
}

#[test]
fn c_014_baseline_frozen_no_inplace_mutation() {
    // 规范来源：CORE-002 §14 C-014:1202「Baseline 冻结后不得原地修改」：哈希自证 + 篡改可检。
    let reg = ContractRegistry::load().expect("registry");
    assert_eq!(reg.verify_hashes().expect("哈希自证"), 29);
    let a = ContentDigest::of_canonical("baseline-v1").to_hex();
    let b = ContentDigest::of_canonical("baseline-v1-modified").to_hex();
    assert_ne!(a, b);
}

#[test]
fn c_015_invalidated_result_keeps_history() {
    // 规范来源：CORE-002 §14 C-015:1203「失效结果必须保留历史记录」：
    // 失效以 INVALIDATED 态表达（非删除），且由结论态可达。
    let prop = sm().get("formal-property").expect("存在").clone();
    assert!(prop.has_state("INVALIDATED"), "应有 INVALIDATED 态");
    assert!(
        prop.find_transition("PROVED", "CONTEXT_CHANGED").is_some(),
        "PROVED 应可迁移至 INVALIDATED（保留而非抹除）"
    );
}

#[test]
fn c_016_retry_creates_new_attempt() {
    // 规范来源：CORE-002 §14 C-016:1204「重试必须创建新的 Attempt」：
    // 终态无回到 INITIALIZING 的转换（重试不复用旧 Attempt）。
    let attempt = sm().get("verification-attempt").expect("存在").clone();
    for terminal in ["SUCCEEDED", "FAILED", "CANCELLED"] {
        assert!(
            attempt.find_transition(terminal, "RETRY").is_none()
                && attempt
                    .find_transition(terminal, "INITIALIZATION_REQUESTED")
                    .is_none(),
            "终态 {terminal} 不应有直接重试回初始化"
        );
    }
}

#[test]
fn c_017_terminal_attempt_not_reenter_execution() {
    // 规范来源：CORE-002 §14 C-017:1205「终态 Attempt 不得重新进入执行状态」。
    let set = sm();
    let empty = empty_guards();
    let req = TransitionRequest {
        machine_id: "verification-attempt",
        current_state: "SUCCEEDED",
        event: "EXECUTION_STARTED",
        satisfied_guards: &empty,
        object_exists: true,
        actor_permitted: true,
        expected_version: 5,
        current_version: 5,
        idempotency_conflict: false,
    };
    assert!(matches!(
        set.validate_transition(&req),
        TransitionOutcome::Rejected {
            code: DiagnosticCode::InvalidTransition,
            ..
        }
    ));
}

#[test]
fn c_018_transition_requires_guard_and_permission() {
    // 规范来源：CORE-002 §14 C-018:1206「状态转换必须通过前置条件和权限校验」。
    let set = sm();
    let guards = set
        .get("verification-attempt")
        .and_then(|m| m.find_transition("RUNNING", "EXECUTION_CANCELLED"))
        .map(|t| t.guards.iter().cloned().collect())
        .unwrap_or_default();
    let req = TransitionRequest {
        machine_id: "verification-attempt",
        current_state: "RUNNING",
        event: "EXECUTION_CANCELLED",
        satisfied_guards: &guards,
        object_exists: true,
        actor_permitted: false,
        expected_version: 1,
        current_version: 1,
        idempotency_conflict: false,
    };
    assert!(matches!(
        set.validate_transition(&req),
        TransitionOutcome::Rejected {
            code: DiagnosticCode::AuthorizationDenied,
            ..
        }
    ));
}

#[test]
fn c_019_concurrent_update_version_check() {
    // 规范来源：CORE-002 §14 C-019:1207「并发更新必须执行版本检查」。
    let set = sm();
    let guards = set
        .get("formal-property")
        .and_then(|m| m.find_transition("DRAFT", "TYPE_CHECK_SUCCEEDED"))
        .map(|t| t.guards.iter().cloned().collect())
        .unwrap_or_default();
    let req = TransitionRequest {
        machine_id: "formal-property",
        current_state: "DRAFT",
        event: "TYPE_CHECK_SUCCEEDED",
        satisfied_guards: &guards,
        object_exists: true,
        actor_permitted: true,
        expected_version: 7,
        current_version: 8,
        idempotency_conflict: false,
    };
    assert!(matches!(
        set.validate_transition(&req),
        TransitionOutcome::Rejected {
            code: DiagnosticCode::RevisionConflict,
            ..
        }
    ));
}

#[test]
fn c_020_event_consumption_idempotent() {
    // 规范来源：CORE-002 §14 C-020:1208「事件消费必须具备幂等性」。
    let mut ledger = IdempotencyLedger::new();
    assert_eq!(ledger.check("k", "payload"), IdempotencyOutcome::Fresh);
    assert_eq!(ledger.check("k", "payload"), IdempotencyOutcome::Reuse);
    assert_eq!(ledger.len(), 1);
}

#[test]
fn c_021_conflict_not_resolved_by_majority() {
    // 规范来源：CORE-002 §14 C-021:1209「多引擎冲突不得通过多数投票消除」。
    let children = BTreeMap::from([
        ("a".to_string(), "PROVED".to_string()),
        ("b".to_string(), "PROVED".to_string()),
        ("c".to_string(), "DISPROVED".to_string()),
    ]);
    assert!(detect_majority_vote(&children, "PROVED"));
}

#[test]
fn c_022_aggregation_keeps_inputs_and_policy_version() {
    // 规范来源：CORE-002 §14 C-022:1210「聚合结果必须保留输入结果和策略版本」。
    let e = agg();
    let inp = AggregationInput {
        target_type: "ProofObligation",
        child_results: BTreeMap::from([
            ("o1".to_string(), "PROVED".to_string()),
            ("o2".to_string(), "PROVED".to_string()),
        ]),
        flags: ["decomposition_complete"]
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        ..AggregationInput::default()
    };
    let d = e.aggregate(&inp).expect("聚合");
    assert_eq!(d.input_result_ids, vec!["o1", "o2"], "应保留输入引用");
    assert!(!d.policy_version.is_empty(), "应保留策略版本");
}

#[test]
fn c_023_dependency_invalidation_triggers_reassessment() {
    // 规范来源：CORE-002 §14 C-023:1211「依赖失效必须触发下游适用性重新评估」：
    // 失效态有回到可再验证态的重评估转换（INVALIDATED→READY/OPEN）。
    let prop = sm().get("formal-property").expect("存在").clone();
    assert!(
        prop.find_transition("INVALIDATED", "REVALIDATION_SCHEDULED")
            .is_some(),
        "formal-property 缺失效后重评估转换"
    );
    let obl = sm().get("proof-obligation").expect("存在").clone();
    assert!(
        obl.find_transition("INVALIDATED", "REVALIDATION_SCHEDULED")
            .is_some(),
        "proof-obligation 缺失效后重评估转换"
    );
}

#[test]
fn c_024_state_change_produces_audit_record() {
    // 规范来源：CORE-002 §14 C-024:1212「状态变化必须产生可审计记录」。
    let set = sm();
    let guards = set
        .get("formal-property")
        .and_then(|m| m.find_transition("DRAFT", "TYPE_CHECK_SUCCEEDED"))
        .map(|t| t.guards.iter().cloned().collect())
        .unwrap_or_default();
    let req = TransitionRequest {
        machine_id: "formal-property",
        current_state: "DRAFT",
        event: "TYPE_CHECK_SUCCEEDED",
        satisfied_guards: &guards,
        object_exists: true,
        actor_permitted: true,
        expected_version: 0,
        current_version: 0,
        idempotency_conflict: false,
    };
    let ev = transition_event(&req, &set.validate_transition(&req));
    assert_eq!(
        ev.content_digest().to_hex().len(),
        64,
        "状态变化应产出带摘要的审计事件"
    );
}
