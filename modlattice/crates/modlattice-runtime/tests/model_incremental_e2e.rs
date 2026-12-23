//! MODEL-P7 e2e：增量影响分析 → 失效落边（MDP7-02，A14）。
//!
//! **判据**（计划 §10 硬约束）：
//! - 变更必触发影响分析：给定变更根 → `ImpactAnalyzer`（复用 traceability 有界 BFS）取受影响集 →
//!   model 侧规则映射 → 触发项落 `invalidate_relationship`（边状态置 `Invalidated`，保留历史非物理删）；
//! - **可复现**：两份同构新鲜图各跑一次 → `impactDigest` 逐字节一致（同输入同失效集）；
//! - **不确定显式标注**：确定变更下 `indeterminate` 为空且 affected 全含处置，绝不静默吞影响；
//! - **超限 BLOCKED 非 OOM**：高扇出达 BFS 节点上限 → `blocked=true` + capped 警告（不静默丢边）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use modlattice_capability::{CapabilityHandler, CapabilityInput};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, RequirementId, Timestamp,
    WorkspaceId,
};
use modlattice_repository::{
    Page, PageOf, RepositoryResult, TraceChain, TraceEdge, TraceKind, TraceOrigin,
    TraceRelationshipStatus, TraceRepository,
};
use modlattice_runtime::capability::incremental::{IncrementalHandler, incremental_catalogue};

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

fn spec() -> &'static modlattice_runtime::capability::model::ModelCapabilitySpec {
    incremental_catalogue()
        .iter()
        .find(|s| s.id == "model.incremental.analyze")
        .unwrap_or_else(|| panic!("未登记增量能力 model.incremental.analyze"))
}

fn uuid(seed: u32) -> String {
    EntityId::parse(&format!("{seed:08x}-0000-4000-8000-000000000abc"))
        .unwrap()
        .to_text()
}

/// 构造一条 Active 传播边（DependsOn），供 `ImpactAnalyzer` BFS 消费。
fn active_edge(from: &str, to: &str, kind: TraceKind, rel: &str) -> TraceEdge {
    TraceEdge {
        from_id: from.to_string(),
        to_id: to.to_string(),
        kind,
        created_at: Timestamp::now_utc(),
        relationship_id: rel.to_string(),
        status: TraceRelationshipStatus::Active,
        origin: TraceOrigin::SystemGenerated,
        execution_id: None,
        version_ref: None,
    }
}

/// 链式图：root → a → b → c（三段 DependsOn，深度 1/2/3）。
fn chain_graph() -> Arc<GraphTraces> {
    let g = Arc::new(GraphTraces::default());
    let root = uuid(1);
    let a = uuid(2);
    let b = uuid(3);
    let c = uuid(4);
    g.link(&active_edge(&root, &a, TraceKind::DependsOn, "rel-root-a"))
        .unwrap();
    g.link(&active_edge(&a, &b, TraceKind::DependsOn, "rel-a-b"))
        .unwrap();
    g.link(&active_edge(&b, &c, TraceKind::DependsOn, "rel-b-c"))
        .unwrap();
    g
}

#[test]
fn change_triggers_impact_and_invalidates_propagating_edges() {
    let g = chain_graph();
    let root = uuid(1);
    let handler =
        IncrementalHandler::with_traces(spec(), Arc::clone(&g) as Arc<dyn TraceRepository>);
    let out = handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "rootRef": root, "changeClass": "DEPENDENCY_CHANGED"
            })),
        )
        .unwrap()
        .into_value();

    // 受影响集覆盖 a/b/c 三段下游。
    let affected = out["affected"].as_array().unwrap();
    assert_eq!(affected.len(), 3, "链式依赖应取三个下游受影响项");
    assert_eq!(out["blocked"], false);
    assert!(
        out["indeterminate"].as_array().unwrap().is_empty(),
        "确定影响不产不确定标注"
    );
    // 每个 affected 项都带处置，绝不静默无影响。
    for item in affected {
        assert!(item["decision"].is_string());
        assert_ne!(item["decision"], "UNCHANGED", "确定变更不得静默判无影响");
    }
    // 触发失效：依赖类变更 ObligationRerun/FullRevalidate 均触发，三段边都应落失效。
    let invalidated = out["invalidations"].as_array().unwrap();
    assert_eq!(invalidated.len(), 3, "三段传播边都应触发失效");

    // 落失效后边状态为 Invalidated 且保留历史（未物理删除，边总数不变）。
    let guard = g.edges.lock().unwrap();
    assert_eq!(guard.len(), 3, "失效不得物理删除边（保留历史）");
    assert!(
        guard
            .iter()
            .all(|e| e.status == TraceRelationshipStatus::Invalidated),
        "触发项对应边应全部置 Invalidated"
    );
}

