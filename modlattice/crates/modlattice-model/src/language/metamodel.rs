//! 元模型注册表（MDP3-04 / MLT-MODEL-02 §4）。
//!
//! ## 组合复用，不建第二套注册表（MC-05）
//!
//! 计划 §MDP3-04 明令元模型注册「组合复用 `model_type/registry.rs::ModelTypeRegistry` 语义」
//! ——点分稳定键、冲突不覆盖、未登记报错——**不新建第二套注册表**。本类型因此只做一件事：
//! 把 [`MetamodelReference`] 登记到一张以「语言根 + 元模型键 + 版本」为组合键的薄表，其
//! 冲突/未登记的错误配对**完全沿用** `ModelTypeRegistry` 已确立的 (L1, L2)：
//!
//! - 同键重复登记 → [`ModelFailure::InvalidState`]（`Conflict / INVALID_STATE`），不静默覆盖；
//! - 解析未登记引用 → [`ModelFailure::IncompatibleAsset`]（`Compatibility / INCOMPATIBLE_ASSET`）。
//!
//! 它不承载生命周期、不做持久化、不定义 Schema 绑定——那些属 `MLT-IMPL-05`/ADR-018 与后续
//! 阶段。首期（P0）只需让 Adapter 能核验「一个元模型引用是否已被系统登记、其版本能否被
//! `ModelContent` 引用」。

use std::collections::BTreeMap;

use modlattice_kernel::DomainResult;

use crate::error::ModelFailure;
use crate::language::identity::{LanguageId, MetamodelReference};

/// 组合键：`(元模型键, 版本)` 拼成的稳定串。用 `BTreeMap` 而非 `HashMap`，让 `list_all`
/// 的输出与登记顺序无关（确定性口径，同 `ModelTypeRegistry::list_all`）。分隔符取 `\u{1}`
/// 防止键文本拼接歧义。语言根不进键：元模型键本身已隐含语言命名空间（`uml.xmi` 之于 `uml`），
/// 若把语言根也编进键，同一元模型经不同语言别名登记会产生重复条目。
fn composite_key(reference: &MetamodelReference) -> String {
    format!("{}\u{1}{}", reference.metamodel_id(), reference.version())
}

/// 已登记的元模型条目：引用 + 归属语言 + 显示名。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetamodelDefinition {
    language_id: LanguageId,
    reference: MetamodelReference,
    display_name: String,
}

impl MetamodelDefinition {
    /// 构造登记条目。`display_name` 是人类可读文案，可随文案变化，不参与键与摘要。
    pub fn new(
        language_id: LanguageId,
        reference: MetamodelReference,
        display_name: impl Into<String>,
    ) -> Self {
        Self {
            language_id,
            reference,
            display_name: display_name.into(),
        }
    }

    /// 归属语言。
    pub fn language_id(&self) -> &LanguageId {
        &self.language_id
    }

    /// 元模型引用（标识 + 版本）。
    pub fn reference(&self) -> &MetamodelReference {
        &self.reference
    }

    /// 显示名。
    pub fn display_name(&self) -> &str {
        &self.display_name
    }
}

/// 元模型注册表：语言 Adapter 解析前核验外部模型引用的元模型是否受支持。
#[derive(Debug, Clone, Default)]
pub struct MetamodelRegistry {
    entries: BTreeMap<String, MetamodelDefinition>,
}

impl MetamodelRegistry {
    /// 空注册表。
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记元模型。同 `(元模型键, 版本)` 重复登记视为冲突而**非覆盖**——静默覆盖会让已入库
    /// 模型引用的元模型语义在重启后漂移，与 `ModelTypeRegistry::register` 同一纪律。
    pub fn register(&mut self, definition: MetamodelDefinition) -> DomainResult<()> {
        let key = composite_key(definition.reference());
        if let Some(existing) = self.entries.get(&key) {
            return Err(ModelFailure::InvalidState.error(
                "MetamodelRegistry",
                format!(
                    "元模型 `{}` 版本 `{}` 已登记（显示名 {:?}），不得静默覆盖",
                    existing.reference().metamodel_id(),
                    existing.reference().version(),
                    existing.display_name()
                ),
            ));
        }
        self.entries.insert(key, definition);
        Ok(())
    }

