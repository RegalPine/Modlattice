//! P5 端到端：跨模型一致性检查 C0~C4 + 映射冲突裁决（MDP5-03 / MDP5-04 / MDP5-05）。
//!
//! **测试边界**：直接构造 `ConsistencyHandler`（含/不含追溯端口），覆盖：
//! - 五层各自可单独触发（C0~C4 level 参数分派）；
//! - 注入冲突 100% 检出且 finding 携带可定位 `involvedElements`（CE-001~CE-007 范式）；
//! - C4 返回 PENDING 占位不报错；有界超限返回 BLOCKED 而非 INCONSISTENT；
//! - MDP5-04：一致结论时以 ValidatedBy 边留痕（回读）；
//! - MDP5-05：裁决记录含来源与责任（decidedBy/rationale/evidenceRefs），
//!   canonical + ContentDigest 摘要可复现（同输入两次 → 同摘要）。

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
use modlattice_runtime::capability::consistency::{ConsistencyHandler, consistency_catalogue};

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

fn spec(id: &str) -> &'static modlattice_runtime::capability::model::ModelCapabilitySpec {
    consistency_catalogue()
        .iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("未登记一致性能力：{id}"))
}

fn check(body: serde_json::Value) -> serde_json::Value {
    let handler = ConsistencyHandler::new(spec("model.consistency.check"));
    handler
        .execute(&ctx(), CapabilityInput::new(body))
        .unwrap_or_else(|e| panic!("model.consistency.check 执行失败：{e}"))
        .into_value()
}

// ─────────────────── 五层各自可单独触发（判据）───────────────────

#[test]
fn each_layer_can_be_triggered_independently() {
    let models = serde_json::json!([
        { "modelId": "m1", "elements": [{ "elementId": "e1" }, { "elementId": "e2" }] }
    ]);
    let relations = serde_json::json!([
        { "sourceElementId": "e1", "targetElementId": "e2", "kind": "REFINEMENT" }
    ]);
    for level in ["C0", "C1", "C2", "C3", "C4"] {
        let out = check(serde_json::json!({
            "level": level,
            "participatingModels": models,
            "mappingRelations": relations
        }));
        assert_eq!(out["layer"], level, "{level} 应回显自身层次");
    }
}

// ───────────────── C0：引用不存在的元素 → INCONSISTENT + 定位 ─────────────────

#[test]
fn c0_detects_dangling_reference_with_element_identity() {
    // CE-001：映射引用了参与模型中不存在的元素。
    let models = serde_json::json!([
        { "modelId": "m1", "elements": [{ "elementId": "e1" }] }
    ]);
    let relations = serde_json::json!([
        { "sourceElementId": "e1", "targetElementId": "ghost", "kind": "MAPS_TO" }
    ]);
    let out = check(serde_json::json!({
        "level": "C0", "participatingModels": models, "mappingRelations": relations
    }));
    assert_eq!(out["status"], "INCONSISTENT");
    let findings = out["findings"].as_array().unwrap();
    assert!(!findings.is_empty(), "C0 应检出悬空引用");
    // 定位判据：每条 finding 携带可定位的 involvedElements。
    for f in findings {
        assert!(
            !f["involvedElements"].as_array().unwrap().is_empty(),
            "finding 必须定位到元素身份"
        );
    }
    assert!(findings.iter().any(|f| {
        f["involvedElements"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("ghost"))
    }));
}

// ───────────────── C1：关系端点引用不存在元素 → INCONSISTENT ─────────────────

#[test]
fn c1_detects_invalid_relationship_endpoint() {
    // CE-002：模型内关系引用不存在的元素。
    let models = serde_json::json!([
        {
            "modelId": "m1",
            "elements": [{ "elementId": "e1" }],
            "relationships": [{ "from": "e1", "to": "missing" }]
        }
    ]);
    let out = check(serde_json::json!({
        "level": "C1", "participatingModels": models, "mappingRelations": []
    }));
    assert_eq!(out["status"], "INCONSISTENT");
    assert!(!out["findings"].as_array().unwrap().is_empty());
}

// ───────────────── C2：映射关系缺 kind → INCONSISTENT(告警) ─────────────────

#[test]
fn c2_flags_missing_relation_kind() {
    // CE-003：语义层要求映射关系标注 kind。
    let relations = serde_json::json!([
        { "sourceElementId": "e1", "targetElementId": "e2" }
    ]);
    let out = check(serde_json::json!({
        "level": "C2", "participatingModels": [], "mappingRelations": relations
    }));
    assert_eq!(out["status"], "INCONSISTENT");
    let f = &out["findings"][0];
    assert_eq!(f["severity"], "WARNING");
    assert!(!f["involvedElements"].as_array().unwrap().is_empty());
}

