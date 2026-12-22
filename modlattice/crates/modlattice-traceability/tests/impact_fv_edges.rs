//! 规范来源：MLT-FV-010 §7.3（FV 追溯边 VALIDATES/PROVES/INVALIDATES）+ MLT-ARCH-011 §11
//! 影响分析 + 计划 D4/FVP5-02「依赖图消费 FV 追溯边」。
//!
//! 证明 [`ImpactAnalyzer`] 的 BFS 传播纳入既有 FV `TraceKind`（`ValidatedBy`/`VerifiedBy`/
//! `Supersedes`），且：
//! - **不加 `ImpactType` 变体**：`ALL` 仍 `[;5]`，`TraceKind::ALL` 仍 `13`（§17.8 冻结零触碰）；
//! - **不建第二张依赖图**：`ImpactAnalyzer` 与 `TraceQueryEngine` 共用同一 `Arc<dyn TraceRepository>`
//!   （结构断言：同一批 FV 边两处皆可见，无新增图库/无第二边集）；
//! - **分类映射忠实**：`VerifiedBy`/`ValidatedBy` 一跳→`Direct`、多跳→`Transitive`；
//!   `Supersedes`→`Direct`（失效直接传播）；
//! - **可证伪**：非传播边（`Implements`）不纳入、失效边（非 Active）不纳入、节点上限截断有警告；
//!   既有 5 边语义逐字节不变（回归锁）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use modlattice_kernel::{RequirementId, Timestamp};
use modlattice_repository::{
    Page, PageOf, RepositoryResult, TraceChain, TraceEdge, TraceKind, TraceOrigin,
    TraceRelationshipStatus, TraceRepository,
};
use modlattice_traceability::{
    Direction, ImpactAnalyzer, ImpactType, TraceQueryBounds, TraceQueryEngine,
};

/// 内存追踪仓储替身（与 `trace_chain_integrity.rs` 同形制，只服务读侧）。
#[derive(Default)]
struct InMemoryTraces {
    edges: Mutex<Vec<TraceEdge>>,
}

impl InMemoryTraces {
    fn add(&self, from: &str, to: &str, kind: TraceKind, status: TraceRelationshipStatus) {
        self.edges.lock().unwrap().push(TraceEdge {
            from_id: from.to_string(),
            to_id: to.to_string(),
            kind,
            created_at: Timestamp::now_utc(),
            relationship_id: format!("rel-{from}-{to}"),
            status,
            origin: TraceOrigin::SystemGenerated,
            execution_id: Some("exec-1".to_string()),
            version_ref: None,
        });
    }
    fn active(&self, from: &str, to: &str, kind: TraceKind) {
        self.add(from, to, kind, TraceRelationshipStatus::Active);
    }
}

impl TraceRepository for InMemoryTraces {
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
        let items: Vec<TraceEdge> = guard
            .iter()
            .filter(|e| e.from_id == from_id && kind.is_none_or(|k| e.kind == k))
            .cloned()
            .collect();
        Ok(PageOf {
            items,
            offset: page.offset,
            limit: page.limit,
            has_more: false,
            total: None,
        })
    }
    fn edges_to(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        let guard = self.edges.lock().unwrap();
        let items: Vec<TraceEdge> = guard
            .iter()
            .filter(|e| e.to_id == to_id && kind.is_none_or(|k| e.kind == k))
            .cloned()
            .collect();
        Ok(PageOf {
            items,
            offset: page.offset,
            limit: page.limit,
            has_more: false,
            total: None,
        })
    }
    fn unlink(&self, _edge: &TraceEdge) -> RepositoryResult<usize> {
        Ok(0)
    }
    fn edges_from_with_status(
        &self,
        from_id: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        let guard = self.edges.lock().unwrap();
        let items: Vec<TraceEdge> = guard
            .iter()
            .filter(|e| {
                e.from_id == from_id
                    && kind.is_none_or(|k| e.kind == k)
                    && status.is_none_or(|s| e.status == s)
            })
            .cloned()
            .collect();
        Ok(PageOf {
            items,
            offset: page.offset,
            limit: page.limit,
            has_more: false,
            total: None,
        })
    }
    fn edges_to_with_status(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        let guard = self.edges.lock().unwrap();
        let items: Vec<TraceEdge> = guard
            .iter()
            .filter(|e| {
                e.to_id == to_id
                    && kind.is_none_or(|k| e.kind == k)
                    && status.is_none_or(|s| e.status == s)
            })
            .cloned()
            .collect();
        Ok(PageOf {
            items,
            offset: page.offset,
            limit: page.limit,
            has_more: false,
            total: None,
        })
    }
    fn invalidate_relationship(&self, _id: &str) -> RepositoryResult<usize> {
        Ok(0)
    }
}