    /// 解析引用；未登记返回 `Compatibility / INCOMPATIBLE_ASSET`（不静默放行未知元模型）。
    pub fn resolve(&self, reference: &MetamodelReference) -> DomainResult<&MetamodelDefinition> {
        self.entries.get(&composite_key(reference)).ok_or_else(|| {
            ModelFailure::IncompatibleAsset.error(
                "MetamodelRegistry",
                format!(
                    "元模型 `{}` 版本 `{}` 未登记，无法确定其语义",
                    reference.metamodel_id(),
                    reference.version()
                ),
            )
        })
    }

    /// 该引用是否已登记。
    pub fn contains(&self, reference: &MetamodelReference) -> bool {
        self.entries.contains_key(&composite_key(reference))
    }

    /// 列出某语言下已登记的全部元模型引用（键升序，输出确定）。
    pub fn list_by_language(&self, language_id: &LanguageId) -> Vec<&MetamodelDefinition> {
        let mut matched: Vec<&MetamodelDefinition> = self
            .entries
            .values()
            .filter(|entry| entry.language_id() == language_id)
            .collect();
        matched.sort_by(|left, right| {
            (
                left.reference().metamodel_id().as_str(),
                left.reference().version().as_str(),
            )
                .cmp(&(
                    right.reference().metamodel_id().as_str(),
                    right.reference().version().as_str(),
                ))
        });
        matched
    }

    /// 列出全部登记条目（组合键升序）。
    pub fn list_all(&self) -> Vec<&MetamodelDefinition> {
        self.entries.values().collect()
    }

    /// 已登记条目数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::language::identity::{LanguageId, MetamodelId, MetamodelVersion};
    use modlattice_kernel::error::code;

    fn reference(mm: &str, ver: &str) -> MetamodelReference {
        MetamodelReference::new(
            MetamodelId::new(mm).unwrap(),
            MetamodelVersion::new(ver).unwrap(),
        )
    }

    fn definition(lang: &str, mm: &str, ver: &str) -> MetamodelDefinition {
        MetamodelDefinition::new(
            LanguageId::new(lang).unwrap(),
            reference(mm, ver),
            mm.to_string(),
        )
    }

    #[test]
    fn same_key_reregistration_is_conflict_not_silent_overwrite() {
        let mut registry = MetamodelRegistry::new();
        registry
            .register(definition("uml", "uml.xmi", "2.5.1"))
            .unwrap();
        let error = registry
            .register(definition("uml", "uml.xmi", "2.5.1"))
            .unwrap_err();
        assert_eq!(error.code, code::INVALID_STATE);
        // 被拒登记不得改变既有映射。
        assert_eq!(registry.len(), 1);
        assert_eq!(
            registry
                .resolve(&reference("uml.xmi", "2.5.1"))
                .unwrap()
                .language_id(),
            &LanguageId::new("uml").unwrap()
        );
    }

    #[test]
    fn different_version_is_a_distinct_entry() {
        let mut registry = MetamodelRegistry::new();
        registry
            .register(definition("uml", "uml.xmi", "2.5.1"))
            .unwrap();
        registry
            .register(definition("uml", "uml.xmi", "2.6.0"))
            .unwrap();
        assert_eq!(registry.len(), 2);
    }

    #[test]
    fn unregistered_reference_is_incompatible_asset_not_defaulted() {
        let registry = MetamodelRegistry::new();
        let error = registry
            .resolve(&reference("uml.xmi", "2.5.1"))
            .unwrap_err();
        assert_eq!(error.code, code::INCOMPATIBLE_ASSET);
    }

    #[test]
    fn listing_is_order_independent() {
        let mut registry = MetamodelRegistry::new();
        for (mm, ver) in [("bpmn.model", "2.0.2"), ("c4.structurizr", "1.0")] {
            registry
                .register(definition(mm.split('.').next().unwrap(), mm, ver))
                .unwrap();
        }
        let listed: Vec<String> = registry
            .list_all()
            .into_iter()
            .map(|entry| entry.reference().metamodel_id().to_string())
            .collect();
        assert_eq!(
            listed,
            vec!["bpmn.model".to_string(), "c4.structurizr".to_string()]
        );
    }
}
