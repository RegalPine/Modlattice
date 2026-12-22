//! 规范来源：MLT-FV-010 §13（验证缓存）+ §13.2:818（禁仅用文件名/ID/版本号）+ 计划 D5/FVP5-04。
//!
//! 用**计数替身进程** + 真 `Z3Adapter` + 真 `VerificationService`（离线）测缓存命中路径：
//! ① 同命令二次调用命中缓存 → **不重复执行引擎**（计数不增）、`decision_digest` 与真跑逐字节相等、
//! 命中行带 `CACHE_REUSE` 轨迹 + WARNING「结论来自缓存，非本轮执行」；
//! ② 改 `content_digest` → §13.2:818 缓存键必变 → 未命中重跑（计数增）；
//! ③ 改义务内容 → 未命中重跑。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use modlattice_application::verification::budget::EngineGate;
use modlattice_application::verification::{
    ObligationInput, VerificationCommand, VerificationService,
};
use modlattice_formal::result_semantics::ResultSemanticEngine;
use modlattice_formal_engine::probe::Z3Fingerprint;
use modlattice_formal_engine::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};
use modlattice_formal_engine::z3::Z3Adapter;

/// 记录引擎实际执行次数的替身进程端口。
struct CountingProcess {
    runs: AtomicUsize,
}

impl EngineProcess for CountingProcess {
    fn run(&self, _p: &str, _a: &[String], _c: &Path, _b: &ResourceBudget) -> ProcessOutcome {
        self.runs.fetch_add(1, Ordering::SeqCst);
        ProcessOutcome {
            exit_code: Some(0),
            stdout: b"unsat\n".to_vec(),
            stderr: Vec::new(),
            timed_out: false,
            cancelled: false,
            stdout_truncated: false,
            stderr_truncated: false,
        }
    }
}

fn obligation(id: &str, body: &str) -> ObligationInput {
    ObligationInput {
        obligation_id: id.to_string(),
        query_semantics: "MODEL_SATISFIABILITY".to_string(),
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

fn work_dir(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fvp5-cache-{tag}"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn cmd(tag: &str, digest: &str, body: &str, idem: &str) -> VerificationCommand {
    VerificationCommand {
        model_id: format!("model-{tag}"),
        revision_id: "rev-1".to_string(),
        content_digest: Some(digest.to_string()),
        work_dir: work_dir(tag),
        idempotency_key: idem.to_string(),
        obligations: vec![obligation("ob-1", body)],
    }
}

fn service() -> (VerificationService, Arc<CountingProcess>) {
    let process = Arc::new(CountingProcess {
        runs: AtomicUsize::new(0),
    });
    let adapter = Z3Adapter::new(
        process.clone(),
        Some(Z3Fingerprint {
            version: "4.12.2".to_string(),
            binary_digest: None,
        }),
        ResultSemanticEngine::load().expect("契约可加载"),
    );
    (
        VerificationService::new(Arc::new(adapter), EngineGate::new(2), None),
        process,
    )
}

// ─────────────── 正向①：命中不重跑 + digest 逐字节相等 + CACHE_REUSE 标注 ───────────────

#[test]
fn cache_hit_skips_engine_and_reproduces_digest_byte_for_byte() {
    let (svc, process) = service();
    let first = svc
        .verify_formal(&cmd("hit", "digest-A", "(assert (> x 0))", "hit-a"))
        .unwrap();
    let runs_after_first = process.runs.load(Ordering::SeqCst);
    assert_eq!(runs_after_first, 1, "首轮应真执行引擎一次");
    assert_eq!(first.tally_status, "PASSED");

    // 异幂等键（台账判 Fresh）→ 只有缓存能阻止二次执行，隔离出缓存机制。
    let second = svc
        .verify_formal(&cmd("hit", "digest-A", "(assert (> x 0))", "hit-b"))
        .unwrap();
    assert_eq!(
        process.runs.load(Ordering::SeqCst),
        runs_after_first,
        "命中缓存不得再执行引擎（省算力是缓存的存在理由）"
    );
    assert_eq!(
        first.decision_digest, second.decision_digest,
        "命中路径 decision_digest 必须与真跑逐字节相等（键基于 canonical → 结果确定）"
    );
    assert_eq!(first.tally_status, second.tally_status);
    assert_eq!(
        first.outcomes[0].logical_result,
        second.outcomes[0].logical_result
    );
    // 命中痕迹：义务行带 CACHE_REUSE 轨迹（不进 decision_projection），diagnostics 记 WARNING。
    assert!(
        second.outcomes[0]
            .decision_trace
            .iter()
            .any(|t| t == "CACHE_REUSE"),
        "命中行须标注 CACHE_REUSE"
    );
    assert!(
        second
            .diagnostics
            .iter()
            .any(|d| d.contains("结论来自缓存")),
        "命中须留 WARNING「结论来自缓存，非本轮执行」"
    );
    // 首轮（真跑）不应带 CACHE_REUSE 痕迹。
    assert!(
        !first.outcomes[0]
            .decision_trace
            .iter()
            .any(|t| t == "CACHE_REUSE"),
        "真跑行不得被误标为缓存复用"
    );
}

// ─────────────── 负向②：§13.2:818 改内容摘要 → 击穿（缓存键变，重跑） ───────────────

#[test]
fn content_digest_change_breaks_cache_never_name_only_key() {
    let (svc, process) = service();
    svc.verify_formal(&cmd("miss", "digest-A", "(assert (> x 0))", "m1"))
        .unwrap();
    let after_first = process.runs.load(Ordering::SeqCst);
    // 同 model_id / 同义务 / 同版本号，仅 content_digest 变 → 键必变 → 未命中重跑。
    let r2 = svc
        .verify_formal(&cmd("miss", "digest-B", "(assert (> x 0))", "m2"))
        .unwrap();
    assert_eq!(
        process.runs.load(Ordering::SeqCst),
        after_first + 1,
        "改内容摘要必须击穿缓存（:818 禁仅用文件名/ID/版本号作键）"
    );
    assert!(
        !r2.outcomes[0]
            .decision_trace
            .iter()
            .any(|t| t == "CACHE_REUSE"),
        "这是重跑行，非缓存复用"
    );
}

// ─────────────── 负向③：改义务内容 → 未命中重跑 ───────────────

#[test]
fn obligation_change_breaks_cache() {
    let (svc, process) = service();
    svc.verify_formal(&cmd("body", "digest-A", "(assert (> x 0))", "b1"))
        .unwrap();
    let after_first = process.runs.load(Ordering::SeqCst);
    svc.verify_formal(&cmd("body", "digest-A", "(assert (< x 0))", "b2"))
        .unwrap();
    assert_eq!(
        process.runs.load(Ordering::SeqCst),
        after_first + 1,
        "义务逻辑内容变 → PO 指纹变 → 缓存键变 → 未命中重跑"
    );
}
