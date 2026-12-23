//! MDP6-05 / MDP6-06 信任评估与失败诊断健全性测试（MLT-FV-009 §5.1/§5.4、MLT-FV-004）。
//!
//! **判据**：
//! - 未登记公理 → `assess` 报错（对齐 `lean CORE_AXIOMS` 审计）；
//! - 未批准假设 → 等级不越过 T1；后端 ERROR → 信任坍缩 T0；
//! - **等级与证明状态分离**（§5.4）：两枚举无同名词面，且可自由组合（UNKNOWN 证明 + T2 合法）；
//! - 诊断纯函数**永不产出「命题被否」类结论**（超时/资源/畸形 → INCONCLUSIVE/UNKNOWN，非反驳）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use modlattice_model::{
    DiagnosticVerdict, EngineVerdict, FailureFacts, ProofStatus, TrustEvidence, TrustLevel, assess,
    classify, locate_source_element,
};

fn entity(index: u32) -> modlattice_model::EntityId {
    modlattice_model::EntityId::parse(&format!("{index:08x}-0000-4000-8000-000000000d00")).unwrap()
}

#[test]
fn unregistered_axioms_are_rejected() {
    // 无据信任不得打分。
    let evidence = TrustEvidence {
        registered_axioms: Vec::new(),
        unconfirmed_assumption_refs: Vec::new(),
        engine_verdict: EngineVerdict::Conclusive,
        artifact_checked: true,
        reproducible: true,
    };
    assert!(assess(&evidence).is_err(), "空公理集必须报错");
}

#[test]
fn unconfirmed_assumptions_cap_level_at_t1() {
    let evidence = TrustEvidence {
        registered_axioms: vec!["Order.total >= 0".to_string()],
        unconfirmed_assumption_refs: vec![entity(1)],
        engine_verdict: EngineVerdict::Conclusive,
        artifact_checked: true,
        reproducible: true,
    };
    let a = assess(&evidence).unwrap();
    assert_eq!(
        a.level,
        TrustLevel::T1StructurallyChecked,
        "未批准假设→等级不升"
    );
    assert_eq!(a.proof_status, ProofStatus::Conditional);
}

#[test]
fn conclusive_engine_escalates_to_t2_and_beyond() {
    let base = TrustEvidence {
        registered_axioms: vec!["inv".to_string()],
        unconfirmed_assumption_refs: Vec::new(),
        engine_verdict: EngineVerdict::Conclusive,
        artifact_checked: false,
        reproducible: false,
    };
    assert_eq!(assess(&base).unwrap().level, TrustLevel::T2EngineVerified);
    let artifact = TrustEvidence {
        artifact_checked: true,
        ..base.clone()
    };
    assert_eq!(
        assess(&artifact).unwrap().level,
        TrustLevel::T3ArtifactChecked
    );
    let repro = TrustEvidence {
        reproducible: true,
        artifact_checked: true,
        ..base.clone()
    };
    assert_eq!(
        assess(&repro).unwrap().level,
        TrustLevel::T4ReproduciblyVerified
    );
}

#[test]
fn error_collapses_trust_to_t0() {
    let evidence = TrustEvidence {
        registered_axioms: vec!["inv".to_string()],
        unconfirmed_assumption_refs: Vec::new(),
        engine_verdict: EngineVerdict::Error,
        artifact_checked: true,
        reproducible: true,
    };
    assert_eq!(assess(&evidence).unwrap().level, TrustLevel::T0Unverified);
}

#[test]
fn trust_level_and_proof_status_are_separate_vocabularies() {
    // §5.4：两维度词表无交集，类型层不得互相赋值。
    let levels: BTreeSet<&str> = TrustLevel::ALL
        .iter()
        .copied()
        .map(TrustLevel::as_str)
        .collect();
    let proofs: BTreeSet<&str> = ProofStatus::ALL
        .iter()
        .copied()
        .map(ProofStatus::as_str)
        .collect();
    let shared: Vec<&&str> = levels.iter().filter(|s| proofs.contains(*s)).collect();
    assert!(
        shared.is_empty(),
        "信任等级与证明状态词表出现同名：{shared:?}"
    );

    // 信任等级词面不得含任何 FV 结论词。
    let fv_conclusions: BTreeSet<&str> = [
        "PROVED",
        "DISPROVED",
        "DISCHARGED",
        "REFUTED",
        "INVALIDATED",
        "IN_VERIFICATION",
    ]
    .into_iter()
    .collect();
    for label in &levels {
        assert!(
            !fv_conclusions.contains(*label),
            "信任等级 {label} 混入 FV 结论词"
        );
    }
}

#[test]
fn indeterminate_proof_with_engine_level_is_legal() {
    // 「UNKNOWN 证明 + T2」在类型层是合法组合：两字段独立赋值（不被 assess 绑死）。
    let assessment = modlattice_model::TrustAssessment {
        level: TrustLevel::T2EngineVerified,
        proof_status: ProofStatus::Indeterminate,
    };
    assert_eq!(assessment.level, TrustLevel::T2EngineVerified);
    assert_eq!(assessment.proof_status, ProofStatus::Indeterminate);
}

#[test]
fn classify_never_produces_a_refuting_verdict() {
    // 诊断结论枚举本身就没有「命题被否」变体：这里穷举常见失败事实，断言只落三类可解释档位。
    let cases = [
        FailureFacts {
            timed_out: true,
            ..Default::default()
        },
        FailureFacts {
            resource_exhausted: true,
            ..Default::default()
        },
        FailureFacts {
            state_space_exhausted: true,
            ..Default::default()
        },
        FailureFacts {
            malformed: true,
            ..Default::default()
        },
        FailureFacts {
            backend_unavailable: true,
            ..Default::default()
        },
        FailureFacts {
            cancelled: true,
            ..Default::default()
        },
        FailureFacts {
            stdout_truncated: true,
            ..Default::default()
        },
    ];
    for facts in cases {
        let d = classify(&facts);
        assert!(
            matches!(
                d.verdict,
                DiagnosticVerdict::Inconclusive
                    | DiagnosticVerdict::Unknown
                    | DiagnosticVerdict::Blocked
            ),
            "超时/资源/畸形等不得伪装为验证失败（MLT-FV-004）"
        );
    }
}

#[test]
fn timeout_is_inconclusive_not_disproved() {
    let facts = FailureFacts {
        timed_out: true,
        ..Default::default()
    };
    let d = classify(&facts);
    assert_eq!(d.verdict, DiagnosticVerdict::Inconclusive);
    assert_eq!(d.class.as_str(), "TIMEOUT");
}

#[test]
fn scale_guardrail_blocks_before_oom() {
    // 关系数超护栏 → BLOCKED（可解释边界），而非拖垮资源。
    let facts = FailureFacts {
        relation_count: modlattice_model::MAX_RELATIONS_CHECK + 1,
        ..Default::default()
    };
    assert_eq!(classify(&facts).verdict, DiagnosticVerdict::Blocked);
}

#[test]
fn counterexample_locates_source_element_or_returns_none() {
    let refs = vec!["element-a".to_string(), "element-b".to_string()];
    assert_eq!(locate_source_element(&refs, 0), Some("element-a"));
    // 越界不猜、不发明身份，返回 None（调用方须登记缺口）。
    assert_eq!(locate_source_element(&refs, 9), None);
}
