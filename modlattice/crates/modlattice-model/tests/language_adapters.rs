//! P4 语言 Adapter 集成级可证伪测试（计划 §Test Plan / §14 / MDP4-06、MDP4-07）。
//!
//! 三语言各注入一份含未知元素的样本，逐条验证四道闸：
//! 1. **身份稳定性**（§14-1）：同一输入两次解析，逐元素 `ElementId` 完全相等；改显示名不改身份。
//! 2. **零静默丢弃**（§14-2）：注入未知元素，未知计数非零且逐条带来源。
//! 3. **Round-trip 差异可枚举 + 原文保留**（§14 / MLT-MODEL-03 §9）：未修改内容原生字节恒等。
//! 4. **无匹配显式报错**（IMPL-05 §9.5）：未注册语言/格式解析返回 `UNSUPPORTED_*`。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_model::{
    AdapterContext, AdapterFailure, AdapterResolver, BpmnAdapter, C4Adapter, ElementId, Fidelity,
    FormatTag, IdentityMapping, LanguageAdapter, LanguageId, ModelId, NativeContentReference,
    UmlAdapter, content::MediaType,
};

const XMI_SAMPLE: &str = r#"<?xml version="1.0"?>
<xmi:XMI xmi:version="2.4.2">
  <Package xmi:id="pkg-1" name="订单域"/>
  <Class xmi:id="cls-1" name="Order"/>
  <Class xmi:id="cls-2" name="OrderItem"/>
  <Mystery xmi:id="unk-1"/>
</xmi:XMI>"#;

const BPMN_SAMPLE: &str = r#"<?xml version="1.0"?>
<definitions>
  <process id="p1">
    <startEvent id="s" name="开始"/>
    <userTask id="t" name="审批"/>
    <endEvent id="e" name="结束"/>
    <sequenceFlow id="f1" sourceRef="s" targetRef="t"/>
    <sequenceFlow id="f2" sourceRef="t" targetRef="e"/>
    <alienThing id="x"/>
  </process>
</definitions>"#;

const C4_SAMPLE: &str = r#"workspace "示例" "d" {
  model {
    u = person "用户"
    a = system "系统A" "核心" "Element;System"
    b = container "容器B" "Web" {
      c = component "组件C"
    }
    u -> a "使用"
    a -> b "委派"
    mysteryKeyword
  }
}"#;

fn element_ids(
    adapter: &dyn LanguageAdapter,
    model: ModelId,
    media: &str,
    bytes: &[u8],
) -> Vec<String> {
    let context = AdapterContext::new(model, media);
    adapter
        .parse(&context, bytes)
        .unwrap()
        .document()
        .elements()
        .iter()
        .map(|element| element.id().to_text())
        .collect()
}

#[test]
fn identity_is_stable_across_two_parses_for_all_three_languages() {
    // §14-1：同一输入两次解析，逐元素身份完全相等（golden 口径）。
    let cases: Vec<(Box<dyn LanguageAdapter>, &str, &[u8])> = vec![
        (
            Box::new(UmlAdapter::new()),
            "application/xmi+xml",
            XMI_SAMPLE.as_bytes(),
        ),
        (
            Box::new(BpmnAdapter::new()),
            "application/bpmn20+xml",
            BPMN_SAMPLE.as_bytes(),
        ),
        (
            Box::new(C4Adapter::new()),
            "text/x-structurizr-dsl",
            C4_SAMPLE.as_bytes(),
        ),
    ];
    for (adapter, media, bytes) in cases {
        let model = ModelId::generate();
        let first = element_ids(adapter.as_ref(), model, media, bytes);
        let second = element_ids(adapter.as_ref(), model, media, bytes);
        assert!(!first.is_empty(), "至少应解析出元素");
        assert_eq!(first, second, "同一输入两次解析身份必须逐元素相等");
    }
}

