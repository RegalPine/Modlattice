//! BPMN Adapter：BPMN 2.0 XML 解析（MLT-MODEL-IMPL-07 / IMPL-05 §11.2 / A03 / MDP4-03）。
//!
//! 复用与 UML 相同的 `quick-xml` 同步事件流。识别 Flow Node / Gateway / Event / SequenceFlow /
//! MessageFlow / Association（IMPL-05 §11.2 控制流可核对）：节点建 [`ModelElement`]，带
//! `sourceRef`/`targetRef` 的连接建 [`ModelRelationship`]（两趟：先节点后连接，因连接端点必须
//! 已存在于文档）。
//!
//! ## 与其它 Adapter 同守三闸
//!
//! - 身份：节点/连接一律 `ElementId::from_semantic_key(model, kind, native_id)`，`native_id` 取
//!   BPMN `id`；无 id 不伪造（§14-1）。
//! - 零静默丢弃：带 `id` 却不认识的 BPMN 元素逐条 [`AdapterDiagnostic::unknown_element`]（§14-2）。
//! - 保真：图形互换信息（BPMNDI 的 Shape/Edge）属可视化非语义，显式记为语义损失但保留原文。

use std::collections::BTreeMap;

use modlattice_kernel::ModelId;
use quick_xml::Reader;
use quick_xml::events::Event;

use crate::content::{MediaType, NativeContentReference};
use crate::element::{
    ElementId, IdentityMapping, ModelDocument, ModelElement, ModelRelationship,
    NativeElementIdentity,
};
use crate::language::adapter::{
    AdapterContext, AdapterDescriptor, AdapterError, LanguageAdapter, ParseOutcome,
};
use crate::language::diagnostics::{
    AdapterDiagnostic, DiagnosticSet, DiagnosticSeverity, SourceLocation,
};
use crate::language::fidelity::{Fidelity, FidelityReport, SemanticLoss};
use crate::language::identity::{LanguageId, MetamodelId, MetamodelReference, MetamodelVersion};
use crate::language::{internal_element_kind, internal_relationship_kind};

/// BPMN 2.0 媒体类型。
pub const BPMN_MEDIA_TYPE: &str = "application/bpmn20+xml";

/// BPMN 节点局部名 → 元素类别键（P0）。
const KNOWN_NODES: &[(&str, &str)] = &[
    ("process", "bpmn.process"),
    ("startEvent", "bpmn.event"),
    ("endEvent", "bpmn.event"),
    ("intermediateCatchEvent", "bpmn.event"),
    ("intermediateThrowEvent", "bpmn.event"),
    ("boundaryEvent", "bpmn.event"),
    ("task", "bpmn.task"),
    ("userTask", "bpmn.task"),
    ("serviceTask", "bpmn.task"),
    ("scriptTask", "bpmn.task"),
    ("manualTask", "bpmn.task"),
    ("businessRuleTask", "bpmn.task"),
    ("sendTask", "bpmn.task"),
    ("receiveTask", "bpmn.task"),
    ("exclusiveGateway", "bpmn.gateway"),
    ("parallelGateway", "bpmn.gateway"),
    ("inclusiveGateway", "bpmn.gateway"),
    ("eventBasedGateway", "bpmn.gateway"),
    ("subProcess", "bpmn.subprocess"),
    ("callActivity", "bpmn.activity"),
    ("participant", "bpmn.participant"),
    ("lane", "bpmn.lane"),
];

/// BPMN 连接局部名 → 关系类别键（P0）。
const KNOWN_FLOWS: &[(&str, &str)] = &[
    ("sequenceFlow", "bpmn.sequence"),
    ("messageFlow", "bpmn.message"),
    ("association", "bpmn.association"),
];

/// BPMNDI 图形互换元素（非语义，跳过并记一次整体损失）。
const DI_ELEMENTS: &[&str] = &[
    "BPMNDiagram",
    "BPMNPlane",
    "BPMNShape",
    "BPMNEdge",
    "BPMNLabel",
];

