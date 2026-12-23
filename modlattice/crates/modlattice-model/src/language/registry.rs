//! Adapter 注册与解析（MLT-MODEL-IMPL-05 §9 / MDP4-01）。
//!
//! ## 薄解析层，不建第二套插件体系（MC-05 / 计划 §6）
//!
//! [`AdapterRegistry`] 只是一张数据驱动的目录：`BTreeMap<(LanguageId, FormatTag) → 适配器槽位>`。
//! 它**不做**适配器生命周期（on_load/on_unload 属 P1/P2）、不加载动态库、不管进程隔离——那些
//! 是 IMPL-05 §12.2 的 P2 议题。真正的注册/解析入口挂到既有 capability 链（见
//! `modlattice-runtime/src/capability/model.rs`），本类型只被它复用。
//!
//! ## 开闭原则（OCP，IMPL-05 §9.4）
//!
//! 对「新增语言」开放：注册一个新 [`LanguageAdapter`] 即接入，无需改动本注册核心或任何 `match`;
//! 对「改解析核心」关闭：resolve 逻辑与语言无关，新增语言不触碰这里。
//!
//! ## 无匹配显式报错（IMPL-05 §9.5）
//!
//! 找不到对应语言/版本/格式一律返回 [`AdapterFailure`]（`UNSUPPORTED_LANGUAGE /
//! UNSUPPORTED_VERSION / UNSUPPORTED_FORMAT`），**绝不**回退到「最接近的适配器」或空实现——
//! 静默兜底会让未知语言被当成受支持。

use std::collections::BTreeMap;

use modlattice_kernel::DomainResult;

use crate::error::ModelFailure;
use crate::language::adapter::{AdapterDescriptor, AdapterFailure, LanguageAdapter};
use crate::language::identity::{LanguageId, MetamodelVersion};

/// 格式标签（如 `xmi-2.4.2`、`bpmn-2.0`、`structurizr-dsl`）。是稳定识别键，非显示名。
///
/// 与点分小写键不同，格式标签习惯含连字符与版本号（`xmi-2.4.2`），故放宽为「ASCII
/// 字母/数字/`.`/`-`/`_`，以字母开头，≤64，非空」。空格、控制字符、非法符号一律拒绝。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FormatTag(String);

impl FormatTag {
    /// 长度上限。
    pub const MAX_LEN: usize = 64;

    /// 受控构造。
    pub fn new(text: &str) -> DomainResult<Self> {
        let bytes = text.as_bytes();
        let invalid = |reason: &str| {
            ModelFailure::InvalidIdentity.error_at("FormatTag", reason, "$.format_tag")
        };
        if bytes.is_empty() {
            return Err(invalid("格式标签不得为空"));
        }
        if bytes.len() > Self::MAX_LEN {
            return Err(invalid(&format!(
                "格式标签长度 {} 超过上限 {}",
                bytes.len(),
                Self::MAX_LEN
            )));
        }
        if !bytes[0].is_ascii_alphabetic() {
            return Err(invalid("格式标签必须以 ASCII 字母开头"));
        }
        if !bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
        {
            return Err(invalid("格式标签只允许字母、数字与 . - _"));
        }
        Ok(Self(text.to_string()))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for FormatTag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// 解析命中的适配器借用视图。
pub struct ResolvedAdapter<'a> {
    adapter: &'a dyn LanguageAdapter,
    descriptor: &'a AdapterDescriptor,
}

// 手写 Debug：`dyn LanguageAdapter` 不是 Debug，用描述符语言/格式作为可辨识摘要。
impl std::fmt::Debug for ResolvedAdapter<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResolvedAdapter")
            .field("language", &self.descriptor.language_id())
            .field("formats", &self.descriptor.format_tags())
            .finish()
    }
}

impl ResolvedAdapter<'_> {
    /// 适配器实例。
    pub fn adapter(&self) -> &dyn LanguageAdapter {
        self.adapter
    }

    /// 适配器描述符。
    pub fn descriptor(&self) -> &AdapterDescriptor {
        self.descriptor
    }
}