// ───────────────── C3：自映射可检出；有界护栏超限返回 BLOCKED ─────────────────

#[test]
fn c3_flags_self_mapping_as_info() {
    // CE-004：源=目标自映射。
    let relations = serde_json::json!([
        { "sourceElementId": "e1", "targetElementId": "e1", "kind": "MAPS_TO" }
    ]);
    let out = check(serde_json::json!({
        "level": "C3", "participatingModels": [], "mappingRelations": relations
    }));
    assert_eq!(out["status"], "INCONSISTENT");
    assert_eq!(out["findings"][0]["severity"], "INFO");
}

#[test]
fn c3_over_bound_returns_blocked_not_inconsistent() {
    // 超过 P0 检查上限（1000）→ BLOCKED，不假报 INCONSISTENT（护栏判据）。
    let relations: Vec<serde_json::Value> = (0..1001)
        .map(|i| {
            serde_json::json!({
                "sourceElementId": format!("s{i}"),
                "targetElementId": format!("t{i}"),
                "kind": "MAPS_TO"
            })
        })
        .collect();
    let out = check(serde_json::json!({
        "level": "C3", "participatingModels": [], "mappingRelations": relations
    }));
    assert_eq!(out["status"], "BLOCKED");
}

// ───────────────── C4：占位 PENDING，不报错 ─────────────────

#[test]
fn c4_returns_pending_placeholder() {
    let out = check(serde_json::json!({
        "level": "C4", "participatingModels": [], "mappingRelations": []
    }));
    assert_eq!(out["status"], "NOT_EXECUTED");
    assert_eq!(out["findings"].as_array().unwrap().len(), 0);
}

// ───────────────── 一致路径：无违规 → CONSISTENT ─────────────────

#[test]
fn c0_clean_relations_are_consistent() {
    let models = serde_json::json!([
        { "modelId": "m1", "elements": [{ "elementId": "e1" }, { "elementId": "e2" }] }
    ]);
    let relations = serde_json::json!([
        { "sourceElementId": "e1", "targetElementId": "e2", "kind": "MAPS_TO" }
    ]);
    let out = check(serde_json::json!({
        "level": "C0", "participatingModels": models, "mappingRelations": relations
    }));
    assert_eq!(out["status"], "CONSISTENT");
}

// ───────────────── MDP5-04：一致结论写 ValidatedBy 边并可回读 ─────────────────

#[test]
fn consistent_check_links_validated_by_edge() {
    let e1 = EntityId::now_v7().to_text();
    let e2 = EntityId::now_v7().to_text();
    let models = serde_json::json!([
        { "modelId": "m1", "elements": [{ "elementId": e1 }, { "elementId": e2 }] }
    ]);
    let relations = serde_json::json!([
        { "sourceElementId": e1, "targetElementId": e2, "kind": "MAPS_TO" }
    ]);
    let traces = Arc::new(InMemoryTraces::default());
    let handler = ConsistencyHandler::with_traces(
        spec("model.consistency.check"),
        Arc::clone(&traces) as Arc<dyn TraceRepository>,
    );
    let out = handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "level": "C0", "participatingModels": models, "mappingRelations": relations
            })),
        )
        .unwrap()
        .into_value();
    assert_eq!(out["status"], "CONSISTENT");
    let page = traces
        .edges_from(&e1, Some(TraceKind::ValidatedBy), Page::first())
        .unwrap();
    assert_eq!(page.len(), 1, "一致结论应写一条 VALIDATED_BY 边");
    assert_eq!(page.items[0].to_id, e2);
}

#[test]
fn inconsistent_check_writes_no_validated_by_edge() {
    let models = serde_json::json!([
        { "modelId": "m1", "elements": [{ "elementId": "e1" }] }
    ]);
    let relations = serde_json::json!([
        { "sourceElementId": "e1", "targetElementId": "ghost", "kind": "MAPS_TO" }
    ]);
    let traces = Arc::new(InMemoryTraces::default());
    let handler = ConsistencyHandler::with_traces(
        spec("model.consistency.check"),
        Arc::clone(&traces) as Arc<dyn TraceRepository>,
    );
    let out = handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "level": "C0", "participatingModels": models, "mappingRelations": relations
            })),
        )
        .unwrap()
        .into_value();
    assert_eq!(out["status"], "INCONSISTENT");
    assert!(traces.is_empty(), "不一致结论不得写 VALIDATED_BY 边");
}

// ───────────────── MDP5-05：裁决能力（来源与责任 + 可复现摘要）─────────────────

