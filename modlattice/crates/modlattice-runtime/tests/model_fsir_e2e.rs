//! MODEL-P6 e2e：FSIR → 义务 → 既有 `model.verify.formal` 接线（MDP6-01/02/03，Step D）。
//!
//! **判据**（计划 §9 / D3「零第二套」）：
//! - `model.fsir.build` 确定性（同输入两次 → 同 `fsirDigest`，身份不依赖 `now_v7`）；
//! - `model.formalization.map` 产出的每条 obligation 都含 `model.verify.formal` 入参必填字段
//!   （`obligationId`/`querySemantics`/`smt2Body`），可直接喂既有能力（无旁路）；
//! - 义务按 `obligationId` 稳定序；同输入两次 map 结果逐字节一致；
//! - VALIDATED/ACTIVE 映射落 `ValidatedBy` 追溯边；
//! - map handler **不自行执行引擎**（输出无 `tallyStatus`/`decisionDigest`）——证明执行汇入既有
//!   路径，而非新建第二套。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use modlattice_capability::{CapabilityHandler, CapabilityInput};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, RequirementId, WorkspaceId,
};
use modlattice_repository::{
    Page, PageOf, RepositoryResult, TraceChain, TraceEdge, TraceKind, TraceRelationshipStatus,
    TraceRepository,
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
    fsir_catalogue()
        .iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("未登记 FSIR 能力：{id}"))
}

fn invoke(id: &str, body: serde_json::Value) -> serde_json::Value {
    FsirHandler::new(spec(id))
        .execute(&ctx(), CapabilityInput::new(body))
        .unwrap_or_else(|e| panic!("{id} 执行失败：{e}"))
        .into_value()
}

fn uuid(seed: u32) -> String {
    EntityId::parse(&format!("{seed:08x}-0000-4000-8000-000000000abc"))
        .unwrap()
        .to_text()
}

fn build_body() -> serde_json::Value {
    serde_json::json!({
        "modelId": uuid(1),
        "revisionId": uuid(2),
        "version": "1.0.0",
        "types": [{ "kind": "RECORD", "name": "Order", "nativeTypeRef": "uml.class" }],
        "elements": [
            { "elementId": uuid(10), "typeKey": "Order", "properties": { "total": 100 } }
        ],
        "constraints": [
            { "constraintId": uuid(20), "constraintKind": "INVARIANT", "expression": "(>= total 0)" }
        ],
        "mappings": [
            { "mappingId": uuid(30), "status": "ACTIVE", "sourceElementRefs": [uuid(10)] }
        ]
    })
}

#[test]
fn build_is_deterministic_and_digest_is_stable() {
    let a = invoke("model.fsir.build", build_body());
    let b = invoke("model.fsir.build", build_body());
    assert_eq!(
        a["fsirDigest"], b["fsirDigest"],
        "同输入两次摘要必须一致（身份走 from_content 非 now_v7）"
    );
    assert_eq!(a["buildStatus"], "FSIR_ASSEMBLED");
    // camelCase 契约文本单口径。
    assert!(a["formalModel"]["formalModelId"].is_string());
    assert!(a["formalModel"]["sourceRefs"].is_array());
}

#[test]
fn map_produces_well_formed_obligations_for_existing_capability() {
    let built = invoke("model.fsir.build", build_body());
    let out = invoke(
        "model.formalization.map",
        serde_json::json!({ "formalModel": built["formalModel"], "defaultBackend": "SMT" }),
    );
    let obligations = out["obligations"].as_array().unwrap();
    assert_eq!(obligations.len(), 1, "一条约束应产一条义务");
    for ob in obligations {
        // model.verify.formal 入参必填三字段齐备 → 可直接喂既有能力（无旁路）。
        assert!(ob["obligationId"].is_string(), "obligationId 必填");
        assert!(ob["querySemantics"].is_string(), "querySemantics 必填");
        assert!(ob["smt2Body"].is_string(), "smt2Body 必填");
        // FV-011 §8.3 附加声明字段齐备。
        for field in [
            "logic",
            "completeness",
            "semanticTranslation",
            "assumptionStatus",
            "evidenceStatus",
            "applicability",
        ] {
            assert!(ob[field].is_string(), "义务字段 {field} 缺失");
        }
    }
}

#[test]
fn map_is_deterministic_and_sorted() {
    let built = invoke("model.fsir.build", build_body());
    let body = serde_json::json!({ "formalModel": built["formalModel"] });
    let a = invoke("model.formalization.map", body.clone());
    let b = invoke("model.formalization.map", body);
    assert_eq!(
        serde_json::to_string(&a["obligations"]).unwrap(),
        serde_json::to_string(&b["obligations"]).unwrap(),
        "同输入两次 map 结果逐字节一致"
    );
    // 多义务时按 obligationId 稳定升序。
    let mut multi = built["formalModel"].clone();
    multi["constraints"] = serde_json::json!([
        { "constraintId": uuid(41), "constraintKind": "INVARIANT", "expression": "(>= a 0)" },
        { "constraintId": uuid(40), "constraintKind": "PRE", "expression": "(< b 10)" }
    ]);
    let out = invoke(
        "model.formalization.map",
        serde_json::json!({ "formalModel": multi }),
    );
    let ids: Vec<&str> = out["obligations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["obligationId"].as_str().unwrap())
        .collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted, "义务必须按 obligationId 稳定序");
}

