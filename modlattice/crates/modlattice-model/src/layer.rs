//! 模型层级（MLT-IMPL-04 §6 + ARCH-003 五层模型体系）。
//!
//! `ModelLayer` 描述模型在抽象层次上的位置，与 `ModelType`（建模语义分类）**正交**：
//! 同一层级可有多个模型类型，同一模型类型也可出现在不同层级。Project Instance
//! **不属于**本枚举（MLT-IMPL-04 §6 明确要求实例与层级分离），它由 F7 的 TaskFlow
//! 领域侧以模型类型表达。
//!
//! P2-5 新增 `Business` 层级，对齐 ARCH-003 五层词表：
//! `BUSINESS → REQUIREMENT → DOMAIN → SOFTWARE → IMPLEMENTATION`。

use serde::{Deserialize, Serialize};

/// 模型层级五值。稳定字符串用于契约对账与持久化列值。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModelLayer {
    /// 业务模型（ARCH-003 顶层业务架构 / 业务能力 / 组织单元）。
    Business,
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
            ModelLayer::Business => "BUSINESS",
            ModelLayer::Requirement => "REQUIREMENT",
            ModelLayer::Domain => "DOMAIN",
            ModelLayer::Software => "SOFTWARE",
            ModelLayer::Implementation => "IMPLEMENTATION",
        }
    }

    /// 层级词表（供测试断言未增删）。
    pub const ALL: [ModelLayer; 5] = [
        ModelLayer::Business,
        ModelLayer::Requirement,
        ModelLayer::Domain,
        ModelLayer::Software,
        ModelLayer::Implementation,
    ];

    /// 上下一致性：层级堆序号（BUSINESS=0 … IMPLEMENTATION=4）。
    #[must_use]
    pub fn depth(self) -> u8 {
        match self {
            ModelLayer::Business => 0,
            ModelLayer::Requirement => 1,
            ModelLayer::Domain => 2,
            ModelLayer::Software => 3,
            ModelLayer::Implementation => 4,
        }
    }

    /// 引用合法性：上层可引用下层（BUSINESS 引用任何东西都不行，IMPLEMENTATION 可被任何层引用）。
    ///
    /// P2-5 `model_layer_purity_preserved` 使用本方法断言跨层引用不越层。
    #[must_use]
    pub fn may_reference(self, target: Self) -> bool {
        self.depth() > target.depth()
    }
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
            vec![
                "BUSINESS",
                "REQUIREMENT",
                "DOMAIN",
                "SOFTWARE",
                "IMPLEMENTATION"
            ]
        );
    }

    #[test]
    fn business_layer_is_top_and_purity_holds() {
        // P2-5 新断言：BUSINESS=0 为顶层，IMPLEMENTATION=4 为底层。
        assert_eq!(ModelLayer::Business.depth(), 0);
        assert_eq!(ModelLayer::Implementation.depth(), 4);
        // 上层→下层引用合法；反向不合法。
        assert!(ModelLayer::Implementation.may_reference(ModelLayer::Business));
        assert!(!ModelLayer::Business.may_reference(ModelLayer::Implementation));
        // 同层不越层。
        assert!(!ModelLayer::Domain.may_reference(ModelLayer::Domain));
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
