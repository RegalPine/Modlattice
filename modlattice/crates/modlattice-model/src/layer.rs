//! 模型层级（MLT-IMPL-04 §6）。
//!
//! `ModelLayer` 描述模型在抽象层次上的位置，与 `ModelType`（建模语义分类）**正交**：
//! 同一层级可有多个模型类型，同一模型类型也可出现在不同层级。Project Instance
//! **不属于**本枚举（MLT-IMPL-04 §6 明确要求实例与层级分离），它由 F7 的 TaskFlow
//! 领域侧以模型类型表达。

use serde::{Deserialize, Serialize};

/// 模型层级四值。稳定字符串用于契约对账与持久化列值。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModelLayer {
    /// 需求模型。
    Requirement,
    /// 领域模型。
    Domain,
    /// 软件模型。
    Software,
    /// 实现模型。
    Implementation,
}

impl ModelLayer {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ModelLayer::Requirement => "REQUIREMENT",
            ModelLayer::Domain => "DOMAIN",
            ModelLayer::Software => "SOFTWARE",
            ModelLayer::Implementation => "IMPLEMENTATION",
        }
    }

    /// 层级词表（供测试断言未增删）。
    pub const ALL: [ModelLayer; 4] = [
        ModelLayer::Requirement,
        ModelLayer::Domain,
        ModelLayer::Software,
        ModelLayer::Implementation,
    ];
}

impl std::fmt::Display for ModelLayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn layer_vocabulary_is_four_and_stable() {
        let rendered: Vec<&str> = ModelLayer::ALL
            .iter()
            .copied()
            .map(ModelLayer::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec!["REQUIREMENT", "DOMAIN", "SOFTWARE", "IMPLEMENTATION"]
        );
    }

    #[test]
    fn layer_serde_round_trip_is_stable() {
        // 持久化列值与契约文本均依赖该形式，不得随字段重命名而变。
        let value = serde_json::to_value(ModelLayer::Domain).unwrap();
        assert_eq!(value, serde_json::json!("DOMAIN"));
        let back: ModelLayer = serde_json::from_value(value).unwrap();
        assert_eq!(back, ModelLayer::Domain);
        assert_eq!(ModelLayer::Implementation.to_string(), "IMPLEMENTATION");
    }
}
