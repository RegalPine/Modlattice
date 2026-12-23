//! 原生元素身份与跨修订映射（MLT-MODEL-IMPL-04 §4、§5 / MLT-MODEL-03 §10）。
//!
//! ## 要解决的问题
//!
//! 外部模型（XMI / BPMN / Structurizr）自带原生标识（`xmi:id`、BPMN `id`、DSL key）。
//! 把这些原生标识直接当 Modlattice 永久身份是错的（IMPL-04 §4.3 明令禁名称/文件路径/
//! XML 位置/行号/下标作永久身份）；但完全丢掉原生标识又无法在两次解析、跨修订之间把
//! 「同一个外部元素」对齐起来。
//!
//! [`NativeElementIdentity`] 是两者的桥：它持有一个**由 Modlattice 语义键派生的**
//! [`ElementId`]（稳定、不依赖名称/位置），并记录它来自哪个原生标识、来源可信度如何。
//! 当外部输入根本没有稳定原生标识时，`origin` 落 [`IdentityOrigin::Uncertain`]——
//! **绝不**用名称/位置伪造稳定身份（宁可标不确定，也不给一个看似稳定实则每次解析都变的号）。
//!
//! [`IdentityMapping`] 承载「原生标识 → 元素身份」的映射集合，冲突一律**报错不静默覆盖**
//! （IMPL-04 §5.6），语义与 `ModelTypeRegistry::register` / `ModelDocument::add_element` 一致。

use std::collections::BTreeMap;

use modlattice_kernel::{DomainResult, ModelId};
use serde::{Deserialize, Serialize};

use crate::element::{ElementId, ElementKind};
use crate::error::ModelFailure;

/// 身份来源可信度（MLT-MODEL-03 §10.5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IdentityOrigin {
    /// 由外部模型自带的稳定原生标识派生——跨解析/跨修订可对齐。
    Native,
    /// 由 Modlattice 侧显式分配的语义键派生（导入时补号）。
    Assigned,
    /// 外部输入无稳定原生标识，身份不保证跨解析稳定；调用方须按不确定处理。
    Uncertain,
}

/// 单个元素的原生身份。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeElementIdentity {
    element_id: ElementId,
    model_id: ModelId,
    native_id: Option<String>,
    origin: IdentityOrigin,
}

impl NativeElementIdentity {
    /// 由原生稳定标识构造：`ElementId = from_semantic_key(model, kind, native_id)`。
    ///
    /// 原生标识为空/纯空白时**不**据此派生身份（否则同文档多个空 `id` 会塌缩到同一号），
    /// 而是回落 [`IdentityOrigin::Uncertain`] 并显式分配一个身份。
    pub fn from_native(
        model_id: ModelId,
        kind: &ElementKind,
        native_id: &str,
    ) -> DomainResult<Self> {
        if native_id.trim().is_empty() {
            let assigned = ElementId::assign();
            return Ok(Self {
                element_id: assigned,
                model_id,
                native_id: None,
                origin: IdentityOrigin::Uncertain,
            });
        }
        let element_id = ElementId::from_semantic_key(model_id, kind.as_str(), native_id)?;
        Ok(Self {
            element_id,
            model_id,
            native_id: Some(native_id.to_string()),
            origin: IdentityOrigin::Native,
        })
    }

    /// 显式分配（作者态新建，非导入）。
    pub fn assigned(model_id: ModelId) -> Self {
        Self {
            element_id: ElementId::assign(),
            model_id,
            native_id: None,
            origin: IdentityOrigin::Assigned,
        }
    }

    /// 元素身份。
    pub fn element_id(&self) -> ElementId {
        self.element_id
    }

    /// 归属模型。
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// 原生标识（不确定态为 `None`）。
    pub fn native_id(&self) -> Option<&str> {
        self.native_id.as_deref()
    }

    /// 来源可信度。
    pub fn origin(&self) -> IdentityOrigin {
        self.origin
    }
}

/// 原生标识 → 元素身份 的映射集合（一次解析产出一张，跨修订据此对齐）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IdentityMapping {
    model_id: Option<ModelId>,
    by_native_id: BTreeMap<String, ElementId>,
}

