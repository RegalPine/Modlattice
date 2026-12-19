//! 模型文档（MLT-IMPL-01 §7.3 的 Element / Relationship / Document 三对象）。
//!
//! ## 为什么文档层承担引用完整性
//!
//! 「关系能够引用正式元素」是**文档级**事实：单个 `ModelRelationship` 看不到元素集合。
//! 因此本类型是元素与关系的唯一登记处，并在写入时检查四件事——同模型、端点存在、
//! 身份不重复、删除不留下悬空引用。读取路径另有 [`ModelDocument::dangling_relationships`]
//! 复检（仓储读回的内容不可信，MLT-IMPL-06 §9 的 `detect_inconsistency` 口径）。
//!
//! ## 顺序无关的规范化摘要
//!
//! 元素与关系在文档内的**存储顺序不是领域事实**（POC-01 已就同一条主张给出证据），
//! 因此 [`ModelDocument::to_value`] 输出前按身份文本升序排列，使「同一组元素的不同插入
//! 顺序 → 同一摘要」成为可测结论。需要顺序时用属性字段显式表达，不靠数组位置隐式表达。

use modlattice_kernel::{ContentDigest, DomainResult, ModelId, canonical};

use crate::element::element_id::ElementId;
use crate::element::model_element::ModelElement;
use crate::element::model_relationship::ModelRelationship;
use crate::error::ModelFailure;

/// 模型文档：一个模型在某一时刻的元素与关系集合。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelDocument {
    model_id: ModelId,
    elements: Vec<ModelElement>,
    relationships: Vec<ModelRelationship>,
}

impl ModelDocument {
    /// 空文档。
    pub fn new(model_id: ModelId) -> Self {
        Self {
            model_id,
            elements: Vec::new(),
            relationships: Vec::new(),
        }
    }

    /// 所属模型。
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// 已登记元素（按身份文本升序，输出确定）。
    pub fn elements(&self) -> Vec<&ModelElement> {
        let mut sorted: Vec<&ModelElement> = self.elements.iter().collect();
        sorted.sort_by_key(|element| element.id().to_text());
        sorted
    }

    /// 已登记关系（按身份文本升序，输出确定）。
    pub fn relationships(&self) -> Vec<&ModelRelationship> {
        let mut sorted: Vec<&ModelRelationship> = self.relationships.iter().collect();
        sorted.sort_by_key(|relationship| relationship.id().to_text());
        sorted
    }

    /// 元素数量。
    pub fn element_count(&self) -> usize {
        self.elements.len()
    }

    /// 关系数量。
    pub fn relationship_count(&self) -> usize {
        self.relationships.len()
    }

