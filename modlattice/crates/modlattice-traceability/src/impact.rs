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
    /// 触发该影响的追溯边类型（含 FV `VerifiedBy`/`ValidatedBy`/`Supersedes`，FVP5-02
    /// 「依赖图消费 FV 追溯边」的可追溯注记）。为内存分析产物，不参与线格式向后兼容契约，
    /// 故 `#[serde(skip)]`（既有 `TraceKind` 在 repository 侧按设计不含 serde，此处不跨 crate 改动）。
    #[serde(skip, default = "no_relation")]
    pub relation: TraceKind,
    /// 传播经由的前驱资产（一跳为根自身；记录路径供 FV 边失效链定位）。
    pub via: Option<String>,
}

/// `relation` 的 serde 缺省（反序列化旧格式无该字段时的回退；分析路径必覆盖）。
fn no_relation() -> TraceKind {
    TraceKind::References
}

/// 影响分析器（ARCH-011 §11）。
pub struct ImpactAnalyzer {
    traces: Arc<dyn TraceRepository>,
    /// BFS 最大深度（默认 10）。
    max_depth: usize,
    /// BFS 访问节点上限（默认 1000，对齐 `query.rs::TraceQueryBounds::max_nodes`，
    /// 防高扇出丢边：达上限即停止并记警告，而非静默截断）。
    max_nodes: usize,
}

impl ImpactAnalyzer {
    /// 构造分析器。
    pub fn new(traces: Arc<dyn TraceRepository>) -> Self {
        Self {
            traces,
            max_depth: 10,
            max_nodes: 1_000,
        }
    }

    /// 设置最大传播深度。
    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = depth;
        self
    }

    /// 设置节点访问上限（FVP5-02 规模限界）。
    pub fn with_max_nodes(mut self, nodes: usize) -> Self {
        self.max_nodes = nodes;
        self
    }

    /// 分析某资产变更的影响范围。
    ///
    /// BFS 沿既有 ARCH-011 传播边（`Modifies`/`DependsOn`/`DerivedFrom`/`RefinedFrom`/
    /// `References`）+ **FVP5-02 纳入的 FV 追溯边**（`ValidatedBy`/`VerifiedBy`/`Supersedes`，
    /// 对应 FV-010 §7.3 VALIDATES/PROVES/INVALIDATES）传播，按深度和关系类型分类影响。
    ///
    /// 计划 D4：**不加 `ImpactType` 变体、零新 `TraceKind`**（不动 `TraceKind::ALL=13` 与
    /// `ImpactType::ALL:[;5]`），FV 边只映射到既有影响桶：`VerifiedBy`/`ValidatedBy` 一跳→
    /// `Direct`、多跳→`Transitive`；`Supersedes`→`Direct`（替代即失效直接传播）。
    pub fn analyze(&self, root_ref: &str) -> Result<ImpactAnalysisResult, String> {
        let mut visited: BTreeSet<String> = BTreeSet::new();
        let mut affected: Vec<AffectedAsset> = Vec::new();
        let mut queue: VecDeque<(String, usize)> = VecDeque::new();
        let mut max_reached: usize = 0;

        visited.insert(root_ref.to_string());
        queue.push_back((root_ref.to_string(), 0));

        // 传播关系类型（既有 5 种 ARCH-011 传播边 + FV 追溯边 3 种，全取自既有 TraceKind）。
        let propagation_kinds = [
            TraceKind::Modifies,
            TraceKind::DependsOn,
            TraceKind::DerivedFrom,
            TraceKind::RefinedFrom,
            TraceKind::References,
            TraceKind::ValidatedBy,
            TraceKind::VerifiedBy,
            TraceKind::Supersedes,
        ];

        let page = Page::first();
        let mut nodes_visited = 1usize;
        let mut capped = false;

        'outer: while let Some((current, depth)) = queue.pop_front() {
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
                    // 规模限界（对齐 `query.rs` trace_bounded 的 max_nodes 范式）：高扇出达
                    // 上限即停止并记警告，不静默丢边。
                    if nodes_visited >= self.max_nodes {
                        capped = true;
                        break 'outer;
                    }
                    visited.insert(target.clone());
                    nodes_visited += 1;

                    let next_depth = depth + 1;
                    if next_depth > max_reached {
                        max_reached = next_depth;
                    }

                    // 影响分类（保持既有 5 边逐字节语义 + FV 边映射，计划 D4）：
                    // - DependsOn → Dependency；
                    // - Supersedes → Direct（替代即失效直接传播，FV-010 §7.3 INVALIDATES）；
                    // - References → 一跳 Direct、多跳 Potential（既有语义）；
                    // - 其余（含 VerifiedBy/ValidatedBy/Modifies/DerivedFrom/RefinedFrom）→
                    //   一跳 Direct、多跳 Transitive（FV-010 §7.3 PROVES/VALIDATES 经既有桶表达）。
                    let impact_type = match kind {
                        TraceKind::DependsOn => ImpactType::Dependency,
                        TraceKind::Supersedes => ImpactType::Direct,
                        TraceKind::References => {
                            if next_depth == 1 {
                                ImpactType::Direct
                            } else {
                                ImpactType::Potential
                            }
                        }
                        _ => {
                            if next_depth == 1 {
                                ImpactType::Direct
                            } else {
                                ImpactType::Transitive
                            }
                        }
                    };

                    affected.push(AffectedAsset {
                        asset_ref: target.clone(),
                        impact_type,
                        depth: next_depth,
                        relation: kind,
                        via: Some(current.clone()),
                    });

                    queue.push_back((target, next_depth));
                }
            }
        }

        let mut warnings = Vec::new();
        if capped {
            warnings.push(format!(
                "FVP5-02: 影响遍历达节点上限 {}，结果被截断（未静默丢边）",
                self.max_nodes
            ));
        }

        Ok(ImpactAnalysisResult {
            root_asset_ref: root_ref.to_string(),
            affected_assets: affected,
            max_depth: max_reached,
            warnings,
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
                relation: TraceKind::VerifiedBy,
                via: Some("root".to_string()),
            }],
            max_depth: 1,
            warnings: Vec::new(),
        };
        assert_eq!(result.affected_assets.len(), 1);
        assert_eq!(result.affected_assets[0].impact_type, ImpactType::Direct);
    }
}
