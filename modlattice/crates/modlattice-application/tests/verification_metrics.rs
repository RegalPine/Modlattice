//! 规范来源：MLT-FV-011 §8.3 / MLT-FV-009 §16 + 计划 D7/FVP5-05。
//!
//! 直接构造命令 + 回执（无需引擎），验证应用侧联表投影：
//! ① 回执 `tally_status` 权威覆盖度量收敛态；
//! ② 语义前置（credibility 四维）按 obligation_id 正确联表；
//! ③ 度量确定性（两次相等）且**不触碰 `decision_projection`**（非确定量不进摘要，红线）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use modlattice_application::verification::metrics::{collect, extensions_value};
use modlattice_application::verification::outcome::decision_projection;
use modlattice_application::verification::{
    ObligationInput, ObligationOutcome, VerificationCommand, VerificationFiveTuple,
    VerificationReceipt,
};

fn input(id: &str, completeness: &str, evidence: &str) -> ObligationInput {
    ObligationInput {
        obligation_id: id.to_string(),
        query_semantics: "MODEL_SATISFIABILITY".to_string(),
        logic: "QF_LIA".to_string(),
        smt2_body: "(assert (> x 0))".to_string(),
        completeness: completeness.to_string(),
        semantic_translation: "EXACT".to_string(),
        assumption_status: "RESOLVED".to_string(),
        evidence_status: evidence.to_string(),
        applicability: "APPLICABLE".to_string(),
        attested_conditions: Vec::new(),
    }
}

fn outcome(id: &str, native: &str, logical: &str) -> ObligationOutcome {
    ObligationOutcome {
        obligation_id: id.to_string(),
        query_semantics: "MODEL_SATISFIABILITY".to_string(),
        native: native.to_string(),
        logical_result: logical.to_string(),
        mapping_rule_id: Some("R-1".to_string()),
        decision_trace: vec!["MAPPED".to_string()],
    }
}

fn fixture() -> (VerificationCommand, VerificationReceipt) {
    let cmd = VerificationCommand {
        model_id: "m1".to_string(),
        revision_id: "rev1".to_string(),
        content_digest: Some("digest".to_string()),
        work_dir: PathBuf::from("/tmp"),
        idempotency_key: "k1".to_string(),
        obligations: vec![
            input("ob-1", "COMPLETE", "VALID"),
            input("ob-2", "BOUNDED", "INVALID"),
        ],
    };
    let receipt = VerificationReceipt {
        tally_status: "PARTIAL".to_string(),
        outcomes: vec![
            outcome("ob-1", "UNSAT", "PROVED"),
            outcome("ob-2", "NOT_EXECUTED", "NOT_EVALUATED"),
        ],
        diagnostics: Vec::new(),
        decision_digest: "digest-xyz".to_string(),
        engine_version: Some("4.12.2".to_string()),
        evidence_refs: Vec::new(),
        five_tuple: VerificationFiveTuple {
            model_id: "m1".to_string(),
            revision_id: "rev1".to_string(),
            content_digest: Some("digest".to_string()),
            engine_id: "z3".to_string(),
            engine_version: Some("4.12.2".to_string()),
        },
    };
    (cmd, receipt)
}

#[test]
fn tally_status_authoritatively_overrides_metrics_status() {
    let (cmd, receipt) = fixture();
    let m = collect(&cmd, &receipt);
    // 服务回执 tally_status 为权威（度量不自建第二套裁决）。
    assert_eq!(m.execution_status, "PARTIAL");
    assert_eq!(m.target_count, 2);
    // 覆盖率：1/2 执行、1/2 已证明。
    assert_eq!(m.coverage.execution.to_json()["percent"], 50.0);
    assert_eq!(m.coverage.proved.to_json()["percent"], 50.0);
}

#[test]
fn credibility_joins_semantic_inputs_by_obligation_id() {
    let (cmd, receipt) = fixture();
    let ext = extensions_value(&cmd, &receipt);
    // evidence_status：ob-1 VALID、ob-2 INVALID → 1/2。
    assert_eq!(ext["credibility"]["evidence_valid"]["numerator"], 1);
    assert_eq!(ext["credibility"]["evidence_valid"]["denominator"], 2);
    // completeness：ob-1 COMPLETE、ob-2 BOUNDED → 1/2。
    assert_eq!(ext["credibility"]["completeness_full"]["percent"], 50.0);
    // 未执行 1 条计入风险敞口。
    assert_eq!(ext["risk"]["unresolved"], 1);
}

#[test]
fn metrics_are_deterministic_and_never_touch_decision_projection() {
    let (cmd, receipt) = fixture();
    // 确定性：两次投影逐字节相等。
    assert_eq!(
        extensions_value(&cmd, &receipt),
        extensions_value(&cmd, &receipt)
    );
    // 红线：decision_projection 只含 tally_status/five_tuple/逐义务逻辑结论，
    // 不含任何度量/版本字段 → 度量存在与否不改变摘要输入。
    let projection = decision_projection(&receipt);
    let text = projection.to_string();
    assert!(
        !text.contains("credibility")
            && !text.contains("governanceMetrics")
            && !text.contains("coverage"),
        "decision_projection 不得被度量污染：{text}"
    );
    assert!(
        !text.contains("engine_version"),
        "非确定量不得进摘要：{text}"
    );
}
