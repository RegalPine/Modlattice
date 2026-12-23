//! MODEL-P6 诊断 e2e：失败事实 → 可解释结论，永不伪装为「命题被否」（MDP6-06，Step G）。
//!
//! 本文件覆盖 FSIR 侧对失败诊断的贡献：
//! - [`classify`]（纯函数）对超时/资源/畸形/取消等事实一律给 INCONCLUSIVE/UNKNOWN/BLOCKED 档，
//!   **类型上不存在**「DISPROVED/命题错误」出口（MLT-FV-004 禁令）；
//! - map handler 把无适配后端的失败投影为可解释缺口（携带源元素引用，供反例定位）；
//! - [`locate_source_element`] 把反例回映射到源元素身份，越界返回 `None` 而非发明身份。
//!
//! **诚实边界**：把伪造 `ProcessOutcome.timed_out=true` 注入真机执行链（fake `EngineProcess`）
//! 属 `model.verify.formal` 既有能力与 FV 引擎测试范畴（见 `fv_engine_wiring.rs` 已覆盖的
//! 归一管线）；本 FSIR 阶段复用其保证，不新建第二套引擎桩，故此处只锁 FSIR 侧纯函数与投影。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_capability::{CapabilityHandler, CapabilityInput};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
};
use modlattice_model::formal_semantic::{
    DiagnosticVerdict, FailureFacts, classify, locate_source_element,
};
use modlattice_runtime::capability::formal_fsir::{FsirHandler, fsir_catalogue};
use serde_json::Value;

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

#[test]
fn timeout_and_resource_facts_never_yield_a_refuting_verdict() {
    // 纯函数：无论哪种失败事实，档位只落可解释三类，永无反驳出口。
    for facts in [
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
            cancelled: true,
            ..Default::default()
        },
    ] {
        let d = classify(&facts);
        assert!(
            matches!(
                d.verdict,
                DiagnosticVerdict::Inconclusive
                    | DiagnosticVerdict::Unknown
                    | DiagnosticVerdict::Blocked
            ),
            "失败事实不得被判为验证失败/命题被否（MLT-FV-004）"
        );
    }
}

#[test]
fn map_attaches_source_refs_so_counterexamples_are_locatable() {
    // 反例定位链：被 TLA 边界拦下的义务，其缺口携带源约束引用，可回映射到元素身份。
    let cid = EntityId::parse("00000032-0000-4000-8000-000000000abc")
        .unwrap()
        .to_text();
    let out = FsirHandler::new(
        fsir_catalogue()
            .iter()
            .find(|s| s.id == "model.formalization.map")
            .unwrap(),
    )
    .execute(
        &ctx(),
        CapabilityInput::new(serde_json::json!({
            "formalModel": {
                "constraints": [
                    { "constraintId": cid, "constraintKind": "TEMPORAL", "expression": "[]safe" }
                ],
                "mappings": [{ "mappingId": "m1", "status": "ACTIVE", "sourceElementRefs": [cid] }],
                "gaps": []
            }
        })),
    )
    .unwrap()
    .into_value();

    let gaps = out["gaps"].as_array().unwrap();
    let gap = gaps
        .iter()
        .find(|g| g["cause"] == "BACKEND_LIMITATION")
        .expect("应有后端限制缺口");
    // 缺口携带可定位的源引用（反例 → 元素身份的锚点）。
    let refs: Vec<String> = gap["sourceElementRefs"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    assert_eq!(
        locate_source_element(&refs, 0),
        Some(cid.as_str()),
        "反例应回映射到源元素身份"
    );
}