fn analyzer(traces: Arc<InMemoryTraces>) -> ImpactAnalyzer {
    ImpactAnalyzer::new(traces)
}

fn find<'a>(
    result: &'a modlattice_traceability::ImpactAnalysisResult,
    asset: &str,
) -> Option<&'a modlattice_traceability::impact::AffectedAsset> {
    result.affected_assets.iter().find(|a| a.asset_ref == asset)
}

// ─────────────── 正向①：VerifiedBy 一跳 → Direct + relation 注记 + via 前驱 ───────────────

#[test]
fn verified_by_one_hop_is_direct_with_relation_and_via() {
    let traces = Arc::new(InMemoryTraces::default());
    traces.active("model-a", "proof-1", TraceKind::VerifiedBy);
    let out = analyzer(traces).analyze("model-a").expect("分析应成功");
    let hit = find(&out, "proof-1").expect("VerifiedBy 一跳应纳入");
    assert_eq!(hit.impact_type, ImpactType::Direct, "一跳应为 Direct");
    assert_eq!(hit.depth, 1);
    assert_eq!(hit.relation, TraceKind::VerifiedBy, "relation 应记边类型");
    assert_eq!(hit.via.as_deref(), Some("model-a"), "via 应记前驱（根）");
}

// ─────────────── 正向②：ValidatedBy 多跳 → Transitive ───────────────

#[test]
fn validated_by_multi_hop_is_transitive() {
    let traces = Arc::new(InMemoryTraces::default());
    traces.active("model-a", "oblig-1", TraceKind::ValidatedBy);
    traces.active("oblig-1", "evid-1", TraceKind::ValidatedBy);
    let out = analyzer(traces).analyze("model-a").expect("分析应成功");
    let one = find(&out, "oblig-1").expect("一跳纳入");
    assert_eq!(one.impact_type, ImpactType::Direct);
    assert_eq!(one.relation, TraceKind::ValidatedBy);
    let two = find(&out, "evid-1").expect("二跳经 ValidatedBy 纳入");
    assert_eq!(
        two.impact_type,
        ImpactType::Transitive,
        "多跳应为 Transitive"
    );
    assert_eq!(two.depth, 2);
    assert_eq!(two.via.as_deref(), Some("oblig-1"), "via 记中间跳前驱");
}

// ─────────────── 正向③：Supersedes → Direct（失效直接传播，即便多跳） ───────────────

#[test]
fn supersedes_propagates_as_direct_invalidation_even_multi_hop() {
    let traces = Arc::new(InMemoryTraces::default());
    traces.active("rev-2", "rev-1", TraceKind::Supersedes);
    traces.active("rev-1", "proof-old", TraceKind::Supersedes);
    let out = analyzer(traces).analyze("rev-2").expect("分析应成功");
    let two = find(&out, "proof-old").expect("Supersedes 二跳应纳入");
    assert_eq!(
        two.impact_type,
        ImpactType::Direct,
        "替代失效即使多跳仍记 Direct（不因桶缺位误降级）"
    );
    assert_eq!(two.relation, TraceKind::Supersedes);
}

// ─────────────── 冻结锁：不加 ImpactType 变体、不动 TraceKind::ALL=13 ───────────────

#[test]
fn vocabulary_freeze_impact_type_and_trace_kind_unchanged() {
    // D4 忠实读法：只扩传播边集，绝不新增 ImpactType 变体 / 新 TraceKind。
    assert_eq!(ImpactType::ALL.len(), 5, "影响类型仍五种（§17.8 冻结）");
    assert_eq!(
        TraceKind::ALL.len(),
        13,
        "追溯关系类型仍十三种（零新 TraceKind）"
    );
    // 三个 FV 边本就是既有词表成员（非本卡新增）。
    for k in [
        TraceKind::ValidatedBy,
        TraceKind::VerifiedBy,
        TraceKind::Supersedes,
    ] {
        assert!(TraceKind::ALL.contains(&k), "{k:?} 应为既有标准类型");
    }
}