    /// 是否为空文档。
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty() && self.relationships.is_empty()
    }

    /// 按身份查找元素。
    pub fn find_element(&self, id: &ElementId) -> Option<&ModelElement> {
        self.elements.iter().find(|element| &element.id() == id)
    }

    /// 按身份查找关系。
    pub fn find_relationship(&self, id: &ElementId) -> Option<&ModelRelationship> {
        self.relationships
            .iter()
            .find(|relationship| &relationship.id() == id)
    }

    /// 与指定元素相关的全部关系（作为起点或终点）。
    pub fn relationships_touching(&self, id: &ElementId) -> Vec<&ModelRelationship> {
        let mut matched: Vec<&ModelRelationship> = self
            .relationships
            .iter()
            .filter(|relationship| relationship.from() == *id || relationship.to() == *id)
            .collect();
        matched.sort_by_key(|relationship| relationship.id().to_text());
        matched
    }

    /// 登记元素。
    ///
    /// 拒绝两类输入：跨模型元素（身份作用域被破坏）、身份重复（同 id 两个元素会让引用
    /// 无法定位到唯一对象）。
    pub fn add_element(&mut self, element: ModelElement) -> DomainResult<()> {
        if element.model_id() != self.model_id {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelDocument",
                format!(
                    "元素属于模型 {}，不得登记进 {}",
                    element.model_id(),
                    self.model_id
                ),
                "$.elements",
            ));
        }
        if self.find_element(&element.id()).is_some() {
            return Err(ModelFailure::RevisionConflict.error_at(
                "ModelDocument",
                format!("元素身份 {} 已存在，不得覆盖", element.id()),
                "$.elements[].id",
            ));
        }
        self.elements.push(element);
        Ok(())
    }

    /// 登记关系：端点必须是本文档内的正式元素。
    pub fn add_relationship(&mut self, relationship: ModelRelationship) -> DomainResult<()> {
        if relationship.model_id() != self.model_id {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelDocument",
                "关系所属模型与文档不一致",
                "$.relationships[].modelId",
            ));
        }
        if self.find_relationship(&relationship.id()).is_some() {
            return Err(ModelFailure::RevisionConflict.error_at(
                "ModelDocument",
                "关系身份已存在，不得覆盖",
                "$.relationships[].id",
            ));
        }
        // 关系身份也占元素身份空间：两者同处一个作用域，否则「引用某身份」会有歧义。
        if self.find_element(&relationship.id()).is_some() {
            return Err(ModelFailure::RevisionConflict.error_at(
                "ModelDocument",
                "该身份已被一个元素占用，关系不得复用",
                "$.relationships[].id",
            ));
        }
        for (label, endpoint) in [("from", relationship.from()), ("to", relationship.to())] {
            if self.find_element(&endpoint).is_none() {
                return Err(ModelFailure::TargetNotFound.error_at(
                    "ModelDocument",
                    format!("关系端点 {endpoint} 不是本文档内的正式元素"),
                    &format!("$.relationships[].{label}"),
                ));
            }
        }
        self.relationships.push(relationship);
        Ok(())
    }

    /// 就地改名（按身份定位，身份不变）。
    pub fn rename_element(&mut self, id: &ElementId, name: &str) -> DomainResult<()> {
        let element = self.find_element_mut(id)?;
        element.rename(name)
    }

    /// 修改元素属性（按身份定位，身份不变）。
    pub fn update_element_properties(
        &mut self,
        id: &ElementId,
        properties: serde_json::Value,
    ) -> DomainResult<()> {
        let element = self.find_element_mut(id)?;
        element.replace_properties(properties)
    }

    /// 删除元素：仍有关系引用它时拒绝，不级联删除关系。
    ///
    /// 级联会静默改变模型语义（用户以为删了一个元素，实际删了一条业务关系），
    /// 因此这里选择「显式失败 + 指出是哪条关系」，与 MLT-04-02 §5.4「不得破坏已有引用」
    /// 同源。
    pub fn remove_element(&mut self, id: &ElementId) -> DomainResult<()> {
        let blocking = self.relationships_touching(id);
        if let Some(first) = blocking.first() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelDocument",
                format!(
                    "关系 {}（{}）仍引用该元素，请先删除关系",
                    first.kind(),
                    first.id()
                ),
                "$.relationships",
            ));
        }
        let position = self
            .elements
            .iter()
            .position(|element| &element.id() == id)
            .ok_or_else(|| {
                ModelFailure::TargetNotFound.error_at(
                    "ModelDocument",
                    format!("元素 {id} 不在本文档内"),
                    "$.elements",
                )
            })?;
        self.elements.remove(position);
        Ok(())
    }

    /// 删除关系。
    pub fn remove_relationship(&mut self, id: &ElementId) -> DomainResult<()> {
        let position = self
            .relationships
            .iter()
            .position(|relationship| &relationship.id() == id)
            .ok_or_else(|| {
                ModelFailure::TargetNotFound.error_at(
                    "ModelDocument",
                    format!("关系 {id} 不在本文档内"),
                    "$.relationships",
                )
            })?;
        self.relationships.remove(position);
        Ok(())
    }

    /// 悬空关系清单（端点已不在元素集合中）。正常构造路径下恒为空；读取仓储数据时
    /// 用于复检。
    pub fn dangling_relationships(&self) -> Vec<&ModelRelationship> {
        self.relationships
            .iter()
            .filter(|relationship| {
                self.find_element(&relationship.from()).is_none()
                    || self.find_element(&relationship.to()).is_none()
            })
            .collect()
    }

    /// 确定性结构表示：元素/关系按身份排序，键名固定。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "modelId": self.model_id.to_text(),
            "elements": self.elements().iter().map(|e| e.to_value()).collect::<Vec<_>>(),
            "relationships": self.relationships().iter().map(|r| r.to_value()).collect::<Vec<_>>(),
        })
    }

    /// 内容载荷：与 [`Self::to_value`] 同形但**不含 `modelId`**，专供 [`crate::ModelContent`] 使用。
    ///
    /// 拆成两个视图是刻意的：文档自身的摘要需要绑定归属模型（模型身份是元素身份的
    /// 作用域，MLT-04-02 §5.4），而 Content 载荷一旦带上 `modelId` 就与
    /// `Model.identity` / `ModelRevision.model_id` 形成两个事实来源，且破坏 ADR-014
    /// 内容寻址「相同内容 → 相同 blob」的前提。归属信息由 Revision 的列承载。
    pub fn content_payload(&self) -> serde_json::Value {
        serde_json::json!({
            "elements": self.elements().iter().map(|e| e.to_value()).collect::<Vec<_>>(),
            "relationships": self.relationships().iter().map(|r| r.to_value()).collect::<Vec<_>>(),
        })
    }

    /// 文档内容摘要（ADR-017 canonical v1 唯一口径）。
    pub fn digest(&self) -> DomainResult<ContentDigest> {
        canonical::digest(&self.to_value())
    }

    fn find_element_mut(&mut self, id: &ElementId) -> DomainResult<&mut ModelElement> {
        let position = self
            .elements
            .iter()
            .position(|element| &element.id() == id)
            .ok_or_else(|| {
                ModelFailure::TargetNotFound.error_at(
                    "ModelDocument",
                    format!("元素 {id} 不在本文档内"),
                    "$.elements",
                )
            })?;
        Ok(&mut self.elements[position])
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::element::model_element::ElementKind;
    use crate::element::model_relationship::RelationshipKind;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn model() -> ModelId {
        ModelId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    fn foreign_model() -> ModelId {
        ModelId::parse("00000002-0000-4000-8000-000000000000").unwrap()
    }

    fn seeded(id: u32) -> ElementId {
        ElementId::parse(&format!("{id:08}-0000-4000-8000-000000000000")).unwrap()
    }

    fn entity(id: u32, name: &str) -> ModelElement {
        ModelElement::new(
            seeded(id),
            model(),
            ElementKind::new("entity").unwrap(),
            name,
            serde_json::json!({}),
        )
        .unwrap()
    }

    fn relationship(id: u32, from: u32, to: u32) -> ModelRelationship {
        ModelRelationship::new(
            seeded(id),
            model(),
            RelationshipKind::new("depends_on").unwrap(),
            seeded(from),
            seeded(to),
            serde_json::json!({}),
        )
        .unwrap()
    }

    #[test]
    fn relationship_endpoints_must_be_registered_elements() {
        let mut document = ModelDocument::new(model());
        document.add_element(entity(1, "订单")).unwrap();
        let error = document
            .add_relationship(relationship(90, 1, 2))
            .unwrap_err();
        assert_eq!(error.category, ErrorCategory::NotFound);
        assert_eq!(error.code, code::RESOURCE_NOT_FOUND);
        assert_eq!(error.path.as_deref(), Some("$.relationships[].to"));
        // 被拒的关系不得留下痕迹。
        assert_eq!(document.relationship_count(), 0);
    }

    #[test]
    fn duplicate_and_foreign_ids_are_refused() {
        let mut document = ModelDocument::new(model());
        document.add_element(entity(1, "订单")).unwrap();
        let error = document.add_element(entity(1, "重复")).unwrap_err();
        assert_eq!(
            (error.category, error.code),
            (ErrorCategory::Conflict, code::REVISION_CONFLICT)
        );
        let error = document
            .add_element(
                ModelElement::new(
                    seeded(7),
                    foreign_model(),
                    ElementKind::new("entity").unwrap(),
                    "跨模型",
                    serde_json::json!({}),
                )
                .unwrap(),
            )
            .unwrap_err();
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(document.element_count(), 1);
    }

    #[test]
    fn removal_keeps_referential_integrity() {
        let mut document = ModelDocument::new(model());
        document.add_element(entity(1, "父")).unwrap();
        document.add_element(entity(2, "子")).unwrap();
        document.add_relationship(relationship(90, 1, 2)).unwrap();
        let error = document.remove_element(&seeded(2)).unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert!(error.message.contains("depends_on"));
        assert!(
            document.find_element(&seeded(2)).is_some(),
            "被拒删除必须保留现场"
        );
        // 先删关系再删元素才可行。
        document.remove_relationship(&seeded(90)).unwrap();
        document.remove_element(&seeded(2)).unwrap();
        assert_eq!(document.element_count(), 1);
        assert!(document.dangling_relationships().is_empty());
    }

    #[test]
    fn digest_ignores_insertion_order() {
        let mut forward = ModelDocument::new(model());
        for id in [1u32, 2, 3] {
            forward.add_element(entity(id, "同")).unwrap();
        }
        forward.add_relationship(relationship(90, 1, 2)).unwrap();

        let mut backward = ModelDocument::new(model());
        for id in [3u32, 1, 2] {
            backward.add_element(entity(id, "同")).unwrap();
        }
        backward.add_relationship(relationship(90, 1, 2)).unwrap();

        assert_eq!(
            forward.digest().unwrap().to_hex(),
            backward.digest().unwrap().to_hex(),
            "元素与关系的登记顺序不是领域事实"
        );
        // 改名会改变内容摘要（身份不变，内容变）。
        let mut renamed = forward.clone();
        renamed.rename_element(&seeded(1), "新名").unwrap();
        assert_ne!(renamed.digest().unwrap(), forward.digest().unwrap());
    }

    #[test]
    fn value_shape_exposes_three_fixed_sections() {
        let mut document = ModelDocument::new(model());
        document.add_element(entity(1, "订单")).unwrap();
        let value = document.to_value();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(|key| key.as_str())
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, vec!["elements", "modelId", "relationships"]);
        assert_eq!(document.find_element(&seeded(1)).unwrap().name(), "订单");
        assert!(document.find_element(&seeded(5)).is_none());
        assert!(document.relationships_touching(&seeded(1)).is_empty());
    }
}
