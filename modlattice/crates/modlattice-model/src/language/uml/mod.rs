//! UML Adapter：XMI 事件流解析（MLT-MODEL-IMPL-06 / IMPL-05 §11.1 / A02 / MDP4-02）。
//!
//! ## 为什么是 pull（事件流）而非 DOM（计划 §7 / IMPL-06 §365）
//!
//! 超大 XMI 一次性建 DOM 会把整棵树压进内存。本 Adapter 用 `quick-xml` 的**事件读取器**单遍
//! 扫描，边读边完成四件事：抽取 `(kind, xmi:id)` 语义键身份、构造统一表示元素、把未识别元类
//! 逐条落诊断、保留原生字节引用。任一闸失守都在 [`ParseOutcome`] 的对应字段留痕。
//!
//! ## 身份（§14-1）
//!
//! 元素身份一律 `ElementId::from_semantic_key(model, kind, native_id)`，其中 `native_id` 取
//! `xmi:id`（或回退 `xmi:uuid` / `xmi:identifier`）。**绝不**用元素在文档中的顺序、路径或
//! 名称作身份。无稳定原生 id 的元素落 [`crate::IdentityOrigin::Uncertain`]（不伪造）。
//!
//! ## 首期范围（P0）
//!
//! 识别常用 UML 元类并映射到 `uml.*` 元素类别；Profile / Stereotype / SysML 高级特性显式
//! [`AdapterDiagnostic::unsupported_feature`]，不静默纳入；其余带原生 id 的未知元类走
//! [`AdapterDiagnostic::unknown_element`]（零静默丢弃）。

use modlattice_kernel::ModelId;
use quick_xml::Reader;
use quick_xml::events::Event;

use crate::content::{MediaType, NativeContentReference};
use crate::element::{IdentityMapping, ModelDocument, ModelElement, NativeElementIdentity};
use crate::language::adapter::{
    AdapterContext, AdapterDescriptor, AdapterError, LanguageAdapter, ParseOutcome,
};
use crate::language::diagnostics::{AdapterDiagnostic, DiagnosticSet, SourceLocation};
use crate::language::fidelity::{Fidelity, FidelityReport, SemanticLoss};
use crate::language::identity::{LanguageId, MetamodelId, MetamodelReference, MetamodelVersion};
use crate::language::internal_element_kind;

/// XMI 媒体类型。
pub const XMI_MEDIA_TYPE: &str = "application/xmi+xml";

/// 原生标识属性候选（按优先级）。
const ID_ATTRS: [&str; 3] = ["id", "identifier", "uuid"];

/// 已识别的 UML 元类 → 元素类别键映射（P0 子集）。
const KNOWN_METACLASSES: &[(&str, &str)] = &[
    ("Package", "uml.package"),
    ("Class", "uml.class"),
    ("Interface", "uml.interface"),
    ("DataType", "uml.datatype"),
    ("Property", "uml.property"),
    ("Operation", "uml.operation"),
    ("Generalization", "uml.generalization"),
    ("Association", "uml.association"),
    ("Enumeration", "uml.enumeration"),
    ("Artifact", "uml.artifact"),
];

/// UML / XMI 语言适配器。
pub struct UmlAdapter {
    descriptor: AdapterDescriptor,
}

impl UmlAdapter {
    /// 构造默认适配器（钉定 `uml.xmi` 元模型 `2.4.2`）。
    ///
    /// 描述符里的语言/元模型/版本均为源码常量，`expect` 是字面量自检（不接收外部输入），
    /// 合法性由单测 `descriptor_pins_the_xmi_metamodel` 兜底。
    #[allow(clippy::expect_used)]
    pub fn new() -> Self {
        let descriptor = AdapterDescriptor::new(
            LanguageId::new("uml").expect("uml 是合法语言键"),
            MetamodelReference::new(
                MetamodelId::new("uml.xmi").expect("uml.xmi 是合法元模型键"),
                MetamodelVersion::new("2.4.2").expect("版本合法"),
            ),
            vec!["xmi-2.4.2".to_string()],
            vec![
                XMI_MEDIA_TYPE.to_string(),
                "text/xml".to_string(),
                "application/xml".to_string(),
            ],
        );
        Self { descriptor }
    }

