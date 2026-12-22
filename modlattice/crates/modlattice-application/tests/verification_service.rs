//! 规范来源：MLT-PLAN-FV-001 §7 FVP4-02 + MLT-FV-005 §8.1/§9.1/§10.3（服务编排红线）。
//!
//! 用替身进程端口 + 真 Z3Adapter + 真 VerificationService（离线，不需真 Z3）测：
//! ① 缺引擎环境 → NOT_EXECUTED 且义务行逐条保留；② SAT 经编排得 SATISFIABLE，**不产 PROVED**；
//! ③ TIMEOUT → UNKNOWN，**不产 DISPROVED**；④ executed==0（全 skip）必为 NOT_EXECUTED；
//! ⑤ 同 Revision 两次调用 decision_digest 逐字节相等（非确定量已排除）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use modlattice_application::verification::budget::EngineGate;
use modlattice_application::verification::{
    ObligationInput, VerificationCommand, VerificationService,
};
use modlattice_formal::result_semantics::ResultSemanticEngine;
use modlattice_formal_engine::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};
use modlattice_formal_engine::z3::Z3Adapter;

/// 按预设原始 stdout / 超时返回的替身进程端口。
struct StubProcess {
    stdout: Vec<u8>,
    timed_out: bool,
}

impl EngineProcess for StubProcess {
    fn run(&self, _p: &str, _a: &[String], _c: &Path, _b: &ResourceBudget) -> ProcessOutcome {
        ProcessOutcome {
            exit_code: if self.timed_out { None } else { Some(0) },
            stdout: self.stdout.clone(),
            stderr: Vec::new(),
            timed_out: self.timed_out,
            cancelled: false,
            stdout_truncated: false,
            stderr_truncated: false,
        }
    }
}

fn work_dir(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fvp4-c4-{tag}"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn obligation(id: &str, query: &str, body: &str) -> ObligationInput {
    ObligationInput {
        obligation_id: id.to_string(),
        query_semantics: query.to_string(),
        logic: "QF_LIA".to_string(),
        smt2_body: body.to_string(),
        completeness: "COMPLETE".to_string(),
        semantic_translation: "EXACT".to_string(),
        assumption_status: "RESOLVED".to_string(),
        evidence_status: "VALID".to_string(),
        applicability: "APPLICABLE".to_string(),
        attested_conditions: Vec::new(),
    }
}

fn cmd(tag: &str, obligations: Vec<ObligationInput>) -> VerificationCommand {
    VerificationCommand {
        model_id: format!("model-{tag}"),
        revision_id: "rev-1".to_string(),
        content_digest: Some("digest-1".to_string()),
        work_dir: work_dir(tag),
        idempotency_key: format!("idem-{tag}"),
        obligations,
    }
}

fn service_with_stdout(stdout: &[u8], timed_out: bool) -> VerificationService {
    let adapter = Z3Adapter::new(
        Arc::new(StubProcess {
            stdout: stdout.to_vec(),
            timed_out,
        }),
        Some(modlattice_formal_engine::probe::Z3Fingerprint {
            version: "4.12.2".to_string(),
            binary_digest: None,
        }),
        ResultSemanticEngine::load().expect("契约可加载"),
    );
    VerificationService::new(Arc::new(adapter), EngineGate::new(2), None)
}

fn unavailable_service() -> VerificationService {
    VerificationService::new(
        Arc::new(modlattice_formal_engine::z3::UnavailableEngine::new()),
        EngineGate::new(2),
        None,
    )
}

#[test]
fn missing_engine_preserves_all_obligation_lines_and_not_executed() {
    let svc = unavailable_service();
    let obligations = vec![
        obligation("ob-1", "MODEL_SATISFIABILITY", "(assert true)"),
        obligation("ob-2", "MODEL_SATISFIABILITY", "(assert false)"),
    ];
    let receipt = svc.verify_formal(&cmd("miss", obligations)).unwrap();
    assert_eq!(receipt.tally_status, "NOT_EXECUTED");
    assert_eq!(
        receipt.outcomes.len(),
        2,
        "缺引擎必须保留全部义务行，不得删行"
    );
    assert!(
        receipt
            .outcomes
            .iter()
            .all(|o| o.logical_result == "NOT_EVALUATED"),
        "未执行一律 NOT_EVALUATED，绝不伪造结论"
    );
    assert!(!receipt.diagnostics.is_empty(), "未执行须留下说明行");
}

#[test]
fn sat_maps_to_satisfiable_never_proved() {
    let svc = service_with_stdout(b"sat\n", false);
    let obligations = vec![obligation(
        "ob-1",
        "MODEL_SATISFIABILITY",
        "(assert (> x 0))",
    )];
    let receipt = svc.verify_formal(&cmd("sat", obligations)).unwrap();
    assert_eq!(receipt.tally_status, "PASSED");
    assert_eq!(receipt.outcomes[0].logical_result, "SATISFIABLE");
    assert_ne!(receipt.outcomes[0].logical_result, "PROVED");
}

#[test]
fn timeout_maps_to_unknown_never_disproved() {
    let svc = service_with_stdout(b"", true);
    let obligations = vec![obligation(
        "ob-1",
        "MODEL_SATISFIABILITY",
        "(assert (> x 0))",
    )];
    let receipt = svc.verify_formal(&cmd("to", obligations)).unwrap();
    assert_eq!(receipt.outcomes[0].native, "TIMEOUT");
    assert_eq!(receipt.outcomes[0].logical_result, "UNKNOWN");
    assert_ne!(receipt.outcomes[0].logical_result, "DISPROVED");
}

#[test]
fn same_revision_two_calls_yield_equal_decision_digest() {
    let svc = service_with_stdout(b"unsat\n", false);
    let obligations = vec![
        obligation("ob-1", "MODEL_SATISFIABILITY", "(assert (> x 0))"),
        obligation("ob-2", "MODEL_SATISFIABILITY", "(assert (< x 0))"),
    ];
    let a = svc.verify_formal(&cmd("det", obligations.clone())).unwrap();
    let b = svc.verify_formal(&cmd("det", obligations)).unwrap();
    assert_eq!(
        a.decision_digest, b.decision_digest,
        "同 Revision 两次调用摘要必须逐字节相等（非确定量已排除）"
    );
    assert_eq!(a.outcomes[0].logical_result, "UNSATISFIABLE");
}

#[test]
fn model_baseline_without_source_is_none_not_fabricated() {
    let svc = unavailable_service();
    assert_eq!(svc.model_baseline("model-x").unwrap(), None);
}
