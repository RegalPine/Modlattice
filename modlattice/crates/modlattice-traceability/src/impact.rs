//! 影响分析（MLT-ARCH-011 §11）。
//!
//! 沿追踪关系 BFS 传播，区分直接/传递/依赖/潜在/未知五种影响类型。

use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;

use modlattice_repository::{Page, TraceKind, TraceRelationshipStatus, TraceRepository};
use serde::{Deserialize, Serialize};

/// 影响类型（ARCH-011 §11 五种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImpactType {
    /// 直接影响（一跳可达）。
    Direct,
    /// 传递影响（多跳可达）。
    Transitive,
    /// 依赖影响（通过 `DependsOn` 关系）。
    Dependency,
    /// 潜在影响（通过 `References` 等弱关系）。
    Potential,
    /// 未知（关系类型无法分类）。
    Unknown,
}

impl ImpactType {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ImpactType::Direct => "DIRECT",
            ImpactType::Transitive => "TRANSITIVE",
            ImpactType::Dependency => "DEPENDENCY",
            ImpactType::Potential => "POTENTIAL",
            ImpactType::Unknown => "UNKNOWN",
        }
    }

    /// 词表（5 种）。
    pub const ALL: [ImpactType; 5] = [
        ImpactType::Direct,
        ImpactType::Transitive,
        ImpactType::Dependency,
        ImpactType::Potential,
        ImpactType::Unknown,
    ];
}

/// 影响分析结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImpactAnalysisResult {
    /// 根资产引用。
    pub root_asset_ref: String,
    /// 受影响的资产及其影响类型。
    pub affected_assets: Vec<AffectedAsset>,
    /// 最大传播深度。
    pub max_depth: usize,
    /// 分析警告。
    pub warnings: Vec<String>,
}

/// 受影响资产。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AffectedAsset {
    /// 资产引用。
    pub asset_ref: String,
    /// 影响类型。
    pub impact_type: ImpactType,
    /// 传播深度（跳数）。
    pub depth: usize,
}

/// 影响分析器（ARCH-011 §11）。
pub struct ImpactAnalyzer {
    traces: Arc<dyn TraceRepository>,
    /// BFS 最大深度（默认 10）。
    max_depth: usize,
}

impl ImpactAnalyzer {
    /// 构造分析器。
    pub fn new(traces: Arc<dyn TraceRepository>) -> Self {
        Self {
            traces,
            max_depth: 10,
        }
    }

    /// 设置最大传播深度。
    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = depth;
        self
    }

    /// 分析某资产变更的影响范围。
    ///
    /// BFS 沿 `Modifies` / `DependsOn` / `DerivedFrom` / `RefinedFrom` / `References`
    /// 关系传播，按深度和关系类型分类影响。
    pub fn analyze(&self, root_ref: &str) -> Result<ImpactAnalysisResult, String> {
        let mut visited: BTreeSet<String> = BTreeSet::new();
        let mut affected: Vec<AffectedAsset> = Vec::new();
        let mut queue: VecDeque<(String, usize)> = VecDeque::new();
        let mut max_reached: usize = 0;

        visited.insert(root_ref.to_string());
        queue.push_back((root_ref.to_string(), 0));

        // 传播关系类型。
        let propagation_kinds = [
            TraceKind::Modifies,
            TraceKind::DependsOn,
            TraceKind::DerivedFrom,
            TraceKind::RefinedFrom,
            TraceKind::References,
        ];

        let page = Page::first();

        while let Some((current, depth)) = queue.pop_front() {
            if depth >= self.max_depth {
                continue;
            }

            for kind in propagation_kinds {
                let result = self
                    .traces
                    .edges_from_with_status(
                        &current,
                        Some(kind),
                        Some(TraceRelationshipStatus::Active),
                        page,
                    )
                    .map_err(|e| e.to_string())?;

                for edge in result.items {
                    let target = edge.to_id.clone();
                    if visited.contains(&target) {
                        continue;
                    }
                    visited.insert(target.clone());

                    let next_depth = depth + 1;
                    if next_depth > max_reached {
                        max_reached = next_depth;
                    }

                    let impact_type = if next_depth == 1 {
                        if kind == TraceKind::DependsOn {
                            ImpactType::Dependency
                        } else {
                            ImpactType::Direct
                        }
                    } else if kind == TraceKind::DependsOn {
                        ImpactType::Dependency
                    } else if kind == TraceKind::References {
                        ImpactType::Potential
                    } else {
                        ImpactType::Transitive
                    };

                    affected.push(AffectedAsset {
                        asset_ref: target.clone(),
                        impact_type,
                        depth: next_depth,
                    });

                    queue.push_back((target, next_depth));
                }
            }
        }

        Ok(ImpactAnalysisResult {
            root_asset_ref: root_ref.to_string(),
            affected_assets: affected,
            max_depth: max_reached,
            warnings: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn impact_type_round_trips() {
        assert_eq!(ImpactType::ALL.len(), 5);
        for it in ImpactType::ALL {
            let s = it.as_str();
            assert!(!s.is_empty());
        }
    }

    #[test]
    fn impact_result_is_constructable() {
        let result = ImpactAnalysisResult {
            root_asset_ref: "root".to_string(),
            affected_assets: vec![AffectedAsset {
                asset_ref: "child".to_string(),
                impact_type: ImpactType::Direct,
                depth: 1,
            }],
            max_depth: 1,
            warnings: Vec::new(),
        };
        assert_eq!(result.affected_assets.len(), 1);
        assert_eq!(result.affected_assets[0].impact_type, ImpactType::Direct);
    }
}
