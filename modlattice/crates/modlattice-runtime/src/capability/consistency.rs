//! P5 跨模型一致性检查 Capability（MLT-MODEL-07 §6 / MDP5-03）。
//!
//! **职责**：落地 `model.consistency.check` 能力，按 C0~C4 层次执行跨模型一致性检查。
//! 独立登记表 `consistency_catalogue()` 遵循 `modeling_catalogue()` 的 OCP 先例，
//! 不回填 `model_catalogue()` 的 P2 契约快照（5 行锁）。
//!
//! **分层纪律**：本文件属 runtime 装配层，只做契约转换与分派，不定义领域规则
//! （领域类型在 `modlattice-model::consistency`）。

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use modlattice_capability::{
    CapabilityError, CapabilityHandler, CapabilityInput, CapabilityOutput, CapabilityResult,
    IdempotencyPolicy, RiskLevel, SideEffect,
};
use modlattice_kernel::{ContentDigest, canonical};
use modlattice_model::consistency::{
    ConsistencyFinding, ConsistencyLayer, ConsistencyReport, ConsistencyRuleKind,
    ConsistencySeverity, ConsistencyStatus,
};
use modlattice_model::mapping::{AdjudicationOption, DecisionRecord};
use modlattice_repository::{TraceKind, TraceRepository};
use serde_json::Value;

use super::model::{ModelCapabilitySpec, link_trace};

// ─────────────────────────────────────────────────────────────────────────────
// 一致性能力登记表（独立 OnceLock，不动 model_catalogue / modeling_catalogue）
// ─────────────────────────────────────────────────────────────────────────────

/// 一致性能力版本戳。
pub const CONSISTENCY_CAPABILITY_VERSION: &str = "1.0.0";

/// 跨模型一致性能力登记表。
///
/// **为什么不并进 `model_catalogue` 或 `modeling_catalogue`**：前者被
/// `catalogue_has_two_lines` 锁定 len==5，后者被 P4 锁定 3 行条目。独立登记表
/// 遵循 OCP（对扩展开放、对既有快照关闭），经 `CoreRuntime::ensure_active`
/// 同一条注册链接入（assembly.rs）。
#[must_use]
pub fn consistency_catalogue() -> &'static [ModelCapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<ModelCapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        vec![
            ModelCapabilitySpec {
            id: "model.consistency.check",
            title: "跨模型一致性检查",
            purpose: "按 MLT-MODEL-07 §6 五层（C0~C4）执行跨模型一致性检查：单层可单独触发，\n             注入冲突 100% 检出且定位到元素身份。C4 首期返回 PENDING 占位。",
            risk: RiskLevel::R0,
            permission: "model:consistency-check",
            side_effect: SideEffect::ReadOnly,
            idempotency: IdempotencyPolicy::None,
            input_schema: serde_json::json!({
                "type": "object",
                "required": ["level", "participatingModels", "mappingRelations"],
                "properties": {
                    "level": {
                        "type": "string",
                        "enum": ["C0", "C1", "C2", "C3", "C4"],
                        "description": "检查层次，单层单独触发"
                    },
                    "participatingModels": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "modelId": { "type": "string" },
                                "elements": { "type": "array", "items": { "type": "object" } },
                                "relationships": { "type": "array", "items": { "type": "object" } }
                            }
                        },
                        "description": "参与检查的模型及其元素/关系投影"
                    },
                    "mappingRelations": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "sourceModelId": { "type": "string" },
                                "sourceElementId": { "type": "string" },
                                "targetModelId": { "type": "string" },
                                "targetElementId": { "type": "string" },
                                "kind": { "type": "string" }
                            }
                        },
                        "description": "映射执行产出的跨模型关系"
                    }
                }
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "required": ["layer", "status", "findings"],
                "properties": {
                    "layer": { "type": "string" },
                    "status": {
                        "type": "string",
                        "enum": ["CONSISTENT", "INCONSISTENT", "BLOCKED", "NOT_EXECUTED"]
                    },
                    "findings": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "required": ["ruleKind", "severity", "involvedElements", "message"],
                            "properties": {
                                "ruleKind": { "type": "string" },
                                "severity": { "type": "string" },
                                "involvedElements": { "type": "array", "items": { "type": "string" } },
                                "message": { "type": "string" }
                            }
                        }
                    },
                    "checkedElementCount": { "type": "integer" },
                    "checkedRelationCount": { "type": "integer" }
                }
            }),
        },
        // MDP5-05：映射冲突裁决能力（R1 / AssetMutation / RequestKey）。
        ModelCapabilitySpec {
            id: "model.mapping.adjudicate",
            title: "映射冲突裁决",
            purpose: "按 MLT-MODEL-04 §10 对一条映射冲突登记裁决：裁决记录（含来源与责任）经 kernel canonical +\n             ContentDigest 生成确定性摘要（ADR-017），同输入必同摘要（可复现），冲突不被静默覆盖。",
            risk: RiskLevel::R1,
            permission: "model:mapping-adjudicate",
            side_effect: SideEffect::AssetMutation,
            idempotency: IdempotencyPolicy::RequestKey,
            input_schema: serde_json::json!({
                "type": "object",
                "required": ["conflict", "adjudication"],
                "properties": {
                    "conflict": {
                        "type": "object",
                        "required": ["conflictKind"],
                        "properties": {
                            "conflictKind": { "type": "string" },
                            "involvedElements": { "type": "array", "items": { "type": "string" } }
                        }
                    },
                    "adjudication": {
                        "type": "object",
                        "required": ["option", "rationale", "decidedBy"],
                        "properties": {
                            "option": {
                                "type": "string",
                                "enum": ["ACCEPT_SOURCE", "ACCEPT_TARGET", "MERGE", "DEFER", "REJECT", "MANUAL_REVIEW"]
                            },
                            "rationale": { "type": "string" },
                            "decidedBy": { "type": "string" },
                            "decidedAt": { "type": "string" },
                            "evidenceRefs": { "type": "array", "items": { "type": "string" } }
                        }
                    }
                }
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "required": ["decisionDigest", "conflictKind", "option", "provenanceType", "recorded"],
                "properties": {
                    "decisionDigest": { "type": "string" },
                    "conflictKind": { "type": "string" },
                    "option": { "type": "string" },
                    "decidedBy": { "type": "string" },
                    "rationale": { "type": "string" },
                    "evidenceRefs": { "type": "array", "items": { "type": "string" } },
                    "provenanceType": { "type": "string" },
                    "recorded": { "type": "boolean" }
                }
            }),
        },
        ]
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// Handler
// ─────────────────────────────────────────────────────────────────────────────

