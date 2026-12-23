//! MODEL-P6 边界测试：TLA+ 首期无真实适配 → 显式 BLOCKED，不以 UNKNOWN 冒充（MDP6-04 / MC-10）。
//!
//! **判据**（计划 §9 / POC-09 结论不变）：
//! - 行为/时序类约束的默认后端为 TLA+，`BackendCapabilityMatrix` 判 `Unsupported`；
//! - 对应义务**保留不删**（维持义务行，承接「绝不删义务行」纪律）；
//! - 每条被边界拦下的义务产出一条 `BACKEND_LIMITATION` 缺口，理由文本可解释且明示 BLOCKED；
//! - 缺口理由**不得**伪称成功，也**不得**把「无法执行」写成「命题被否」；
//! - 结构/逻辑类约束走默认 SMT/Lean，不被 TLA 边界误伤（无多余缺口）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_capability::{CapabilityHandler, CapabilityInput};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
};
use modlattice_runtime::capability::formal_fsir::{FsirHandler, fsir_catalogue};

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

fn spec(id: &str) -> &'static modlattice_runtime::capability::model::ModelCapabilitySpec {
    fsir_catalogue().iter().find(|s| s.id == id).unwrap()
}

fn map(model: serde_json::Value) -> serde_json::Value {
    FsirHandler::new(spec("model.formalization.map"))
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({ "formalModel": model })),
        )
        .unwrap()
        .into_value()
}

fn uuid(seed: u32) -> String {
    EntityId::parse(&format!("{seed:08x}-0000-4000-8000-000000000bcd"))
        .unwrap()
        .to_text()
}

#[test]
fn temporal_constraint_records_backend_limitation_gap_but_keeps_obligation() {
    let cid = uuid(50);
    let out = map(serde_json::json!({
        "constraints": [
            { "constraintId": cid, "constraintKind": "TEMPORAL", "expression": "[]safe" }
        ],
        "mappings": [],
        "gaps": []
    }));
    // 义务保留（不删行）。
    let obligations = out["obligations"].as_array().unwrap();
    assert_eq!(obligations.len(), 1, "TLA 义务必须保留，绝不删义务行");
    // 缺口登记为 BACKEND_LIMITATION。
    assert!(
        out["gapCount"].as_u64().unwrap() >= 1,
        "无适配后端应产显式缺口"
    );
    let gaps = out["gaps"].as_array().unwrap();
    let gap = gaps
        .iter()
        .find(|g| g["cause"] == "BACKEND_LIMITATION")
        .expect("应有一条后端能力限制缺口");
    let rationale = gap["description"].as_str().unwrap();
    assert!(
        rationale.contains("BLOCKED"),
        "缺口须明示 BLOCKED：{rationale}"
    );
    assert!(
        !rationale.contains("DISPROVED"),
        "缺口理由不得伪装为命题被否"
    );
}

#[test]
fn structural_constraint_on_default_backend_is_not_blocked() {
    // 不变量走默认 SMT（有真实适配）→ 不误伤，无 BACKEND_LIMITATION 缺口。
    let out = map(serde_json::json!({
        "constraints": [
            { "constraintId": uuid(60), "constraintKind": "INVARIANT", "expression": "(>= n 0)" }
        ],
        "mappings": [],
        "gaps": []
    }));
    assert_eq!(
        out["gapCount"].as_u64().unwrap(),
        0,
        "SMT 适配不应产后端限制缺口"
    );
    let ob = &out["obligations"].as_array().unwrap()[0];
    assert_eq!(ob["completeness"], "COMPLETE");
    assert_eq!(ob["applicability"], "APPLICABLE");
}

#[test]
fn behavior_and_concurrency_also_route_to_tla_boundary() {
    for kind in ["BEHAVIOR", "TRANSITION", "CONCURRENCY"] {
        let out = map(serde_json::json!({
            "constraints": [
                { "constraintId": uuid(70), "constraintKind": kind, "expression": "true" }
            ],
            "mappings": [],
            "gaps": []
        }));
        let ob = &out["obligations"].as_array().unwrap()[0];
        assert_eq!(
            ob["logic"], "TLA",
            "{kind} 类约束首期应落 TLA 后端（无适配）"
        );
        assert!(
            out["gapCount"].as_u64().unwrap() >= 1,
            "{kind} 应触发后端能力边界缺口，不以 UNKNOWN 冒充可执行"
        );
    }
}