#[test]
fn same_graph_twice_yields_identical_impact_digest() {
    // 可复现：两份同构新鲜图各跑一次 → impactDigest 逐字节一致。
    let root = uuid(1);
    let body = serde_json::json!({ "rootRef": root, "changeClass": "TYPE_CHANGED" });

    let g1 = chain_graph();
    let d1 = IncrementalHandler::with_traces(spec(), Arc::clone(&g1) as Arc<dyn TraceRepository>)
        .execute(&ctx(), CapabilityInput::new(body.clone()))
        .unwrap()
        .into_value()["impactDigest"]
        .as_str()
        .unwrap()
        .to_string();

    let g2 = chain_graph();
    let d2 = IncrementalHandler::with_traces(spec(), Arc::clone(&g2) as Arc<dyn TraceRepository>)
        .execute(&ctx(), CapabilityInput::new(body))
        .unwrap()
        .into_value()["impactDigest"]
        .as_str()
        .unwrap()
        .to_string();

    assert_eq!(d1, d2, "同输入两次失效集摘要必须一致（可复现）");
    assert!(!d1.is_empty());
}

#[test]
fn deep_wide_tree_reaching_node_cap_is_blocked_not_silent() {
    // 影响传播累计节点超 BFS max_nodes=1000 → 达上限记 capped 警告、blocked=true，不 OOM、不静默丢边。
    // 构造 root → 50 分支 → 每支 40 叶（DependsOn 链）：可达 ~1+50+2000 远超上限。
    let g = Arc::new(GraphTraces::default());
    let root = uuid(1);
    for i in 0..50u32 {
        let branch = uuid(1_000 + i);
        g.link(&active_edge(
            &root,
            &branch,
            TraceKind::DependsOn,
            &format!("rel-b-{i}"),
        ))
        .unwrap();
        for j in 0..40u32 {
            let leaf = uuid(100_000 + i * 100 + j);
            g.link(&active_edge(
                &branch,
                &leaf,
                TraceKind::DependsOn,
                &format!("rel-l-{i}-{j}"),
            ))
            .unwrap();
        }
    }
    let handler =
        IncrementalHandler::with_traces(spec(), Arc::clone(&g) as Arc<dyn TraceRepository>);
    let out = handler
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "rootRef": root, "changeClass": "DEPENDENCY_CHANGED"
            })),
        )
        .unwrap()
        .into_value();

    assert_eq!(out["blocked"], true, "达节点上限须 BLOCKED（非 OOM）");
    assert!(
        !out["warnings"].as_array().unwrap().is_empty(),
        "截断必须显式记警告，不得静默丢边"
    );
    // 受影响集覆盖大量节点（证明确实遍历到上限而非空返回）。
    assert!(
        out["affected"].as_array().unwrap().len() >= 999,
        "应遍历至节点上限"
    );
}

#[test]
fn missing_traces_port_is_rejected_not_silent() {
    // 无追溯端口 → 明确报错（不静默产空影响集冒充「无影响」）。
    let out = IncrementalHandler::new(spec()).execute(
        &ctx(),
        CapabilityInput::new(serde_json::json!({
            "rootRef": uuid(1), "changeClass": "DEPENDENCY_CHANGED"
        })),
    );
    assert!(out.is_err(), "缺追溯端口必须报错而非静默");
}

#[test]
fn unknown_change_class_is_rejected() {
    let g = chain_graph();
    let out = IncrementalHandler::with_traces(spec(), Arc::clone(&g) as Arc<dyn TraceRepository>)
        .execute(
            &ctx(),
            CapabilityInput::new(serde_json::json!({
                "rootRef": uuid(1), "changeClass": "BOGUS_CLASS"
            })),
        );
    assert!(out.is_err(), "未知变更类别必须拒绝（不默认某类静默处理）");
}

// ───────────────── 最小内存追溯图 fake（状态感知 + 支持失效） ─────────────────

#[derive(Default)]
struct GraphTraces {
    edges: Mutex<Vec<TraceEdge>>,
}

impl TraceRepository for GraphTraces {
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
