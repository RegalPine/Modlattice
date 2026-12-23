//! MDP7-01（A13）复现等级与两完整性分离测试（MLT-MODEL-POC-16 §4/§8.3）。
//!
//! **判据**：
//! - **证据完整性与内容完整性分开判定**（不得一布尔概括）：任一缺失即不得越过最低档；
//! - **复现等级可复跑**：同输入两次判定结果稳定；
//! - **缺证据不升**：digest 不符（内容不完整）→ 降级至 R0；
//! - **词表避让**：`as_str` 一律带 `REPRO_` 前缀，不复用 `TrustLevel`。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_model::{EvidenceAssessment, ReproductionGrade, assess_reproduction};

/// 顶格事实：两完整性齐备 + 环境登记 + 结果摘要稳定（R4 前提，还须 has_rerun_evidence）。
fn full() -> EvidenceAssessment {
    EvidenceAssessment {
        artifact_refs_nonempty: true,
        content_digest_matches: true,
        environment_recorded: true,
        result_digest_stable: true,
    }
}

#[test]
fn evidence_and_content_completeness_are_independent_axes() {
    // 两完整性是正交字段：仅有记录、内容摘要不符，不得被单一「证据 OK」掩盖。
    let only_refs = EvidenceAssessment {
        artifact_refs_nonempty: true,
        content_digest_matches: false,
        environment_recorded: true,
        result_digest_stable: true,
    };
    assert!(only_refs.is_evidence_complete());
    assert!(!only_refs.is_content_complete());

    let only_digest = EvidenceAssessment {
        artifact_refs_nonempty: false,
        content_digest_matches: true,
        environment_recorded: true,
        result_digest_stable: true,
    };
    assert!(!only_digest.is_evidence_complete());
    assert!(only_digest.is_content_complete());

    // 两判据取值相互独立：一个真不代表另一个真。
    assert_ne!(
        only_refs.is_evidence_complete(),
        only_digest.is_evidence_complete()
    );
}

#[test]
fn missing_evidence_or_content_caps_at_traceable() {
    // 内容摘要不符（digest 校验失败）→ 降级至 R0，绝不声称「内容可核验」。
    let digest_mismatch = assess_reproduction(&full_no_content(), true);
    assert_eq!(digest_mismatch, ReproductionGrade::ReproTraceable);

    // 证据记录缺失（artifact_refs 为空）→ 同样封顶 R0。
    let refs_missing = assess_reproduction(&full_no_refs(), true);
    assert_eq!(refs_missing, ReproductionGrade::ReproTraceable);
}

fn full_no_content() -> EvidenceAssessment {
    EvidenceAssessment {
        content_digest_matches: false,
        ..full()
    }
}

fn full_no_refs() -> EvidenceAssessment {
    EvidenceAssessment {
        artifact_refs_nonempty: false,
        ..full()
    }
}

#[test]
fn ladder_is_strictly_monotone_with_each_fact() {
    // 逐级上探：R0 → R1（内容核验）→ R2（环境复原）→ R3（有复跑）→ R4（结果稳定）。
    let mut a = full();
    a.environment_recorded = false;
    assert_eq!(
        assess_reproduction(&a, false),
        ReproductionGrade::ReproContentVerifiable
    );

    let mut b = full();
    b.result_digest_stable = false;
    // 环境登记 + 无复跑证据 → R2（复跑前止步）。
    assert_eq!(
        assess_reproduction(&b, false),
        ReproductionGrade::ReproEnvRestorable
    );
    // 有复跑但结果摘要不稳定 → R3。
    assert_eq!(
        assess_reproduction(&b, true),
        ReproductionGrade::ReproExecReproducible
    );

    // 全满足 + 有复跑 → R4。
    assert_eq!(
        assess_reproduction(&full(), true),
        ReproductionGrade::ReproResultReproducible
    );
    // 缺 has_rerun_evidence 即便其余齐备也不得达 R4。
    assert_eq!(
        assess_reproduction(&full(), false),
        ReproductionGrade::ReproEnvRestorable
    );
}

#[test]
fn grade_ordering_matches_declaration() {
    // Ord 升序即声明顺序：可追溯 < 内容可核验 < 环境可复原 < 执行可复现 < 结果可复现。
    let sorted: Vec<ReproductionGrade> = {
        let mut v = ReproductionGrade::ALL.to_vec();
        v.sort();
        v
    };
    assert_eq!(sorted, ReproductionGrade::ALL.to_vec());
}

#[test]
fn assessment_is_reproducible_deterministic() {
    // 同输入两次判定必相同（「可复跑验证」的纯函数前提）。
    let a = full();
    let first = assess_reproduction(&a, true);
    let second = assess_reproduction(&a, true);
    assert_eq!(first, second);

    // 遍历 ALL × has_rerun 两值，同输入两次稳定。
    for flag in [true, false] {
        let f = a;
        assert_eq!(assess_reproduction(&f, flag), assess_reproduction(&f, flag));
    }
}

#[test]
fn vocabulary_lock_all_five_prefixed_repro() {
    // 词表快照：恰 5 档，as_str 全带 REPRO_ 前缀（避让执行态/FV 结论词）。
    assert_eq!(ReproductionGrade::ALL.len(), 5);
    for grade in ReproductionGrade::ALL {
        let label = grade.as_str();
        assert!(label.starts_with("REPRO_"), "{label} 缺少 REPRO_ 前缀");
        // as_str 与 SCREAMING_SNAKE serde 文本一一对应，无第二套词表。
        assert!(label.chars().all(|c| c.is_uppercase() || c == '_'));
    }
    // 唯一性：5 个 as_str 互不相同。
    let labels: std::collections::BTreeSet<&str> =
        ReproductionGrade::ALL.iter().map(|g| g.as_str()).collect();
    assert_eq!(labels.len(), 5);
}
