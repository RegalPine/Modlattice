//! 元素身份（MLT-04-02 §5.4 / MLT-03-02 §5.5）。
//!
//! ## 身份作用域
//!
//! MLT-04-02 §5.4 要求「Model Element ID 必须在系统约定的身份作用域内唯一」。本实现的
//! 作用域是**单个模型**：派生输入含 `ModelId`，因此不同模型里语义键相同的元素不会撞号，
//! 同一模型里同一语义键必然收敛到同一身份。
//!
//! ## 三条规则的类型层落点
//!
//! | 规则 | 落点 |
//! |---|---|
//! | 元素名称不是元素身份 | 派生输入是 `(model, kind, stable_key)`，**不含 name**（`ModelElement::rename` 不改 id） |
//! | 重命名不得自动创建新元素 | [`crate::ModelDocument::rename_element`] 按 id 定位后就地改名 |
//! | 重命名不得破坏已有关系 | [`crate::ModelDocument`] 的关系端点存 `ElementId`，与名称无耦合 |
//!
//! 顺序无关性（POC-01 `identity_independent_of_element_insertion_order` 的同一条主张）
//! 由派生输入不含下标/路径保证；`tests/element_identity.rs` 用乱序构造断言。

use modlattice_kernel::{DomainResult, EntityId, ModelId};
use serde::{Deserialize, Serialize};

use crate::error::ModelFailure;

/// 元素身份的域分隔命名空间（ADR-017 规则 6 的口径：口径演进只允许递增版本段）。
pub const ELEMENT_NAMESPACE: &str = "modlattice:element:v1";

/// 模型内元素身份。
///
/// 与 `ModelId` 一样是 newtype，但**不是** kernel 的资产身份（kernel 的 17 个 newtype 是
/// 跨资产身份体系，元素身份属模型域，定义在此）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ElementId(EntityId);

impl ElementId {
    /// 显式分配（作者态：手工新建元素时给一个随机身份）。
    pub fn assign() -> Self {
        Self(EntityId::now_v7())
    }

    /// 由语义键派生（导入/复制/跨文档对齐态）。
    ///
    /// 相同 `(model_id, kind, stable_key)` 恒得同一身份，与元素在文档中的位置、名称、
    /// 属性内容无关——属性内容变化属「同一元素被修改」，不得换号（MLT-04-02 §5.4）。
    pub fn from_semantic_key(
        model_id: ModelId,
        kind: &str,
        stable_key: &str,
    ) -> DomainResult<Self> {
        if stable_key.trim().is_empty() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ElementId",
                "语义键不得为空（否则同一模型内多个元素会塌缩到同一身份）",
                "$.stable_key",
            ));
        }
        let envelope = serde_json::json!({
            "model": model_id.to_text(),
            "kind": kind,
            "key": stable_key,
        });
        // 走 ADR-017 唯一口径，不自己拼字符串：拼接顺序敏感会破坏确定性。
        let canonical = modlattice_kernel::canonical::serialize(&envelope)?;
        Ok(Self(EntityId::from_content(
            ELEMENT_NAMESPACE,
            canonical.as_bytes(),
        )))
    }

    /// 解析外部输入文本。
    pub fn parse(text: &str) -> DomainResult<Self> {
        Ok(Self(EntityId::parse(text)?))
    }

    /// 由既有基础身份包装（读取仓储记录时使用）。
    pub fn from_entity_id(id: EntityId) -> Self {
        Self(id)
    }

    /// 取回基础身份。
    pub fn as_entity_id(&self) -> EntityId {
        self.0
    }

    /// 稳定文本形式。
    pub fn to_text(&self) -> String {
        self.0.to_text()
    }
}

impl std::fmt::Display for ElementId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_text())
    }
}

impl Serialize for ElementId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_text())
    }
}

impl<'de> Deserialize<'de> for ElementId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn model(seed: u32) -> ModelId {
        // 确定的非随机身份，方便跨运行对账（不引 uuid crate，经严格文本解析得）。
        ModelId::parse(&format!("{seed:08}-0000-4000-8000-000000000000")).unwrap()
    }

    #[test]
    fn semantic_key_derivation_is_deterministic_and_scoped() {
        let left = model(1);
        let right = model(2);
        let a = ElementId::from_semantic_key(left, "entity", "order").unwrap();
        let b = ElementId::from_semantic_key(left, "entity", "order").unwrap();
        assert_eq!(a, b, "同作用域同语义键必须收敛");
        assert_ne!(
            a,
            ElementId::from_semantic_key(right, "entity", "order").unwrap(),
            "身份作用域是模型，跨模型不得撞号"
        );
        assert_ne!(
            a,
            ElementId::from_semantic_key(left, "relationship", "order").unwrap(),
            "类别参与派生"
        );
        assert_eq!(a, ElementId::parse(&a.to_text()).unwrap());
    }

    #[test]
    fn empty_semantic_key_is_refused() {
        let error = ElementId::from_semantic_key(model(1), "entity", "   ").unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::INVALID_ARGUMENT);
        assert_eq!(error.path.as_deref(), Some("$.stable_key"));
    }

    #[test]
    fn assigned_ids_do_not_collide_with_derived_ids() {
        let assigned = ElementId::assign();
        let derived = ElementId::from_semantic_key(model(1), "entity", "order").unwrap();
        assert_ne!(assigned, derived);
        assert_ne!(assigned, ElementId::assign());
    }
}
