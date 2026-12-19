//! 模型元素（MLT-03-02 §5.5 / MLT-04-02 §5）。
//!
//! 字段取 MLT-03-02 §5.5 表格的必需列：`id / modelId / elementType / name / properties`。
//! 可选列 `constraintReferences` 与 `sourceReferences` 在阶段 1 不落字段（无真实调用方，
//! 且约束引用的语义由 `MLT-IMPL-05` §9 的 Constraint Definition 承载），已登记在
//! `docs/implementation/F3-evidence.md` 的缺口小节。
//!
//! ## 元素类别不是硬编码枚举
//!
//! MLT-04-02 §5.3 末句「示例类型仅用于说明，不构成全局固定类型列表」→ `ElementKind` 是
//! **校验过的键**，不是枚举。类别的正式注册表属 Schema/元模型（MLT-04-02 §7.3），落 F4；
//! F3 只保证键的语法可持久化、可进摘要，不对类别集合做穷举判断。

use modlattice_kernel::{DomainResult, ModelId};
use serde::{Deserialize, Serialize};

use crate::element::element_id::ElementId;
use crate::error::ModelFailure;
use crate::naming::{validate_display_text, validate_dotted_key};

/// 元素类别键（如 `entity`、`state.machine`）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ElementKind(String);

impl ElementKind {
    /// 语法上限：3 段、64 字节。
    pub const MAX_LEN: usize = 64;
    /// 最大分段数。
    pub const MAX_SEGMENTS: usize = 3;

    /// 受控构造。
    pub fn new(text: &str) -> DomainResult<Self> {
        Ok(Self(validate_dotted_key(
            "ElementKind",
            "kind",
            text,
            Self::MAX_SEGMENTS,
            Self::MAX_LEN,
        )?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ElementKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for ElementKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ElementKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 模型元素：文档内的正式建模对象。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelElement {
    id: ElementId,
    model_id: ModelId,
    kind: ElementKind,
    name: String,
    properties: serde_json::Value,
}

impl ModelElement {
    /// 名称长度上限。
    pub const NAME_MAX_CHARS: usize = 200;

    /// 以既有身份构造元素。
    ///
    /// `properties` 必须是 JSON 对象（MLT-03-02 §5.5「类型化属性」）：数组或标量会让
    /// 「按属性名取值」在 Schema 校验前就没有稳定语义。
    pub fn new(
        id: ElementId,
        model_id: ModelId,
        kind: ElementKind,
        name: &str,
        properties: serde_json::Value,
    ) -> DomainResult<Self> {
        if !properties.is_object() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelElement",
                "属性集合必须是 JSON 对象，不得是数组或标量",
                "$.properties",
            ));
        }
        Ok(Self {
            id,
            model_id,
            kind,
            name: validate_display_text("ModelElement", "name", name, Self::NAME_MAX_CHARS)?,
            properties,
        })
    }

    /// 由语义键构造（导入态：身份由 `(model, kind, stable_key)` 派生）。
    pub fn from_semantic_key(
        model_id: ModelId,
        kind: ElementKind,
        stable_key: &str,
        name: &str,
        properties: serde_json::Value,
    ) -> DomainResult<Self> {
        let id = ElementId::from_semantic_key(model_id, kind.as_str(), stable_key)?;
        Self::new(id, model_id, kind, name, properties)
    }

    /// 就地改名：**不产生新身份**（MLT-04-02 §5.4 第二、三句）。
    pub fn rename(&mut self, name: &str) -> DomainResult<()> {
        self.name = validate_display_text("ModelElement", "name", name, Self::NAME_MAX_CHARS)?;
        Ok(())
    }

    /// 就地修改属性：仍属同一元素，身份不变。
    pub fn replace_properties(&mut self, properties: serde_json::Value) -> DomainResult<()> {
        if !properties.is_object() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelElement",
                "属性集合必须是 JSON 对象",
                "$.properties",
            ));
        }
        self.properties = properties;
        Ok(())
    }

    /// 元素身份。
    pub fn id(&self) -> ElementId {
        self.id
    }

    /// 所属模型。
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// 类别键。
    pub fn kind(&self) -> &ElementKind {
        &self.kind
    }

    /// 名称。
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 类型化属性。
    pub fn properties(&self) -> &serde_json::Value {
        &self.properties
    }

    /// 确定性结构表示（键名固定，供摘要与序列化复用同一形状）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id.to_text(),
            "modelId": self.model_id.to_text(),
            "kind": self.kind.as_str(),
            "name": self.name,
            "properties": self.properties,
        })
    }
}

// 结构出口只有 [`ModelElement::to_value`] 一处：字段名在此固定，摘要与对外表示共用同一
// 份定义，不另外维护一套 wire 字段集。

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn model() -> ModelId {
        ModelId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    fn element(name: &str) -> ModelElement {
        ModelElement::from_semantic_key(
            model(),
            ElementKind::new("entity").unwrap(),
            "order",
            name,
            serde_json::json!({"state": "draft"}),
        )
        .unwrap()
    }

    #[test]
    fn rename_and_property_change_never_change_the_id() {
        let mut original = element("订单");
        let id = original.id();
        original.rename("订单（改名）").unwrap();
        original
            .replace_properties(serde_json::json!({"state": "done"}))
            .unwrap();
        assert_eq!(original.id(), id, "重命名与改属性都不得产生新元素身份");
        assert_eq!(original.name(), "订单（改名）");
        assert_eq!(original.properties()["state"], serde_json::json!("done"));
    }

    #[test]
    fn construction_rejects_non_object_properties_and_bad_names() {
        let kind = ElementKind::new("entity").unwrap();
        let id = ElementId::assign();
        let error = ModelElement::new(
            id,
            model(),
            kind.clone(),
            "合法名",
            serde_json::json!([1, 2]),
        )
        .unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.properties"));

        let error = ModelElement::new(id, model(), kind, "  含前导空白", serde_json::json!({}))
            .unwrap_err();
        assert_eq!(
            (error.category, error.code),
            (ErrorCategory::Validation, code::INVALID_ARGUMENT)
        );
    }

    #[test]
    fn kind_key_grammar_is_shared_with_model_type_key() {
        assert_eq!(
            ElementKind::new("state.machine").unwrap().as_str(),
            "state.machine"
        );
        for bad in [
            "",
            "Entity",
            "a.b.c.d",
            &"x".repeat(ElementKind::MAX_LEN + 1),
        ] {
            assert!(ElementKind::new(bad).is_err(), "{bad:?} 必须被拒");
        }
    }

    #[test]
    fn value_shape_is_fixed_for_digesting() {
        let value = element("订单").to_value();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(|key| key.as_str())
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, vec!["id", "kind", "modelId", "name", "properties"]);
        // 身份与所属模型必须能在结构视图里读到（引用可定位）。
        assert_eq!(value["modelId"], serde_json::json!(model().to_text()));
    }
}
