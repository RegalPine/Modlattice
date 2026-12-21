//! 集成测试（B07 §3）：追踪链完整性。
//!
//! 验证：追踪边由真实身份产生、查询限深度/规模/项目作用域且循环有界、
//! 覆盖率由真实边与分母计算，悬空边与错误覆盖率被识别（不伪造）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use modlattice_kernel::{RequirementId, Timestamp};
use modlattice_repository::{
    Page, PageOf, ProvenanceCompleteness, ProvenanceRecord, ProvenanceRepository, RepositoryError,
    RepositoryResult, TraceChain, TraceEdge, TraceKind, TraceOrigin, TraceRelationshipStatus,
    TraceRepository,
};
use modlattice_traceability::{
    CoverageAnalyzer, CoverageStatus, Direction, TraceQueryBounds, TraceQueryEngine,
};

/// 内存追踪仓储测试替身：仅够驱动查询引擎的读侧。
#[derive(Default)]
struct InMemoryTraces {
    edges: Mutex<Vec<TraceEdge>>,
}

impl InMemoryTraces {
    fn add(&self, from: &str, to: &str, kind: TraceKind) {
        let mut guard = self.edges.lock().unwrap();
        guard.push(TraceEdge {
            from_id: from.to_string(),
            to_id: to.to_string(),
            kind,
            created_at: Timestamp::now_utc(),
            relationship_id: format!("rel-{from}-{to}"),
            status: TraceRelationshipStatus::Active,
            origin: TraceOrigin::SystemGenerated,
            execution_id: Some("exec-1".to_string()),
            version_ref: None,
        });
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
        // 内存假件未截断，本批过滤结果就是全量，可如实报总数。
        let total = items.len() as u64;
        Ok(PageOf {
            items,
            offset: page.offset,
            limit: page.limit,
            has_more: false,
            total: Some(total),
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
        // 内存假件未截断，本批过滤结果就是全量，可如实报总数。
        let total = items.len() as u64;
        Ok(PageOf {
            items,
            offset: page.offset,
            limit: page.limit,
            has_more: false,
            total: Some(total),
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
        // 内存假件未截断，本批过滤结果就是全量，可如实报总数。
        let total = items.len() as u64;
        Ok(PageOf {
            items,
            offset: page.offset,
            limit: page.limit,
            has_more: false,
            total: Some(total),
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
        // 内存假件未截断，本批过滤结果就是全量，可如实报总数。
        let total = items.len() as u64;
        Ok(PageOf {
            items,
            offset: page.offset,
            limit: page.limit,
            has_more: false,
            total: Some(total),
        })
    }
    fn invalidate_relationship(&self, _id: &str) -> RepositoryResult<usize> {
        Ok(0)
    }
}

/// 来源仓储空替身（trace_bounded 不使用，仅满足构造）。
struct NoProvenance;
impl ProvenanceRepository for NoProvenance {
    fn record(&self, _p: &ProvenanceRecord) -> RepositoryResult<()> {
        Err(RepositoryError::storage("unused"))
    }
    fn get(&self, _id: &str) -> RepositoryResult<Option<ProvenanceRecord>> {
        Ok(None)
    }
    fn list_for_asset(
        &self,
        _asset: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ProvenanceRecord>> {
        Ok(PageOf::empty(page))
    }
    fn chain_for_asset(
        &self,
        _asset: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ProvenanceRecord>> {
        Ok(PageOf::empty(page))
    }
    fn check_completeness(&self, _asset: &str) -> RepositoryResult<ProvenanceCompleteness> {
        Ok(ProvenanceCompleteness::Untraced)
    }
}

fn engine(traces: Arc<InMemoryTraces>) -> TraceQueryEngine {
    TraceQueryEngine::new(
        traces as Arc<dyn TraceRepository>,
        Arc::new(NoProvenance) as Arc<dyn ProvenanceRepository>,
    )
}

/// §3：深度限界截断长链并给出可核对警告，而非无限展开。
#[test]
fn depth_bound_truncates_long_chain() {
    let traces = Arc::new(InMemoryTraces::default());
    // n0 → n1 → n2 → n3 → n4
    for i in 0..4 {
        traces.add(
            &format!("n{i}"),
            &format!("n{}", i + 1),
            TraceKind::DependsOn,
        );
    }
    let eng = engine(Arc::clone(&traces));
    let result = eng
        .trace_bounded(
            "n0",
            &[TraceKind::DependsOn],
            Direction::Forward,
            TraceQueryBounds {
                max_depth: 2,
                max_nodes: 100,
            },
            None,
        )
        .unwrap();
    // 深度上限 2：可达 n1、n2，不含 n3/n4。
    assert!(result.related_assets.contains(&"n1".to_string()));
    assert!(result.related_assets.contains(&"n2".to_string()));
    assert!(!result.related_assets.contains(&"n4".to_string()));
    assert!(
        result.warnings.iter().any(|w| w.contains("深度上限")),
        "截断须留警告: {:?}",
        result.warnings
    );
}

/// §3：循环有界——A→B→A 不死循环，正常返回。
#[test]
fn cycles_are_bounded() {
    let traces = Arc::new(InMemoryTraces::default());
    traces.add("A", "B", TraceKind::DependsOn);
    traces.add("B", "A", TraceKind::DependsOn);
    let eng = engine(Arc::clone(&traces));
    let result = eng
        .trace_bounded(
            "A",
            &[TraceKind::DependsOn],
            Direction::Forward,
            TraceQueryBounds::default(),
            None,
        )
        .unwrap();
    assert!(result.related_assets.contains(&"B".to_string()));
    // 终止即证明循环有界（否则本测试挂起）。
}

/// §3：项目作用域——越界节点被标记而非伪造纳入。
#[test]
fn out_of_scope_edge_is_flagged_not_followed() {
    let traces = Arc::new(InMemoryTraces::default());
    traces.add("root", "inside", TraceKind::DerivedFrom);
    traces.add("inside", "foreign", TraceKind::DerivedFrom);
    let mut scope = std::collections::BTreeSet::new();
    scope.insert("root".to_string());
    scope.insert("inside".to_string());
    let eng = engine(Arc::clone(&traces));
    let result = eng
        .trace_bounded(
            "root",
            &[TraceKind::DerivedFrom],
            Direction::Forward,
            TraceQueryBounds::default(),
            Some(&scope),
        )
        .unwrap();
    assert!(result.related_assets.contains(&"inside".to_string()));
    assert!(
        !result.related_assets.contains(&"foreign".to_string()),
        "越界节点不得纳入"
    );
    assert!(
        result.warnings.iter().any(|w| w.contains("越出项目作用域")),
        "{:?}",
        result.warnings
    );
}

/// §3：覆盖率真算——分母来自真实需求集合，未覆盖需求不被伪造。
#[test]
fn coverage_rate_uses_real_denominator() {
    let traces = Arc::new(InMemoryTraces::default());
    // req-1 有建模边；req-2 无任何边（应记为未覆盖，而非硬编码 83%）。
    traces.add("req-1", "model-1", TraceKind::DerivedFrom);
    let analyzer = CoverageAnalyzer::new(traces as Arc<dyn TraceRepository>);
    let reqs: Vec<String> = vec!["req-1".into(), "req-2".into()];
    let infra: Vec<String> = vec!["README.md".into()];
    let cov = analyzer.analyze_project(&reqs, &infra).unwrap();

    assert_eq!(cov.total_requirements, 2, "分母 = 真实需求数");
    assert_eq!(cov.covered, 1);
    assert_eq!(cov.uncovered, 1);
    // 覆盖率 50%，绝非伪造的固定值。
    assert!((cov.coverage_rate_percent - 50.0).abs() < f64::EPSILON);
    // 无来源基础设施文件被单独分类，不进需求分母。
    assert!(
        cov.infrastructure_unsourced
            .contains(&"README.md".to_string())
    );

    let req2 = cov
        .requirements
        .iter()
        .find(|r| r.requirement_ref == "req-2")
        .unwrap();
    assert_eq!(req2.status, CoverageStatus::Unmapped);
}