impl IdentityMapping {
    /// 空映射，钉定到某模型。
    pub fn new(model_id: ModelId) -> Self {
        Self {
            model_id: Some(model_id),
            by_native_id: BTreeMap::new(),
        }
    }

    /// 归属模型。
    pub fn model_id(&self) -> Option<ModelId> {
        self.model_id
    }

    /// 已登记条目数。
    pub fn len(&self) -> usize {
        self.by_native_id.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.by_native_id.is_empty()
    }

    /// 按原生标识查元素身份。
    pub fn resolve(&self, native_id: &str) -> Option<ElementId> {
        self.by_native_id.get(native_id).copied()
    }

    /// 登记一条原生标识→身份映射。
    ///
    /// 冲突**报错不静默覆盖**：同一 `native_id` 映射到不同 `ElementId`（IMPL-04 §5.6），
    /// 或同一 `ElementId` 被两个不同 `native_id` 抢占（身份重复会让引用无法定位唯一对象），
    /// 都拒绝。空原生标识不登记（不确定态由 [`NativeElementIdentity::origin`] 承载）。
    pub fn register(&mut self, identity: &NativeElementIdentity) -> DomainResult<()> {
        if let Some(model) = self.model_id {
            if identity.model_id() != model {
                return Err(ModelFailure::InvariantViolation.error_at(
                    "IdentityMapping",
                    format!(
                        "身份属于模型 {}，不得登记进模型 {model} 的映射",
                        identity.model_id()
                    ),
                    "$.model_id",
                ));
            }
        } else {
            self.model_id = Some(identity.model_id());
        }
        let Some(native_id) = identity.native_id() else {
            // 无稳定原生标识：不登记到映射表（否则多个不确定元素会因 native_id 同为空而互相覆盖）。
            return Ok(());
        };
        if let Some(existing) = self.by_native_id.get(native_id) {
            if *existing != identity.element_id() {
                return Err(ModelFailure::RevisionConflict.error_at(
                    "IdentityMapping",
                    format!(
                        "原生标识 `{native_id}` 已映射到身份 {existing}，不得静默改指 {}",
                        identity.element_id()
                    ),
                    "$.native_id",
                ));
            }
            // 同键同身份：幂等重复登记，放行。
            return Ok(());
        }
        self.by_native_id
            .insert(native_id.to_string(), identity.element_id());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn model() -> ModelId {
        ModelId::generate()
    }

    #[test]
    fn same_native_key_yields_same_identity_across_parses() {
        let m = model();
        let kind = ElementKind::new("entity").unwrap();
        let first = NativeElementIdentity::from_native(m, &kind, "uuid-1").unwrap();
        let second = NativeElementIdentity::from_native(m, &kind, "uuid-1").unwrap();
        assert_eq!(first.element_id(), second.element_id());
        assert_eq!(first.origin(), IdentityOrigin::Native);
    }

    #[test]
    fn empty_native_id_is_marked_uncertain_not_fabricated() {
        let m = model();
        let kind = ElementKind::new("entity").unwrap();
        let identity = NativeElementIdentity::from_native(m, &kind, "   ").unwrap();
        assert_eq!(identity.origin(), IdentityOrigin::Uncertain);
        assert_eq!(identity.native_id(), None);
    }

    #[test]
    fn conflicting_native_mapping_is_rejected_not_overwritten() {
        let m = model();
        let kind = ElementKind::new("entity").unwrap();
        let mut mapping = IdentityMapping::new(m);
        let a = NativeElementIdentity::from_native(m, &kind, "dup").unwrap();
        let b = NativeElementIdentity::assigned(m);
        mapping.register(&a).unwrap();
        // 同 native_id 想改指到别的身份 → 报错。
        let spoof = NativeElementIdentity {
            element_id: b.element_id(),
            model_id: m,
            native_id: Some("dup".to_string()),
            origin: IdentityOrigin::Native,
        };
        assert!(
            mapping.register(&spoof).is_err(),
            "IMPL-04 §5.6：不得静默覆盖"
        );
    }

    #[test]
    fn cross_model_registration_is_rejected() {
        let kind = ElementKind::new("entity").unwrap();
        let mut mapping = IdentityMapping::new(model());
        let other = NativeElementIdentity::assigned(model());
        assert!(mapping.register(&other).is_err());
        let _ = kind;
    }
}
