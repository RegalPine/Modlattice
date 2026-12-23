//! P6 FSIR → FV 衔接 Capability 入口（MLT-MODEL-POC-13 / MDP6-01、MDP6-02、MDP6-03）。
//!
//! **职责**：落地两条能力——
//! - `model.fsir.build`：把模型元素投影为 [`modlattice_model::FormalSemanticModel`]（FSIR 语义对象），回显
//!   canonical + [`ContentDigest`] 摘要（ADR-017 单一口径）；
//! - `model.formalization.map`：从 FSIR 的形式化映射/约束**产出 `obligations[]`**，喂既有
//!   `model.verify.formal` 能力（字段与 FV-011 §8.3 对齐），VALIDATED/ACTIVE 映射落 `ValidatedBy`
//!   追溯边，TLA+ 等无适配后端产**显式能力边界缺口**（Step E）。
//!
//! **单向衔接、零第二套（计划 §9 / MC-09 / D3）**：本文件只做 JSON↔领域转换、义务投影与追溯
//! 落边——**实际求解执行一律汇入既有 `model.verify.formal`**（`capability/formal.rs` →
//! `VerificationService` → `EngineProcess`），此处**绝不新建第二套引擎调用路径、零新求解器依赖**。
//!
//! **分层纪律**：属 runtime 装配层，只做契约转换与分派，不定义领域规则（领域类型在
//! `modlattice-model::formal_semantic`）。
//!
//! **确定性**：所有派生身份走 [`EntityId::from_content`]（内容确定性，非 `now_v7`），义务按
//! `obligationId` 稳定序，同输入必同输出（可复现摘要）。

use std::sync::{Arc, OnceLock};

use modlattice_capability::{
    CapabilityError, CapabilityHandler, CapabilityInput, CapabilityOutput, CapabilityResult,
    IdempotencyPolicy, RiskLevel, SideEffect,
};
use modlattice_kernel::{ContentDigest, EntityId, canonical};
use modlattice_model::formal_semantic::{
    BackendCapabilityMatrix, FsirBackend, GapCause, MappingStatus, SemanticGap,
};
use modlattice_repository::{TraceKind, TraceRepository};
use serde_json::Value;

use super::model::{ModelCapabilitySpec, link_trace};

/// FSIR 能力版本戳。
pub const FSIR_CAPABILITY_VERSION: &str = "1.0.0";

// ─────────────────────────────────────────────────────────────────────────────
// 能力登记表（独立 OnceLock，不回填 model_catalogue / consistency_catalogue 快照）
// ─────────────────────────────────────────────────────────────────────────────

/// FSIR 能力登记表。
///
/// **为什么不并进既有登记表**：`model_catalogue`（5 行）与 `consistency_catalogue`（2 行）都是
/// 已验收契约快照，被行数锁测试保护。独立登记表遵循 P4/P5 确立的 OCP 先例（对扩展开放、对既有
/// 快照关闭），经 `CoreRuntime::ensure_active` 同一条注册链接入（`assembly.rs`），不新建第二套
/// 注册体系。
#[must_use]
pub fn fsir_catalogue() -> &'static [ModelCapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<ModelCapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        vec![
            ModelCapabilitySpec {
                id: "model.fsir.build",
                title: "构建形式语义中间表示（FSIR）",
                purpose: "把模型元素/约束投影为 modlattice-model::formal_semantic 的 FSIR 语义对象，\n             身份用 EntityId 不依赖名称，摘要走 canonical + ContentDigest（ADR-017），\n             语义缺口显式登记（零静默丢弃）。",
                risk: RiskLevel::R1,
                permission: "model:fsir-build",
                side_effect: SideEffect::AssetMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["modelId", "revisionId"],
                    "properties": {
                        "modelId": { "type": "string" },
                        "revisionId": { "type": "string" },
                        "version": { "type": "string" },
                        "types": { "type": "array", "items": { "type": "object" } },
                        "elements": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "required": ["elementId"],
                                "properties": {
                                    "elementId": { "type": "string" },
                                    "typeKey": { "type": "string" },
                                    "properties": { "type": "object" }
                                }
                            }
                        }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["formalModel", "fsirDigest", "buildStatus"],
                    "properties": {
                        "formalModel": { "type": "object" },
                        "fsirDigest": { "type": "string" },
                        "buildStatus": { "type": "string" }
                    }
                }),
            },
            ModelCapabilitySpec {
                id: "model.formalization.map",
                title: "形式化映射与义务产出",
                purpose: "从 FSIR 的形式化映射/约束产出 model.verify.formal 的 obligations[]（FV-011 §8.3 字段），\n             按 obligationId 稳定序；VALIDATED/ACTIVE 映射落 ValidatedBy 追溯边；无适配后端（TLA+）\n             产显式能力边界缺口，不以 UNKNOWN 冒充（POC-09 结论不变）。执行汇入既有能力，零第二套路径。",
                risk: RiskLevel::R0,
                permission: "model:formalization-map",
                side_effect: SideEffect::ReadOnly,
                idempotency: IdempotencyPolicy::None,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["formalModel"],
                    "properties": {
                        "formalModel": { "type": "object" },
                        "defaultBackend": {
                            "type": "string",
                            "enum": ["SMT", "LEAN", "TLA_PLUS"]
                        }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["obligations", "gapCount", "traceEdgesRecorded"],
                    "properties": {
                        "obligations": { "type": "array", "items": { "type": "object" } },
                        "gapCount": { "type": "integer" },
                        "traceEdgesRecorded": { "type": "integer" },
                        "gaps": { "type": "array", "items": { "type": "object" } }
                    }
                }),
            },
        ]
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// Handler
// ─────────────────────────────────────────────────────────────────────────────

