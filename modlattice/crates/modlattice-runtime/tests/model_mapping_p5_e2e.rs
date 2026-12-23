//! P5 端到端：映射执行扩展 + 冲突不覆盖 + 追溯落库（MDP5-02 / MDP5-04 / MDP5-05）。
//!
//! **测试边界**：直接构造 `ModelMappingHandler`（含/不含追溯端口），覆盖：
//! - 既有 P2 入参回归（`sourceSkeleton` + `mappingRules` 数组 → 原行为不变）；
//! - `mappingDefinition` 元数据透传（kind/direction）；
//! - 冲突检出：目标键碰撞 → `conflicts[]` 非空、targetSkeleton 保留首次值（不覆盖）；
//! - 双向同步可复现：同输入两次 → 同冲突集（确定性纯函数）；
//! - MDP5-04 追溯写回：执行映射后经内存 TraceRepository 回读 MAPS_TO / DERIVED_FROM 边。
//!
//! 与 P2 已验收的 `model_mapping_e2e.rs` 分离，不改既有测试。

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
use modlattice_runtime::capability::model::{ModelMappingHandler, model_catalogue};

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

fn spec(id: &str) -> &'static modlattice_runtime::capability::model::ModelCapabilitySpec {
    model_catalogue()
        .iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("未登记能力：{id}"))
}

/// 无追溯端口的调用（回归 + 冲突 + 幂等）。
fn invoke(id: &str, body: serde_json::Value) -> serde_json::Value {
    let handler = ModelMappingHandler::new(spec(id));
    handler
        .execute(&ctx(), CapabilityInput::new(body))
        .unwrap_or_else(|e| panic!("{id} 执行失败：{e}"))
        .into_value()
}

/// 带追溯端口的调用，返回 (输出, 留存边)。
fn invoke_with_traces(
    id: &str,
    body: serde_json::Value,
) -> (serde_json::Value, Arc<InMemoryTraces>) {
    let traces = Arc::new(InMemoryTraces::default());
    let handler =
        ModelMappingHandler::with_traces(spec(id), Arc::clone(&traces) as Arc<dyn TraceRepository>);
    let out = handler
        .execute(&ctx(), CapabilityInput::new(body))
        .unwrap_or_else(|e| panic!("{id} 执行失败：{e}"))
        .into_value();
    (out, traces)
}

// ─────────────────────────── 回归：P2 入参行为不变 ───────────────────────────

#[test]
fn legacy_input_behaves_unchanged() {
    let source = serde_json::json!({
        "businessObjects": [{ "name": "订单" }, { "name": "客户" }]
    });
    let rules = serde_json::json!([
        { "kind": "RENAME", "field": "businessObjects", "from": "name", "to": "label" }
    ]);
    let out = invoke(
        "model.mapping.apply",
        serde_json::json!({ "sourceSkeleton": source, "mappingRules": rules }),
    );
    assert_eq!(out["appliedCount"], 1);
    let bo = out["targetSkeleton"]["businessObjects"].as_array().unwrap();
    assert_eq!(bo[0]["label"], "订单");
    assert!(bo[0].get("name").is_none(), "RENAME 后原键应移除");
    // 新增字段存在但为空（无元素身份 → 不写追溯）。
    assert_eq!(out["conflicts"].as_array().unwrap().len(), 0);
    // 两条 item → 两条字段级关系（无元素身份）。
    assert_eq!(out["relations"].as_array().unwrap().len(), 2);
    assert!(out["relations"][0].get("sourceElementId").is_none());
}

// ─────────────────────── mappingDefinition 元数据透传（MDP5-02）───────────────────────

#[test]
fn mapping_definition_metadata_passthrough() {
    let source = serde_json::json!({ "entities": [{ "name": "A" }] });
    let rules = serde_json::json!([
        { "kind": "RENAME", "field": "entities", "from": "name", "to": "label" }
    ]);
    let out = invoke(
        "model.mapping.apply",
        serde_json::json!({
            "sourceSkeleton": source,
            "mappingRules": rules,
            "mappingDefinition": { "kind": "REFINEMENT", "direction": "UNIDIRECTIONAL" }
        }),
    );
    assert_eq!(out["mappingKind"], "REFINEMENT");
    assert_eq!(out["mappingDirection"], "UNIDIRECTIONAL");
}

// ──────────────────── 冲突不覆盖 + 可复现（MDP5-05 判据）────────────────────

#[test]
fn target_collision_is_recorded_not_overwritten() {
    // COPY：from=businessObjects, to=domainEvents，而 domainEvents 已存在不同值 → 冲突、保留首值。
    let source = serde_json::json!({
        "businessObjects": [{ "name": "订单" }],
        "domainEvents": [{ "name": "既有事件" }]
    });
    let rules = serde_json::json!([
        { "kind": "COPY", "from": "businessObjects", "to": "domainEvents" }
    ]);
    let out = invoke(
        "model.mapping.apply",
        serde_json::json!({ "sourceSkeleton": source, "mappingRules": rules }),
    );
    let conflicts = out["conflicts"].as_array().unwrap();
    assert_eq!(conflicts.len(), 1, "目标碰撞应检出 1 条冲突");
    assert_eq!(conflicts[0]["conflictKind"], "TARGET_COLLISION");
    // 不覆盖：domainEvents 保留首次值。
    let de = out["targetSkeleton"]["domainEvents"].as_array().unwrap();
    assert_eq!(de[0]["name"], "既有事件", "冲突不得静默覆盖目标值");
}

