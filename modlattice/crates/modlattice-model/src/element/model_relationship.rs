//! 模型关系（MLT-04-02 §7 / MLT-03-02 §5.6）。
//!
//! ## 关系端点必须是正式元素
//!
//! `MLT-IMPL-01` §7.3 的验收条「关系能够引用正式元素」在这里是构造期约束：
//! [`ModelRelationship::new`] 只接受 [`ElementId`]，端点存在性由 [`crate::ModelDocument`]
//! 在登记关系时检查（见 `model_document.rs`）。因此「引用一个名称」或「引用一个尚未
//! 声明的元素」在本层无法表达。
//!
//! ## 关系类别同样不是枚举
//!
//! MLT-04-02 §7.3「关系类型必须由 Schema 或元模型定义」→ `RelationshipKind` 只做语法
//! 校验；**未注册类别的拒绝发生在 F4 的 Schema 校验层**（那里有 Constraint/Relationship
//! Definition 与 Rule ID），不在 F3 构造期硬编码。此边界已登记在
//! `docs/implementation/F3-evidence.md`。

use modlattice_kernel::{DomainResult, ModelId};
use serde::{Deserialize, Serialize};

use crate::element::element_id::ElementId;
use crate::error::ModelFailure;
use crate::naming::validate_dotted_key;

/// 关系类别键（如 `depends_on`、`refines`）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RelationshipKind(String);

impl RelationshipKind {
    /// 语法上限：3 段、64 字节（与 [`crate::ElementKind`] 同口径）。
    pub const MAX_LEN: usize = 64;
    /// 最大分段数。
    pub const MAX_SEGMENTS: usize = 3;

    /// 受控构造。
    pub fn new(text: &str) -> DomainResult<Self> {
        Ok(Self(validate_dotted_key(
            "RelationshipKind",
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

impl std::fmt::Display for RelationshipKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for RelationshipKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for RelationshipKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 模型内关系：连接两个正式元素的具名边。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelRelationship {
    id: ElementId,
    model_id: ModelId,
    kind: RelationshipKind,
    from: ElementId,
    to: ElementId,
    properties: serde_json::Value,
}

impl ModelRelationship {
    /// 构造关系。
    ///
    /// 自环（`from == to`）在构造期即拒：它会让「关系引用完整性」检查与后续追溯图的
    /// 深度计算产生歧义，而 MLT-04-02 的关系语义没有自环用例。端点存在性不在此检查
    /// （本类型看不到文档），由 `ModelDocument::add_relationship` 负责。
    pub fn new(
        id: ElementId,
        model_id: ModelId,
        kind: RelationshipKind,
        from: ElementId,
        to: ElementId,
        properties: serde_json::Value,
    ) -> DomainResult<Self> {
        if from == to {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelRelationship",
                "关系端点不得相同（自环无建模语义）",
                "$.from",
            ));
        }
        if !properties.is_object() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelRelationship",
                "关系属性必须是 JSON 对象",
                "$.properties",
            ));
        }
        Ok(Self {
            id,
            model_id,
            kind,
            from,
            to,
            properties,
        })
    }

    /// 关系身份。
    pub fn id(&self) -> ElementId {
        self.id
    }

    /// 所属模型（端点必须同属该模型）。
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// 关系类别。
    pub fn kind(&self) -> &RelationshipKind {
        &self.kind
    }

    /// 起点元素。
    pub fn from(&self) -> ElementId {
        self.from
    }

    /// 终点元素。
    pub fn to(&self) -> ElementId {
        self.to
    }

    /// 关系属性。
    pub fn properties(&self) -> &serde_json::Value {
        &self.properties
    }

    /// 确定性结构表示。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id.to_text(),
            "modelId": self.model_id.to_text(),
            "kind": self.kind.as_str(),
            "from": self.from.to_text(),
            "to": self.to.to_text(),
            "properties": self.properties,
        })
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn model() -> ModelId {
        ModelId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    fn id(seed: u32) -> ElementId {
        ElementId::parse(&format!("{seed:08}-0000-4000-8000-000000000000")).unwrap()
    }

    #[test]
    fn self_loop_and_non_object_properties_are_refused() {
        let kind = RelationshipKind::new("depends_on").unwrap();
        let error = ModelRelationship::new(
            id(9),
            model(),
            kind.clone(),
            id(1),
            id(1),
            serde_json::json!({}),
        )
        .unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.from"));

        let error = ModelRelationship::new(
            id(9),
            model(),
            kind,
            id(1),
            id(2),
            serde_json::json!("按名字连"),
        )
        .unwrap_err();
        assert_eq!(error.path.as_deref(), Some("$.properties"));
    }

    #[test]
    fn endpoints_are_ids_not_names() {
        let relationship = ModelRelationship::new(
            id(9),
            model(),
            RelationshipKind::new("refines").unwrap(),
            id(1),
            id(2),
            serde_json::json!({"reason": "细化"}),
        )
        .unwrap();
        assert_eq!(relationship.from(), id(1));
        assert_eq!(relationship.to(), id(2));
        let value = relationship.to_value();
        assert_eq!(value["from"], serde_json::json!(id(1).to_text()));
        // 结构里没有可放名称的位置：改名不可能影响关系端点。
        assert!(value.get("fromName").is_none());
        assert!(value.get("name").is_none());
    }

    #[test]
    fn kind_grammar_matches_element_kind() {
        assert!(RelationshipKind::new("depends_on").is_ok());
        assert!(RelationshipKind::new("Depends On").is_err());
        assert!(RelationshipKind::new("a.b.c.d").is_err());
    }
}