/// FSIR 能力 Handler。
pub struct FsirHandler {
    spec: &'static ModelCapabilitySpec,
    traces: Option<Arc<dyn TraceRepository>>,
}

impl FsirHandler {
    /// 为指定能力规格构造 Handler（无追溯端口）。
    #[must_use]
    pub fn new(spec: &'static ModelCapabilitySpec) -> Self {
        Self { spec, traces: None }
    }

    /// 注入追溯端口：VALIDATED/ACTIVE 映射完成后写 `ValidatedBy` 边。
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

impl CapabilityHandler for FsirHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        // 与 ConsistencyHandler 同法：从登记表派生与能力 ID 不同形的 Handler ID（§5.1）。
        static IDS: OnceLock<Vec<(&str, String)>> = OnceLock::new();
        let table = IDS.get_or_init(|| {
            fsir_catalogue()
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
            "model.fsir.build" => self.run_fsir_build(body),
            "model.formalization.map" => self.run_formalization_map(context, body),
            other => Err(CapabilityError::invalid_field(
                "/capability",
                format!("未知 FSIR 能力：{other}"),
            )),
        }
    }
}

impl FsirHandler {
    /// `model.fsir.build`：元素 → FSIR 语义对象，回显确定性摘要。
    fn run_fsir_build(&self, body: &Value) -> CapabilityResult<CapabilityOutput> {
        let model_id = text_field(body, "modelId")?;
        let revision_id = text_field(body, "revisionId")?;
        let version = body
            .get("version")
            .and_then(Value::as_str)
            .unwrap_or("1.0.0")
            .to_string();

        // 身份确定性：FSIR 顶层身份由 (modelId, revisionId) 内容派生，绝不用 now_v7（否则
        // 同输入摘要不稳）。
        let formal_model_id =
            EntityId::from_content("fsir.model", format!("{model_id}:{revision_id}").as_bytes());

        let formal_model_key = formal_model_id.to_text();

        let mut contexts = Vec::new();
        let mut type_definitions = Vec::new();
        for (idx, t) in array_of(body, "types").into_iter().enumerate() {
            let kind = map_type_kind(t.get("kind").and_then(Value::as_str));
            type_definitions.push(serde_json::json!({
                "typeId": EntityId::from_content("fsir.type", format!("{formal_model_key}:{idx}").as_bytes()).to_text(),
                "kind": kind.as_str(),
                "name": t.get("name").and_then(Value::as_str).unwrap_or("Type"),
                "nativeTypeRef": t.get("nativeTypeRef").and_then(Value::as_str),
            }));
        }
        if let Some(ctx) = body.get("context") {
            contexts.push(serde_json::json!({
                "contextId": EntityId::from_content("fsir.context", formal_model_key.as_bytes()).to_text(),
                "domain": ctx.get("domain").and_then(Value::as_str).unwrap_or("general"),
                "systemBoundary": ctx.get("systemBoundary").and_then(Value::as_str).unwrap_or("system"),
                "environment": ctx.get("environment").and_then(Value::as_str).unwrap_or("open"),
                "timeModel": ctx.get("timeModel").and_then(Value::as_str).unwrap_or("discrete"),
                "stateModel": ctx.get("stateModel").and_then(Value::as_str).unwrap_or("explicit"),
                "concurrencyModel": ctx.get("concurrencyModel").and_then(Value::as_str).unwrap_or("interleaving"),
            }));
        }

        // 语义实体：身份由源元素身份内容派生（不依赖显示名，§3.2）。
        let mut entities = Vec::new();
        for el in array_of(body, "elements") {
            let element_id = el
                .get("elementId")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            let entity_id = EntityId::from_content("fsir.entity", element_id.as_bytes());
            entities.push(serde_json::json!({
                "entityId": entity_id.to_text(),
                "typeId": el.get("typeKey").and_then(Value::as_str).unwrap_or("untyped"),
                "properties": el.get("properties").cloned().unwrap_or_else(|| serde_json::json!({})),
                "sourceElementRefs": [element_id],
            }));
        }

        let constraints: Vec<Value> = array_of(body, "constraints");

        let formal_model = serde_json::json!({
            "formalModelId": formal_model_id.to_text(),
            "sourceRefs": [{ "modelId": model_id, "revisionId": revision_id }],
            "sourceBaselineId": body.get("sourceBaselineId").and_then(Value::as_str),
            "contexts": contexts,
            "typeDefinitions": type_definitions,
            "entities": entities,
            "relations": array_of(body, "relations"),
            "constraints": constraints,
            "mappings": array_of(body, "mappings"),
            "gaps": array_of(body, "gaps"),
            "status": "FSIR_ASSEMBLED",
            "version": version,
        });

        let digest = canonical_digest(&formal_model)?;
        CapabilityOutput::object(serde_json::json!({
            "formalModel": formal_model,
            "fsirDigest": digest.to_string(),
            "buildStatus": "FSIR_ASSEMBLED",
        }))
    }