#[test]
fn collision_is_reproducible_across_two_runs() {
    let source = serde_json::json!({
        "businessObjects": [{ "name": "订单" }],
        "domainEvents": [{ "name": "既有事件" }]
    });
    let rules = serde_json::json!([
        { "kind": "COPY", "from": "businessObjects", "to": "domainEvents" }
    ]);
    let body = serde_json::json!({ "sourceSkeleton": source, "mappingRules": rules });
    let a = invoke("model.mapping.apply", body.clone());
    let b = invoke("model.mapping.apply", body);
    assert_eq!(
        a["conflicts"], b["conflicts"],
        "同输入两次 → 同冲突集（确定性）"
    );
    assert_eq!(a["targetSkeleton"], b["targetSkeleton"]);
}

#[test]
fn derive_is_reproducible_and_carries_stable_identity() {
    let source = serde_json::json!({ "id": EntityId::now_v7().to_text(), "name": "订单" });
    let body = serde_json::json!({
        "sourceElement": source,
        "derivationKind": "RENAME",
        "params": { "from": "name", "to": "label" }
    });
    let a = invoke("model.element.derive", body.clone());
    let b = invoke("model.element.derive", body);
    // _elementId 为稳定身份字段（UUIDv7，每次派生新生成，结构一致）。
    assert!(a["derivedElement"]["_elementId"].is_string());
    assert!(a["derivedElement"]["_derivedFrom"].is_object());
    // 结构一致（去掉随时间生成的身份字段后 deep-equal）。
    let strip = |v: &serde_json::Value| {
        let mut c = v.clone();
        if let Some(obj) = c["derivedElement"].as_object_mut() {
            obj.remove("_elementId");
        }
        c
    };
    assert_eq!(strip(&a), strip(&b));
}

// ──────────────────── MDP5-04：追溯写回 + 回读 ────────────────────

#[test]
fn mapping_apply_links_maps_to_edges() {
    let src_elem = EntityId::now_v7().to_text();
    let tgt_elem = EntityId::now_v7().to_text();
    let source = serde_json::json!({ "entities": [{ "name": "A" }] });
    let rules = serde_json::json!([
        {
            "kind": "RENAME",
            "field": "entities",
            "from": "name",
            "to": "label",
            "sourceElementId": src_elem,
            "targetElementId": tgt_elem
        }
    ]);
    let (out, traces) = invoke_with_traces(
        "model.mapping.apply",
        serde_json::json!({ "sourceSkeleton": source, "mappingRules": rules }),
    );
    assert_eq!(out["relations"].as_array().unwrap().len(), 1);
    // 回读：MAPS_TO 边存在，端点为元素身份。
    let page = traces
        .edges_from(&src_elem, Some(TraceKind::MapsTo), Page::first())
        .unwrap();
    assert_eq!(page.len(), 1, "应回读到一条 MAPS_TO 边");
    assert_eq!(page.items[0].to_id, tgt_elem);
    assert_eq!(page.items[0].status, TraceRelationshipStatus::Proposed);
}

#[test]
fn derive_links_derived_from_edge() {
    let src_elem = EntityId::now_v7().to_text();
    let source = serde_json::json!({ "id": src_elem, "name": "订单" });
    let (out, traces) = invoke_with_traces(
        "model.element.derive",
        serde_json::json!({
            "sourceElement": source,
            "derivationKind": "RENAME",
            "params": { "from": "name", "to": "label" }
        }),
    );
    let derived_id = out["derivedElement"]["_elementId"]
        .as_str()
        .unwrap()
        .to_string();
    let page = traces
        .edges_from(&derived_id, Some(TraceKind::DerivedFrom), Page::first())
        .unwrap();
    assert_eq!(page.len(), 1, "派生应写一条 DERIVED_FROM 边");
    assert_eq!(page.items[0].to_id, src_elem);
}

#[test]
fn field_only_relations_write_no_trace_edges() {
    // 无元素身份 → 即便注入端口也不写边（向后兼容，避免非法 UUID 端点）。
    let source = serde_json::json!({ "entities": [{ "name": "A" }] });
    let rules = serde_json::json!([
        { "kind": "RENAME", "field": "entities", "from": "name", "to": "label" }
    ]);
    let (_out, traces) = invoke_with_traces(
        "model.mapping.apply",
        serde_json::json!({ "sourceSkeleton": source, "mappingRules": rules }),
    );
    assert!(traces.is_empty(), "字段级关系不应产生追溯边");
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
        // 幂等：同 relationship_id 不重复。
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