#[test]
fn map_does_not_execute_engine_itself() {
    // 零第二套：map handler 只产义务，不自己跑引擎——输出绝不含验证结果字段。
    let built = invoke("model.fsir.build", build_body());
    let out = invoke(
        "model.formalization.map",
        serde_json::json!({ "formalModel": built["formalModel"] }),
    );
    assert!(
        out.get("tallyStatus").is_none() && out.get("decisionDigest").is_none(),
        "map handler 不得内联执行引擎（执行须汇入既有 model.verify.formal）"
    );
}

#[test]
fn active_mapping_links_validated_by_edge() {
    let src = uuid(10);
    let mapping = uuid(30);
    let built = invoke("model.fsir.build", build_body());
    let traces = Arc::new(RecordingTraces::default());
    let handler = FsirHandler::with_traces(
        spec("model.formalization.map"),
        Arc::clone(&traces) as Arc<dyn TraceRepository>,
    );
    let _ = built;
    handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "formalModel": {
                    "constraints": [],
                    "mappings": [{ "mappingId": mapping, "status": "ACTIVE", "sourceElementRefs": [src] }]
                }
            })),
        )
        .unwrap();
    let page = traces
        .edges_from(&src, Some(TraceKind::ValidatedBy), Page::first())
        .unwrap();
    assert_eq!(page.len(), 1, "ACTIVE 映射应写一条 ValidatedBy 边");
    assert_eq!(page.items[0].to_id, mapping);
}

#[test]
fn proposed_mapping_writes_no_trace_edge() {
    let src = uuid(10);
    let traces = Arc::new(RecordingTraces::default());
    let handler = FsirHandler::with_traces(
        spec("model.formalization.map"),
        Arc::clone(&traces) as Arc<dyn TraceRepository>,
    );
    handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "formalModel": {
                    "constraints": [],
                    "mappings": [{ "mappingId": uuid(30), "status": "PROPOSED", "sourceElementRefs": [src] }]
                }
            })),
        )
        .unwrap();
    assert!(
        traces.is_empty(),
        "PROPOSED（未校验）映射不得落 ValidatedBy 边"
    );
}

// ───────────────── 最小内存追溯仓储 fake ─────────────────

#[derive(Default)]
struct RecordingTraces {
    edges: Mutex<Vec<TraceEdge>>,
}

impl RecordingTraces {
    fn is_empty(&self) -> bool {
        self.edges.lock().unwrap().is_empty()
    }
}

impl TraceRepository for RecordingTraces {
    fn link(&self, edge: &TraceEdge) -> RepositoryResult<()> {
        self.edges.lock().unwrap().push(edge.clone());
        Ok(())
    }
    fn trace_from_requirement(&self, _r: RequirementId) -> RepositoryResult<TraceChain> {
        Ok(TraceChain::default())
    }
    fn edges_from(
        &self,
        from_id: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        let guard = self.edges.lock().unwrap();
        let rows: Vec<TraceEdge> = guard
            .iter()
            .filter(|e| e.from_id == from_id && kind.is_none_or(|k| e.kind == k))
            .cloned()
            .collect();
        Ok(PageOf::from_window(rows, page))
    }
    fn edges_to(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        let guard = self.edges.lock().unwrap();
        let rows: Vec<TraceEdge> = guard
            .iter()
            .filter(|e| e.to_id == to_id && kind.is_none_or(|k| e.kind == k))
            .cloned()
            .collect();
        Ok(PageOf::from_window(rows, page))
    }
    fn unlink(&self, edge: &TraceEdge) -> RepositoryResult<usize> {
        let mut guard = self.edges.lock().unwrap();
        let before = guard.len();
        guard.retain(|e| e.relationship_id != edge.relationship_id);
        Ok(before - guard.len())
    }
    fn edges_from_with_status(
        &self,
        from_id: &str,
        kind: Option<TraceKind>,
        _status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        self.edges_from(from_id, kind, page)
    }
    fn edges_to_with_status(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        _status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        self.edges_to(to_id, kind, page)
    }
    fn invalidate_relationship(&self, relationship_id: &str) -> RepositoryResult<usize> {
        let mut guard = self.edges.lock().unwrap();
        let mut n = 0;
        for e in guard.iter_mut() {
            if e.relationship_id == relationship_id {
                e.status = TraceRelationshipStatus::Invalidated;
                n += 1;
            }
        }
        Ok(n)
    }
}