/// 内部登记项：一个适配器实例 + 它在目录里占据的槽位序号。
struct Registered {
    /// `Send + Sync` 是为了让注册表能被装配层的 Capability Handler（`CapabilityHandler: Send +
    /// Sync`）以 `Arc` 共享；三语言 Adapter 均为无状态单元结构体，不因此引入锁或异步
    /// （ADR-016 全同步）。
    adapter: Box<dyn LanguageAdapter + Send + Sync>,
}

/// 语言 Adapter 注册表（数据驱动、无生命周期框架）。
#[derive(Default)]
pub struct AdapterRegistry {
    adapters: Vec<Registered>,
    /// 组合键 → 适配器槽位序号。用 BTreeMap 保证 `descriptors()` 输出确定（键升序）。
    index: BTreeMap<(LanguageId, FormatTag), usize>,
}

impl std::fmt::Debug for AdapterRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdapterRegistry")
            .field("slots", &self.index.len())
            .field("adapters", &self.adapters.len())
            .finish()
    }
}

impl AdapterRegistry {
    /// 空注册表。
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册适配器。为描述符声明的每个格式标签建一个槽位。
    ///
    /// 冲突**不静默覆盖**（同 `ModelTypeRegistry`）：同一 `(语言, 格式)` 已被占用即拒绝——
    /// 否则新增语言时误用已存在键会让既有解析无声换实现。
    pub fn register(
        &mut self,
        adapter: Box<dyn LanguageAdapter + Send + Sync>,
    ) -> DomainResult<()> {
        let descriptor = adapter.descriptor();
        let language = descriptor.language_id().clone();
        let mut claimed = Vec::new();
        for tag in descriptor.format_tags() {
            let format = FormatTag::new(tag)?;
            let key = (language.clone(), format);
            if self.index.contains_key(&key) {
                return Err(ModelFailure::InvalidState.error(
                    "AdapterRegistry",
                    format!("语言 `{language}` 的格式 `{tag}` 已由既有适配器占据，不得静默覆盖"),
                ));
            }
            claimed.push(key);
        }
        let slot = self.adapters.len();
        self.adapters.push(Registered { adapter });
        for key in claimed {
            self.index.insert(key, slot);
        }
        Ok(())
    }

    /// 已登记槽位数。
    pub fn len(&self) -> usize {
        self.index.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    /// 列出全部适配器描述符（槽位键升序，输出确定）。
    pub fn descriptors(&self) -> Vec<&AdapterDescriptor> {
        // 按槽位序号去重（一个适配器占多槽），保持稳定顺序。
        let mut seen = Vec::new();
        let mut out = Vec::new();
        for slot in self.index.values() {
            if !seen.contains(slot) {
                seen.push(*slot);
                out.push(self.adapters[*slot].adapter.descriptor());
            }
        }
        out
    }

    /// 解析核心：`(语言, 格式)` → 适配器。无匹配按语义分档报错（IMPL-05 §9.5）。
    pub fn resolve(
        &self,
        language: &LanguageId,
        format: &FormatTag,
    ) -> Result<ResolvedAdapter<'_>, AdapterFailure> {
        if let Some(slot) = self.index.get(&(language.clone(), format.clone())) {
            let registered = &self.adapters[*slot];
            return Ok(ResolvedAdapter {
                adapter: registered.adapter.as_ref(),
                descriptor: registered.adapter.descriptor(),
            });
        }
        // 语言在不在目录里？区分「语言不认识」与「语言认识但该格式不认识」。
        let language_known = self
            .index
            .keys()
            .any(|(registered, _tag)| registered == language);
        if language_known {
            Err(AdapterFailure::UnsupportedFormat)
        } else {
            Err(AdapterFailure::UnsupportedLanguage)
        }
    }