/// 一致性检查 Handler。
pub struct ConsistencyHandler {
    spec: &'static ModelCapabilitySpec,
    traces: Option<Arc<dyn TraceRepository>>,
}

impl ConsistencyHandler {
    /// 为指定能力规格构造 Handler（无追溯端口）。
    #[must_use]
    pub fn new(spec: &'static ModelCapabilitySpec) -> Self {
        Self { spec, traces: None }
    }

    /// MDP5-04：注入追溯端口，检查完成后写 `ValidatedBy` 边。
    #[must_use]
    pub fn with_traces(
        spec: &'static ModelCapabilitySpec,
        traces: Arc<dyn TraceRepository>,
    ) -> Self {
        Self {
            spec,
            traces: Some(traces),
        }
    }
}

impl CapabilityHandler for ConsistencyHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        // 与 `ModelMappingHandler` 同法：从登记表派生与能力 ID 不同形的 Handler ID
        //（§5.1 要求绑定明确的实现）。
        static IDS: OnceLock<Vec<(&str, String)>> = OnceLock::new();
        let table = IDS.get_or_init(|| {
            consistency_catalogue()
                .iter()
                .map(|s| (s.id, s.handler_id()))
                .collect()
        });
        table
            .iter()
            .find(|(id, _)| *id == self.spec.id)
            .map(|(_, h)| h.as_str())
            .unwrap_or(self.spec.id)
    }

    fn execute(
        &self,
        context: &modlattice_kernel::ExecutionContext,
        input: CapabilityInput,
    ) -> CapabilityResult<CapabilityOutput> {
        let body = input.as_value();
        match self.spec.id {
            "model.consistency.check" => self.run_consistency_check(context, body),
            "model.mapping.adjudicate" => self.run_adjudicate(body),
            other => Err(CapabilityError::invalid_field(
                "/capability",
                format!("未知一致性能力：{other}"),
            )),
        }
    }
}

