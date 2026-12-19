//! 模型外部关联（MLT-IMPL-04 §3 `Associations` 分支、§13.1 关系语义）。
//!
//! ## 三段集合与 §3 结构树逐一对应
//!
//! | §3 节点 | 本模块字段 | 目标形态 |
//! |---|---|---|
//! | RequirementReferences | [`ModelAssociations::requirements`] | `RequirementId` + 关系语义 |
//! | ParentModelReferences | [`ModelAssociations::parents`] | 钉定的 [`ModelReference`] |
//! | RelatedModelReferences | [`ModelAssociations::related`] | 钉定的 `ModelReference` + 关系语义 |
//!
//! §16 第 11 条「模型资产能够追踪来源和工程使用关系」由前两段承担；关系语义取 §13.1
//! 列出的五种，**不多造**（Derived From / Refines / Satisfies / Conflicts With / Depends On）。
//!
//! ## 为什么这里是引用而不是内嵌
//!
//! 关联集合只存身份，不存目标模型的内容副本——一旦内嵌，目标模型出新修订时这里就成了
//! 过期事实（§5「不应复制整个模型内容」的同一条纪律跨资产版本）。目标是否存在、是否可达
//! 属解析期检查（MLT-IMPL-05 §8 Reference Resolver），领域层只保证「引用形态正确」。

use modlattice_kernel::{DomainResult, ModelId, RequirementId};
use serde::{Deserialize, Serialize};

use crate::error::ModelFailure;
use crate::reference::model_reference::{ModelReference, PinnedTarget};

/// 关联语义（§13.1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AssociationKind {
    /// 派生自（来源追踪）。
    DerivedFrom,
    /// 细化。
    Refines,
    /// 满足（需求覆盖）。
    Satisfies,
    /// 冲突。
    ConflictsWith,
    /// 依赖。
    DependsOn,
}

impl AssociationKind {
    /// 全部取值（转换表与测试遍历用）。
    pub const ALL: [AssociationKind; 5] = [
        AssociationKind::DerivedFrom,
        AssociationKind::Refines,
        AssociationKind::Satisfies,
        AssociationKind::ConflictsWith,
        AssociationKind::DependsOn,
    ];

    /// 稳定文本形式。
    pub fn as_str(&self) -> &'static str {
        match self {
            AssociationKind::DerivedFrom => "DERIVED_FROM",
            AssociationKind::Refines => "REFINES",
            AssociationKind::Satisfies => "SATISFIES",
            AssociationKind::ConflictsWith => "CONFLICTS_WITH",
            AssociationKind::DependsOn => "DEPENDS_ON",
        }
    }
}

/// 指向需求的追踪边。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RequirementAssociation {
    requirement_id: RequirementId,
    kind: AssociationKind,
}

impl RequirementAssociation {
    /// 构造一条需求追踪边。
    pub fn new(requirement_id: RequirementId, kind: AssociationKind) -> Self {
        Self {
            requirement_id,
            kind,
        }
    }

    /// 需求身份。
    pub fn requirement_id(&self) -> RequirementId {
        self.requirement_id
    }

    /// 关系语义。
    pub fn kind(&self) -> AssociationKind {
        self.kind
    }

    /// 结构表示（键名固定，供摘要使用）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "kind": self.kind.as_str(),
            "requirementId": self.requirement_id.to_text(),
        })
    }
}

/// 与其它模型的关系边。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModelAssociation {
    reference: ModelReference,
    kind: AssociationKind,
}

impl ModelAssociation {
    /// 构造一条模型关系边。
    pub fn new(reference: ModelReference, kind: AssociationKind) -> Self {
        Self { reference, kind }
    }

    /// 钉定的目标引用。
    pub fn reference(&self) -> ModelReference {
        self.reference
    }

    /// 关系语义。
    pub fn kind(&self) -> AssociationKind {
        self.kind
    }

    /// 结构表示。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "kind": self.kind.as_str(),
            "reference": self.reference.to_value(),
        })
    }
}

/// 模型的关联集合（§3 第四分支）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModelAssociations {
    requirements: Vec<RequirementAssociation>,
    parents: Vec<ModelReference>,
    related: Vec<ModelAssociation>,
}

impl ModelAssociations {
    /// 空集合（新建模型的起点）。
    pub fn empty() -> Self {
        Self::default()
    }

    /// 构造集合并去重。
    ///
    /// 重复边（同语义同目标）被折叠而非报错：来源清单常在合并两份关联集时产生重复，
    /// 集合语义下重复没有附加信息。自引用则是有意的错误输入，必须拒绝。
    pub fn new(
        requirements: Vec<RequirementAssociation>,
        parents: Vec<ModelReference>,
        related: Vec<ModelAssociation>,
    ) -> DomainResult<Self> {
        let subject = Self {
            requirements: dedup(requirements),
            parents: dedup(parents),
            related: dedup(related),
        };
        for parent in &subject.parents.clone() {
            subject.reject_nil_target(parent.model_id(), "parents")?;
            subject.reject_nil_pinned(parent, "$.parents[]")?;
        }
        for edge in &subject.related.clone() {
            subject.reject_nil_target(edge.reference().model_id(), "related")?;
            subject.reject_nil_pinned(&edge.reference(), "$.related[]")?;
        }
        for link in &subject.requirements.clone() {
            if link.requirement_id().is_nil() {
                return Err(ModelFailure::InvalidIdentity.error_at(
                    "ModelAssociations",
                    "需求追踪边的目标身份不得为 nil",
                    "$.requirements[]",
                ));
            }
        }
        Ok(subject)
    }

