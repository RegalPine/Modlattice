//! 规范来源：MLT-PLAN-FV-001 §7 FVP4-04 + MLT-FV-005 §8.1/§10.3（classify 红线 + 映射委托）。
//!
//! 用替身 [`crate::process_port::EngineProcess`]（离线，不需真 Z3）测四条：
//! ① classify 只认独占行 sat/unsat/unknown，畸形/污染必判 Malformed；
//! ② SAT 经映射委托得 SATISFIABLE，**绝不产 PROVED**；
//! ③ TIMEOUT 经映射得 UNKNOWN，**绝不产 DISPROVED**；
//! ④ parse_version 解析版本串（缺位诚实 None）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use modlattice_formal::result_semantics::ResultSemanticEngine;
use modlattice_formal_engine::adapter::{
    EngineGoal, NativeVerdict, NormalizedVerdict, RawRun, SemanticsContext,
    VerificationEngineAdapter,
};
use modlattice_formal_engine::probe::parse_version;
use modlattice_formal_engine::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};
use modlattice_formal_engine::z3::{Z3Adapter, classify};

/// 可编排输出的替身进程端口：按预设 [`ProcessOutcome`] 返回，并记录是否被调用。
struct StubProcess {
    outcome: ProcessOutcome,
    called: Mutex<usize>,
}

impl EngineProcess for StubProcess {
    fn run(
        &self,
        _program: &str,
        _args: &[String],
        _cwd: &Path,
        _budget: &ResourceBudget,
    ) -> ProcessOutcome {
        *self.called.lock().unwrap() += 1;
        self.outcome.clone()
    }
}

fn outcome_stdout(stdout: &[u8]) -> ProcessOutcome {
    ProcessOutcome {
        exit_code: Some(0),
        stdout: stdout.to_vec(),
        stderr: Vec::new(),
        timed_out: false,
        cancelled: false,
        stdout_truncated: false,
        stderr_truncated: false,
    }
}

fn semantics() -> ResultSemanticEngine {
    ResultSemanticEngine::load().expect("formal 契约应可加载")
}

fn ctx<'a>(
    query: &'a str,
    attested: &'a std::collections::BTreeSet<String>,
) -> SemanticsContext<'a> {
    SemanticsContext {
        query_semantics: query,
        completeness: "COMPLETE",
        semantic_translation: "EXACT",
        assumption_status: "RESOLVED",
        evidence_status: "VALID",
        applicability: "APPLICABLE",
        attested_conditions: attested,
    }
}

#[test]
fn classify_only_recognizes_dedicated_lines() {
    // 正例：独占行。
    assert_eq!(classify(b"sat\n"), NativeVerdict::Sat);
    assert_eq!(classify(b"unsat\n"), NativeVerdict::Unsat);
    assert_eq!(classify(b"  unknown\n"), NativeVerdict::Unknown);
    // 多行：首个命中即返回（前面的告警行不是独占 verdict）。
    assert_eq!(classify(b"WARNING: deprecated\nsat\n"), NativeVerdict::Sat);
    // 负例：污染 / 畸形 / 空 —— 绝不猜测。
    assert_eq!(classify(b"(echo_sat)\n"), NativeVerdict::Malformed);
    assert_eq!(classify(b"satisfaction\n"), NativeVerdict::Malformed);
    assert_eq!(classify(b""), NativeVerdict::Malformed);
    // CRLF 行尾仍识别。
    assert_eq!(classify(b"unsat\r\n"), NativeVerdict::Unsat);
}

#[test]
fn sat_never_becomes_proved() {
    let adapter = Z3Adapter::new(
        Arc::new(StubProcess {
            outcome: outcome_stdout(b"sat\n"),
            called: Mutex::new(0),
        }),
        Some(modlattice_formal_engine::probe::Z3Fingerprint {
            version: "4.12.2".to_string(),
            binary_digest: None,
        }),
        semantics(),
    );
    let attested = std::collections::BTreeSet::new();
    let run = RawRun {
        native: NativeVerdict::Sat,
        outcome: outcome_stdout(b"sat\n"),
    };
    match adapter.normalize(&run, &ctx("MODEL_SATISFIABILITY", &attested)) {
        NormalizedVerdict::Mapped { logical_result, .. } => {
            assert_eq!(logical_result, "SATISFIABLE");
            assert_ne!(logical_result, "PROVED", "SAT 红线：绝不产 PROVED");
        }
        other => panic!("SAT 应命中映射，实际: {other:?}"),
    }
}