// ─────────────── 「只有一张图」结构断言：同一 Arc 两处皆见 FV 边 ───────────────

#[test]
fn single_graph_shared_by_impact_and_query_no_second_store() {
    let traces = Arc::new(InMemoryTraces::default());
    traces.active("model-a", "proof-1", TraceKind::VerifiedBy);
    // ImpactAnalyzer 与 TraceQueryEngine 共用同一 Arc<dyn TraceRepository>（无第二边集）。
    let shared: Arc<dyn TraceRepository> = traces.clone();
    let out = ImpactAnalyzer::new(Arc::clone(&shared))
        .analyze("model-a")
        .expect("影响分析应成功");
    assert!(find(&out, "proof-1").is_some(), "影响图应见 VerifiedBy 边");
    let query = TraceQueryEngine::with_traces(Arc::clone(&shared));
    let bounded = query
        .trace_bounded(
            "model-a",
            &[TraceKind::VerifiedBy],
            Direction::Forward,
            TraceQueryBounds::default(),
            None,
        )
        .expect("有界追踪应成功");
    assert!(
        bounded.related_assets.iter().any(|a| a == "proof-1"),
        "同一仓储经查询引擎亦应见同一 FV 边（证明只有一张依赖图）"
    );
}

// ─────────────── 负向/变异：非传播边、失效边、节点上限截断 ───────────────

#[test]
fn non_propagated_edge_is_not_traversed() {
    let traces = Arc::new(InMemoryTraces::default());
    // Implements 不在传播边集（既有 5 + FV 3 之外）→ 不应纳入。
    traces.active("model-a", "impl-1", TraceKind::Implements);
    let out = analyzer(traces).analyze("model-a").expect("分析应成功");
    assert!(
        find(&out, "impl-1").is_none(),
        "Implements 非传播边，不应被纳入影响集"
    );
}

#[test]
fn invalidated_edge_is_not_traversed() {
    let traces = Arc::new(InMemoryTraces::default());
    traces.add(
        "model-a",
        "proof-old",
        TraceKind::VerifiedBy,
        TraceRelationshipStatus::Invalidated,
    );
    let out = analyzer(traces).analyze("model-a").expect("分析应成功");
    assert!(
        find(&out, "proof-old").is_none(),
        "非 Active 的 FV 边不应被纳入（仅 Active 传播）"
    );
}

#[test]
fn node_cap_records_warning_not_silent_loss() {
    let traces = Arc::new(InMemoryTraces::default());
    // 根扇出 3 个 VerifiedBy 目标。
    for t in ["p1", "p2", "p3"] {
        traces.active("model-a", t, TraceKind::VerifiedBy);
    }
    // 上限设为 2（含根自身已计 1）→ 至多纳入 1 个目标后截断并告警。
    let out = analyzer(traces)
        .with_max_nodes(2)
        .analyze("model-a")
        .expect("分析应成功");
    assert!(!out.warnings.is_empty(), "达节点上限应记警告，绝不静默丢边");
    assert!(out.affected_assets.len() < 3, "上限截断后纳入数必小于全量");
}

// ─────────────── 回归锁：既有 5 边语义逐字节不变 ───────────────

#[test]
fn legacy_five_edge_semantics_unchanged() {
    let traces = Arc::new(InMemoryTraces::default());
    traces.active("root", "dep", TraceKind::DependsOn);
    traces.active("dep", "ref", TraceKind::References);
    let out = analyzer(traces).analyze("root").expect("分析应成功");
    assert_eq!(
        find(&out, "dep").expect("DependsOn").impact_type,
        ImpactType::Dependency,
        "DependsOn 仍映射 Dependency"
    );
    assert_eq!(
        find(&out, "ref").expect("References").impact_type,
        ImpactType::Potential,
        "References 多跳仍映射 Potential（既有语义不变）"
    );
}