    /// `model.formalization.map`：FSIR → obligations[]（喂既有 `model.verify.formal`）。
    fn run_formalization_map(
        &self,
        context: &modlattice_kernel::ExecutionContext,
        body: &Value,
    ) -> CapabilityResult<CapabilityOutput> {
        let formal_model = body.get("formalModel").ok_or_else(|| {
            CapabilityError::invalid_field("/input/formalModel", "formalModel 必填")
        })?;
        let default_backend = parse_backend(
            body.get("defaultBackend")
                .and_then(Value::as_str)
                .unwrap_or("SMT"),
        );

        let mut obligations = Vec::new();
        let mut gaps: Vec<Value> = array_of(formal_model, "gaps");
        let mut trace_edges_recorded = 0usize;

        for (idx, constraint) in array_of(formal_model, "constraints")
            .into_iter()
            .enumerate()
        {
            let constraint_id = constraint
                .get("constraintId")
                .and_then(Value::as_str)
                .unwrap_or("constraint");
            let expression = constraint
                .get("expression")
                .and_then(Value::as_str)
                .unwrap_or("true");
            let kind = constraint
                .get("constraintKind")
                .and_then(Value::as_str)
                .unwrap_or("INVARIANT");

            // 后端选择：行为/时序类语义在首期落 TLA+（无适配），其余落默认后端。
            let backend = select_backend(kind, default_backend);
            let support = BackendCapabilityMatrix::support(backend, category_of(kind));

            // 能力边界声明：后端无真实适配 → 显式缺口（零静默丢弃 + 不以 UNKNOWN 冒充）。
            if (!support.can_discharge() || !BackendCapabilityMatrix::has_real_adapter(backend))
                && let Some(gap) = SemanticGap::new(
                    category_of(kind),
                    GapCause::BackendLimitation,
                    format!(
                        "后端 {} 对语义类别 {} 首期无真实适配，义务保留但不执行（BLOCKED，非 UNKNOWN 冒充）",
                        backend.as_str(),
                        category_of(kind)
                    ),
                    vec![constraint_id.to_string()],
                )
            {
                gaps.push(serde_json::to_value(&gap).map_err(|e| {
                    CapabilityError::invalid_field("/output", format!("缺口序列化失败：{e}"))
                })?);
            }

            // 完整性/保真口径按覆盖与保真分开度量的定性类别推导（对齐 §5.5/§5.6）。
            let completeness = completeness_of(support);
            let obligation_id = EntityId::from_content(
                "fsir.obligation",
                format!("{constraint_id}:{idx}").as_bytes(),
            );

            obligations.push(serde_json::json!({
                "obligationId": obligation_id.to_text(),
                "querySemantics": expression,
                "logic": logic_of(backend),
                "smt2Body": smt2_body(expression),
                "completeness": completeness,
                "semanticTranslation": if support.can_discharge() { "EXACT" } else { "APPROXIMATE" },
                "assumptionStatus": constraint.get("assumptionStatus").and_then(Value::as_str).unwrap_or("OPEN"),
                "evidenceStatus": "MISSING",
                "applicability": if support.can_discharge() { "APPLICABLE" } else { "UNKNOWN" },
            }));
        }

        // 确定性 + 稳定序：按 obligationId 升序（复用 FV 侧排序纪律）。
        obligations.sort_by(|a, b| {
            let ka = a.get("obligationId").and_then(Value::as_str).unwrap_or("");
            let kb = b.get("obligationId").and_then(Value::as_str).unwrap_or("");
            ka.cmp(kb)
        });

        // 追溯：VALIDATED/ACTIVE 映射以 ValidatedBy 边落到既有 TraceRepository（复用 P5 link_trace）。
        if let Some(repo) = self.traces.as_ref() {
            for mapping in array_of(formal_model, "mappings") {
                let status = parse_mapping_status(mapping.get("status").and_then(Value::as_str));
                if status.is_some_and(|s| s.is_traceable()) {
                    let target = mapping
                        .get("mappingId")
                        .and_then(Value::as_str)
                        .unwrap_or("mapping");
                    for src in mapping
                        .get("sourceElementRefs")
                        .and_then(Value::as_array)
                        .map(|arr| arr.iter().filter_map(Value::as_str).collect::<Vec<_>>())
                        .unwrap_or_default()
                    {
                        link_trace(repo, context, src, target, TraceKind::ValidatedBy);
                        trace_edges_recorded += 1;
                    }
                }
            }
        }

        CapabilityOutput::object(serde_json::json!({
            "obligations": obligations,
            "gapCount": gaps.len(),
            "traceEdgesRecorded": trace_edges_recorded,
            "gaps": gaps,
        }))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 纯辅助（映射表驱动，无副作用）
// ─────────────────────────────────────────────────────────────────────────────

fn text_field(body: &Value, key: &str) -> CapabilityResult<String> {
    body.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| {
            CapabilityError::invalid_field(format!("/input/{key}"), format!("{key} 必填"))
        })
}

fn array_of(body: &Value, key: &str) -> Vec<Value> {
    body.get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn canonical_digest(value: &Value) -> CapabilityResult<ContentDigest> {
    let text = canonical::serialize(value).map_err(|e| {
        CapabilityError::invalid_field("/output", format!("FSIR 规范化失败：{}", e.message))
    })?;
    Ok(ContentDigest::of_canonical(&text))
}

/// 语义类别 → FSIR 后端能力矩阵行键（POC-13 §9）。
fn category_of(kind: &str) -> &'static str {
    use modlattice_model::formal_semantic::semantic_category as c;
    match kind {
        "BEHAVIOR" | "TRANSITION" => c::STATE_TRANSITION,
        "TEMPORAL" | "CONCURRENCY" => c::TEMPORAL_PROPERTY,
        "INVARIANT" => c::OBJECT_INVARIANT,
        "PRE" | "POST" => c::STATIC_LOGIC_CONSTRAINT,
        _ => c::STATIC_LOGIC_CONSTRAINT,
    }
}

/// 首期后端选择：行为/时序落 TLA+（无适配 → 后续 BLOCKED），其余落默认后端。
fn select_backend(kind: &str, default: FsirBackend) -> FsirBackend {
    match kind {
        "BEHAVIOR" | "TRANSITION" | "TEMPORAL" | "CONCURRENCY" => FsirBackend::TlaPlus,
        _ => default,
    }
}

fn logic_of(backend: FsirBackend) -> &'static str {
    match backend {
        FsirBackend::Lean => "LEAN",
        FsirBackend::TlaPlus => "TLA",
        // Smt 及后续新增后端默认一阶逻辑。
        _ => "QF_LIA",
    }
}