    /// 带版本核验的解析：命中语言/格式后，再比对钉定的元模型版本。
    ///
    /// 版本不匹配 → `UNSUPPORTED_VERSION`（IMPL-05 §9.5），不把「同语言不同元模型版本」
    /// 当成可用适配——版本漂移会悄悄改变解析语义，破坏身份稳定性。
    pub fn resolve_versioned(
        &self,
        language: &LanguageId,
        format: &FormatTag,
        requested_version: &MetamodelVersion,
    ) -> Result<ResolvedAdapter<'_>, AdapterFailure> {
        let resolved = self.resolve(language, format)?;
        if resolved.descriptor().metamodel().version() != requested_version {
            return Err(AdapterFailure::UnsupportedVersion);
        }
        Ok(resolved)
    }
}

/// 只读解析视图：把 [`AdapterRegistry`] 的查询能力单列，供 capability 入口在不持有可变注册表的
/// 场景下解析适配器（含按输入字节嗅探的 `resolve_for_input`）。
pub struct AdapterResolver<'a> {
    registry: &'a AdapterRegistry,
}

impl<'a> AdapterResolver<'a> {
    /// 借用一张注册表构造解析器。
    pub fn new(registry: &'a AdapterRegistry) -> Self {
        Self { registry }
    }

    /// 显式 `(语言, 格式)` 解析。
    pub fn resolve(
        &self,
        language: &LanguageId,
        format: &FormatTag,
    ) -> Result<ResolvedAdapter<'a>, AdapterFailure> {
        self.registry.resolve(language, format)
    }

    /// 带版本核验的解析：版本漂移按 `UNSUPPORTED_VERSION` 拒绝（同注册表语义）。
    pub fn resolve_versioned(
        &self,
        language: &LanguageId,
        format: &FormatTag,
        requested_version: &MetamodelVersion,
    ) -> Result<ResolvedAdapter<'a>, AdapterFailure> {
        self.registry
            .resolve_versioned(language, format, requested_version)
    }

    /// 按输入字节嗅探可用适配器（`detect` 命中的第一个）。无命中 → `UNSUPPORTED_LANGUAGE`。
    pub fn resolve_for_input(&self, bytes: &[u8]) -> Result<ResolvedAdapter<'a>, AdapterFailure> {
        self.registry
            .first_matching(bytes)
            .ok_or(AdapterFailure::UnsupportedLanguage)
    }
}

