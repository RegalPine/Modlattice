//! 规范来源：MLT-FV-005 §8.2（Alloy）/ §8.4（Lean）+ MLT-PLAN-FV-001 §8 FVP5-01b。
//!
//! 证明 FVP5-01b 的多引擎接线复用**同一条** `VerificationService` 编排链（计划 D1 单一真源，
//! 不破 §11 复用面红线）：Alloy/Lean 适配器经泛化后的 [`VerificationEngineAdapter`] 契约驱动，
//! Handler → Service → 适配器 → 归一委托 `formal::result_semantics`。四道闸：
//! ① Alloy/Lean 分类器正负例（锚定 poc08/poc10 实测文本）；
//! ② Alloy Handler 级 wiring：结论真由引擎输出驱动、变异必翻转、**绝不产 `PROVED`**；
//! ③ TLA+ 诚实不可用（`build_engine_for(.., TlaPlus)` → 自报名 `tlc`、health 假，计划 D9）；
//! ④ 真 Alloy/Lean 端到端（env 门控 `MODLATTICE_REQUIRE_ALLOY/LEAN=1`，缺位报红不跳过当通过）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use modlattice_application::verification::VerificationService;
use modlattice_application::verification::budget::EngineGate;
use modlattice_capability::{CapabilityHandler, CapabilityInput};
use modlattice_formal::result_semantics::ResultSemanticEngine;
use modlattice_formal_engine::adapter::{NativeVerdict, VerificationEngineAdapter};
use modlattice_formal_engine::alloy::{AlloyAdapter, classify_alloy};
use modlattice_formal_engine::lean::{LeanAdapter, classify_axioms, classify_lean};
use modlattice_formal_engine::probe::EngineFingerprint;
use modlattice_formal_engine::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};
use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
};
use modlattice_runtime::capability::formal::{
    EngineKind, FormalCapabilitySpec, FormalVerificationHandler, formal_catalogue,
};
use modlattice_runtime::worker::WorkerEngineProcess;

/// 可编排输出的替身进程端口（离线，不需真 Alloy/Lean）。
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

