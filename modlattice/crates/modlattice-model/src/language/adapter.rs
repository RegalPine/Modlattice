//! 语言 Adapter 契约（MLT-MODEL-IMPL-05 §4、§9 / MLT-MODEL-03 §4.1 / MDP4-01）。
//!
//! ## P0 必需子集（IMPL-05 §15 / 计划 §7 不做清单）
//!
//! [`LanguageAdapter`] 只声明首期必需的能力：[`LanguageAdapter::descriptor`]（自述支持的
//! 语言/元模型/格式）、[`LanguageAdapter::detect`]（按字节嗅探是否本 Adapter 的料）、
//! [`LanguageAdapter::parse`]（解析 + 身份抽取 + 逐条诊断 + 原生保留 + 统一表示投影，一次完成）。
//! Serializer 全量、Adapter 生命周期钩子（on_load/on_unload）属 P1/P2，**不在首期**——故 trait
//! 里不出现 `serialize`/`lifecycle`，避免为空实现铺路。
//!
//! ## 全同步（ADR-016 / MC-16）
//!
//! trait 方法一律同步、接收 `&[u8]`，**不出现** `async`/`Future`/`tokio`/`futures`。deps-check
//! 对 `modlattice-model` 明令禁 async（见 `scripts/deps-check.py`），本契约天然合规。
//!
//! ## 三条硬闸在返回类型上的体现
//!
//! [`ParseOutcome`] 同时携带：统一表示 [`ModelDocument`]、身份映射 [`IdentityMapping`]（§14-1）、
//! 诊断集合 [`DiagnosticSet`]（§14-2 零静默丢弃）、保真报告 [`FidelityReport`]、原生引用
//! [`NativeContentReference`]（IMPL-03 双表示）。任一闸失守都会在对应字段留下可核对的痕迹。

use modlattice_kernel::{DomainError, DomainResult, ModelId};

use crate::content::NativeContentReference;
use crate::element::{IdentityMapping, ModelDocument};
use crate::error::ModelFailure;
use crate::language::diagnostics::DiagnosticSet;
use crate::language::fidelity::FidelityReport;
use crate::language::identity::{LanguageId, MetamodelReference};

/// 无匹配/不支持类失败的稳定码（IMPL-05 §9.5）。这些是 Adapter 层的**结果标签**，
/// 落到对外契约时映射回 kernel 已登记码（见 [`AdapterError::into_domain_error`]），不新增码表。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdapterFailure {
    /// 语言未注册（`UNSUPPORTED_LANGUAGE`）。
    UnsupportedLanguage,
    /// 版本不受支持（`UNSUPPORTED_VERSION`）。
    UnsupportedVersion,
    /// 格式不受支持（`UNSUPPORTED_FORMAT`）。
    UnsupportedFormat,
    /// 能力不可用（`CAPABILITY_NOT_AVAILABLE`）。
    CapabilityNotAvailable,
}

impl AdapterFailure {
    /// 稳定文本标签。
    pub fn as_str(self) -> &'static str {
        match self {
            AdapterFailure::UnsupportedLanguage => "UNSUPPORTED_LANGUAGE",
            AdapterFailure::UnsupportedVersion => "UNSUPPORTED_VERSION",
            AdapterFailure::UnsupportedFormat => "UNSUPPORTED_FORMAT",
            AdapterFailure::CapabilityNotAvailable => "CAPABILITY_NOT_AVAILABLE",
        }
    }

    /// 映射到 kernel 已登记的 (L1, L2)：兼容类失败走 `IncompatibleAsset`（`Compatibility /
    /// INCOMPATIBLE_ASSET`），能力缺失走 `Unsupported`（`Validation / VALIDATION_FAILED`）。
    /// 不自立错误码（MC-05 / 门禁词表红线）。
    pub fn to_domain_error(self, detail: impl Into<String>) -> DomainError {
        let detail = detail.into();
        match self {
            AdapterFailure::UnsupportedLanguage
            | AdapterFailure::UnsupportedVersion
            | AdapterFailure::UnsupportedFormat => {
                ModelFailure::IncompatibleAsset.error("LanguageAdapter", detail)
            }
            AdapterFailure::CapabilityNotAvailable => {
                ModelFailure::Unsupported.error("LanguageAdapter", detail)
            }
        }
    }
}

/// Adapter 层错误：要么是不支持类结果标签，要么是解析中的领域错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterError {
    /// 语言/版本/格式/能力不匹配。
    Failure(AdapterFailure, String),
    /// 解析/投影过程中的领域错误（复用 kernel `DomainError`，不另立类型）。
    Domain(DomainError),
}

impl AdapterError {
    /// 由不支持标签构造。
    pub fn failure(failure: AdapterFailure, detail: impl Into<String>) -> Self {
        Self::Failure(failure, detail.into())
    }

