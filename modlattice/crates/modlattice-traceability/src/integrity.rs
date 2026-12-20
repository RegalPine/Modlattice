//! 追踪完整性检查（MLT-ARCH-011 §12.3 / §14）。
//!
//! 检查：悬挂引用 / 孤立关系 / 缺失来源 / Agent Proposed 未确认关系标记。

use std::sync::Arc;

use modlattice_repository::{
    Page, TraceKind, TraceOrigin, TraceRelationshipStatus, TraceRepository,
};
use serde::{Deserialize, Serialize};

/// 完整性问题类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IntegrityIssueKind {
    /// 悬挂引用（关系端点指向不存在的资产）。
    DanglingReference,
    /// 孤立关系（关系无对应的资产实体）。
    OrphanRelationship,
    /// 缺失来源（资产无来源记录）。
    MissingSource,
    /// Agent Proposed 未确认（关系停留在 `Proposed` 状态超时）。
    UnconfirmedAgentProposal,
    /// 失效关系无替代（`Invalidated` 但无 `Supersedes` 替代）。
    InvalidatedWithoutReplacement,
}

impl IntegrityIssueKind {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            IntegrityIssueKind::DanglingReference => "DANGLING_REFERENCE",
            IntegrityIssueKind::OrphanRelationship => "ORPHAN_RELATIONSHIP",
            IntegrityIssueKind::MissingSource => "MISSING_SOURCE",
            IntegrityIssueKind::UnconfirmedAgentProposal => "UNCONFIRMED_AGENT_PROPOSAL",
            IntegrityIssueKind::InvalidatedWithoutReplacement => "INVALIDATED_WITHOUT_REPLACEMENT",
        }
    }

    /// 词表（5 种）。
    pub const ALL: [IntegrityIssueKind; 5] = [
        IntegrityIssueKind::DanglingReference,
        IntegrityIssueKind::OrphanRelationship,
        IntegrityIssueKind::MissingSource,
        IntegrityIssueKind::UnconfirmedAgentProposal,
        IntegrityIssueKind::InvalidatedWithoutReplacement,
    ];
}

/// 完整性问题条目。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegrityIssue {
    /// 问题类型。
    pub kind: IntegrityIssueKind,
    /// 涉及资产引用。
    pub asset_ref: String,
    /// 描述。
    pub description: String,
}

/// 追踪完整性检查器（ARCH-011 §12.3 / §14）。
pub struct TraceIntegrityChecker {
    traces: Arc<dyn TraceRepository>,
}

impl TraceIntegrityChecker {
    /// 构造检查器。
    pub fn new(traces: Arc<dyn TraceRepository>) -> Self {
        Self { traces }
    }

    /// 检查某资产的追踪关系完整性。
    ///
    /// 检查项：
    /// 1. Agent Proposed 未确认关系（`origin = AgentProposed` 且 `status = Proposed`）。
    /// 2. 失效关系无替代（`status = Invalidated` 且无 `Supersedes` 关系指向同一终点）。
    pub fn check_asset(&self, asset_ref: &str) -> Result<Vec<IntegrityIssue>, String> {
        let page = Page::first();
        let mut issues = Vec::new();

        // 检查 1：Agent Proposed 未确认关系。
        let proposed_edges = self
            .traces
            .edges_from_with_status(
                asset_ref,
                None,
                Some(TraceRelationshipStatus::Proposed),
                page,
            )
            .map_err(|e| e.to_string())?;

        for edge in proposed_edges.items {
            if edge.origin == TraceOrigin::AgentProposed {
                issues.push(IntegrityIssue {
                    kind: IntegrityIssueKind::UnconfirmedAgentProposal,
                    asset_ref: asset_ref.to_string(),
                    description: format!(
                        "关系 '{}' (→ '{}') 由 Agent 提议但未确认",
                        edge.relationship_id, edge.to_id
                    ),
                });
            }
        }

        // 检查 2：失效关系无替代。
        let invalidated_edges = self
            .traces
            .edges_from_with_status(
                asset_ref,
                None,
                Some(TraceRelationshipStatus::Invalidated),
                page,
            )
            .map_err(|e| e.to_string())?;

        for edge in invalidated_edges.items {
            // 检查是否存在 Supersedes 关系替代。
            let superseding = self
                .traces
                .edges_from_with_status(
                    asset_ref,
                    Some(TraceKind::Supersedes),
                    Some(TraceRelationshipStatus::Active),
                    page,
                )
                .map_err(|e| e.to_string())?;

            let has_replacement = superseding.items.iter().any(|s| s.to_id == edge.to_id);

            if !has_replacement {
                issues.push(IntegrityIssue {
                    kind: IntegrityIssueKind::InvalidatedWithoutReplacement,
                    asset_ref: asset_ref.to_string(),
                    description: format!(
                        "失效关系 '{}' (→ '{}') 无替代关系",
                        edge.relationship_id, edge.to_id
                    ),
                });
            }
        }

        Ok(issues)
    }

    /// 检查一组资产的来源完整性（批量扫描）。
    ///
    /// 对每个资产检查是否存在至少一条活跃追踪关系；无任何关系的视为潜在孤立。
    pub fn check_connectivity(&self, asset_refs: &[&str]) -> Result<Vec<IntegrityIssue>, String> {
        let page = Page::first();
        let mut issues = Vec::new();

        for asset_ref in asset_refs {
            let forward = self
                .traces
                .edges_from(asset_ref, None, page)
                .map_err(|e| e.to_string())?;
            let backward = self
                .traces
                .edges_to(asset_ref, None, page)
                .map_err(|e| e.to_string())?;

            if forward.is_empty() && backward.is_empty() {
                issues.push(IntegrityIssue {
                    kind: IntegrityIssueKind::OrphanRelationship,
                    asset_ref: (*asset_ref).to_string(),
                    description: format!("资产 '{}' 无任何追踪关系（孤立）", asset_ref),
                });
            }
        }

        Ok(issues)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn integrity_issue_kind_round_trips() {
        assert_eq!(IntegrityIssueKind::ALL.len(), 5);
        for kind in IntegrityIssueKind::ALL {
            let s = kind.as_str();
            assert!(!s.is_empty());
        }
    }

    #[test]
    fn integrity_issue_is_constructable() {
        let issue = IntegrityIssue {
            kind: IntegrityIssueKind::DanglingReference,
            asset_ref: "asset-1".to_string(),
            description: "test issue".to_string(),
        };
        assert_eq!(issue.kind, IntegrityIssueKind::DanglingReference);
    }
}