    /// 三段集合内不得出现指向自身的引用（【§16】「追踪来源」要求追溯链可定向）。
    pub fn validate_not_self_referencing(&self, model_id: ModelId) -> DomainResult<()> {
        for parent in &self.parents {
            self.reject_self_reference_with(model_id, parent.model_id(), "$.parents[]")?;
        }
        for edge in &self.related {
            self.reject_self_reference_with(model_id, edge.reference().model_id(), "$.related[]")?;
        }
        Ok(())
    }

    /// 引用目标必须是已分配的正式身份（nil 意味着上游未解析出目标）。
    fn reject_nil_target(&self, target: ModelId, section: &str) -> DomainResult<()> {
        if target.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelAssociations",
                "引用目标身份不得为 nil",
                &format!("$.{section}[]"),
            ));
        }
        Ok(())
    }

    /// 钉定目标（修订或版本）身份不得为 nil：nil 等价于「尚未解析出具体状态」，
    /// 而 §13 要求引用必须指向一个确定的修订或版本，因此不得静默放过。
    fn reject_nil_pinned(&self, reference: &ModelReference, path: &str) -> DomainResult<()> {
        let pinned_nil = match reference.target() {
            PinnedTarget::Revision(id) => id.is_nil(),
            PinnedTarget::Version(id) => id.is_nil(),
        };
        if pinned_nil {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelAssociations",
                "引用未钉定到具体修订或版本",
                path,
            ));
        }
        Ok(())
    }

    fn reject_self_reference_with(
        &self,
        subject: ModelId,
        target: ModelId,
        path: &str,
    ) -> DomainResult<()> {
        if subject == target {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelAssociations",
                "模型不得把自身登记为父模型或相关模型（追溯链必须可定向）",
                path,
            ));
        }
        if target.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelAssociations",
                "引用目标身份不得为 nil",
                path,
            ));
        }
        Ok(())
    }

    /// 需求追踪边（按需求身份 + 语义升序，摘要与展示共用）。
    pub fn requirements(&self) -> &[RequirementAssociation] {
        &self.requirements
    }

    /// 父模型引用（按引用形态升序）。
    pub fn parents(&self) -> &[ModelReference] {
        &self.parents
    }

    /// 相关模型关系边。
    pub fn related(&self) -> &[ModelAssociation] {
        &self.related
    }

    /// 追踪到的需求身份清单（去重，升序）。
    pub fn requirement_ids(&self) -> Vec<RequirementId> {
        let mut ids: Vec<RequirementId> = self
            .requirements
            .iter()
            .map(|e| e.requirement_id())
            .collect();
        ids.sort_by_key(|id| id.to_text());
        ids.dedup();
        ids
    }

    /// 按语义筛选关系边（来源/使用关系统计用）。
    pub fn find(&self, kind: AssociationKind) -> Vec<&ModelAssociation> {
        self.related
            .iter()
            .filter(|edge| edge.kind == kind)
            .collect()
    }

    /// 是否三段皆空。
    pub fn is_empty(&self) -> bool {
        self.requirements.is_empty() && self.parents.is_empty() && self.related.is_empty()
    }

    /// 边总数。
    pub fn len(&self) -> usize {
        self.requirements.len() + self.parents.len() + self.related.len()
    }

    /// 结构表示：三段固定键 + 段内按身份排序，因此集合登记顺序不进摘要。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "parents": self.parents.iter().map(|r| r.to_value()).collect::<Vec<_>>(),
            "related": self.related.iter().map(|e| e.to_value()).collect::<Vec<_>>(),
            "requirements": self.requirements.iter().map(|e| e.to_value()).collect::<Vec<_>>(),
        })
    }
}

/// 保持首次出现顺序去重（顺序在 `to_value` 前会被排序，这里只消重复边）。
fn dedup<T: PartialEq>(mut items: Vec<T>) -> Vec<T> {
    let mut kept: Vec<T> = Vec::with_capacity(items.len());
    for item in items.drain(..) {
        if !kept.contains(&item) {
            kept.push(item);
        }
    }
    kept
}

// 关联集合的序列化形态：三段对象，未知字段拒绝。
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AssociationsWire {
    requirements: Vec<RequirementAssociation>,
    parents: Vec<ModelReference>,
    related: Vec<ModelAssociation>,
}