fn fp(version: &str) -> EngineFingerprint {
    EngineFingerprint {
        version: version.to_string(),
        binary_digest: None,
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

fn fv_spec() -> &'static FormalCapabilitySpec {
    formal_catalogue()
        .iter()
        .find(|s| s.id == "model.verify.formal")
        .expect("model.verify.formal 必须已登记")
}

fn handler_with(
    engine: Arc<dyn VerificationEngineAdapter>,
    work_root: &Path,
) -> FormalVerificationHandler {
    let service = Arc::new(VerificationService::new(engine, EngineGate::new(2), None));
    FormalVerificationHandler::with_service(fv_spec(), service, work_root)
}

/// Alloy 义务 body 走 `smt2Body` 字段（多引擎复用同一 JSON 契约，Rust 字段名遗留见 Finding）。
fn body(src_a: &str, src_b: &str) -> serde_json::Value {
    serde_json::json!({
        "modelId": "m-multi",
        "revisionId": "r-1",
        "contentDigest": "digest-abc",
        "idempotencyKey": format!("fv-{}", EntityId::now_v7()),
        "obligations": [
            { "obligationId": "obl-a", "querySemantics": "MODEL_SATISFIABILITY", "logic": "QF_LIA", "smt2Body": src_a },
            { "obligationId": "obl-b", "querySemantics": "MODEL_SATISFIABILITY", "logic": "QF_LIA", "smt2Body": src_b }
        ]
    })
}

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

// ─────────────── 闸①a：Alloy 分类器（check 反向语义，锚定 poc08 实测裁决行） ───────────────

#[test]
fn alloy_classifier_check_sat_unsat_run_malformed() {
    // check 行 SAT = 找到反例 → 如实提取为原始 Sat（反向语义由 result-mapping 依 query 裁决）。
    assert_eq!(
        classify_alloy(b"00. check Single    1/1    SAT\n"),
        NativeVerdict::Sat
    );
    // check 行 UNSAT = 无反例 → 原始 Unsat（unsat 含 sat 子串，须先判 unsat）。
    assert_eq!(
        classify_alloy(b"00. check AllTrue    0    UNSAT\n"),
        NativeVerdict::Unsat
    );
    // run 行 SAT = 可满足实例 → 原始 Sat。
    assert_eq!(
        classify_alloy(b"00. run    1/1    SAT\n"),
        NativeVerdict::Sat
    );
    // 无任何 check/run 裁决行（含告警/语法错误文本里有 sat/unsat 子串）→ 保守 Malformed。
    assert_eq!(
        classify_alloy(b"solving SATISFIABILITY ...\n"),
        NativeVerdict::Malformed
    );
    assert_eq!(classify_alloy(b""), NativeVerdict::Malformed);
}

// ─────────────── 闸①b：Lean `#print axioms` 公理审计（锚定 poc10） ───────────────

#[test]
fn lean_classifier_axioms_audit_never_fabricates_proof() {
    // 现代形制：不依赖任何公理 → 证成 → 映射 Unsat（无失效）。
    assert!(matches!(
        classify_lean(b"'t' does not depend on any axioms\n"),
        NativeVerdict::Unsat
    ));
    // 仅核心公理 → 证成 → Unsat。
    assert!(matches!(
        classify_lean(b"'t' depends on axioms: [propext, Classical.choice, Quot.sound]\n"),
        NativeVerdict::Unsat
    ));
    // sorryAx 出现 = 未证 → 保守 Malformed（归一 UNKNOWN），绝不升为已证。
    assert!(matches!(
        classify_lean(b"'u' depends on axioms: [sorryAx]\n"),
        NativeVerdict::Malformed
    ));
    // 核心之外未登记公理 → 不可采信 → 保守 Malformed。
    assert!(matches!(
        classify_lean(b"'u' depends on axioms: [my.magic.axiom]\n"),
        NativeVerdict::Malformed
    ));
    // 编译告警含 sorry 但无 axioms 行 → 不污染 → Malformed（照 poc10 红线）。
    assert!(matches!(
        classify_lean(b"warning: declaration uses 'sorry'\n"),
        NativeVerdict::Malformed
    ));
    // classify_axioms 空集 → Proven(Unsat)。
    assert!(matches!(classify_axioms(&[]), NativeVerdict::Unsat));
}

// ─────────────── 闸②：Alloy 经 Handler 复用同一编排链 + 变异翻转 + 绝不 PROVED ───────────────

#[test]
fn alloy_handler_reuses_single_orchestration_and_mutates() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fv-multi-alloy");
    let semantics = ResultSemanticEngine::load().expect("formal 契约应可加载");

    // 无反例（check UNSAT）→ 原始 Unsat → 归一 UNSATISFIABLE（绝非 PROVED）。
    let proven = Arc::new(AlloyAdapter::new(
        Arc::new(StubProcess::with_stdout(
            b"00. check AllTrue    0    UNSAT\n",
        )),
        Some(fp("stub-6.2")),
        semantics.clone(),
    ));
    let out = handler_with(proven, &root)
        .execute(
            &ctx(),
            CapabilityInput::new(body("check AllTrue for 2", "check AllTrue for 2")),
        )
        .expect("Alloy stub 应成功")
        .into_value();
    let v = logical_of(&out, "obl-a");
    assert_eq!(
        v, "UNSATISFIABLE",
        "Alloy check-UNSAT → 原始 Unsat → UNSATISFIABLE：{out}"
    );
    assert_ne!(v, "PROVED", "红线：任何引擎结论绝不自动产 PROVED");
    assert_eq!(out["tallyStatus"].as_str(), Some("PASSED"));

    // 变异：喂找到反例（check SAT）→ 结论翻转（证明真由引擎输出驱动）。
    let counter = Arc::new(AlloyAdapter::new(
        Arc::new(StubProcess::with_stdout(
            b"00. check Single    1/1    SAT\n",
        )),
        Some(fp("stub-6.2")),
        semantics,
    ));
    let out2 = handler_with(counter, &root)
        .execute(
            &ctx(),
            CapabilityInput::new(body("check Single for 3", "check Single for 3")),
        )
        .expect("Alloy stub 变异跑应成功")
        .into_value();
    assert_eq!(
        logical_of(&out2, "obl-a"),
        "SATISFIABLE",
        "变异翻转：{out2}"
    );
    assert_ne!(logical_of(&out, "obl-a"), logical_of(&out2, "obl-a"));
}