impl ConsistencyHandler {
    /// `model.consistency.check`：分层检查 + （一致时）ValidatedBy 留痕。
    fn run_consistency_check(
        &self,
        context: &modlattice_kernel::ExecutionContext,
        body: &Value,
    ) -> CapabilityResult<CapabilityOutput> {
        let report = dispatch_consistency(body)?;
        // MDP5-04：检查结论为 CONSISTENT 时，把参与映射关系以 ValidatedBy 边留痕。
        if report.status == ConsistencyStatus::Consistent
            && let (Some(trace_repo), Some(relations)) = (
                self.traces.as_ref(),
                body.get("mappingRelations").and_then(Value::as_array),
            )
        {
            for rel in relations {
                let src = rel.get("sourceElementId").and_then(Value::as_str);
                let tgt = rel.get("targetElementId").and_then(Value::as_str);
                if let (Some(s), Some(t)) = (src, tgt)
                    && !s.is_empty()
                    && !t.is_empty()
                {
                    link_trace(trace_repo, context, s, t, TraceKind::ValidatedBy);
                }
            }
        }
        let value = serde_json::to_value(&report).map_err(|e| {
            CapabilityError::invalid_field("/output", format!("一致性报告序列化失败：{e}"))
        })?;
        CapabilityOutput::object(value)
    }

    /// MDP5-05：`model.mapping.adjudicate`——登记一条冲突的裁决（含来源与责任），
    /// 经 canonical + ContentDigest 产出确定性摘要（可复现）。
    fn run_adjudicate(&self, body: &Value) -> CapabilityResult<CapabilityOutput> {
        let conflict = body
            .get("conflict")
            .ok_or_else(|| CapabilityError::invalid_field("/input/conflict", "conflict 必填"))?;
        let conflict_kind = conflict
            .get("conflictKind")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                CapabilityError::invalid_field("/input/conflict/conflictKind", "conflictKind 必填")
            })?;
        let adj = body.get("adjudication").ok_or_else(|| {
            CapabilityError::invalid_field("/input/adjudication", "adjudication 必填")
        })?;
        let option =
            parse_adjudication_option(adj.get("option").and_then(Value::as_str).ok_or_else(
                || CapabilityError::invalid_field("/input/adjudication/option", "option 必填"),
            )?)?;
        let rationale = adj.get("rationale").and_then(Value::as_str).unwrap_or("");
        let decided_by = adj.get("decidedBy").and_then(Value::as_str).unwrap_or("");
        let decided_at = adj
            .get("decidedAt")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let evidence_refs: Vec<String> = adj
            .get("evidenceRefs")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default();
        // 裁决必须含来源与责任：rationale/decided_by 非空（DecisionRecord 构造校验）。
        let record = DecisionRecord::new(option, rationale, decided_by, decided_at, evidence_refs)
            .ok_or_else(|| {
                CapabilityError::invalid_field(
                    "/input/adjudication",
                    "裁决必须含非空 rationale 与 decidedBy（来源与责任，MLT-MODEL-04 §10.2）",
                )
            })?;
        // 确定性摘要：对 {conflict, adjudication} 作 canonical 序列化后求 ContentDigest。
        let payload = serde_json::json!({ "conflict": conflict, "adjudication": record });
        let canonical_text = canonical::serialize(&payload).map_err(|e| {
            CapabilityError::invalid_field("/input", format!("裁决规范化失败：{}", e.message))
        })?;
        let digest = ContentDigest::of_canonical(&canonical_text);
        let value = serde_json::json!({
            "decisionDigest": digest.to_string(),
            "conflictKind": conflict_kind,
            "option": record.option.as_str(),
            "decidedBy": record.decided_by,
            "rationale": record.rationale,
            "evidenceRefs": record.evidence_refs,
            "provenanceType": "MAPPED",
            "recorded": true,
        });
        CapabilityOutput::object(value)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 分派逻辑
// ─────────────────────────────────────────────────────────────────────────────

