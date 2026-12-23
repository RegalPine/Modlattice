//! 一致性检查层次（MLT-MODEL-07 §6.1~§6.5）。
//!
//! 五层 C0~C4 各自可单独触发（判据），每层检查不同维度的跨模型一致性。

use serde::{Deserialize, Serialize};

/// 一致性检查层次（MLT-MODEL-07 §6，5 值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConsistencyLayer {
    /// C0：身份一致性——验证引用可达性与身份唯一性。
    C0,
    /// C1：结构一致性——验证层级/边界/基数关系。
    C1,
    /// C2：语义一致性——验证映射规则两端语义等价。
    C2,
    /// C3：行为一致性——验证流程/状态不产生矛盾。
    C3,
    /// C4：形式一致性——联合数学约束（P0 仅占位）。
    C4,
}

impl ConsistencyLayer {
    /// 全部取值。
    pub const ALL: [ConsistencyLayer; 5] = [
        ConsistencyLayer::C0,
        ConsistencyLayer::C1,
        ConsistencyLayer::C2,
        ConsistencyLayer::C3,
        ConsistencyLayer::C4,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            ConsistencyLayer::C0 => "C0",
            ConsistencyLayer::C1 => "C1",
            ConsistencyLayer::C2 => "C2",
            ConsistencyLayer::C3 => "C3",
            ConsistencyLayer::C4 => "C4",
        }
    }

    /// 层次描述。
    pub fn description(self) -> &'static str {
        match self {
            ConsistencyLayer::C0 => "Identity Consistency",
            ConsistencyLayer::C1 => "Structural Consistency",
            ConsistencyLayer::C2 => "Semantic Consistency",
            ConsistencyLayer::C3 => "Behavioral Consistency",
            ConsistencyLayer::C4 => "Formal Consistency",
        }
    }

    /// 本层在 P0 是否实际执行（C4 仅占位）。
    pub fn is_executable_in_p0(self) -> bool {
        !matches!(self, ConsistencyLayer::C4)
    }
}