/// 取属性值：先精确名，再任意命名空间后缀（`bpmn:id` 形态）。空串视同缺失。
fn attr(attrs: &[(String, String)], name: &str) -> Option<String> {
    attrs
        .iter()
        .find(|(key, _)| key == name || key.ends_with(&format!(":{name}")))
        .map(|(_, value)| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// BPMN 2.0 语言适配器。
pub struct BpmnAdapter {
    descriptor: AdapterDescriptor,
}

impl BpmnAdapter {
    /// 构造默认适配器（钉定 `bpmn.model` 元模型 `2.0.2`）。
    ///
    /// 描述符均为源码常量，`expect` 是字面量自检（不接收外部输入）。
    #[allow(clippy::expect_used)]
    pub fn new() -> Self {
        let descriptor = AdapterDescriptor::new(
            LanguageId::new("bpmn").expect("bpmn 合法"),
            MetamodelReference::new(
                MetamodelId::new("bpmn.model").expect("bpmn.model 合法"),
                MetamodelVersion::new("2.0.2").expect("版本合法"),
            ),
            vec!["bpmn-2.0".to_string()],
            vec![
                BPMN_MEDIA_TYPE.to_string(),
                "text/xml".to_string(),
                "application/xml".to_string(),
            ],
        );
        Self { descriptor }
    }
}

impl Default for BpmnAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// 收集到的节点。
struct PendingNode {
    native_id: String,
    kind: &'static str,
    name: String,
}

/// 收集到的连接。
struct PendingFlow {
    native_id: String,
    kind: &'static str,
    source: String,
    target: String,
}

impl LanguageAdapter for BpmnAdapter {
    fn descriptor(&self) -> &AdapterDescriptor {
        &self.descriptor
    }

    fn detect(&self, bytes: &[u8]) -> bool {
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]);
        let lower = head.to_ascii_lowercase();
        lower.contains("bpmn") && lower.contains("<")
    }

    fn parse(&self, context: &AdapterContext, bytes: &[u8]) -> Result<ParseOutcome, AdapterError> {
        let media =
            MediaType::new(BPMN_MEDIA_TYPE).map_err(|error| AdapterError::from(error.clone()))?;
        let native = NativeContentReference::of_bytes(media.clone(), bytes);
        let model_id: ModelId = context.model_id();
        let mut diagnostics = DiagnosticSet::new();
        let mut losses = Vec::new();
        let mut nodes: Vec<PendingNode> = Vec::new();
        let mut flows: Vec<PendingFlow> = Vec::new();
        let mut saw_di = false;

        let mut reader = Reader::from_reader(bytes);
        reader.config_mut().trim_text(true);
        let mut buffer = Vec::new();

        loop {
            match reader.read_event_into(&mut buffer) {
                Ok(Event::Start(start)) | Ok(Event::Empty(start)) => {
                    let local_name = start.local_name().as_ref().to_string();
                    if DI_ELEMENTS.contains(&local_name.as_str()) {
                        saw_di = true;
                        continue;
                    }
                    let attrs: Vec<(String, String)> = start
                        .attributes()
                        .filter_map(|item| {
                            item.ok().map(|a| {
                                (
                                    a.key.local_name().as_ref().to_string(),
                                    a.value.into_owned(),
                                )
                            })
                        })
                        .collect();
                    let Some(native_id) = attr(&attrs, "id") else {
                        continue;
                    };
                    let name = attr(&attrs, "name").unwrap_or_else(|| native_id.clone());

                    if let Some((_, kind)) =
                        KNOWN_NODES.iter().find(|(meta, _)| *meta == local_name)
                    {
                        nodes.push(PendingNode {
                            native_id,
                            kind,
                            name,
                        });
                    } else if let Some((_, kind)) =
                        KNOWN_FLOWS.iter().find(|(meta, _)| *meta == local_name)
                    {
                        let source = attr(&attrs, "sourceRef").unwrap_or_default();
                        let target = attr(&attrs, "targetRef").unwrap_or_default();
                        flows.push(PendingFlow {
                            native_id,
                            kind,
                            source,
                            target,
                        });
                    } else {
                        // 带 id 却无法归类 → 未知，逐条诊断且不丢（§14-2）。
                        diagnostics.push(AdapterDiagnostic::unknown_element(SourceLocation {
                            native_tag: Some(local_name),
                            native_id: Some(native_id.clone()),
                            path_hint: None,
                        }));
                        nodes.push(PendingNode {
                            native_id,
                            kind: "unknown.element",
                            name,
                        });
                    }
                }
                Ok(Event::Eof) => break,
                Err(error) => {
                    diagnostics.push(AdapterDiagnostic::new(
                        DiagnosticSeverity::Error,
                        crate::language::diagnostics::DiagnosticCode::MalformedInput,
                        format!("BPMN XML 解析失败：{error}"),
                        None,
                    ));
                    break;
                }
                _ => {}
            }
            buffer.clear();
        }

        if saw_di {
            losses.push(SemanticLoss::new(
                "diagram-interchange",
                "BPMNDI 图形布局信息未纳入统一表示，但原样保留于原生字节",
                true,
            ));
        }

        // 两趟：先节点（建身份 + id_by_native），后连接（端点必须已存在）。
        let mut document = ModelDocument::new(model_id);
        let mut identity = IdentityMapping::new(model_id);
        let mut id_by_native: BTreeMap<String, ElementId> = BTreeMap::new();

        for node in nodes {
            let kind = internal_element_kind(node.kind);
            let native = NativeElementIdentity::from_native(model_id, &kind, &node.native_id)
                .map_err(|error| AdapterError::from(error.clone()))?;
            if let Err(error) = identity.register(&native) {
                diagnostics.push(AdapterDiagnostic::new(
                    DiagnosticSeverity::Error,
                    crate::language::diagnostics::DiagnosticCode::IdentityConflict,
                    error.message,
                    None,
                ));
                continue;
            }
            match ModelElement::from_semantic_key(
                model_id,
                kind,
                &node.native_id,
                &node.name,
                serde_json::json!({ "nativeId": node.native_id }),
            ) {
                Ok(element) => {
                    id_by_native.insert(node.native_id.clone(), element.id());
                    // 写回被拒也要留痕（§14-2）。
                    if let Err(error) = document.add_element(element) {
                        diagnostics.push(AdapterDiagnostic::projection_rejected(
                            Some(node.kind.to_string()),
                            Some(node.native_id.clone()),
                            &error.message,
                        ));
                    }
                }
                Err(error) => diagnostics.push(AdapterDiagnostic::new(
                    DiagnosticSeverity::Error,
                    crate::language::diagnostics::DiagnosticCode::MalformedInput,
                    error.message,
                    None,
                )),
            }
        }

        for flow in flows {
            let (Some(from), Some(to)) = (
                id_by_native.get(&flow.source).copied(),
                id_by_native.get(&flow.target).copied(),
            ) else {
                diagnostics.push(AdapterDiagnostic::new(
                    DiagnosticSeverity::Warning,
                    crate::language::diagnostics::DiagnosticCode::UnknownElement,
                    format!(
                        "连接 `{}` 的端点未解析（source={:?} target={:?}），已记录未建关系",
                        flow.native_id, flow.source, flow.target
                    ),
                    Some(SourceLocation {
                        native_tag: Some(flow.kind.to_string()),
                        native_id: Some(flow.native_id),
                        path_hint: None,
                    }),
                ));
                continue;
            };
            let rel_kind = internal_relationship_kind(flow.kind);
            let rel_id = ElementId::from_semantic_key(model_id, flow.kind, &flow.native_id)
                .map_err(|error| AdapterError::from(error.clone()))?;
            match ModelRelationship::new(
                rel_id,
                model_id,
                rel_kind,
                from,
                to,
                serde_json::json!({ "nativeId": flow.native_id }),
            ) {
                Ok(relationship) => {
                    // 端点齐全但写回被拒（如同 id 重复）同样不得静默（§14-2）。
                    if let Err(error) = document.add_relationship(relationship) {
                        diagnostics.push(AdapterDiagnostic::projection_rejected(
                            Some(flow.kind.to_string()),
                            Some(flow.native_id.clone()),
                            &error.message,
                        ));
                    }
                }
                Err(error) => diagnostics.push(AdapterDiagnostic::new(
                    DiagnosticSeverity::Warning,
                    crate::language::diagnostics::DiagnosticCode::MalformedInput,
                    error.message,
                    None,
                )),
            }
        }

        let fidelity = if diagnostics.has_error() || diagnostics.unknown_count() > 0 {
            Fidelity::Partial
        } else if !losses.is_empty() || !diagnostics.is_empty() {
            Fidelity::LosslessWithExtensions
        } else {
            Fidelity::Exact
        };
        Ok(ParseOutcome::new(
            document,
            identity,
            diagnostics,
            FidelityReport::new(fidelity, losses),
            native,
        ))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn sample() -> &'static str {
        r#"<?xml version="1.0"?>
<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL">
  <process id="p1">
    <startEvent id="start" name="开始"/>
    <userTask id="t1" name="审批"/>
    <endEvent id="end" name="结束"/>
    <sequenceFlow id="f1" sourceRef="start" targetRef="t1"/>
    <sequenceFlow id="f2" sourceRef="t1" targetRef="end"/>
    <mysteryThing id="unk"/>
  </process>
  <bpmndi:BPMNDiagram id="diagram"/>
</definitions>"#
    }

    #[test]
    fn detect_matches_bpmn_only() {
        let adapter = BpmnAdapter::new();
        assert!(adapter.detect(sample().as_bytes()));
        assert!(!adapter.detect(b"<xmi:XMI/>"));
    }

    #[test]
    fn control_flow_is_reconstructable() {
        // IMPL-05 §11.2：Flow Node / SequenceFlow 可核对。
        let adapter = BpmnAdapter::new();
        let context = AdapterContext::new(ModelId::generate(), BPMN_MEDIA_TYPE);
        let outcome = adapter.parse(&context, sample().as_bytes()).unwrap();
        // process + start + task + end + unknown = 5 节点；2 条 sequenceFlow。
        assert_eq!(outcome.document().element_count(), 5);
        assert_eq!(outcome.document().relationship_count(), 2);
    }

    #[test]
    fn unknown_element_diagnosed_di_loss_recorded() {
        let adapter = BpmnAdapter::new();
        let context = AdapterContext::new(ModelId::generate(), BPMN_MEDIA_TYPE);
        let outcome = adapter.parse(&context, sample().as_bytes()).unwrap();
        assert!(
            outcome.diagnostics().unknown_count() >= 1,
            "mysteryThing 必须进诊断"
        );
        assert!(
            outcome
                .fidelity()
                .losses()
                .iter()
                .any(|loss| loss.category == "diagram-interchange"),
            "BPMNDI 应记为语义损失"
        );
    }

    #[test]
    fn identity_stable_across_parses() {
        let adapter = BpmnAdapter::new();
        let context = AdapterContext::new(ModelId::generate(), BPMN_MEDIA_TYPE);
        let a: Vec<String> = adapter
            .parse(&context, sample().as_bytes())
            .unwrap()
            .document()
            .elements()
            .iter()
            .map(|element| element.id().to_text())
            .collect();
        let b: Vec<String> = adapter
            .parse(&context, sample().as_bytes())
            .unwrap()
            .document()
            .elements()
            .iter()
            .map(|element| element.id().to_text())
            .collect();
        assert_eq!(a, b);
    }

    #[test]
    fn every_internal_kind_literal_is_valid() {
        use crate::element::{ElementKind, RelationshipKind};

        // 节点/连接的类型名全部来自常量表：非法即回落，故回落必须不可达。
        for (meta, kind) in KNOWN_NODES {
            assert!(
                ElementKind::new(kind).is_ok(),
                "内置 kind `{kind}` 必须合法（来自 {meta}）"
            );
        }
        for (meta, kind) in KNOWN_FLOWS {
            assert!(
                RelationshipKind::new(kind).is_ok(),
                "内置关系 kind `{kind}` 必须合法（来自 {meta}）"
            );
        }
    }
}