#[test]
fn adjudicate_records_source_and_responsibility() {
    let out = adjudicate(serde_json::json!({
        "conflict": { "conflictKind": "TARGET_COLLISION", "involvedElements": ["e1", "e2"] },
        "adjudication": {
            "option": "ACCEPT_SOURCE",
            "rationale": "源侧为权威模型",
            "decidedBy": "architect-01",
            "decidedAt": "2026-01-01T00:00:00Z",
            "evidenceRefs": ["rev-123"]
        }
    }));
    assert_eq!(out["recorded"], true);
    assert_eq!(out["option"], "ACCEPT_SOURCE");
    assert_eq!(out["decidedBy"], "architect-01");
    assert_eq!(out["rationale"], "源侧为权威模型");
    assert_eq!(out["provenanceType"], "MAPPED");
    assert!(out["decisionDigest"].as_str().unwrap().len() >= 64);
    assert_eq!(out["evidenceRefs"].as_array().unwrap().len(), 1);
}

#[test]
fn adjudicate_digest_is_reproducible() {
    let body = serde_json::json!({
        "conflict": { "conflictKind": "IDENTITY_CONFLICT", "involvedElements": ["e1"] },
        "adjudication": {
            "option": "MERGE",
            "rationale": "两侧合并",
            "decidedBy": "lead",
            "decidedAt": "2026-01-02T00:00:00Z",
            "evidenceRefs": []
        }
    });
    let a = adjudicate(body.clone());
    let b = adjudicate(body);
    assert_eq!(
        a["decisionDigest"], b["decisionDigest"],
        "同输入 → 同摘要（可复现）"
    );
}

#[test]
fn adjudicate_rejects_missing_responsibility() {
    // rationale/decidedBy 缺失 → 违反「来源与责任」，应报错。
    let handler = ConsistencyHandler::new(spec("model.mapping.adjudicate"));
    let err = handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "conflict": { "conflictKind": "TARGET_COLLISION" },
                "adjudication": { "option": "REJECT", "rationale": "", "decidedBy": "" }
            })),
        )
        .expect_err("空 rationale/decidedBy 必须被拒");
    assert!(format!("{err:?}").contains("rationale") || format!("{err:?}").contains("来源与责任"));
}

#[test]
fn adjudicate_rejects_unknown_option() {
    let handler = ConsistencyHandler::new(spec("model.mapping.adjudicate"));
    let err = handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "conflict": { "conflictKind": "TARGET_COLLISION" },
                "adjudication": { "option": "WING_WING", "rationale": "x", "decidedBy": "y" }
            })),
        )
        .expect_err("未知裁决选项必须被拒");
    assert!(format!("{err:?}").contains("未知裁决选项"));
}

fn adjudicate(body: serde_json::Value) -> serde_json::Value {
    let handler = ConsistencyHandler::new(spec("model.mapping.adjudicate"));
    handler
        .execute(&ctx(), CapabilityInput::new(body))
        .unwrap_or_else(|e| panic!("model.mapping.adjudicate 执行失败：{e}"))
        .into_value()
}

// ─────────────────────────── 内存 TraceRepository ───────────────────────────

#[derive(Default)]
struct InMemoryTraces {
    edges: Mutex<Vec<TraceEdge>>,
}

impl InMemoryTraces {
    fn is_empty(&self) -> bool {
        self.edges.lock().unwrap().is_empty()
    }
}

impl TraceRepository for InMemoryTraces {
    fn link(&self, edge: &TraceEdge) -> RepositoryResult<()> {
        let mut guard = self.edges.lock().unwrap();
        if !guard
            .iter()
            .any(|e| e.relationship_id == edge.relationship_id)
        {
            guard.push(edge.clone());
        }
        Ok(())
    }

    fn trace_from_requirement(&self, _requirement: RequirementId) -> RepositoryResult<TraceChain> {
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
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        let guard = self.edges.lock().unwrap();
        let rows: Vec<TraceEdge> = guard
            .iter()
            .filter(|e| {
                e.from_id == from_id
                    && kind.is_none_or(|k| e.kind == k)
                    && status.is_none_or(|s| e.status == s)
            })
            .cloned()
            .collect();
        Ok(PageOf::from_window(rows, page))
    }

    fn edges_to_with_status(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        let guard = self.edges.lock().unwrap();
        let rows: Vec<TraceEdge> = guard
            .iter()
            .filter(|e| {
                e.to_id == to_id
                    && kind.is_none_or(|k| e.kind == k)
                    && status.is_none_or(|s| e.status == s)
            })
            .cloned()
            .collect();
        Ok(PageOf::from_window(rows, page))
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
