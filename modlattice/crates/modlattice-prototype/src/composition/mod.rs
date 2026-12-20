//! Prototype 组合与依赖（MLT-08-01 §6、MLT-08-02 §8）。
//!
//! ## 循环依赖必须导致验证失败
//!
//! MLT-08-02 §8.7 约束：循环依赖导致验证失败。[`DependencyGraph::detect_cycle`]
//! 在发现环时返回 `Some(cycle)`，调用方必须据此拒绝发布。

use std::collections::{HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::error::PrototypeFailure;

/// 组合类型（MLT-08-01 §6.1，5 种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CompositionType {
    /// 包含（聚合）。
    Inclusion,
    /// 扩展。
    Extension,
    /// 覆盖。
    Overlay,
    /// 继承。
    Inheritance,
    /// 委托。
    Delegation,
}

/// 依赖图中的有向边：`from` 依赖 `to`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyEdge {
    /// 来源 Prototype ID（文本表示）。
    pub from: String,
    /// 目标 Prototype ID（文本表示）。
    pub to: String,
}

/// Prototype 依赖图（有向图，用于环检测与拓扑排序）。
///
/// 节点为 Prototype ID 文本，边为依赖关系。
#[derive(Debug, Clone, Default)]
pub struct DependencyGraph {
    /// 邻接表：`adj[from]` = `from` 依赖的所有 `to`。
    adj: HashMap<String, Vec<String>>,
    /// 所有节点。
    nodes: HashSet<String>,
}

impl DependencyGraph {
    /// 创建空图。
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加节点。
    pub fn add_node(&mut self, id: impl Into<String>) {
        self.nodes.insert(id.into());
    }

    /// 添加有向边（`from` 依赖 `to`），自动添加缺失的节点。
    pub fn add_edge(&mut self, from: impl Into<String>, to: impl Into<String>) {
        let from = from.into();
        let to = to.into();
        self.nodes.insert(from.clone());
        self.nodes.insert(to.clone());
        self.adj.entry(from).or_default().push(to);
    }

    /// 节点数。
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 边数。
    pub fn edge_count(&self) -> usize {
        self.adj.values().map(|v| v.len()).sum()
    }

    /// 检测是否存在环。
    ///
    /// 返回 `None` 表示无环（DAG）；返回 `Some(cycle)` 表示存在环，`cycle` 为
    /// 环上的节点序列（首尾相连）。
    ///
    /// 使用 DFS 三色标记法（白/灰/黑）：发现灰色邻居即找到后向边（环）。
    pub fn detect_cycle(&self) -> Option<Vec<String>> {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Color {
            White,
            Gray,
            Black,
        }

        let mut color: HashMap<&str, Color> = self
            .nodes
            .iter()
            .map(|n| (n.as_str(), Color::White))
            .collect();
        let mut parent: HashMap<&str, Option<&str>> =
            self.nodes.iter().map(|n| (n.as_str(), None)).collect();
        let mut cycle_start = None;
        let mut cycle_end = None;

        for start in &self.nodes {
            if color[start.as_str()] != Color::White {
                continue;
            }
            color.insert(start.as_str(), Color::Gray);
            let mut stack: Vec<(&str, usize)> = vec![(start.as_str(), 0)];
            while let Some(&(node, edge_idx)) = stack.last() {
                let neighbors = self.adj.get(node).map(|v| v.as_slice()).unwrap_or(&[]);
                if edge_idx >= neighbors.len() {
                    color.insert(node, Color::Black);
                    stack.pop();
                    continue;
                }
                // 推进边索引
                if let Some(top) = stack.last_mut() {
                    top.1 += 1;
                }
                let neighbor = &neighbors[edge_idx];
                match color[neighbor.as_str()] {
                    Color::White => {
                        color.insert(neighbor.as_str(), Color::Gray);
                        parent.insert(neighbor.as_str(), Some(node));
                        stack.push((neighbor.as_str(), 0));
                    }
                    Color::Gray => {
                        // 后向边 → 环
                        cycle_start = Some(neighbor.as_str().to_owned());
                        cycle_end = Some(node.to_owned());
                        break;
                    }
                    Color::Black => {} // 横边或前向边，忽略
                }
            }
            if cycle_start.is_some() {
                break;
            }
        }

        // 重建环路径
        if let (Some(start), Some(end)) = (cycle_start, cycle_end) {
            let mut path = vec![end.clone()];
            let mut current = end.as_str();
            while current != start.as_str() {
                if let Some(&Some(p)) = parent.get(current) {
                    path.push(p.to_owned());
                    current = p;
                } else {
                    break;
                }
            }
            path.reverse();
            path.push(start);
            Some(path)
        } else {
            None
        }
    }