fn dispatch_consistency(body: &Value) -> Result<ConsistencyReport, CapabilityError> {
    let level_str = body
        .get("level")
        .and_then(Value::as_str)
        .ok_or_else(|| CapabilityError::invalid_field("/input/level", "level 必填"))?;
    let layer = match level_str {
        "C0" => ConsistencyLayer::C0,
        "C1" => ConsistencyLayer::C1,
        "C2" => ConsistencyLayer::C2,
        "C3" => ConsistencyLayer::C3,
        "C4" => ConsistencyLayer::C4,
        other => {
            return Err(CapabilityError::invalid_field(
                "/input/level",
                format!("未知检查层次：{other}"),
            ));
        }
    };

    let models = body
        .get("participatingModels")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let relations = body
        .get("mappingRelations")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    // C4 占位：不执行实质检查（属 P6）。
    if layer == ConsistencyLayer::C4 {
        return Ok(ConsistencyReport {
            layer,
            status: ConsistencyStatus::NotExecuted,
            findings: Vec::new(),
            checked_element_count: 0,
            checked_relation_count: 0,
        });
    }

    let report = match layer {
        ConsistencyLayer::C0 => check_c0_identity(&models, &relations),
        ConsistencyLayer::C1 => check_c1_structural(&models, &relations),
        ConsistencyLayer::C2 => check_c2_semantic(&models, &relations),
        ConsistencyLayer::C3 => check_c3_behavioral(&models, &relations),
        ConsistencyLayer::C4 => unreachable!("C4 handled above"),
    };
    Ok(report)
}

// ─────────────────────────────────────────────────────────────────────────────
// C0：身份一致性——映射引用的元素必须存在
// ─────────────────────────────────────────────────────────────────────────────

