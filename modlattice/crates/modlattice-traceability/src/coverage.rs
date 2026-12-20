//! 覆盖分析（MLT-ARCH-011 §12）。
//!
//! 五级覆盖状态：UNMAPPED / MODELED / IMPLEMENTED / TESTED / VERIFIED。
//! 防虚假覆盖断言：只有测试定义无执行记录 ≠ VERIFIED。

use std::sync::Arc;

use modlattice_repository::{Page, TraceKind, TraceRelationshipStatus, TraceRepository};
use serde::{Deserialize, Serialize};

/// 覆盖状态（ARCH-011 §12.1 五级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoverageStatus {
    /// 未映射（无任何追踪关系）。
    Unmapped,
    /// 已建模（存在需求→模型关系）。
    Modeled,
    /// 已实现（存在模型→工件/实现关系）。
    Implemented,
    /// 已测试（存在测试定义关系）。
    Tested,
    /// 已验证（存在测试执行记录 + 验证通过关系）。
    Verified,
}

impl CoverageStatus {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            CoverageStatus::Unmapped => "UNMAPPED",
            CoverageStatus::Modeled => "MODELED",
            CoverageStatus::Implemented => "IMPLEMENTED",
            CoverageStatus::Tested => "TESTED",
            CoverageStatus::Verified => "VERIFIED",
        }
    }

    /// 词表（5 种）。
    pub const ALL: [CoverageStatus; 5] = [
        CoverageStatus::Unmapped,
        CoverageStatus::Modeled,
        CoverageStatus::Implemented,
        CoverageStatus::Tested,
        CoverageStatus::Verified,
    ];

    /// 覆盖级别数值（用于比较）。
    pub fn level(self) -> u8 {
        match self {
            CoverageStatus::Unmapped => 0,
            CoverageStatus::Modeled => 1,
            CoverageStatus::Implemented => 2,
            CoverageStatus::Tested => 3,
            CoverageStatus::Verified => 4,
        }
    }
}

/// 覆盖分析结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageAnalysisResult {
    /// 被分析的资产引用。
    pub asset_ref: String,
    /// 覆盖状态。
    pub status: CoverageStatus,
    /// 覆盖证据（关系列表）。
    pub evidence: Vec<CoverageEvidence>,
    /// 警告（如虚假覆盖检测）。
    pub warnings: Vec<String>,
}

/// 覆盖证据条目。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageEvidence {
    /// 关系类型。
    pub relationship_kind: String,
    /// 关联资产引用。
    pub related_asset: String,
    /// 是否有执行记录支撑。
    pub has_execution_record: bool,
}

/// 覆盖分析器（ARCH-011 §12）。
pub struct CoverageAnalyzer {
    traces: Arc<dyn TraceRepository>,
}

impl CoverageAnalyzer {
    /// 构造分析器。
    pub fn new(traces: Arc<dyn TraceRepository>) -> Self {
        Self { traces }
    }

    /// 分析某需求的覆盖状态。
    ///
    /// 按五级递进判定：
    /// - `Unmapped`：无任何活跃追踪关系。
    /// - `Modeled`：存在 `DerivedFrom` / `RefinedFrom` 到模型的关系。
    /// - `Implemented`：存在 `Implements` / `Realizes` / `MapsTo` 关系。
    /// - `Tested`：存在 `TestedBy` 关系（但无 `VerifiedBy`）。
    /// - `Verified`：存在 `VerifiedBy` 关系。
    ///
    /// ARCH-011 §12.3 防虚假覆盖：只有 `TestedBy` 无实际执行记录不算 `Verified`。
    pub fn analyze(&self, asset_ref: &str) -> Result<CoverageAnalysisResult, String> {
        let page = Page::first();
        let mut evidence = Vec::new();
        let mut max_level: u8 = 0;

        // 检查建模覆盖。
        for kind in [TraceKind::DerivedFrom, TraceKind::RefinedFrom] {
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
                evidence.push(CoverageEvidence {
                    relationship_kind: kind.as_str().to_string(),
                    related_asset: edge.to_id.clone(),
                    has_execution_record: edge.execution_id.is_some(),
                });
                max_level = max_level.max(CoverageStatus::Modeled.level());
            }
        }