impl AdapterRegistry {
    /// 按 `detect` 找到第一个能处理该字节的适配器（内部供解析器使用）。
    fn first_matching(&self, bytes: &[u8]) -> Option<ResolvedAdapter<'_>> {
        for registered in &self.adapters {
            if registered.adapter.detect(bytes) {
                return Some(ResolvedAdapter {
                    adapter: registered.adapter.as_ref(),
                    descriptor: registered.adapter.descriptor(),
                });
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::content::MediaType;
    use crate::element::ModelDocument;
    use crate::language::adapter::{AdapterContext, ParseOutcome};
    use crate::language::diagnostics::DiagnosticSet;
    use crate::language::fidelity::FidelityReport;
    use crate::language::identity::{MetamodelId, MetamodelReference};
    use modlattice_kernel::ModelId;

    struct StubAdapter {
        descriptor: AdapterDescriptor,
    }

    impl StubAdapter {
        fn new(language: &str, formats: &[&str]) -> Self {
            let descriptor = AdapterDescriptor::new(
                LanguageId::new(language).unwrap(),
                MetamodelReference::new(
                    MetamodelId::new(language).unwrap(),
                    MetamodelVersion::new("1.0").unwrap(),
                ),
                formats.iter().map(|tag| tag.to_string()).collect(),
                vec!["application/xml".to_string()],
            );
            Self { descriptor }
        }
    }

    impl LanguageAdapter for StubAdapter {
        fn descriptor(&self) -> &AdapterDescriptor {
            &self.descriptor
        }
        fn detect(&self, bytes: &[u8]) -> bool {
            bytes.starts_with(b"<uml")
        }
        fn parse(
            &self,
            context: &AdapterContext,
            bytes: &[u8],
        ) -> Result<ParseOutcome, crate::language::adapter::AdapterError> {
            let media = MediaType::new("application/xml").unwrap();
            Ok(ParseOutcome::new(
                ModelDocument::new(context.model_id()),
                crate::element::IdentityMapping::new(context.model_id()),
                DiagnosticSet::new(),
                FidelityReport::exact(),
                crate::content::NativeContentReference::of_bytes(media, bytes),
            ))
        }
    }

    fn registry_with_uml() -> AdapterRegistry {
        let mut registry = AdapterRegistry::new();
        registry
            .register(Box::new(StubAdapter::new("uml", &["xmi-2.4.2"])))
            .unwrap();
        registry
    }

    #[test]
    fn unregistered_language_reports_unsupported_language() {
        let registry = registry_with_uml();
        let error = registry
            .resolve(
                &LanguageId::new("bpmn").unwrap(),
                &FormatTag::new("bpmn-2.0").unwrap(),
            )
            .unwrap_err();
        assert_eq!(error, AdapterFailure::UnsupportedLanguage);
    }

    #[test]
    fn known_language_unknown_format_reports_unsupported_format() {
        let registry = registry_with_uml();
        let error = registry
            .resolve(
                &LanguageId::new("uml").unwrap(),
                &FormatTag::new("svg").unwrap(),
            )
            .unwrap_err();
        assert_eq!(error, AdapterFailure::UnsupportedFormat);
    }

    #[test]
    fn version_mismatch_reports_unsupported_version() {
        let registry = registry_with_uml();
        let error = registry
            .resolve_versioned(
                &LanguageId::new("uml").unwrap(),
                &FormatTag::new("xmi-2.4.2").unwrap(),
                &MetamodelVersion::new("9.9").unwrap(),
            )
            .unwrap_err();
        assert_eq!(error, AdapterFailure::UnsupportedVersion);
    }

    #[test]
    fn duplicate_language_format_is_rejected_not_overwritten() {
        let mut registry = registry_with_uml();
        let error = registry
            .register(Box::new(StubAdapter::new("uml", &["xmi-2.4.2"])))
            .unwrap_err();
        assert_eq!(
            error.code,
            modlattice_kernel::error::code::INVALID_STATE,
            "同键重复注册不得静默覆盖"
        );
    }

    #[test]
    fn format_tag_rejects_illicit_characters() {
        assert!(FormatTag::new("xmi-2.4.2").is_ok());
        for bad in ["", "-lead", "with space", "带中文"] {
            assert!(FormatTag::new(bad).is_err(), "{bad:?} 必须被拒");
        }
    }

    #[test]
    fn resolve_for_input_uses_detection() {
        let registry = registry_with_uml();
        let resolver = AdapterResolver::new(&registry);
        let hit = resolver.resolve_for_input(b"<uml ...>").unwrap();
        assert_eq!(
            hit.descriptor().language_id(),
            &LanguageId::new("uml").unwrap()
        );
        let miss = resolver.resolve_for_input(b"not uml at all").unwrap_err();
        assert_eq!(miss, AdapterFailure::UnsupportedLanguage);
    }

    #[test]
    fn registering_uses_model_id_scope_for_stub_parse() {
        // 冒烟：StubAdapter 的 parse 能产出带原生引用的结果，验证契约形状可用。
        let registry = registry_with_uml();
        let resolved = registry
            .resolve(
                &LanguageId::new("uml").unwrap(),
                &FormatTag::new("xmi-2.4.2").unwrap(),
            )
            .unwrap();
        let context = AdapterContext::new(ModelId::generate(), "application/xml");
        let outcome = resolved.adapter().parse(&context, b"<uml/>").unwrap();
        assert_eq!(outcome.native().byte_len(), 6);
        assert!(outcome.diagnostics().is_empty());
    }
}