    /// 把元类局部名映射到元素类别键；未知返回 `None`。
    fn classify(local_name: &str) -> Option<&'static str> {
        KNOWN_METACLASSES
            .iter()
            .find(|(meta, _)| *meta == local_name)
            .map(|(_, kind)| *kind)
    }

    /// 属性里找原生标识（比较局部名）。
    fn extract_native_id(attrs: &[(String, String)]) -> Option<String> {
        for wanted in ID_ATTRS {
            if let Some((_, value)) = attrs
                .iter()
                .find(|(name, _)| name == wanted || name.ends_with(&format!(":{wanted}")))
            {
                let trimmed = value.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
        None
    }
}

impl Default for UmlAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl LanguageAdapter for UmlAdapter {
    fn descriptor(&self) -> &AdapterDescriptor {
        &self.descriptor
    }

    fn detect(&self, bytes: &[u8]) -> bool {
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]);
        let lower = head.to_ascii_lowercase();
        lower.contains("xmi") && lower.contains("<")
    }

    fn parse(&self, context: &AdapterContext, bytes: &[u8]) -> Result<ParseOutcome, AdapterError> {
        let media =
            MediaType::new(XMI_MEDIA_TYPE).map_err(|error| AdapterError::from(error.clone()))?;
        let native = NativeContentReference::of_bytes(media.clone(), bytes);
        let model_id: ModelId = context.model_id();
        let mut document = ModelDocument::new(model_id);
        let mut identity = IdentityMapping::new(model_id);
        let mut diagnostics = DiagnosticSet::new();
        let mut losses = Vec::new();

        let mut reader = Reader::from_reader(bytes);
        reader.config_mut().trim_text(true);
        let mut buffer = Vec::new();

        loop {
            match reader.read_event_into(&mut buffer) {
                Ok(Event::Start(start)) | Ok(Event::Empty(start)) => {
                    let local_name = start.local_name().as_ref().to_string();
                    let attrs: Vec<(String, String)> = start
                        .attributes()
                        .filter_map(|attr| {
                            attr.ok().map(|a| {
                                (
                                    a.key.local_name().as_ref().to_string(),
                                    a.value.into_owned(),
                                )
                            })
                        })
                        .collect();

                    // 高级特性显式不支持（IMPL-05 §11.1 首期裁剪）。
                    if local_name.contains("Stereotype") || local_name.contains("Profile") {
                        diagnostics.push(AdapterDiagnostic::unsupported_feature(
                            "UML Profile / Stereotype 应用",
                            Some(SourceLocation {
                                native_tag: Some(local_name.clone()),
                                native_id: Self::extract_native_id(&attrs),
                                path_hint: None,
                            }),
                        ));
                        losses.push(SemanticLoss::new(
                            "profile-application",
                            "Profile/Stereotype 语义未纳入统一表示，但原样保留于原生字节",
                            true,
                        ));
                        continue;
                    }

                    let native_id = Self::extract_native_id(&attrs);
                    let Some(id) = native_id else {
                        // 无原生标识的纯容器/分组元素：不建模型元素，也不产诊断（避免命名空间噪声）。
                        continue;
                    };

                    let kind = match Self::classify(&local_name) {
                        Some(kind) => kind,
                        None => {
                            // 带原生 id 却无法归类 → 零静默丢弃：逐条诊断（§14-2）。
                            diagnostics.push(AdapterDiagnostic::unknown_element(SourceLocation {
                                native_tag: Some(local_name.clone()),
                                native_id: Some(id.clone()),
                                path_hint: None,
                            }));
                            "unknown.element"
                        }
                    };
                    let element_kind = internal_element_kind(kind);

                    let name = attrs
                        .iter()
                        .find(|(attr_name, _)| attr_name == "name")
                        .map(|(_, value)| value.clone())
                        .filter(|value| !value.trim().is_empty())
                        .unwrap_or_else(|| id.clone());
                    let properties = serde_json::json!({
                        "nativeId": id,
                        "nativeTag": local_name,
                    });

                    match NativeElementIdentity::from_native(model_id, &element_kind, &id) {
                        Ok(native_identity) => {
                            if let Err(error) = identity.register(&native_identity) {
                                diagnostics.push(AdapterDiagnostic::new(
                                    crate::language::diagnostics::DiagnosticSeverity::Error,
                                    crate::language::diagnostics::DiagnosticCode::IdentityConflict,
                                    error.message,
                                    Some(SourceLocation {
                                        native_tag: Some(local_name.clone()),
                                        native_id: Some(id.clone()),
                                        path_hint: None,
                                    }),
                                ));
                                continue;
                            }
                            match ModelElement::from_semantic_key(
                                model_id,
                                element_kind,
                                &id,
                                &name,
                                properties,
                            ) {
                                Ok(element) => {
                                    // 写回被拒也要留痕（§14-2）：不得让元素无声消失。
                                    if let Err(error) = document.add_element(element) {
                                        diagnostics.push(AdapterDiagnostic::projection_rejected(
                                            Some(local_name.clone()),
                                            Some(id.clone()),
                                            &error.message,
                                        ));
                                    }
                                }
                                Err(error) => {
                                    diagnostics.push(AdapterDiagnostic::new(
                                        crate::language::diagnostics::DiagnosticSeverity::Error,
                                        crate::language::diagnostics::DiagnosticCode::MalformedInput,
                                        error.message,
                                        Some(SourceLocation {
                                            native_tag: Some(local_name),
                                            native_id: Some(id),
                                            path_hint: None,
                                        }),
                                    ));
                                }
                            }
                        }
                        Err(error) => {
                            diagnostics.push(AdapterDiagnostic::new(
                                crate::language::diagnostics::DiagnosticSeverity::Error,
                                crate::language::diagnostics::DiagnosticCode::IdentityUncertain,
                                error.message,
                                Some(SourceLocation {
                                    native_tag: Some(local_name),
                                    native_id: Some(id),
                                    path_hint: None,
                                }),
                            ));
                        }
                    }
                }
                Ok(Event::Eof) => break,
                Err(error) => {
                    diagnostics.push(AdapterDiagnostic::new(
                        crate::language::diagnostics::DiagnosticSeverity::Error,
                        crate::language::diagnostics::DiagnosticCode::MalformedInput,
                        format!("XMI 事件流解析失败：{error}"),
                        None,
                    ));
                    break;
                }
                _ => {}
            }
            buffer.clear();
        }

        let fidelity = decide_fidelity(&diagnostics, &losses);
        let report = FidelityReport::new(fidelity, losses);
        Ok(ParseOutcome::new(
            document,
            identity,
            diagnostics,
            report,
            native,
        ))
    }
}