    /// 拓扑排序（Kahn 算法）。
    ///
    /// # Errors
    ///
    /// 存在环时返回错误（MLT-08-02 §8.7）。
    pub fn topological_sort(&self) -> modlattice_kernel::DomainResult<Vec<String>> {
        let mut in_degree: HashMap<&str, usize> =
            self.nodes.iter().map(|n| (n.as_str(), 0)).collect();
        for tos in self.adj.values() {
            for to in tos {
                *in_degree.entry(to.as_str()).or_insert(0) += 1;
            }
        }

        let mut queue: VecDeque<&str> = in_degree
            .iter()
            .filter(|(_, deg)| **deg == 0)
            .map(|(&node, _)| node)
            .collect();

        let mut result = Vec::with_capacity(self.nodes.len());
        while let Some(node) = queue.pop_front() {
            result.push(node.to_owned());
            if let Some(neighbors) = self.adj.get(node) {
                for neighbor in neighbors {
                    if let Some(deg) = in_degree.get_mut(neighbor.as_str()) {
                        *deg -= 1;
                        if *deg == 0 {
                            queue.push_back(neighbor.as_str());
                        }
                    }
                }
            }
        }

        if result.len() != self.nodes.len() {
            return Err(PrototypeFailure::InvariantViolation.error(
                "DependencyGraph",
                "cycle detected: topological sort impossible",
            ));
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn empty_graph_has_no_cycle() {
        let g = DependencyGraph::new();
        assert!(g.detect_cycle().is_none());
        assert_eq!(g.topological_sort().unwrap().len(), 0);
    }

    #[test]
    fn single_node_no_cycle() {
        let mut g = DependencyGraph::new();
        g.add_node("A");
        assert!(g.detect_cycle().is_none());
        assert_eq!(g.topological_sort().unwrap(), vec!["A"]);
    }

    #[test]
    fn dag_no_cycle() {
        let mut g = DependencyGraph::new();
        g.add_edge("A", "B");
        g.add_edge("B", "C");
        g.add_edge("A", "C");
        assert!(g.detect_cycle().is_none());
        let sorted = g.topological_sort().unwrap();
        assert_eq!(sorted.len(), 3);
        // A 在 B 前，B 在 C 前
        assert!(
            sorted.iter().position(|x| x == "A").unwrap()
                < sorted.iter().position(|x| x == "B").unwrap()
        );
        assert!(
            sorted.iter().position(|x| x == "B").unwrap()
                < sorted.iter().position(|x| x == "C").unwrap()
        );
    }

    #[test]
    fn simple_cycle_detected() {
        let mut g = DependencyGraph::new();
        g.add_edge("A", "B");
        g.add_edge("B", "C");
        g.add_edge("C", "A"); // 环
        let cycle = g.detect_cycle();
        assert!(cycle.is_some());
        // 拓扑排序应失败（MLT-08-02 §8.7 循环依赖必须导致验证失败）
        assert!(g.topological_sort().is_err());
    }

    #[test]
    fn self_loop_detected() {
        let mut g = DependencyGraph::new();
        g.add_edge("A", "A");
        assert!(g.detect_cycle().is_some());
        assert!(g.topological_sort().is_err());
    }

    #[test]
    fn two_node_cycle() {
        let mut g = DependencyGraph::new();
        g.add_edge("A", "B");
        g.add_edge("B", "A");
        assert!(g.detect_cycle().is_some());
    }

    #[test]
    fn diamond_dag_no_cycle() {
        let mut g = DependencyGraph::new();
        g.add_edge("A", "B");
        g.add_edge("A", "C");
        g.add_edge("B", "D");
        g.add_edge("C", "D");
        assert!(g.detect_cycle().is_none());
        let sorted = g.topological_sort().unwrap();
        assert_eq!(sorted.len(), 4);
    }

    #[test]
    fn node_and_edge_counts() {
        let mut g = DependencyGraph::new();
        g.add_edge("A", "B");
        g.add_edge("A", "C");
        assert_eq!(g.node_count(), 3);
        assert_eq!(g.edge_count(), 2);
    }
}
