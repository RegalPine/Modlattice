//! 规范来源：MLT-PLAN-FV-001 §7 FVP4-04b/05/06 + MLT-FV-005 §8.1/§9.1/§10.3。
//!
//! 证明 runtime 把 formal-engine 的 [`EngineProcess`] 端口与 `model.verify.formal` 能力
//! 端到端接线：Handler（契约转换）→ VerificationService（编排 + 台账）→ Z3Adapter
//! （classify + 映射委托）。四道闸：① 缺引擎诚实 `NOT_EXECUTED` 保留全部义务行；
//! ② SAT 经映射得 `SATISFIABLE`，**绝不产 `PROVED`**；③ 未过策略的命令绝不 spawn；
//! ④ 真 Z3 端到端（env 门控 `MODLATTICE_REQUIRE_Z3=1`）+ 变异必翻转。
//!
//! 无 Z3 环境时门控用例记 `NOT_EXECUTED` 后 `return`（cargo 报 ok 但台账诚实）；
//! 显式 `MODLATTICE_REQUIRE_Z3=1` 却缺 z3 → 直接报红（不接受「跳过当通过」）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use modlattice_application::verification::VerificationService;
use modlattice_application::verification::budget::EngineGate;
use modlattice_capability::{CapabilityHandler, CapabilityInput};
use modlattice_formal::result_semantics::ResultSemanticEngine;
use modlattice_formal_engine::adapter::VerificationEngineAdapter;
use modlattice_formal_engine::probe::Z3Fingerprint;
use modlattice_formal_engine::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};
use modlattice_formal_engine::z3::{UnavailableEngine, Z3Adapter};
use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
};
use modlattice_runtime::capability::formal::{FormalVerificationHandler, formal_catalogue};
use modlattice_runtime::worker::WorkerEngineProcess;

/// 可编排输出的替身进程端口（离线，不需真 Z3）。
struct StubProcess {
    stdout: Vec<u8>,
    calls: Mutex<usize>,
}

impl StubProcess {
    fn with_stdout(stdout: &[u8]) -> Self {
        Self {
            stdout: stdout.to_vec(),
            calls: Mutex::new(0),
        }
    }
}

impl EngineProcess for StubProcess {
    fn run(
        &self,
        _program: &str,
        _args: &[String],
        _cwd: &Path,
        _budget: &ResourceBudget,
    ) -> ProcessOutcome {
        *self.calls.lock().unwrap() += 1;
        ProcessOutcome {
            exit_code: Some(0),
            stdout: self.stdout.clone(),
            stderr: Vec::new(),
            timed_out: false,
            cancelled: false,
            stdout_truncated: false,
            stderr_truncated: false,
        }
    }
}

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

fn fv_spec() -> &'static modlattice_runtime::capability::formal::FormalCapabilitySpec {
    formal_catalogue()
        .iter()
        .find(|s| s.id == "model.verify.formal")
        .expect("model.verify.formal 必须已登记")
}

/// 用给定引擎适配器装配 Handler（复用真实 VerificationService）。
fn handler_with(
    engine: Arc<dyn VerificationEngineAdapter>,
    work_root: &Path,
) -> FormalVerificationHandler {
    let service = Arc::new(VerificationService::new(engine, EngineGate::new(2), None));
    FormalVerificationHandler::with_service(fv_spec(), service, work_root)
}

fn body(smt2_a: &str, smt2_b: &str) -> serde_json::Value {
    serde_json::json!({
        "modelId": "m-1",
        "revisionId": "r-1",
        "contentDigest": "digest-abc",
        "idempotencyKey": format!("fv-{}", uuid_like()),
        "obligations": [
            {
                "obligationId": "obl-a",
                "querySemantics": "MODEL_SATISFIABILITY",
                "logic": "QF_LIA",
                "smt2Body": smt2_a
            },
            {
                "obligationId": "obl-b",
                "querySemantics": "MODEL_SATISFIABILITY",
                "logic": "QF_LIA",
                "smt2Body": smt2_b
            }
        ]
    })
}

fn uuid_like() -> String {
    EntityId::now_v7().to_string()
}

/// 取 outcomes 数组中某义务的逻辑结论。
fn logical_of(output: &serde_json::Value, obligation_id: &str) -> String {
    output["outcomes"]
        .as_array()
        .expect("outcomes 应为数组")
        .iter()
        .find(|o| o["obligationId"] == serde_json::json!(obligation_id))
        .unwrap_or_else(|| panic!("义务 {obligation_id} 应有一行"))["logicalResult"]
        .as_str()
        .expect("logicalResult 应为字符串")
        .to_string()
}

// ─────────────── 用例 1：缺引擎 → NOT_EXECUTED，保留全部义务行，绝不删行 ───────────────

