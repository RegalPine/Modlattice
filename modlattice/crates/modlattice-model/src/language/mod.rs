//! 多建模语言接入层（MLT-MODEL-02 / MLT-MODEL-IMPL-05 / MDP3-04、MDP4-*）。
//!
//! 本模块承载「外部建模语言（UML / BPMN / C4）如何进入 Modlattice 统一模型表示」的契约与
//! 实现：语言与元模型身份（[`identity`]）、元模型注册（[`metamodel`]）、语言 Adapter 契约与
//! 注册解析（[`adapter`] / [`registry`]）、解析保真与诊断治理（[`diagnostics`] / [`fidelity`]）、
//! Round-trip（[`roundtrip`]）以及三语言子模块（[`uml`] / [`bpmn`] / [`c4`]）。
//!
//! ## 落点与零第二套（计划 §Summary / D4 / MC-05）
//!
//! 依权威判定 MDP1-evidence §2/§3，全部落在 `modlattice-model::language` 及其子模块——
//! **零新建 crate、零改 `CRATES`/`deps-check` 分组/Cargo.toml members**。Adapter 注册借道既有
//! capability 入口链（`modlattice-runtime::capability::model`），`AdapterRegistry` 仅薄解析层；
//! 元模型复用 `ModelTypeRegistry` 语义，不另建第二套注册表。
//!
//! ## 首期范围（P0，IMPL-05 §15 / 计划 §7 不做清单）
//!
//! 首期只做 LanguageAdapter 契约、注册解析、三语言解析投影、诊断、契约测试。Serializer 全量、
//! Adapter 生命周期、进程隔离 / WASM / 插件市场（P1/P2）**不做**。
//!
//! ## 三条硬闸（违反即判红）
//!
//! 1. **身份稳定性**（§14-1）：元素身份一律 `ElementId::from_semantic_key(model, kind, native_id)`，
//!    禁名称/路径/XML 位置/行号/下标作永久身份（见 [`crate::NativeElementIdentity`]）。
//! 2. **零静默丢弃**（§14-2）：未知元素逐条进 [`diagnostics::DiagnosticCode::UnknownElement`]
//!    诊断且带来源，不得丢弃。
//! 3. **全同步 + 单一摘要口径**（ADR-016 / ADR-017）：trait/解析器同步，禁 `tokio`/`futures`；
//!    摘要统一走 `modlattice_kernel::canonical` + `ContentDigest`。

pub mod adapter;
pub mod bpmn;
pub mod c4;
pub mod diagnostics;
pub mod fidelity;
pub mod identity;
pub mod metamodel;
pub mod registry;
pub mod roundtrip;
pub mod uml;

pub use adapter::{
    AdapterContext, AdapterDescriptor, AdapterError, AdapterFailure, LanguageAdapter, ParseOutcome,
};
pub use bpmn::BpmnAdapter;
pub use c4::C4Adapter;
pub use diagnostics::{
    AdapterDiagnostic, DiagnosticCode, DiagnosticSet, DiagnosticSeverity, ParseCompleteness,
    SourceLocation,
};
pub use fidelity::{Fidelity, FidelityReport, SemanticLoss};
pub use identity::{
    LanguageId, MetamodelId, MetamodelReference, MetamodelVersion, NativeTypeReference,
};
pub use metamodel::{MetamodelDefinition, MetamodelRegistry};
pub use registry::{AdapterRegistry, AdapterResolver, FormatTag, ResolvedAdapter};
pub use roundtrip::{RoundTripDiff, RoundTripKind, compare_documents, native_preservation_holds};
pub use uml::UmlAdapter;

use crate::element::{ElementKind, RelationshipKind};

/// 未知构造的统一回落元素 kind（原生标签与标识仍逐条进诊断，不因回落而丢信息）。
pub(crate) const FALLBACK_ELEMENT_KIND: &str = "unknown.element";

/// 内部字面量 → [`ElementKind`]（三语言解析器的回落入口）。
///
/// 这里的 `expect` 只对**源码常量** [`FALLBACK_ELEMENT_KIND`] 生效：进本函数的 `text` 均来自
/// 解析器的常量表（`uml.*` / `bpmn.*` / `c4.*`）而非外部输入，且回落值合法性由单测
/// `every_internal_kind_literal_is_valid` 兜底——因此这是可证伪的字面量自检，不是运行期
/// panic 路径（与 `modlattice-runtime::capability` 装配期 `expect` 同纪律）。
#[allow(clippy::expect_used)]
pub(crate) fn internal_element_kind(text: &str) -> ElementKind {
    ElementKind::new(text).unwrap_or_else(|_| {
        ElementKind::new(FALLBACK_ELEMENT_KIND).expect("内置回落 kind 必须合法")
    })
}

/// 内部字面量 → [`RelationshipKind`]（关系类型同样来自解析器常量表，非外部输入）。
#[allow(clippy::expect_used)]
pub(crate) fn internal_relationship_kind(text: &str) -> RelationshipKind {
    RelationshipKind::new(text).expect("内置关系 kind 字面量必须合法")
}
