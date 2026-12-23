//! MDP5-01 词表锁与边界测试（MLT-MODEL-04 §4.2/§4.3/§10、§2.4）。
//!
//! **判据**：
//! - 映射种类与方向可区分（`ALL` 遍历 + `as_str` 双射）；
//! - 映射 ≠ 生成边界不混淆（MappingKind 词面集与生成轨道词面集无交集）；
//! - 冲突/裁决词表锁死；
//! - DecisionRecord 构造校验 rationale/decided_by 必填非空。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use modlattice_model::mapping::{
    AdjudicationOption, DecisionRecord, MappingConflictKind, MappingDirection, MappingKind,
};

// ───────────────────── MappingKind：8 值互斥可区分 ─────────────────────

#[test]
fn mapping_kind_has_eight_distinct_labels() {
    assert_eq!(MappingKind::ALL.len(), 8, "MLT-MODEL-04 §4.2 锁定 8 值");
    let labels: BTreeSet<&str> = MappingKind::ALL
        .iter()
        .copied()
        .map(MappingKind::as_str)
        .collect();
    assert_eq!(labels.len(), 8, "as_str 必须双射（无重复词面）");
}

#[test]
fn mapping_kind_serde_round_trips() {
    for kind in MappingKind::ALL {
        let json = serde_json::to_string(&kind).unwrap();
        let back: MappingKind = serde_json::from_str(&json).unwrap();
        assert_eq!(kind, back, "{kind:?} 序列化回环不一致");
        assert_eq!(json, format!("\"{}\"", kind.as_str()));
    }
}

// ───────────────────── 映射 ≠ 生成（MLT-MODEL-04 §2.4）─────────────────────

#[test]
fn mapping_kind_is_disjoint_from_generation_vocabulary() {
    // 生成轨道的稳定词面（TraceKind::GeneratedBy 等）。modlattice-model 不依赖
    // repository，因此按字面量集合声明边界：映射种类不得吞并「生成」语义。
    let generation: BTreeSet<&str> = ["GENERATED_BY", "GENERATION", "GENERATES", "PRODUCED_BY"]
        .into_iter()
        .collect();
    let mapping: BTreeSet<&str> = MappingKind::ALL
        .iter()
        .copied()
        .map(MappingKind::as_str)
        .collect();
    let shared: Vec<&&str> = mapping.iter().filter(|s| generation.contains(*s)).collect();
    assert!(
        shared.is_empty(),
        "映射词表与生成轨道越界：{shared:?}（§2.4 映射≠生成）"
    );
}

// ───────────────────── MappingDirection：5 值互斥可区分 ─────────────────────

#[test]
fn mapping_direction_has_five_distinct_labels() {
    assert_eq!(
        MappingDirection::ALL.len(),
        5,
        "MLT-MODEL-04 §4.3 锁定 5 值"
    );
    let labels: BTreeSet<&str> = MappingDirection::ALL
        .iter()
        .copied()
        .map(MappingDirection::as_str)
        .collect();
    assert_eq!(labels.len(), 5, "as_str 必须双射");
}

#[test]
fn bidirectional_has_both_forward_and_backward() {
    assert!(MappingDirection::Bidirectional.has_forward());
    assert!(MappingDirection::Bidirectional.has_backward());
    assert!(MappingDirection::SourceToTarget.has_forward());
    assert!(!MappingDirection::SourceToTarget.has_backward());
}

// ───────────────────── 冲突与裁决词表锁 ─────────────────────

#[test]
fn conflict_and_adjudication_vocabularies_are_locked() {
    assert_eq!(
        MappingConflictKind::ALL.len(),
        9,
        "MLT-MODEL-04 §10.1 锁定 9 值"
    );
    let kinds: BTreeSet<&str> = MappingConflictKind::ALL
        .iter()
        .copied()
        .map(MappingConflictKind::as_str)
        .collect();
    assert_eq!(kinds.len(), 9, "冲突 kind 词面必须互斥");

    assert_eq!(
        AdjudicationOption::ALL.len(),
        6,
        "MLT-MODEL-04 §10.2 锁定 6 值"
    );
    let opts: BTreeSet<&str> = AdjudicationOption::ALL
        .iter()
        .copied()
        .map(AdjudicationOption::as_str)
        .collect();
    assert_eq!(opts.len(), 6, "裁决选项词面必须互斥");
}

// ───────────────────── DecisionRecord 含来源与责任 ─────────────────────

#[test]
fn decision_record_requires_rationale_and_owner() {
    // rationale 空 → 拒。
    assert!(
        DecisionRecord::new(
            AdjudicationOption::AcceptSource,
            "",
            "arch-01",
            "t",
            Vec::new()
        )
        .is_none(),
        "空 rationale 必须被拒（责任不可缺）"
    );
    // decided_by 空 → 拒。
    assert!(
        DecisionRecord::new(
            AdjudicationOption::AcceptSource,
            "理由",
            "",
            "t",
            Vec::new()
        )
        .is_none(),
        "空 decided_by 必须被拒（来源不可缺）"
    );
    // 仅空白 → 拒。
    assert!(
        DecisionRecord::new(AdjudicationOption::Merge, "   ", "  ", "t", Vec::new()).is_none(),
        "空白 rationale/decided_by 等同缺失"
    );
    // 合法 → 构造成功且逐字段保留。
    let rec = DecisionRecord::new(
        AdjudicationOption::AcceptTarget,
        "目标为权威",
        "arch-02",
        "2026-01-01T00:00:00Z",
        vec!["rev-9".to_string()],
    )
    .expect("合法裁决应构造成功");
    assert_eq!(rec.option, AdjudicationOption::AcceptTarget);
    assert_eq!(rec.rationale, "目标为权威");
    assert_eq!(rec.decided_by, "arch-02");
    assert_eq!(rec.evidence_refs, vec!["rev-9".to_string()]);
}