#[test]
fn unavailable_engine_reports_not_executed_and_keeps_all_rows() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fv-unavailable");
    let handler = handler_with(Arc::new(UnavailableEngine::new()), &root);
    let out = handler
        .execute(
            &ctx(),
            CapabilityInput::new(body("(check-sat)", "(check-sat)")),
        )
        .expect("UnavailableEngine 仍应成功返回诚实回执，不 panic")
        .into_value();

    assert_eq!(
        out["tallyStatus"].as_str(),
        Some("NOT_EXECUTED"),
        "缺引擎台账必为 NOT_EXECUTED，不得读成通过：{out}"
    );
    let outcomes = out["outcomes"].as_array().expect("outcomes 数组");
    assert_eq!(outcomes.len(), 2, "义务行必须全保留，绝不删行");
    for ob in outcomes {
        assert_eq!(ob["logicalResult"].as_str(), Some("NOT_EVALUATED"));
        assert_eq!(ob["native"].as_str(), Some("NOT_EXECUTED"));
    }
}

// ─────────────── 用例 2：SAT 经映射 → SATISFIABLE，绝不产 PROVED；变异必翻转 ───────────────

#[test]
fn stub_sat_maps_to_satisfiable_never_proved_and_mutates() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fv-stub");
    let semantics = ResultSemanticEngine::load().expect("formal 契约应可加载");

    // SAT 替身。
    let sat_engine = Arc::new(Z3Adapter::new(
        Arc::new(StubProcess::with_stdout(b"sat\n")),
        Some(Z3Fingerprint {
            version: "stub-4.12".to_string(),
            binary_digest: None,
        }),
        semantics.clone(),
    ));
    let out = handler_with(sat_engine, &root)
        .execute(
            &ctx(),
            CapabilityInput::new(body("(check-sat)", "(check-sat)")),
        )
        .expect("stub 引擎执行应成功")
        .into_value();
    let verdict_a = logical_of(&out, "obl-a");
    assert_eq!(verdict_a, "SATISFIABLE", "SAT 必映射为 SATISFIABLE：{out}");
    assert_ne!(verdict_a, "PROVED", "红线：SAT 绝不产 PROVED");
    assert_eq!(out["tallyStatus"].as_str(), Some("PASSED"));

    // 变异：同一义务喂 UNSAT → 结论翻转（证明结论真由引擎输出驱动，非硬编码）。
    let unsat_engine = Arc::new(Z3Adapter::new(
        Arc::new(StubProcess::with_stdout(b"unsat\n")),
        Some(Z3Fingerprint {
            version: "stub-4.12".to_string(),
            binary_digest: None,
        }),
        semantics,
    ));
    let out2 = handler_with(unsat_engine, &root)
        .execute(
            &ctx(),
            CapabilityInput::new(body("(check-sat)", "(check-sat)")),
        )
        .expect("stub 引擎执行应成功")
        .into_value();
    assert_eq!(
        logical_of(&out2, "obl-a"),
        "UNSATISFIABLE",
        "变异：喂 UNSAT 后结论必翻转，否则视为硬编码通过"
    );
    assert_ne!(logical_of(&out, "obl-a"), logical_of(&out2, "obl-a"));
}

// ─────────────── 用例 3：未过白名单的命令绝不 spawn（R9 安全边界） ───────────────

#[test]
fn engine_process_rejects_non_allowlisted_program() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fv-policy");
    std::fs::create_dir_all(&root).expect("建工作根");
    let proc = WorkerEngineProcess::z3_policy(root.clone());
    // 只放行裸名 z3；对 rm/cat 等一律策略拒绝，绝不进入 spawn。
    let outcome = proc.run(
        "rm",
        &[
            "-rf".to_string(),
            "/nonexistent-should-never-run".to_string(),
        ],
        &root,
        &ResourceBudget {
            timeout_ms: 1_000,
            max_stdout_bytes: 1024,
            max_stderr_bytes: 1024,
        },
    );
    assert_eq!(outcome.exit_code, None, "策略拒绝不得有退出码（未 spawn）");
    let stderr = String::from_utf8_lossy(&outcome.stderr);
    assert!(
        stderr.contains("策略拒绝"),
        "应记录策略拒绝而非执行：{stderr}"
    );
}

// ─────────────── 用例 4：真 Z3 端到端（env 门控）+ 落台账 + 变异翻转 ───────────────

