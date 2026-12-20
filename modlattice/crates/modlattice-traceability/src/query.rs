//! 追踪查询引擎（MLT-ARCH-011 §10）。
//!
//! 七种标准查询：需求→模型、需求→工件、元素→文件、文件→来源、
//! 生成 I/O、验证证据、模型变更影响。

use std::collections::BTreeSet;
use std::sync::Arc;

use modlattice_kernel::EntityId;
use modlattice_repository::{
    Page, PageOf, ProvenanceCompleteness, ProvenanceRecord, ProvenanceRepository, RepositoryResult,
    TraceEdge, TraceKind, TraceRelationshipStatus, TraceRepository,
};

/// 追踪查询结果（ARCH-011 §10.1）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceQueryResult {
    /// 查询身份。
    pub query_id: String,
    /// 根资产引用。
    pub root_asset_ref: String,
    /// 关联资产集合（去重、升序）。
    pub related_assets: Vec<String>,
    ///  traversed 关系边。
    pub relationships: Vec<TraceEdge>,
    /// 完整性状态。
    pub completeness_status: CompletenessStatus,
    /// 警告信息。
    pub warnings: Vec<String>,
}

/// 完整性状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompletenessStatus {
    /// 完整（所有预期路径均已追踪）。
    Complete,
    /// 部分（存在路径但非全部覆盖）。
    Partial,
    /// 缺失（无追踪关系）。
    Missing,
}

impl CompletenessStatus {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            CompletenessStatus::Complete => "COMPLETE",
            CompletenessStatus::Partial => "PARTIAL",
            CompletenessStatus::Missing => "MISSING",
        }
    }
}

/// 追踪查询限界（B07 §3：查询限制深度与访问规模，循环有界）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceQueryBounds {
    /// 最大遍历深度（跳数）；达到上限即停止扩展并记入警告。
    pub max_depth: usize,
    /// 最大访问节点数（防爆炸）；超出即截断并记入警告。
    pub max_nodes: usize,
}

impl Default for TraceQueryBounds {
    fn default() -> Self {
        Self {
            max_depth: 16,
            max_nodes: 1000,
        }
    }
}

/// 遍历方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// 正向：沿 `from_id == 当前节点` 出边。
    Forward,
    /// 反向：沿 `to_id == 当前节点` 入边。
    Backward,
}

/// 空来源仓储：为 [`TraceQueryEngine::with_traces`] 提供占位端口。
struct EmptyProvenance;