// ─────────────── 闸②b：Lean 经 Handler 复用同一编排链（证成→UNSAT 侧，绝不 PROVED） ───────────────

#[test]
fn lean_handler_reuses_single_orchestration() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fv-multi-lean");
    let semantics = ResultSemanticEngine::load().expect("formal 契约应可加载");
    let lean = Arc::new(LeanAdapter::new(
        Arc::new(StubProcess::with_stdout(
            b"'t' does not depend on any axioms\n",
        )),
        Some(fp("stub-4.37")),
        semantics,
    ));
    let out = handler_with(lean, &root)
        .execute(
            &ctx(),
            CapabilityInput::new(body(
                "theorem t : True := trivial",
                "theorem u : True := trivial",
            )),
        )
        .expect("Lean stub 应成功")
        .into_value();
    assert_eq!(out["tallyStatus"].as_str(), Some("PASSED"));
    // sorry 替身 → Malformed → UNKNOWN（未证不伪造）。
    let lean_sorry = Arc::new(LeanAdapter::new(
        Arc::new(StubProcess::with_stdout(
            b"'u' depends on axioms: [sorryAx]\n",
        )),
        Some(fp("stub-4.37")),
        ResultSemanticEngine::load().expect("契约"),
    ));
    let out2 = handler_with(lean_sorry, &root)
        .execute(
            &ctx(),
            CapabilityInput::new(body(
                "theorem u : 1 = 2 := by sorry",
                "theorem u : 1 = 2 := by sorry",
            )),
        )
        .expect("Lean sorry 替身应成功")
        .into_value();
    assert_eq!(
        logical_of(&out2, "obl-a"),
        "UNKNOWN",
        "sorry=未证→UNKNOWN，绝不伪造"
    );
    assert_ne!(logical_of(&out2, "obl-a"), "PROVED");
}

// ─────────────── 闸③：TLA+ 诚实不可用（D9，无假开关） ───────────────

#[test]
fn tlaplus_is_honestly_unavailable() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fv-multi-tlaplus");
    std::fs::create_dir_all(&root).expect("建根");
    let engine = FormalVerificationHandler::build_engine_for(&root, EngineKind::TlaPlus);
    assert!(
        !engine.health_check().available,
        "TLA+ 无真适配器，health 必为假"
    );
    assert!(!engine.check_compatibility(), "TLA+ 兼容性必为假");
    assert_eq!(
        engine.describe().name,
        "tlc",
        "缺位替身应诚实自报引擎语言名"
    );
    // 经 Handler 逐义务保留行、台账 NOT_EXECUTED（不删行、不伪造）。
    let out = handler_with(engine, &root)
        .execute(&ctx(), CapabilityInput::new(body("a", "b")))
        .expect("缺 TLA+ 仍应成功返回诚实回执")
        .into_value();
    assert_eq!(out["tallyStatus"].as_str(), Some("NOT_EXECUTED"));
    assert_eq!(
        out["outcomes"].as_array().expect("数组").len(),
        2,
        "义务行全保留"
    );
}

// ─────────────── 闸④：真 Alloy / Lean 端到端（env 门控，缺位报红不跳过当通过） ───────────────