    /// 收敛为对外 `DomainError`（错误码全部来自 kernel 词表）。
    pub fn into_domain_error(self) -> DomainError {
        match self {
            AdapterError::Failure(failure, detail) => failure.to_domain_error(detail),
            AdapterError::Domain(error) => error,
        }
    }
}

impl From<DomainError> for AdapterError {
    fn from(error: DomainError) -> Self {
        AdapterError::Domain(error)
    }
}

/// Adapter 自述描述符（IMPL-05 §3.2）。是注册/解析的数据，不含行为。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterDescriptor {
    language_id: LanguageId,
    metamodel: MetamodelReference,
    /// 本 Adapter 能处理的格式标签（如 `xmi-2.4.2`、`bpmn-2.0`、`structurizr-dsl`）。
    format_tags: Vec<String>,
    /// 能处理的媒体类型（嗅探与对外声明用）。
    media_types: Vec<String>,
}

impl AdapterDescriptor {
    /// 构造描述符。
    pub fn new(
        language_id: LanguageId,
        metamodel: MetamodelReference,
        format_tags: Vec<String>,
        media_types: Vec<String>,
    ) -> Self {
        Self {
            language_id,
            metamodel,
            format_tags,
            media_types,
        }
    }

    /// 语言标识。
    pub fn language_id(&self) -> &LanguageId {
        &self.language_id
    }

    /// 元模型引用（含钉定版本）。
    pub fn metamodel(&self) -> &MetamodelReference {
        &self.metamodel
    }

    /// 支持的格式标签。
    pub fn format_tags(&self) -> &[String] {
        &self.format_tags
    }

    /// 支持的媒体类型。
    pub fn media_types(&self) -> &[String] {
        &self.media_types
    }

    /// 是否声明支持某格式标签。
    pub fn supports_format(&self, tag: &str) -> bool {
        self.format_tags.iter().any(|item| item == tag)
    }
}

/// 解析上下文（IMPL-05 §4.3）：投影目标模型 + 输入媒体类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterContext {
    model_id: ModelId,
    media_type: String,
}

impl AdapterContext {
    /// 构造上下文。
    pub fn new(model_id: ModelId, media_type: impl Into<String>) -> Self {
        Self {
            model_id,
            media_type: media_type.into(),
        }
    }

    /// 投影目标模型身份（元素身份以此为作用域派生）。
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// 输入媒体类型。
    pub fn media_type(&self) -> &str {
        &self.media_type
    }
}

/// 一次解析的完整产出（三硬闸的载体）。
#[derive(Debug, Clone, PartialEq)]
pub struct ParseOutcome {
    document: ModelDocument,
    identity: IdentityMapping,
    diagnostics: DiagnosticSet,
    fidelity: FidelityReport,
    native: NativeContentReference,
}

impl ParseOutcome {
    /// 组装产出。
    pub fn new(
        document: ModelDocument,
        identity: IdentityMapping,
        diagnostics: DiagnosticSet,
        fidelity: FidelityReport,
        native: NativeContentReference,
    ) -> Self {
        Self {
            document,
            identity,
            diagnostics,
            fidelity,
            native,
        }
    }

    /// 统一表示文档。
    pub fn document(&self) -> &ModelDocument {
        &self.document
    }

    /// 原生标识→身份映射。
    pub fn identity(&self) -> &IdentityMapping {
        &self.identity
    }

    /// 诊断集合。
    pub fn diagnostics(&self) -> &DiagnosticSet {
        &self.diagnostics
    }

    /// 保真报告。
    pub fn fidelity(&self) -> &FidelityReport {
        &self.fidelity
    }

    /// 原生内容引用。
    pub fn native(&self) -> &NativeContentReference {
        &self.native
    }

    /// 可变借用统一表示（供 round-trip 与后续编辑）。
    pub fn document_mut(&mut self) -> &mut ModelDocument {
        &mut self.document
    }
}

/// 语言 Adapter 契约：把某外部建模语言的字节解析并投影进 Modlattice 统一表示。
///
/// P0 只需实现三法（见模块头）。实现者必须保证：身份走语义键、未知逐条诊断、摘要走唯一口径。
pub trait LanguageAdapter {
    /// 自述描述符。
    fn descriptor(&self) -> &AdapterDescriptor;

    /// 按字节嗅探本 Adapter 是否能处理该输入（不保证成功，只做快速筛选）。
    fn detect(&self, bytes: &[u8]) -> bool;

    /// 解析 + 投影（一次完成身份抽取、逐条诊断、原生保留、统一表示构造）。
    fn parse(&self, context: &AdapterContext, bytes: &[u8]) -> Result<ParseOutcome, AdapterError>;

    /// 便捷入口：解析并把统一表示文档摘要（走唯一 canonical 口径）算出。
    fn project_digest(&self, context: &AdapterContext, bytes: &[u8]) -> DomainResult<String> {
        let outcome = self
            .parse(context, bytes)
            .map_err(|error| error.into_domain_error())?;
        Ok(outcome.document().digest()?.to_hex())
    }
}