impl ProvenanceRepository for EmptyProvenance {
    fn record(&self, _provenance: &ProvenanceRecord) -> RepositoryResult<()> {
        Ok(())
    }
    fn get(&self, _provenance_id: &str) -> RepositoryResult<Option<ProvenanceRecord>> {
        Ok(None)
    }
    fn list_for_asset(
        &self,
        _asset_ref: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ProvenanceRecord>> {
        Ok(PageOf::empty(page))
    }
    fn chain_for_asset(
        &self,
        _asset_ref: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ProvenanceRecord>> {
        Ok(PageOf::empty(page))
    }
    fn check_completeness(&self, _asset_ref: &str) -> RepositoryResult<ProvenanceCompleteness> {
        Ok(ProvenanceCompleteness::Untraced)
    }
}

/// 追踪查询引擎（ARCH-011 §10.1 七种查询）。
pub struct TraceQueryEngine {
    traces: Arc<dyn TraceRepository>,
    provenance: Arc<dyn ProvenanceRepository>,
}

impl TraceQueryEngine {
    /// 构造查询引擎（持有 `Arc` 端口，与运行时装配同形）。
    pub fn new(
        traces: Arc<dyn TraceRepository>,
        provenance: Arc<dyn ProvenanceRepository>,
    ) -> Self {
        Self { traces, provenance }
    }

    /// 仅注入追踪仓储的构造：来源链查询（查询 4）将返回空，其余追踪查询可用。
    ///
    /// 适用于宿主只有 `TraceRepository` 端口、尚未装配 `ProvenanceRepository` 的场景
    /// （如 B07 §3 示例工程回读）。
    #[must_use]
    pub fn with_traces(traces: Arc<dyn TraceRepository>) -> Self {
        Self {
            traces,
            provenance: Arc::new(EmptyProvenance),
        }
    }

    /// 查询 1：需求 → 模型（`DerivedFrom` / `RefinedFrom` 关系）。
    pub fn trace_requirement_to_model(
        &self,
        requirement_ref: &str,
    ) -> Result<TraceQueryResult, String> {
        let mut related = BTreeSet::new();
        let mut edges = Vec::new();
        let page = Page::first();

        for kind in [TraceKind::DerivedFrom, TraceKind::RefinedFrom] {
            let result = self
                .traces
                .edges_from_with_status(
                    requirement_ref,
                    Some(kind),
                    Some(TraceRelationshipStatus::Active),
                    page,
                )
                .map_err(|e| e.to_string())?;
            for edge in result.items {
                related.insert(edge.to_id.clone());
                edges.push(edge);
            }
        }

        let completeness = if related.is_empty() {
            CompletenessStatus::Missing
        } else {
            CompletenessStatus::Complete
        };

        Ok(TraceQueryResult {
            query_id: EntityId::now_v7().to_text(),
            root_asset_ref: requirement_ref.to_string(),
            related_assets: related.into_iter().collect(),
            relationships: edges,
            completeness_status: completeness,
            warnings: Vec::new(),
        })
    }

    /// 查询 2：需求 → 工件（经模型中转到工件）。
    pub fn trace_requirement_to_artifact(
        &self,
        requirement_ref: &str,
    ) -> Result<TraceQueryResult, String> {
        let mut related = BTreeSet::new();
        let mut edges = Vec::new();
        let page = Page::first();

        // 第一跳：需求 → 模型
        let first_hop = self
            .traces
            .edges_from_with_status(
                requirement_ref,
                Some(TraceKind::DerivedFrom),
                Some(TraceRelationshipStatus::Active),
                page,
            )
            .map_err(|e| e.to_string())?;

        for edge in first_hop.items {
            let model_ref = edge.to_id.clone();
            edges.push(edge);

            // 第二跳：模型 → 工件
            let second_hop = self
                .traces
                .edges_from_with_status(
                    &model_ref,
                    Some(TraceKind::GeneratedBy),
                    Some(TraceRelationshipStatus::Active),
                    page,
                )
                .map_err(|e| e.to_string())?;
            for edge2 in second_hop.items {
                related.insert(edge2.to_id.clone());
                edges.push(edge2);
            }
        }

        let completeness = if related.is_empty() {
            CompletenessStatus::Missing
        } else {
            CompletenessStatus::Complete
        };

        Ok(TraceQueryResult {
            query_id: EntityId::now_v7().to_text(),
            root_asset_ref: requirement_ref.to_string(),
            related_assets: related.into_iter().collect(),
            relationships: edges,
            completeness_status: completeness,
            warnings: Vec::new(),
        })
    }

    /// 查询 3：元素 → 文件（`Implements` / `Realizes` / `MapsTo`）。
    pub fn trace_element_to_file(&self, element_ref: &str) -> Result<TraceQueryResult, String> {
        let mut related = BTreeSet::new();
        let mut edges = Vec::new();
        let page = Page::first();

        for kind in [
            TraceKind::Implements,
            TraceKind::Realizes,
            TraceKind::MapsTo,
        ] {
            let result = self
                .traces
                .edges_from_with_status(
                    element_ref,
                    Some(kind),
                    Some(TraceRelationshipStatus::Active),
                    page,
                )
                .map_err(|e| e.to_string())?;
            for edge in result.items {
                related.insert(edge.to_id.clone());
                edges.push(edge);
            }
        }

        let completeness = if related.is_empty() {
            CompletenessStatus::Missing
        } else {
            CompletenessStatus::Complete
        };

        Ok(TraceQueryResult {
            query_id: EntityId::now_v7().to_text(),
            root_asset_ref: element_ref.to_string(),
            related_assets: related.into_iter().collect(),
            relationships: edges,
            completeness_status: completeness,
            warnings: Vec::new(),
        })
    }

    /// 查询 4：文件 → 来源（通过 Provenance 来源链反向查询）。
    pub fn trace_file_to_source(&self, file_ref: &str) -> Result<TraceQueryResult, String> {
        let page = Page::first();
        let chain = self
            .provenance
            .chain_for_asset(file_ref, page)
            .map_err(|e| e.to_string())?;

        let mut related = BTreeSet::new();
        for record in &chain.items {
            for source in &record.source_asset_refs {
                related.insert(source.clone());
            }
        }

        let completeness = if related.is_empty() {
            CompletenessStatus::Missing
        } else {
            CompletenessStatus::Complete
        };

        Ok(TraceQueryResult {
            query_id: EntityId::now_v7().to_text(),
            root_asset_ref: file_ref.to_string(),
            related_assets: related.into_iter().collect(),
            relationships: Vec::new(),
            completeness_status: completeness,
            warnings: Vec::new(),
        })
    }

    /// 查询 5：生成 I/O（`GeneratedBy` 关系的正向与反向）。
    pub fn trace_generation_io(&self, generation_ref: &str) -> Result<TraceQueryResult, String> {
        let mut related = BTreeSet::new();
        let mut edges = Vec::new();
        let page = Page::first();

        // 正向：此活动生成了什么
        let forward = self
            .traces
            .edges_from_with_status(
                generation_ref,
                Some(TraceKind::GeneratedBy),
                Some(TraceRelationshipStatus::Active),
                page,
            )
            .map_err(|e| e.to_string())?;
        for edge in forward.items {
            related.insert(edge.to_id.clone());
            edges.push(edge);
        }

        // 反向：什么活动生成了此资产
        let backward = self
            .traces
            .edges_to_with_status(
                generation_ref,
                Some(TraceKind::GeneratedBy),
                Some(TraceRelationshipStatus::Active),
                page,
            )
            .map_err(|e| e.to_string())?;
        for edge in backward.items {
            related.insert(edge.from_id.clone());
            edges.push(edge);
        }

        let completeness = if related.is_empty() {
            CompletenessStatus::Missing
        } else {
            CompletenessStatus::Complete
        };

        Ok(TraceQueryResult {
            query_id: EntityId::now_v7().to_text(),
            root_asset_ref: generation_ref.to_string(),
            related_assets: related.into_iter().collect(),
            relationships: edges,
            completeness_status: completeness,
            warnings: Vec::new(),
        })
    }

    /// 查询 6：验证证据（`ValidatedBy` / `VerifiedBy` / `TestedBy`）。
    pub fn trace_verification_evidence(&self, asset_ref: &str) -> Result<TraceQueryResult, String> {
        let mut related = BTreeSet::new();
        let mut edges = Vec::new();
        let page = Page::first();

        for kind in [
            TraceKind::ValidatedBy,
            TraceKind::VerifiedBy,
            TraceKind::TestedBy,
        ] {
            let result = self
                .traces
                .edges_from_with_status(
                    asset_ref,
                    Some(kind),
                    Some(TraceRelationshipStatus::Active),
                    page,
                )
                .map_err(|e| e.to_string())?;
            for edge in result.items {
                related.insert(edge.to_id.clone());
                edges.push(edge);
            }
        }

        let completeness = if related.is_empty() {
            CompletenessStatus::Missing
        } else {
            CompletenessStatus::Complete
        };

        Ok(TraceQueryResult {
            query_id: EntityId::now_v7().to_text(),
            root_asset_ref: asset_ref.to_string(),
            related_assets: related.into_iter().collect(),
            relationships: edges,
            completeness_status: completeness,
            warnings: Vec::new(),
        })
    }

    /// 查询 7：模型变更影响（`Modifies` / `DependsOn` 正向传播）。
    pub fn trace_model_change_impact(&self, model_ref: &str) -> Result<TraceQueryResult, String> {
        let mut related = BTreeSet::new();
        let mut edges = Vec::new();
        let page = Page::first();

        // 直接影响：谁修改了此模型
        for kind in [TraceKind::Modifies, TraceKind::DependsOn] {
            let result = self
                .traces
                .edges_from_with_status(
                    model_ref,
                    Some(kind),
                    Some(TraceRelationshipStatus::Active),
                    page,
                )
                .map_err(|e| e.to_string())?;
            for edge in result.items {
                related.insert(edge.to_id.clone());
                edges.push(edge);
            }

            // 反向：谁依赖此模型
            let reverse = self
                .traces
                .edges_to_with_status(
                    model_ref,
                    Some(kind),
                    Some(TraceRelationshipStatus::Active),
                    page,
                )
                .map_err(|e| e.to_string())?;
            for edge in reverse.items {
                related.insert(edge.from_id.clone());
                edges.push(edge);
            }
        }

        let completeness = if related.is_empty() {
            CompletenessStatus::Missing
        } else {
            CompletenessStatus::Complete
        };

        Ok(TraceQueryResult {
            query_id: EntityId::now_v7().to_text(),
            root_asset_ref: model_ref.to_string(),
            related_assets: related.into_iter().collect(),
            relationships: edges,
            completeness_status: completeness,
            warnings: Vec::new(),
        })
    }

    /// 有界、循环安全、可限项目作用域的可达闭包（B07 §3）。
    ///
    /// - **深度限界**：超过 `bounds.max_depth` 不再扩展，被截断的深度记入警告。
    /// - **循环有界**：`visited` 集合保证有环图也能终止（自环/互环/长环）。
    /// - **规模限界**：访问节点超过 `bounds.max_nodes` 即停止并警告。
    /// - **项目/租户作用域**：`scope` 给定时，仅遍历落在集合内的节点；越界边
    ///   记为警告而不计入关联资产，从而「跨项目/无来源」的边被识别而非伪造纳入。
    pub fn trace_bounded(
        &self,
        root_ref: &str,
        kinds: &[TraceKind],
        direction: Direction,
        bounds: TraceQueryBounds,
        scope: Option<&BTreeSet<String>>,
    ) -> Result<TraceQueryResult, String> {
        let page = Page::first();
        let mut visited: BTreeSet<String> = BTreeSet::new();
        visited.insert(root_ref.to_string());
        let mut related: BTreeSet<String> = BTreeSet::new();
        let mut edges: Vec<TraceEdge> = Vec::new();
        let mut warnings: Vec<String> = Vec::new();
        let mut queue: std::collections::VecDeque<(String, usize)> =
            std::collections::VecDeque::new();
        queue.push_back((root_ref.to_string(), 0));
        let mut nodes_visited = 1usize;
        let mut truncated_by_depth = false;

        while let Some((current, depth)) = queue.pop_front() {
            if depth >= bounds.max_depth {
                truncated_by_depth = true;
                continue;
            }
            for kind in kinds {
                let result = match direction {
                    Direction::Forward => self.traces.edges_from_with_status(
                        &current,
                        Some(*kind),
                        Some(TraceRelationshipStatus::Active),
                        page,
                    ),
                    Direction::Backward => self.traces.edges_to_with_status(
                        &current,
                        Some(*kind),
                        Some(TraceRelationshipStatus::Active),
                        page,
                    ),
                }
                .map_err(|e| e.to_string())?;
                for edge in result.items {
                    let next = match direction {
                        Direction::Forward => edge.to_id.clone(),
                        Direction::Backward => edge.from_id.clone(),
                    };
                    // 项目作用域过滤：越界边记警告，不纳入、不继续扩展。
                    if let Some(set) = scope
                        && !set.contains(&next)
                    {
                        warnings.push(format!(
                            "B07 §3: 边 {current} → {next} 越出项目作用域，未纳入追踪"
                        ));
                        continue;
                    }
                    // 循环有界：重复访问的节点跳过（记录边但不重复入队）。
                    if visited.contains(&next) {
                        edges.push(edge);
                        related.insert(next);
                        continue;
                    }
                    if nodes_visited >= bounds.max_nodes {
                        warnings.push(format!(
                            "B07 §3: 追踪遍历达节点上限 {}，结果被截断",
                            bounds.max_nodes
                        ));
                        return Ok(TraceQueryResult {
                            query_id: EntityId::now_v7().to_text(),
                            root_asset_ref: root_ref.to_string(),
                            related_assets: related.into_iter().collect(),
                            relationships: edges,
                            completeness_status: CompletenessStatus::Partial,
                            warnings,
                        });
                    }
                    visited.insert(next.clone());
                    nodes_visited += 1;
                    edges.push(edge);
                    related.insert(next.clone());
                    queue.push_back((next, depth + 1));
                }
            }
        }

        if truncated_by_depth {
            warnings.push(format!(
                "B07 §3: 追踪遍历达深度上限 {}，更深层未展开",
                bounds.max_depth
            ));
        }

        let completeness = if related.is_empty() {
            CompletenessStatus::Missing
        } else if !warnings.is_empty() {
            CompletenessStatus::Partial
        } else {
            CompletenessStatus::Complete
        };

        Ok(TraceQueryResult {
            query_id: EntityId::now_v7().to_text(),
            root_asset_ref: root_ref.to_string(),
            related_assets: related.into_iter().collect(),
            relationships: edges,
            completeness_status: completeness,
            warnings,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn completeness_status_round_trips() {
        assert_eq!(CompletenessStatus::Complete.as_str(), "COMPLETE");
        assert_eq!(CompletenessStatus::Partial.as_str(), "PARTIAL");
        assert_eq!(CompletenessStatus::Missing.as_str(), "MISSING");
    }

    #[test]
    fn query_result_is_constructable() {
        let result = TraceQueryResult {
            query_id: "q-1".to_string(),
            root_asset_ref: "asset-1".to_string(),
            related_assets: vec!["asset-2".to_string()],
            relationships: Vec::new(),
            completeness_status: CompletenessStatus::Complete,
            warnings: Vec::new(),
        };
        assert_eq!(result.completeness_status, CompletenessStatus::Complete);
        assert_eq!(result.related_assets.len(), 1);
    }
}