#[test]
fn timeout_never_becomes_disproved() {
    let adapter = Z3Adapter::new(
        Arc::new(StubProcess {
            outcome: outcome_stdout(b""),
            called: Mutex::new(0),
        }),
        Some(modlattice_formal_engine::probe::Z3Fingerprint {
            version: "4.12.2".to_string(),
            binary_digest: None,
        }),
        semantics(),
    );
    let attested = std::collections::BTreeSet::new();
    let run = RawRun {
        native: NativeVerdict::Timeout,
        outcome: ProcessOutcome {
            exit_code: None,
            stdout: Vec::new(),
            stderr: Vec::new(),
            timed_out: true,
            cancelled: false,
            stdout_truncated: false,
            stderr_truncated: false,
        },
    };
    match adapter.normalize(&run, &ctx("MODEL_SATISFIABILITY", &attested)) {
        NormalizedVerdict::Mapped { logical_result, .. } => {
            assert_eq!(logical_result, "UNKNOWN", "TIMEOUT 红线：绝不产 DISPROVED");
            assert_ne!(logical_result, "DISPROVED");
        }
        other => panic!("TIMEOUT 应经映射得 UNKNOWN，实际: {other:?}"),
    }
}

#[test]
fn execute_writes_script_and_classifies_stub_stdout() {
    let tmp: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fvp4-execute-case");
    std::fs::create_dir_all(&tmp).unwrap();
    let stub = Arc::new(StubProcess {
        outcome: outcome_stdout(b"unsat\n"),
        called: Mutex::new(0),
    });
    let adapter = Z3Adapter::new(
        stub.clone(),
        Some(modlattice_formal_engine::probe::Z3Fingerprint {
            version: "4.12.2".to_string(),
            binary_digest: None,
        }),
        semantics(),
    );
    let goals = vec![EngineGoal {
        obligation_id: "ob-1".to_string(),
        logic: "QF_LIA".to_string(),
        body: "(declare-const x Int)\n(assert (> x 0))".to_string(),
    }];
    let script = adapter.translate(&goals).unwrap();
    let budget = ResourceBudget {
        timeout_ms: 1000,
        max_stdout_bytes: 1024,
        max_stderr_bytes: 1024,
    };
    let run = adapter.execute(&script, &tmp, &budget);
    assert_eq!(run.native, NativeVerdict::Unsat);
    assert_eq!(*stub.called.lock().unwrap(), 1, "端口应被调用一次");
    // 脚本应落盘且含框架与逐目标定界。
    let written =
        std::fs::read_to_string(tmp.join(modlattice_formal_engine::z3::Z3_SCRIPT_FILE)).unwrap();
    assert!(written.contains("(set-logic QF_LIA)"));
    assert!(written.contains("(check-sat)"));
    assert!(written.contains("ob-1"));
}

#[test]
fn empty_goals_translate_is_error_not_silent() {
    let adapter = Z3Adapter::new(
        Arc::new(StubProcess {
            outcome: outcome_stdout(b""),
            called: Mutex::new(0),
        }),
        None,
        semantics(),
    );
    // 空目标：诚实报错，且 check_compatibility 为假（无指纹）。
    assert!(adapter.translate(&[]).is_err());
    assert!(!adapter.check_compatibility());
    assert!(!adapter.health_check().available);
}

#[test]
fn probe_parses_version_and_rejects_missing() {
    assert_eq!(
        parse_version(b"Z3 version 4.12.2 - 64 bit"),
        Some("4.12.2".to_string())
    );
    assert_eq!(parse_version(b"no version here"), None);
    assert_eq!(parse_version(b""), None);
}