/// 把完整性事实映射为 FV `fv_result_completeness` 词表（COMPLETE/BOUNDED/PARTIAL/UNKNOWN）。
fn completeness_of(support: modlattice_model::formal_semantic::BackendSupport) -> &'static str {
    use modlattice_model::formal_semantic::BackendSupport as B;
    match support {
        B::Strong | B::Supported => "COMPLETE",
        B::Limited => "BOUNDED",
        B::NotPrimary => "PARTIAL",
        // Unsupported 及后续新增档一律 UNKNOWN（保守：未覆盖即不完整）。
        _ => "UNKNOWN",
    }
}

fn smt2_body(expression: &str) -> String {
    format!("(set-logic QF_LIA)\n(assert {expression})\n(check-sat)\n")
}

fn parse_backend(text: &str) -> FsirBackend {
    FsirBackend::ALL
        .into_iter()
        .find(|b| b.as_str() == text)
        .unwrap_or(FsirBackend::Smt)
}

fn parse_mapping_status(text: Option<&str>) -> Option<MappingStatus> {
    let text = text?;
    MappingStatus::ALL.into_iter().find(|s| s.as_str() == text)
}

fn map_type_kind(text: Option<&str>) -> modlattice_model::formal_semantic::SemanticTypeKind {
    use modlattice_model::formal_semantic::SemanticTypeKind as K;
    match text {
        Some("ENUMERATION") => K::Enumeration,
        Some("SUM_TYPE") => K::SumType,
        Some("COLLECTION") => K::Collection,
        Some("FUNCTION") => K::Function,
        Some("STATE_TYPE") => K::StateType,
        Some("REFERENCE") => K::Reference,
        Some("RELATION_TYPE") => K::RelationType,
        Some("PRIMITIVE") => K::Primitive,
        _ => K::Record,
    }
}