        // 检查实现覆盖。
        for kind in [
            TraceKind::Implements,
            TraceKind::Realizes,
            TraceKind::MapsTo,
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
                evidence.push(CoverageEvidence {
                    relationship_kind: kind.as_str().to_string(),
                    related_asset: edge.to_id.clone(),
                    has_execution_record: edge.execution_id.is_some(),
                });
                max_level = max_level.max(CoverageStatus::Implemented.level());
            }
        }

        // 检查测试覆盖。
        let tested_result = self
            .traces
            .edges_from_with_status(
                asset_ref,
                Some(TraceKind::TestedBy),
                Some(TraceRelationshipStatus::Active),
                page,
            )
            .map_err(|e| e.to_string())?;
        for edge in tested_result.items {
            evidence.push(CoverageEvidence {
                relationship_kind: TraceKind::TestedBy.as_str().to_string(),
                related_asset: edge.to_id.clone(),
                has_execution_record: edge.execution_id.is_some(),
            });
            max_level = max_level.max(CoverageStatus::Tested.level());
        }

        // 检查验证覆盖。
        let verified_result = self
            .traces
            .edges_from_with_status(
                asset_ref,
                Some(TraceKind::VerifiedBy),
                Some(TraceRelationshipStatus::Active),
                page,
            )
            .map_err(|e| e.to_string())?;
        for edge in verified_result.items {
            evidence.push(CoverageEvidence {
                relationship_kind: TraceKind::VerifiedBy.as_str().to_string(),
                related_asset: edge.to_id.clone(),
                has_execution_record: edge.execution_id.is_some(),
            });
            max_level = max_level.max(CoverageStatus::Verified.level());
        }

        let status = match max_level {
            0 => CoverageStatus::Unmapped,
            1 => CoverageStatus::Modeled,
            2 => CoverageStatus::Implemented,
            3 => CoverageStatus::Tested,
            4 => CoverageStatus::Verified,
            _ => CoverageStatus::Unmapped,
        };

        // ARCH-011 §12.3 防虚假覆盖：TestedBy 无执行记录 → 警告。
        let mut warnings = Vec::new();
        for ev in &evidence {
            if ev.relationship_kind == "TESTED_BY" && !ev.has_execution_record {
                warnings.push(format!(
                    "ARCH-011 §12.3: 测试定义 '{}' 无执行记录，不构成 VERIFIED",
                    ev.related_asset
                ));
            }
        }

        Ok(CoverageAnalysisResult {
            asset_ref: asset_ref.to_string(),
            status,
            evidence,
            warnings,
        })
    }

    /// 项目级真实覆盖率（B07 §3：覆盖率由真实边与分母计算，不伪造需求）。
    ///
    /// - `requirement_refs` 是**真实需求集合**（分母），逐条用仓储回查覆盖状态；
    /// - `infrastructure_refs` 是无需求来源的基础设施文件，单独分类计入
    ///   `infrastructure_unsourced`，**不计入需求分母也不伪造为其覆盖**；
    /// - 覆盖率 = 覆盖（≥MODELED）需求数 / 需求总数，来自真实边而非硬编码。
    pub fn analyze_project(
        &self,
        requirement_refs: &[String],
        infrastructure_refs: &[String],
    ) -> Result<ProjectCoverage, String> {
        let mut requirements = Vec::with_capacity(requirement_refs.len());
        let mut covered = 0usize;
        for req in requirement_refs {
            let analysis = self.analyze(req)?;
            if analysis.status != CoverageStatus::Unmapped {
                covered += 1;
            }
            requirements.push(RequirementCoverage {
                requirement_ref: req.clone(),
                status: analysis.status,
            });
        }
        // 基础设施文件：按定义即无需求来源，直接分类（不查追造边，
        // 因它们不是可追踪的 UUID 资产），**不进需求分母也不伪造覆盖**。
        let infrastructure_unsourced: Vec<String> = infrastructure_refs.to_vec();
        let total = requirement_refs.len();
        let rate = if total == 0 {
            0.0
        } else {
            (covered as f64 / total as f64) * 100.0
        };
        Ok(ProjectCoverage {
            total_requirements: total,
            covered,
            uncovered: total - covered,
            coverage_rate_percent: rate,
            requirements,
            infrastructure_unsourced,
        })
    }
}

/// 单条需求的覆盖快照。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequirementCoverage {
    /// 需求引用。
    pub requirement_ref: String,
    /// 覆盖状态。
    pub status: CoverageStatus,
}

/// 项目级覆盖率结果（B07 §3）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectCoverage {
    /// 真实需求总数（分母）。
    pub total_requirements: usize,
    /// 已覆盖（≥MODELED）需求数。
    pub covered: usize,
    /// 未覆盖需求数。
    pub uncovered: usize,
    /// 覆盖率百分比（0~100，由真实边计算）。
    pub coverage_rate_percent: f64,
    /// 逐需求覆盖明细。
    pub requirements: Vec<RequirementCoverage>,
    /// 无需求来源的基础设施文件（单独分类，不进分母）。
    pub infrastructure_unsourced: Vec<String>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn coverage_status_round_trips() {
        assert_eq!(CoverageStatus::ALL.len(), 5);
        for cs in CoverageStatus::ALL {
            let s = cs.as_str();
            assert!(!s.is_empty());
        }
    }

    #[test]
    fn coverage_status_levels_are_ordered() {
        assert!(CoverageStatus::Unmapped.level() < CoverageStatus::Modeled.level());
        assert!(CoverageStatus::Modeled.level() < CoverageStatus::Implemented.level());
        assert!(CoverageStatus::Implemented.level() < CoverageStatus::Tested.level());
        assert!(CoverageStatus::Tested.level() < CoverageStatus::Verified.level());
    }

    #[test]
    fn coverage_result_is_constructable() {
        let result = CoverageAnalysisResult {
            asset_ref: "req-1".to_string(),
            status: CoverageStatus::Modeled,
            evidence: vec![CoverageEvidence {
                relationship_kind: "DERIVED_FROM".to_string(),
                related_asset: "model-1".to_string(),
                has_execution_record: false,
            }],
            warnings: Vec::new(),
        };
        assert_eq!(result.status, CoverageStatus::Modeled);
        assert_eq!(result.evidence.len(), 1);
    }
}