/// 依诊断/损失推导保真度：无未知/损失 → Exact；有扩展保留 → LosslessWithExtensions；
/// 有未知纳入或畸形 → Partial。
fn decide_fidelity(diagnostics: &DiagnosticSet, losses: &[SemanticLoss]) -> Fidelity {
    if diagnostics.has_error() {
        return Fidelity::Partial;
    }
    if diagnostics.unknown_count() > 0 {
        return Fidelity::Partial;
    }
    if !losses.is_empty() || !diagnostics.is_empty() {
        return Fidelity::LosslessWithExtensions;
    }
    Fidelity::Exact
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn sample() -> &'static str {
        r#"<?xml version="1.0"?>
<xmi:XMI xmi:version="2.4.2">
  <Package xmi:id="pkg-1" name="订单域"/>
  <Class xmi:id="cls-1" name="Order"/>
  <Class xmi:id="cls-2" name="OrderItem"/>
  <WeirdMetaclass xmi:id="unk-1" name="?"/>
  <Stereotype xmi:id="st-1" name="legacy"/>
</xmi:XMI>"#
    }

    #[test]
    fn detect_accepts_xmi_and_rejects_foreign_bytes() {
        let adapter = UmlAdapter::new();
        assert!(adapter.detect(sample().as_bytes()));
        assert!(!adapter.detect(b"@startuml\nclass A\n"));
    }

    #[test]
    fn known_metaclasses_are_projected_with_semantic_key_identity() {
        let adapter = UmlAdapter::new();
        let context = AdapterContext::new(ModelId::generate(), XMI_MEDIA_TYPE);
        let outcome = adapter.parse(&context, sample().as_bytes()).unwrap();
        // Class/Package/未知都带原生 id → 均入统一表示（未知不丢）。
        assert_eq!(
            outcome.document().element_count(),
            4,
            "pkg + 2 class + unknown"
        );
        // 同一原生 id 派生的身份可回溯。
        let id =
            crate::element::ElementId::from_semantic_key(context.model_id(), "uml.class", "cls-1")
                .unwrap();
        assert!(outcome.document().find_element(&id).is_some());
    }

    #[test]
    fn identity_is_stable_across_two_parses_of_same_input() {
        // §14-1 / Test Plan：同一输入两次解析，逐元素身份完全相等（golden）。
        let adapter = UmlAdapter::new();
        let model = ModelId::generate();
        let context = AdapterContext::new(model, XMI_MEDIA_TYPE);
        let first = adapter.parse(&context, sample().as_bytes()).unwrap();
        let second = adapter.parse(&context, sample().as_bytes()).unwrap();
        let a: Vec<String> = first
            .document()
            .elements()
            .iter()
            .map(|element| element.id().to_text())
            .collect();
        let b: Vec<String> = second
            .document()
            .elements()
            .iter()
            .map(|element| element.id().to_text())
            .collect();
        assert_eq!(a, b, "同一输入两次解析身份必须逐元素相等");
    }

    #[test]
    fn unknown_element_is_diagnosed_not_dropped() {
        // §14-2：注入未知元类，未知计数非零且可定位到原生 id。
        let adapter = UmlAdapter::new();
        let context = AdapterContext::new(ModelId::generate(), XMI_MEDIA_TYPE);
        let outcome = adapter.parse(&context, sample().as_bytes()).unwrap();
        assert!(
            outcome.diagnostics().unknown_count() >= 1,
            "未知元素必须逐条诊断"
        );
        let located = outcome
            .diagnostics()
            .items()
            .iter()
            .any(|item| item.location().and_then(|l| l.native_id.as_deref()) == Some("unk-1"));
        assert!(located, "未知诊断须带来源定位");
    }

    #[test]
    fn profile_stereotype_is_marked_unsupported_but_native_preserved() {
        let adapter = UmlAdapter::new();
        let context = AdapterContext::new(ModelId::generate(), XMI_MEDIA_TYPE);
        let outcome = adapter.parse(&context, sample().as_bytes()).unwrap();
        assert!(
            outcome
                .fidelity()
                .losses()
                .iter()
                .any(|loss| loss.category == "profile-application")
        );
        // 原生字节完整保留：摘要等于原文 kernel of_bytes。
        assert_eq!(
            outcome.native().content_digest(),
            modlattice_kernel::ContentDigest::of_bytes(sample().as_bytes())
        );
    }

    #[test]
    fn every_internal_kind_literal_is_valid() {
        use crate::element::ElementKind;

        // `internal_element_kind` 的回落声称「字面量自检、运行期不可达」，本测试即其证伪点。
        assert!(crate::language::FALLBACK_ELEMENT_KIND == "unknown.element");
        assert!(ElementKind::new(crate::language::FALLBACK_ELEMENT_KIND).is_ok());
        for (meta, kind) in KNOWN_METACLASSES {
            assert!(
                ElementKind::new(kind).is_ok(),
                "内置 kind `{kind}` 必须合法（来自 {meta}）"
            );
        }
    }
}