#[test]
fn real_z3_end_to_end_gated() {
    let require = std::env::var("MODLATTICE_REQUIRE_Z3").unwrap_or_default() == "1";
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fv-real");
    std::fs::create_dir_all(&base).expect("建真跑工作根");
    let root = std::fs::canonicalize(&base).expect("canonicalize 工作根");

    let engine = FormalVerificationHandler::build_engine(&root);
    if !engine.health_check().available {
        if require {
            panic!("MODLATTICE_REQUIRE_Z3=1 但未探测到 z3——环境缺失应报红，不得跳过当通过");
        }
        eprintln!("未探测到 z3，跳过真跑（NOT_EXECUTED）");
        return;
    }

    // 版本指纹（禁抄录，取实跑自报）。
    let descriptor = engine.describe();
    let version = descriptor.version.clone().expect("可用引擎应带版本");

    // 真义务：A 可满足（x>0）；B 不可满足（y>0 ∧ y<0）。
    let sat_body = "(declare-const x Int)\n(assert (> x 0))";
    let unsat_body = "(declare-const y Int)\n(assert (> y 0))\n(assert (< y 0))";
    let service = Arc::new(VerificationService::new(engine, EngineGate::new(2), None));
    let handler = FormalVerificationHandler::with_service(fv_spec(), service, root.clone());
    let out = handler
        .execute(&ctx(), CapabilityInput::new(body(sat_body, unsat_body)))
        .expect("真 z3 端到端应成功")
        .into_value();

    assert_eq!(
        out["tallyStatus"].as_str(),
        Some("PASSED"),
        "真跑台账：{out}"
    );
    assert_eq!(logical_of(&out, "obl-a"), "SATISFIABLE");
    assert_eq!(logical_of(&out, "obl-b"), "UNSATISFIABLE");
    let digest_a = out["decisionDigest"]
        .as_str()
        .expect("应有决策摘要")
        .to_string();

    // 原始子进程证据：直接经端口跑一次已知可满足脚本，取 exit_code + stdout 原文。
    let raw_dir = root.join("raw");
    std::fs::create_dir_all(&raw_dir).expect("建 raw 目录");
    std::fs::write(
        raw_dir.join("fv-model.smt2"),
        format!("(set-logic QF_LIA)\n{sat_body}\n(check-sat)\n"),
    )
    .expect("写 smt2");
    let proc = WorkerEngineProcess::z3_policy(root.clone());
    let raw = proc.run(
        "z3",
        &["-smt2".to_string(), "fv-model.smt2".to_string()],
        &raw_dir,
        &ResourceBudget {
            timeout_ms: 30_000,
            max_stdout_bytes: 4096,
            max_stderr_bytes: 4096,
        },
    );
    let stdout_text = String::from_utf8_lossy(&raw.stdout).to_string();
    assert_eq!(raw.exit_code, Some(0), "z3 正常退出");
    assert!(
        stdout_text.contains("sat") && !raw.stdout_truncated,
        "原始 stdout：{stdout_text}"
    );

    // 变异：同义务改成矛盾式 → 结论翻转（真跑驱动，非硬编码）。
    let mutate_body = format!("{sat_body}\n(assert (< x 0))");
    let out2 = handler
        .execute(&ctx(), CapabilityInput::new(body(&mutate_body, unsat_body)))
        .expect("变异跑应成功")
        .into_value();
    assert_eq!(
        logical_of(&out2, "obl-a"),
        "UNSATISFIABLE",
        "变异翻转：加 (x<0) 后 obl-a 必翻转"
    );

    // 两次同输入调用 → 决策摘要一致（排除非确定量）。
    let out_repeat = handler
        .execute(&ctx(), CapabilityInput::new(body(sat_body, unsat_body)))
        .expect("重复调用应成功")
        .into_value();
    assert_eq!(
        digest_a,
        out_repeat["decisionDigest"].as_str().unwrap(),
        "同 Revision 两次调用 decision_digest 必须相等"
    );

    // 台账落 target/gate/fv-z3.json（原始 exit_code/stdout/digest + 版本指纹 + 逐义务一行）。
    let gate_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/gate");
    std::fs::create_dir_all(&gate_dir).expect("建 gate 目录");
    let ledger = serde_json::json!({
        "engine": {"program": "z3", "version": version, "source": "实跑自报，禁抄录"},
        "raw_run": {
            "command": ["z3", "-smt2", "fv-model.smt2"],
            "exit_code": raw.exit_code,
            "stdout": stdout_text,
            "stdout_digest": ContentDigest::of_bytes(&raw.stdout).to_hex(),
            "truncated": raw.stdout_truncated
        },
        "tally_status": out["tallyStatus"],
        "decision_digest": digest_a,
        "decision_digest_repeat_equal": out_repeat["decisionDigest"],
        "obligations": out["outcomes"],
        "mutation": {"obl_a_after": logical_of(&out2, "obl-a")}
    });
    std::fs::write(
        gate_dir.join("fv-z3.json"),
        serde_json::to_string_pretty(&ledger).expect("序列化台账"),
    )
    .expect("写 fv-z3.json");
}