#[test]
fn real_alloy_end_to_end_gated() {
    let require = std::env::var("MODLATTICE_REQUIRE_ALLOY").unwrap_or_default() == "1";
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fv-real-alloy");
    std::fs::create_dir_all(&root).expect("建根");
    let root = std::fs::canonicalize(&root).expect("canonicalize");
    let engine = FormalVerificationHandler::build_engine_for(&root, EngineKind::Alloy);
    if !engine.health_check().available {
        if require {
            panic!("MODLATTICE_REQUIRE_ALLOY=1 但未探测到 alloy——环境缺失应报红，不得跳过当通过");
        }
        eprintln!("未探测到 alloy（或缺 JAVA_HOME），跳过真跑");
        return;
    }
    let version = engine.describe().version.expect("可用引擎带版本");
    let handler = handler_with(engine, &root);
    // 恒真断言（无反例）+ 单元素域反例。
    let out = handler
        .execute(
            &ctx(),
            CapabilityInput::new(body(
                "sig A {}\nassert AllTrue { all a: A | a = a }\ncheck AllTrue for 2",
                "sig A {}\nassert Single { all x, y: A | x = y }\ncheck Single for 3",
            )),
        )
        .expect("真 alloy 端到端应成功")
        .into_value();
    write_ledger("fv-alloy.json", "alloy", &version, &out);
}

#[test]
fn real_lean_end_to_end_gated() {
    let require = std::env::var("MODLATTICE_REQUIRE_LEAN").unwrap_or_default() == "1";
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fv-real-lean");
    std::fs::create_dir_all(&root).expect("建根");
    let root = std::fs::canonicalize(&root).expect("canonicalize");
    let engine = FormalVerificationHandler::build_engine_for(&root, EngineKind::Lean);
    if !engine.health_check().available {
        if require {
            panic!("MODLATTICE_REQUIRE_LEAN=1 但未探测到 lean——环境缺失应报红，不得跳过当通过");
        }
        eprintln!("未探测到 lean（或 elan 工具链未就绪），跳过真跑");
        return;
    }
    let version = engine.describe().version.expect("可用引擎带版本");
    let handler = handler_with(engine, &root);
    let out = handler
        .execute(
            &ctx(),
            CapabilityInput::new(body(
                "theorem t : True := trivial\n#print axioms t",
                "theorem u : True := trivial\n#print axioms u",
            )),
        )
        .expect("真 lean 端到端应成功")
        .into_value();
    write_ledger("fv-lean.json", "lean", &version, &out);
}

/// 落 target/gate 台账（原始逐义务行 + 自报版本，禁抄录）。
fn write_ledger(name: &str, program: &str, version: &str, out: &serde_json::Value) {
    let gate_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/gate");
    std::fs::create_dir_all(&gate_dir).expect("建 gate 目录");
    let ledger = serde_json::json!({
        "engine": { "program": program, "version": version, "source": "实跑自报，禁抄录" },
        "stdout_digest": ContentDigest::of_bytes(out.to_string().as_bytes()).to_hex(),
        "tally_status": out["tallyStatus"],
        "decision_digest": out["decisionDigest"],
        "obligations": out["outcomes"],
    });
    std::fs::write(
        gate_dir.join(name),
        serde_json::to_string_pretty(&ledger).expect("序列化台账"),
    )
    .expect("写台账");
}

// 复用 WorkerEngineProcess 的策略隔离断言：alloy_policy 拒绝非白名单程序（绝不 spawn）。
#[test]
fn alloy_policy_rejects_non_allowlisted_program() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fv-multi-policy");
    std::fs::create_dir_all(&root).expect("建根");
    let proc = WorkerEngineProcess::alloy_policy(root.clone());
    let outcome = proc.run(
        "rm",
        &["-rf".to_string(), "/nope-never-run".to_string()],
        &root,
        &ResourceBudget {
            timeout_ms: 1_000,
            max_stdout_bytes: 1024,
            max_stderr_bytes: 1024,
        },
    );
    assert_eq!(outcome.exit_code, None, "策略拒绝不得有退出码（未 spawn）");
    assert!(
        String::from_utf8_lossy(&outcome.stderr).contains("策略拒绝"),
        "应记录策略拒绝"
    );
}
