//! 追踪查询引擎（MLT-ARCH-011 §10）。
//!
//! 七种标准查询：需求→模型、需求→工件、元素→文件、文件→来源、
//! 生成 I/O、验证证据、模型变更影响。

use std::collections::BTreeSet;

use modlattice_kernel::EntityId;
use modlattice_repository::{
    Page, ProvenanceRepository, TraceEdge, TraceKind, TraceRelationshipStatus, TraceRepository,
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

/// 追踪查询引擎（ARCH-011 §10.1 七种查询）。
pub struct TraceQueryEngine {
    traces: Box<dyn TraceRepository>,
    provenance: Box<dyn ProvenanceRepository>,
}

impl TraceQueryEngine {
    /// 构造查询引擎。
    pub fn new(
        traces: Box<dyn TraceRepository>,
        provenance: Box<dyn ProvenanceRepository>,
    ) -> Self {
        Self { traces, provenance }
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
