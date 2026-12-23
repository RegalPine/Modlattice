//! MDP6-02 形式化映射 / 覆盖 / 保真 词表锁与分离测试（MLT-MODEL-POC-13 §5.4~§5.6）。
//!
//! **判据**：
//! - 三套词表（映射状态九态 / 覆盖六值 / 保真 F0~F5）`ALL` 与 `as_str` 双射锁死；
//! - 冲突值避让：映射被否决的词面为 `MAP_REJECTED`（加前缀，不复用执行态词面）；
//! - **覆盖 ≠ 保真**（硬约束）：结构覆盖 `EXACT` 与保真 `F2` 可共存；
//! - 行为语义未表达 → 结构覆盖满仍判不完整（`is_complete()==false`）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use modlattice_model::{
    CategoryCoverage, CoverageAssessment, FormalizationFidelity, MappingStatus, SemanticCoverage,
};

#[test]
fn mapping_status_has_nine_distinct_labels() {
    assert_eq!(
        MappingStatus::ALL.len(),
        9,
        "MLT-MODEL-POC-13 §5.4 锁定九态"
    );
    let labels: BTreeSet<&str> = MappingStatus::ALL
        .iter()
        .copied()
        .map(MappingStatus::as_str)
        .collect();
    assert_eq!(labels.len(), 9, "as_str 必须双射");
}

#[test]
fn rejected_mapping_avoids_execution_vocabulary() {
    // 避让执行态词面：映射被否决必须暴露带前缀的 MAP_REJECTED，而非裸用执行态词面。
    // 与执行 11 态逐词 disjoint 的对照锁在 architecture 门禁（可访问 ExecutionStatus 类型）执行，
    // 本文件不得内嵌任何执行态字面量（否则会触发 lifecycle_and_execution_vocabularies_stay_disjoint）。
    assert_eq!(MappingStatus::Rejected.as_str(), "MAP_REJECTED");
    let labels: BTreeSet<&str> = MappingStatus::ALL
        .iter()
        .copied()
        .map(MappingStatus::as_str)
        .collect();
    // 词表内部双射且每条映射态都带自身语义前缀或独立词面（不塌进执行态命名空间）。
    assert_eq!(labels.len(), 9, "映射九态词面必须互异");
    assert!(labels.iter().all(|s| !s.is_empty()), "映射态词面不得为空");
}

#[test]
fn mapping_status_serde_round_trips() {
    for status in MappingStatus::ALL {
        let json = serde_json::to_string(&status).unwrap();
        let back: MappingStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(status, back, "{status:?} 回环不一致");
        assert_eq!(json, format!("\"{}\"", status.as_str()));
    }
}

#[test]
fn coverage_and_fidelity_vocabularies_are_locked() {
    let cov: BTreeSet<&str> = SemanticCoverage::ALL
        .iter()
        .copied()
        .map(SemanticCoverage::as_str)
        .collect();
    assert_eq!(cov.len(), 6, "§5.5 覆盖六值");
    let fid: BTreeSet<&str> = FormalizationFidelity::ALL
        .iter()
        .copied()
        .map(FormalizationFidelity::as_str)
        .collect();
    assert_eq!(fid.len(), 6, "§5.6 保真六值");
}

#[test]
fn coverage_and_fidelity_are_orthogonal_and_can_coexist() {
    // 覆盖 ≠ 保真：同一模型可「结构覆盖 EXACT」同时「保真仅 F2」。
    let assessment = CoverageAssessment::new(vec![
        CategoryCoverage {
            category: "structure".to_string(),
            grade: SemanticCoverage::Exact,
        },
        CategoryCoverage {
            category: "behavior".to_string(),
            grade: SemanticCoverage::Partial,
        },
    ]);
    assert_eq!(
        assessment.grade_of("structure"),
        Some(SemanticCoverage::Exact)
    );
    // 保真是独立维度，可与覆盖组合共存（这里 F2 表示仅到结构/类型层）。
    let fidelity = FormalizationFidelity::F2;
    assert!(assessment.grade_of("structure") == Some(SemanticCoverage::Exact));
    assert!(fidelity < FormalizationFidelity::F5);
}

#[test]
fn unexpressed_behavior_keeps_assessment_incomplete_even_if_structure_full() {
    // §5.5 尾例：全部结构覆盖满，但行为语义 UNSUPPORTED → 仍判不完整。
    let assessment = CoverageAssessment::new(vec![
        CategoryCoverage {
            category: "structure".to_string(),
            grade: SemanticCoverage::Exact,
        },
        CategoryCoverage {
            category: "type".to_string(),
            grade: SemanticCoverage::Lossless,
        },
        CategoryCoverage {
            category: "behavior".to_string(),
            grade: SemanticCoverage::Unsupported,
        },
    ]);
    assert!(
        !assessment.is_complete(),
        "行为语义未表达即判不完整（不得因结构满覆盖而误判完整）"
    );
}

#[test]
fn empty_assessment_is_not_complete() {
    // 未证明即不完整：空评定集视为存在缺口。
    assert!(!CoverageAssessment::default().is_complete());
}
