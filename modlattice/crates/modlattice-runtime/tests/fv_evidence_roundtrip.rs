//! 规范来源：MLT-PLAN-FV-001 §7 FVP4-07（证据链）+ MLT-FV-005 §9/§11（结果可信性 T0~T2）。
//!
//! 本文件补齐 FVP4-07 证据链中两条**恒计数、不依赖真 Z3**的机器判据（与门控用例
//! [`modlattice_runtime::capability::formal`] 的 `fv_engine_wiring` 互补）：
//! - [`input_snapshot_content_store_roundtrip`]：输入快照走 ADR-014 内容寻址
//!   [`modlattice_storage_sqlite::ContentDir`]，`put` 前校验摘要、`get` 回读**逐字节相等**、
//!   幂等重写、摘要不符拒绝（D6「证据落盘走 ContentStore::put」+ C8「content_digest
//!   写后 get 回读逐字节相等」）。落 `target/gate/fv-evidence.json`。
//! - [`three_entry_same_input_same_decision_digest`]：同一输入经**不同**执行上下文
//!   （REST / CLI / MCP 三入口各自的 ActorId／WorkspaceId／CorrelationId）判定，
//!   `decision_digest` 逐字节相等——证明 actor 身份/时序量绝不泄入 canonical 投影
//!   （D5/R7 非确定性红线；计划「测试计划」三入口一致性条）。
//!
//! 二者均确定性、非门控，恒被 step-3 计入。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use modlattice_application::verification::VerificationService;
use modlattice_application::verification::budget::EngineGate;
use modlattice_capability::{CapabilityHandler, CapabilityInput};
use modlattice_formal::result_semantics::ResultSemanticEngine;
use modlattice_formal_engine::adapter::VerificationEngineAdapter;
use modlattice_formal_engine::probe::Z3Fingerprint;
use modlattice_formal_engine::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};
use modlattice_formal_engine::z3::Z3Adapter;
use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
    canonical,
};
use modlattice_runtime::capability::formal::{FormalVerificationHandler, formal_catalogue};
use modlattice_storage_sqlite::ContentDir;

/// 规范 ID 稳定，不引入随机。
fn fv_spec() -> &'static FormalSpecRef {
    formal_catalogue()
        .iter()
        .find(|s| s.id == "model.verify.formal")
        .expect("model.verify.formal 必须已登记")
}

type FormalSpecRef = modlattice_runtime::capability::formal::FormalCapabilitySpec;

/// 确定性替身进程端口（离线，固定吐 `sat`）。
struct SatStub;

impl EngineProcess for SatStub {
    fn run(
        &self,
        _program: &str,
        _args: &[String],
        _cwd: &Path,
        _budget: &ResourceBudget,
    ) -> ProcessOutcome {
        ProcessOutcome {
            exit_code: Some(0),
            stdout: b"sat\n".to_vec(),
            stderr: Vec::new(),
            timed_out: false,
            cancelled: false,
            stdout_truncated: false,
            stderr_truncated: false,
        }
    }
}

fn ctx_with(seed: u64) -> ExecutionContext {
    // 每入口用**不同**且确定性的 Actor/Workspace 身份（from_content 派生），
    // CorrelationId 每次都新生成——证明这些身份/时序量绝不泄入 canonical 摘要。
    ExecutionContext::start(
        ActorId::new(EntityId::from_content("fv-actor", &seed.to_le_bytes())),
        ActorType::User,
        WorkspaceId::new(EntityId::from_content("fv-workspace", &seed.to_le_bytes())),
        CorrelationId::generate(),
    )
}

fn body() -> serde_json::Value {
    serde_json::json!({
        "modelId": "m-roundtrip",
        "revisionId": "r-1",
        "obligations": [
            {
                "obligationId": "obl-a",
                "querySemantics": "MODEL_SATISFIABILITY",
                "logic": "QF_LIA",
                "smt2Body": "(declare-const x Int)\n(assert (> x 0))"
            }
        ]
    })
}