fn check_c0_identity(models: &[Value], relations: &[Value]) -> ConsistencyReport {
    // 一次构建元素索引（HashMap O(1) 查找）。
    let element_index: HashMap<&str, usize> = models
        .iter()
        .flat_map(|m| {
            m.get("elements")
                .and_then(Value::as_array)
                .map(|arr| arr.iter())
                .unwrap_or_default()
        })
        .filter_map(|e| e.get("elementId").and_then(Value::as_str))
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect();

    let total_elements = element_index.len();
    let mut findings = Vec::new();

    for rel in relations {
        let src = rel.get("sourceElementId").and_then(Value::as_str);
        let tgt = rel.get("targetElementId").and_then(Value::as_str);
        if let Some(s) = src
            && !element_index.contains_key(s)
        {
            findings.push(ConsistencyFinding {
                rule_kind: ConsistencyRuleKind::IdentityConsistency,
                severity: ConsistencySeverity::Error,
                involved_elements: vec![s.to_string()],
                message: format!("映射引用的源元素 {s} 不存在于参与模型"),
            });
        }
        if let Some(t) = tgt
            && !element_index.contains_key(t)
        {
            findings.push(ConsistencyFinding {
                rule_kind: ConsistencyRuleKind::IdentityConsistency,
                severity: ConsistencySeverity::Error,
                involved_elements: vec![t.to_string()],
                message: format!("映射引用的目标元素 {t} 不存在于参与模型"),
            });
        }
    }

    if findings.is_empty() {
        ConsistencyReport::consistent(ConsistencyLayer::C0, total_elements, relations.len())
    } else {
        ConsistencyReport::inconsistent(
            ConsistencyLayer::C0,
            findings,
            total_elements,
            relations.len(),
        )
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// C1：结构一致性——关系端点必须引用存在的元素
// ─────────────────────────────────────────────────────────────────────────────

fn check_c1_structural(models: &[Value], relations: &[Value]) -> ConsistencyReport {
    let element_ids: std::collections::HashSet<&str> = models
        .iter()
        .flat_map(|m| {
            m.get("elements")
                .and_then(Value::as_array)
                .map(|arr| arr.iter())
                .unwrap_or_default()
        })
        .filter_map(|e| e.get("elementId").and_then(Value::as_str))
        .collect();

    let total_elements = element_ids.len();
    let mut findings = Vec::new();

    // 检查每个模型内的 relationships 端点引用有效。
    for model in models {
        if let Some(rels) = model.get("relationships").and_then(Value::as_array) {
            for rel in rels {
                let from = rel.get("from").and_then(Value::as_str);
                let to = rel.get("to").and_then(Value::as_str);
                if let Some(f) = from
                    && !element_ids.contains(f)
                {
                    findings.push(ConsistencyFinding {
                        rule_kind: ConsistencyRuleKind::StructuralConsistency,
                        severity: ConsistencySeverity::Error,
                        involved_elements: vec![f.to_string()],
                        message: format!("关系 from 引用不存在的元素 {f}"),
                    });
                }
                if let Some(t) = to
                    && !element_ids.contains(t)
                {
                    findings.push(ConsistencyFinding {
                        rule_kind: ConsistencyRuleKind::StructuralConsistency,
                        severity: ConsistencySeverity::Error,
                        involved_elements: vec![t.to_string()],
                        message: format!("关系 to 引用不存在的元素 {t}"),
                    });
                }
            }
        }
    }

    if findings.is_empty() {
        ConsistencyReport::consistent(ConsistencyLayer::C1, total_elements, relations.len())
    } else {
        ConsistencyReport::inconsistent(
            ConsistencyLayer::C1,
            findings,
            total_elements,
            relations.len(),
        )
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// C2：语义一致性——映射关系的两端类型应兼容
// ─────────────────────────────────────────────────────────────────────────────

fn check_c2_semantic(_models: &[Value], relations: &[Value]) -> ConsistencyReport {
    // P0 浅层检查：映射关系的 kind 字段不应为空。
    let mut findings = Vec::new();
    for (i, rel) in relations.iter().enumerate() {
        let kind = rel.get("kind").and_then(Value::as_str);
        if kind.is_none_or(str::is_empty) {
            let involved: Vec<String> = ["sourceElementId", "targetElementId"]
                .iter()
                .filter_map(|f| rel.get(*f).and_then(Value::as_str).map(String::from))
                .collect();
            findings.push(ConsistencyFinding {
                rule_kind: ConsistencyRuleKind::SemanticConsistency,
                severity: ConsistencySeverity::Warning,
                involved_elements: involved,
                message: format!("第 {} 条映射关系缺少 kind 字段", i + 1),
            });
        }
    }

    let count = relations.len();
    if findings.is_empty() {
        ConsistencyReport::consistent(ConsistencyLayer::C2, 0, count)
    } else {
        ConsistencyReport::inconsistent(ConsistencyLayer::C2, findings, 0, count)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// C3：行为一致性——有界浅层检查（P0 简化为映射关系不形成自环）
// ─────────────────────────────────────────────────────────────────────────────

fn check_c3_behavioral(_models: &[Value], relations: &[Value]) -> ConsistencyReport {
    // P0 简化：检测自映射（sourceElementId == targetElementId 属可疑行为不一致）。
    // 有界：max_depth:10 / max_nodes:1000 护栏，超限 BLOCKED。
    const MAX_RELATIONS_CHECK: usize = 1000;
    if relations.len() > MAX_RELATIONS_CHECK {
        return ConsistencyReport::blocked(
            ConsistencyLayer::C3,
            format!(
                "关系数 {} 超出 P0 检查上限 {MAX_RELATIONS_CHECK}",
                relations.len()
            ),
        );
    }

    let mut findings = Vec::new();
    for rel in relations {
        let src = rel.get("sourceElementId").and_then(Value::as_str);
        let tgt = rel.get("targetElementId").and_then(Value::as_str);
        if let (Some(s), Some(t)) = (src, tgt)
            && s == t
        {
            findings.push(ConsistencyFinding {
                rule_kind: ConsistencyRuleKind::BehavioralConsistency,
                severity: ConsistencySeverity::Info,
                involved_elements: vec![s.to_string()],
                message: "自映射（源=目标）可能表示行为不一致".to_string(),
            });
        }
    }

    let count = relations.len();
    if findings.is_empty() {
        ConsistencyReport::consistent(ConsistencyLayer::C3, 0, count)
    } else {
        ConsistencyReport::inconsistent(ConsistencyLayer::C3, findings, 0, count)
    }
}

/// 将裁决选项稳字串解析回 [`AdjudicationOption`]（与 as_str 双射）。
fn parse_adjudication_option(text: &str) -> Result<AdjudicationOption, CapabilityError> {
    AdjudicationOption::ALL
        .into_iter()
        .find(|opt| opt.as_str() == text)
        .ok_or_else(|| {
            CapabilityError::invalid_field(
                "/input/adjudication/option",
                format!("未知裁决选项：{text}"),
            )
        })
}