#[test]
fn injected_unknown_elements_are_never_silently_dropped() {
    // §14-2：三份样本各注入一个未知元素，未知计数非零且可定位到原生标识。
    let uml = UmlAdapter::new();
    let context = AdapterContext::new(ModelId::generate(), "application/xmi+xml");
    let outcome = uml.parse(&context, XMI_SAMPLE.as_bytes()).unwrap();
    assert!(outcome.diagnostics().unknown_count() >= 1);
    assert!(
        outcome
            .diagnostics()
            .items()
            .iter()
            .any(|item| item.location().and_then(|l| l.native_id.as_deref()) == Some("unk-1"))
    );

    let bpmn = BpmnAdapter::new();
    let context = AdapterContext::new(ModelId::generate(), "application/bpmn20+xml");
    let outcome = bpmn.parse(&context, BPMN_SAMPLE.as_bytes()).unwrap();
    assert!(outcome.diagnostics().unknown_count() >= 1);

    let c4 = C4Adapter::new();
    let context = AdapterContext::new(ModelId::generate(), "text/x-structurizr-dsl");
    let outcome = c4.parse(&context, C4_SAMPLE.as_bytes()).unwrap();
    assert!(outcome.diagnostics().unknown_count() >= 1);
}

#[test]
fn native_bytes_are_preserved_so_round_trip_loss_is_enumerable() {
    // Round-trip 底线：未修改内容原生字节摘要恒等（IMPL-03 双表示）。
    let uml = UmlAdapter::new();
    let context = AdapterContext::new(ModelId::generate(), "application/xmi+xml");
    let first = uml.parse(&context, XMI_SAMPLE.as_bytes()).unwrap();
    let second = uml.parse(&context, XMI_SAMPLE.as_bytes()).unwrap();
    assert!(modlattice_model::native_preservation_holds(
        first.native(),
        second.native()
    ));
    assert_eq!(
        first.native().content_digest(),
        modlattice_model::ContentDigest::of_bytes(XMI_SAMPLE.as_bytes()),
        "原生引用摘要必须走唯一 kernel 口径"
    );
    // 差异分级：同一文档自身对比无差异。
    let diff = modlattice_model::compare_documents(first.document(), second.document());
    assert!(
        diff.is_clean(),
        "未修改内容不应产生结构/语义差异：{:?}",
        diff.items()
    );
}

#[test]
fn fidelity_reports_partial_when_unknown_present_but_native_kept() {
    // 有未知纳入 → Partial；但原文完整保留（损失可枚举非真丢）。
    let c4 = C4Adapter::new();
    let context = AdapterContext::new(ModelId::generate(), "text/x-structurizr-dsl");
    let outcome = c4.parse(&context, C4_SAMPLE.as_bytes()).unwrap();
    assert_eq!(outcome.fidelity().fidelity(), Fidelity::Partial);
    assert_eq!(outcome.native().byte_len(), C4_SAMPLE.len());
}

#[test]
fn unregistered_language_reports_explicit_unsupported() {
    // IMPL-05 §9.5：注册表为空时任何解析请求都显式报 UNSUPPORTED_LANGUAGE，绝不静默兜底。
    let mut registry = modlattice_model::AdapterRegistry::new();
    registry.register(Box::new(UmlAdapter::new())).unwrap();
    let resolver = AdapterResolver::new(&registry);
    // 未注册语言。
    let error = resolver
        .resolve(
            &LanguageId::new("sysml").unwrap(),
            &FormatTag::new("xmi-2.4.2").unwrap(),
        )
        .unwrap_err();
    assert_eq!(error, AdapterFailure::UnsupportedLanguage);
    // 已注册语言但未知格式。
    let error = resolver
        .resolve(
            &LanguageId::new("uml").unwrap(),
            &FormatTag::new("drawio").unwrap(),
        )
        .unwrap_err();
    assert_eq!(error, AdapterFailure::UnsupportedFormat);
    // 按字节嗅探未命中 → UNSUPPORTED_LANGUAGE。
    let error = resolver
        .resolve_for_input(b"plain text, no model")
        .unwrap_err();
    assert_eq!(error, AdapterFailure::UnsupportedLanguage);
}

#[test]
fn cross_revision_identity_alignment_via_semantic_key() {
    // 元素身份与修订无关：同一原生 id 跨"修订"重派生得同一身份（可追溯）。
    let model = ModelId::generate();
    let before = ElementId::from_semantic_key(model, "uml.class", "cls-1").unwrap();
    let after = ElementId::from_semantic_key(model, "uml.class", "cls-1").unwrap();
    assert_eq!(before, after);
    let mapping = IdentityMapping::new(model);
    assert_eq!(mapping.model_id(), Some(model));
    // 原生引用可独立于文档构造，摘要走唯一口径。
    let reference =
        NativeContentReference::of_bytes(MediaType::new("application/xmi+xml").unwrap(), b"<x/>");
    assert_eq!(
        reference.content_digest(),
        modlattice_model::ContentDigest::of_bytes(b"<x/>")
    );
}