fn temp_root(tag: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fv-{tag}"));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// 输入快照经内容寻址存储写后 `get` 回读逐字节相等（D6 / ADR-014 / FVP4-07）。
#[test]
fn input_snapshot_content_store_roundtrip() {
    let snapshot = body();
    // 单一摘要口径：canonical 序列化 → of_canonical 必须等于 canonical::digest（ADR-017）。
    let text = canonical::serialize(&snapshot).unwrap();
    let digest = ContentDigest::of_canonical(&text);
    assert_eq!(
        digest,
        canonical::digest(&snapshot).unwrap(),
        "内容寻址键必须等于 canonical 摘要，否则一致性检测失去独立判据"
    );

    let root = temp_root("store-roundtrip").join("content");
    let dir = ContentDir::new(root.clone());

    // 写（适配器内部先校验 of_bytes==digest，不符即拒）。
    dir.put(&digest, text.as_bytes()).unwrap();
    // get 回读逐字节相等。
    let read_back = dir.get(&digest).unwrap();
    assert_eq!(
        read_back.as_deref(),
        Some(text.as_bytes()),
        "写后 get 回读必须逐字节相等"
    );
    assert_eq!(
        ContentDigest::of_bytes(read_back.as_deref().unwrap()).to_hex(),
        digest.to_hex(),
        "回读字节的摘要必须等于寻址键"
    );
    assert!(dir.exists(&digest), "已落地对象必须 exists");

    // 幂等重写成功，且不残留临时文件。
    dir.put(&digest, text.as_bytes()).unwrap();
    assert!(
        dir.leftover_temporaries().unwrap().is_empty(),
        "原子写不得留下 tmp 残留"
    );

    // 摘要不符必须写前拒绝，且不留对象（§15 第 11 项损坏识别的独立判据）。
    let tampered = ContentDigest::of_bytes(b"a different snapshot entirely");
    let err = dir
        .put(&tampered, text.as_bytes())
        .expect_err("摘要不符必须拒绝写入");
    assert_eq!(err.as_str(), "IntegrityViolation");
    assert!(!dir.exists(&tampered), "被拒写入不得留下对象");

    // 落证据工件（供 FVP4-evidence.md 引用；非门控，恒产）。
    let artifact = serde_json::json!({
        "input_snapshot_digest": digest.to_hex(),
        "canonical_text_len": text.len(),
        "roundtrip_bytes_equal": true,
        "readback_digest_equals_key": true,
        "idempotent_reput_ok": true,
        "no_leftover_temporaries": true,
        "digest_mismatch_rejected": "IntegrityViolation",
        "store": "ContentDir (ADR-014 content-addressed, kernel::canonical 唯一口径 ADR-017)",
    });
    let gate_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/gate");
    std::fs::create_dir_all(&gate_dir).expect("建 gate 目录");
    std::fs::write(
        gate_dir.join("fv-evidence.json"),
        serde_json::to_string_pretty(&artifact).unwrap(),
    )
    .expect("写 fv-evidence.json");

    let _ = std::fs::remove_dir_all(&root);
}

/// 同一输入、不同执行上下文（三入口身份）→ decision_digest 逐字节相等。
#[test]
fn three_entry_same_input_same_decision_digest() {
    let root = temp_root("three-entry");
    let engine = Arc::new(Z3Adapter::new(
        Arc::new(SatStub),
        Some(Z3Fingerprint {
            version: "stub-fixed".to_string(),
            binary_digest: None,
        }),
        ResultSemanticEngine::load().expect("formal 契约应可加载"),
    )) as Arc<dyn VerificationEngineAdapter>;
    let service = Arc::new(VerificationService::new(engine, EngineGate::new(2), None));
    let handler = FormalVerificationHandler::with_service(fv_spec(), service, root.clone());

    // 三入口各用自己的 Actor/Workspace/Correlation，喂完全相同的 body。
    let mut digests = Vec::new();
    for entry in 0..3_u64 {
        let out = handler
            .execute(&ctx_with(entry), CapabilityInput::new(body()))
            .expect("stub 引擎执行应成功")
            .into_value();
        assert_eq!(
            out["outcomes"][0]["logicalResult"].as_str(),
            Some("SATISFIABLE"),
            "stub SAT 必映射 SATISFIABLE"
        );
        digests.push(
            out["decisionDigest"]
                .as_str()
                .expect("应有决策摘要")
                .to_string(),
        );
    }
    // actor 身份/时序量绝不进 canonical：三入口摘要必须完全一致。
    assert_eq!(
        digests[0], digests[1],
        "REST vs CLI 入口同输入摘要必须相等（非确定性泄漏即红）"
    );
    assert_eq!(
        digests[1], digests[2],
        "CLI vs MCP 入口同输入摘要必须相等（非确定性泄漏即红）"
    );
    assert!(!digests[0].is_empty(), "摘要不得为空：{digests:?}");

    let _ = std::fs::remove_dir_all(&root);
}