impl Serialize for ModelAssociations {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        AssociationsWire {
            requirements: self.requirements.clone(),
            parents: self.parents.clone(),
            related: self.related.clone(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ModelAssociations {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = AssociationsWire::deserialize(deserializer)?;
        Self::new(wire.requirements, wire.parents, wire.related).map_err(serde::de::Error::custom)
    }
}

impl Serialize for RequirementAssociation {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        #[derive(Serialize)]
        struct Wire<'a> {
            requirement_id: modlattice_kernel::RequirementId,
            kind: &'a str,
        }
        Wire {
            requirement_id: self.requirement_id,
            kind: self.kind.as_str(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for RequirementAssociation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            requirement_id: RequirementId,
            kind: AssociationKind,
        }
        let wire = Wire::deserialize(deserializer)?;
        Ok(Self::new(wire.requirement_id, wire.kind))
    }
}

impl Serialize for ModelAssociation {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        #[derive(Serialize)]
        struct Wire<'a> {
            reference: &'a ModelReference,
            kind: &'a str,
        }
        Wire {
            reference: &self.reference,
            kind: self.kind.as_str(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ModelAssociation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            reference: ModelReference,
            kind: AssociationKind,
        }
        let wire = Wire::deserialize(deserializer)?;
        Ok(Self::new(wire.reference, wire.kind))
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};
    use modlattice_kernel::{ModelId, RevisionId};

    fn model(seed: u32) -> ModelId {
        ModelId::parse(&format!("{seed:08}-0000-4000-8000-000000000000")).unwrap()
    }

    fn requirement(seed: u32) -> RequirementId {
        RequirementId::parse(&format!("{seed:08}-0000-4000-8000-000000000000")).unwrap()
    }

    fn reference(seed: u32) -> ModelReference {
        ModelReference::to_revision(
            model(seed),
            RevisionId::parse(&format!("{seed:08}-0000-4000-8000-000000000000")).unwrap(),
        )
    }

    #[test]
    fn five_kinds_are_the_documented_set() {
        let texts: Vec<&str> = AssociationKind::ALL.iter().map(|k| k.as_str()).collect();
        assert_eq!(
            texts,
            vec![
                "DERIVED_FROM",
                "REFINES",
                "SATISFIES",
                "CONFLICTS_WITH",
                "DEPENDS_ON"
            ]
        );
        // 序列化名与 as_str 一致（跨进程契约不出现第二套拼写）。
        let value = serde_json::to_value(AssociationKind::DerivedFrom).unwrap();
        assert_eq!(value, serde_json::json!("DERIVED_FROM"));
        assert_eq!(
            serde_json::to_value(ModelAssociations::empty()).unwrap()["related"],
            serde_json::json!([])
        );
    }

    #[test]
    fn duplicate_edges_collapse_and_nil_targets_are_refused() {
        let edge = RequirementAssociation::new(requirement(1), AssociationKind::Satisfies);
        let set = ModelAssociations::new(vec![edge, edge], vec![reference(2)], vec![]).unwrap();
        assert_eq!(set.requirements().len(), 1, "重复边不得计两次");
        assert_eq!(set.len(), 2);
        assert_eq!(set.requirement_ids(), vec![requirement(1)]);

        let error = ModelAssociations::new(
            vec![],
            vec![ModelReference::to_revision(
                ModelId::parse("00000000-0000-0000-0000-000000000000").unwrap(),
                RevisionId::parse("00000005-0000-4000-8000-000000000000").unwrap(),
            )],
            vec![],
        )
        .unwrap_err();
        assert_eq!(
            (error.category, error.code),
            (ErrorCategory::Validation, code::INVALID_ARGUMENT)
        );
        assert_eq!(error.path.as_deref(), Some("$.parents[]"));
    }

    #[test]
    fn self_reference_is_refused_by_the_owner_side_check() {
        let set = ModelAssociations::new(vec![], vec![reference(1)], vec![]).unwrap();
        let error = set.validate_not_self_referencing(model(1)).unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.parents[]"));
        // 指向别的模型则通过。
        assert!(set.validate_not_self_referencing(model(9)).is_ok());
    }

    #[test]
    fn value_shape_has_three_fixed_sections() {
        let set = ModelAssociations::new(
            vec![RequirementAssociation::new(
                requirement(3),
                AssociationKind::DerivedFrom,
            )],
            vec![reference(2)],
            vec![ModelAssociation::new(
                reference(4),
                AssociationKind::DependsOn,
            )],
        )
        .unwrap();
        let value = set.to_value();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(|key| key.as_str())
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, vec!["parents", "related", "requirements"]);
        assert_eq!(set.find(AssociationKind::DependsOn).len(), 1);
        assert!(set.find(AssociationKind::Refines).is_empty());
        assert!(!set.is_empty());

        let back: ModelAssociations =
            serde_json::from_value(serde_json::to_value(&set).unwrap()).unwrap();
        assert_eq!(
            back, set,
            "仓储形态往返必须无损（两套文本约定见 crate 根文档）"
        );
    }
}
