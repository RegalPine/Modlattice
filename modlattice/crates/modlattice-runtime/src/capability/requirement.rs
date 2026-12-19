//! 需求建模侧装配（P2-1 · MLT-IMPL-07 §12 + 计划文档 §121~§144；P2-2 · MLT-05-01/02 追加两条能力）。
//!
//! ## 本文件承担三件事
//!
//! 1. **Capability 契约登记**（`catalogue()`）：`requirement.model.*` 三条 +
//!    `requirement.element.*` 两条（P2-1）+ `requirement.source.import` /
//!    `requirement.structure.extract` 两条（P2-2）共七行，`category = Requirement`、
//!    `risk = R0/R1`、`execution_mode = Synchronous`、写类走
//!    `IdempotencyPolicy::RequestKey`；权限串形态 `requirement:动作`（ARCH-006 §8.1）。
//! 2. **Handler 契约转换**（[`RequirementModelingHandler`]）：把 `CapabilityHandler`
//!    的入参 JSON 交给 [`modlattice_application::RequirementModelingService`] 的五个
//!    领域用例；Handler 本身不做业务判定（IMPL-07 §12）。
//! 3. **Validation Rule Set**（[`requirement_rules`]）：6 条 Semantic 层规则（计划
//!    文档 §132~§139 表格），走 F4 已 VERIFIED 的 `ValidationEngine` + `rule_fn`。
//!
//! ## 与仓储的边界
//!
//! Handler 不直接落库：`Model + ModelRevision + ModelContent + SchemaReference`
//! 联合构造需要 runtime 启动期先把 `REQUIREMENT_SCHEMA_TEXT` 通过 `SchemaRepository`
//! 落库取回稳定 `SchemaId`（属装配步骤，见 `execution_coordinator.rs`）。本文件因此
//! 只把「输入 → 领域用例 → 语义规则 → 输出」串起来，落库路径留给调用方（integration
//! 测试 `requirement_e2e.rs` 里通过 `ModelRepository` 端口完成）。
//!
//! ## 幂等与并发
//!
//! 写类三条（`model.create` / `model.update` / `element.add` / `element.update`）走
//! `IdempotencyPolicy::ClientToken`；`model.update` / `element.update` 强制 `expected_revision`
//! 并由应用服务给出 `REVISION_CONFLICT` 稳定码（复用 F5/F7 CAS 模式）。

use std::sync::{Arc, OnceLock};

use modlattice_application::{ElementKind, RequirementModelingService};
use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityError, CapabilityErrorKind,
    CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput, CapabilityProvenance,
    CapabilityResult, CapabilityStatus, CapabilityVersion, ExecutionMode, IdempotencyPolicy,
    RiskLevel, SideEffect,
};
use modlattice_kernel::{DomainError, ErrorCategory};
use modlattice_requirement::{
    ClarificationItem, ClarificationStatus, CsvParser, DecisionRecord, DocumentParser, Finding,
    LlmParserStub, MarkdownParser, PlainTextParser, RequirementSpec, SourceId, SourceKind,
    dedup_by_digest, detect_all, extract_all, map_requirement, map_requirements, to_spec_input,
};
use modlattice_schema::{
    EvaluationStrategy, RuleType, Severity, ValidationRule, ValidationRuleSet, rule_fn,
};
use serde_json::Value;

/// 五条能力的契约版本（与 `requirement.schema.json` 主版本对齐）。
pub const REQUIREMENT_CAPABILITY_VERSION: &str = "1.0.0";
/// 规则声明版本（改判定必须抬版本号，对齐 IMPL-05 §9.3）。
pub const REQUIREMENT_RULE_VERSION: u32 = 1;

/// 五条 `requirement.*` 能力的静态规格（计划文档 §34~§41 表格）。
pub struct RequirementCapabilitySpec {
    /// 能力 ID 文本。
    pub id: &'static str,
    /// 一句话名称。
    pub title: &'static str,
    /// 用途说明（进 Definition 的 description）。
    pub purpose: &'static str,
    /// 风险等级：读 R0，写 R1。
    pub risk: RiskLevel,
    /// 权限要求（`域:动作` 形态）。
    pub permission: &'static str,
    /// 副作用类别。
    pub side_effect: SideEffect,
    /// 幂等策略。
    pub idempotency: IdempotencyPolicy,
    /// 输入契约（JSON Schema 2020-12 形态）。
    pub input_schema: Value,
    /// 输出契约。
    pub output_schema: Value,
}

impl RequirementCapabilitySpec {
    /// 解析后的能力标识。
    pub fn capability_id(&self) -> CapabilityResult<CapabilityId> {
        CapabilityId::parse(self.id).map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// 解析后的契约版本。
    pub fn version(&self) -> CapabilityResult<CapabilityVersion> {
        CapabilityVersion::parse(REQUIREMENT_CAPABILITY_VERSION)
            .map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// Handler 自报身份（点分小写，含版本便于多版本共存时区分）。
    pub fn handler_id(&self) -> String {
        format!("requirement.handler.{}.v1", self.id.replace('.', "_"))
    }

    /// 派生正式 Definition（`Draft` 起步，由装配推进到 `Active`）。
    pub fn definition(&self) -> CapabilityResult<CapabilityDefinition> {
        let built = CapabilityDefinition::builder(
            self.capability_id()?,
            self.title,
            self.purpose,
            CapabilityCategory::Requirement,
        )
        .version(self.version()?)
        .input_schema(self.input_schema.clone())
        .output_schema(self.output_schema.clone())
        .risk_level(self.risk)
        .permission_requirement(self.permission)
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(self.idempotency)
        .timeout_millis(5_000)
        .status(CapabilityStatus::Draft)
        .side_effect(self.side_effect)
        // P2-1 五条均属实施专用能力（BASE-03 未收录），映射待评审。
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build();
        built.map_err(|err| CapabilityError::from_domain_error(&err))
    }
}

/// 五条能力的登记表（`OnceLock` 保证只构造一次，供装配与测试共享）。
#[must_use]
pub fn requirement_catalogue() -> &'static [RequirementCapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<RequirementCapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        let spec_schema = serde_json::json!({
            "type": "object",
            "description": "requirement.spec 契约（详见 requirement.schema.json §typeDefinitions）",
            "required": ["identity", "statement", "traceability", "acceptanceCriteria"],
            "properties": {
                "identity": { "type": "object" },
                "statement": { "type": "object" },
                "traceability": { "type": "object" },
                "acceptanceCriteria": { "type": "array" }
            }
        });
        let out_schema = serde_json::json!({
            "type": "object",
            "required": ["spec"],
            "properties": { "spec": spec_schema.clone() }
        });
        vec![
            RequirementCapabilitySpec {
                id: "requirement.model.create",
                title: "创建 Requirement Model",
                purpose: "按 MLT-05-03 §2.1 十二段结构建立需求规格并进入 Draft 生命周期。",
                risk: RiskLevel::R1,
                permission: "requirement:model-create",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: spec_schema.clone(),
                output_schema: out_schema.clone(),
            },
            RequirementCapabilitySpec {
                id: "requirement.model.read",
                title: "查询 Requirement Model",
                purpose: "按 ModelId / RequirementId 读取当前 head 的规格投影。",
                risk: RiskLevel::R0,
                permission: "requirement:model-read",
                side_effect: SideEffect::ReadOnly,
                idempotency: IdempotencyPolicy::None,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["modelId"],
                    "properties": { "modelId": { "type": "string", "minLength": 36 } }
                }),
                output_schema: out_schema.clone(),
            },
            RequirementCapabilitySpec {
                id: "requirement.model.update",
                title: "更新 Requirement Model",
                purpose: "带 expected_revision 的整段替换，成功必须产生新 Revision。",
                risk: RiskLevel::R1,
                permission: "requirement:model-update",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["modelId", "expectedRevision", "spec"],
                    "properties": {
                        "modelId": { "type": "string", "minLength": 36 },
                        "expectedRevision": { "type": "string", "minLength": 36 },
                        "spec": spec_schema.clone()
                    }
                }),
                output_schema: out_schema.clone(),
            },
            RequirementCapabilitySpec {
                id: "requirement.element.add",
                title: "追加需求元素",
                purpose: "向既有 Spec 追加 AC / Constraint / Actor / Precondition / Traceability 元素。",
                risk: RiskLevel::R1,
                permission: "requirement:element-add",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["kind", "payload"],
                    "properties": {
                        "kind": {
                            "type": "string",
                            "enum": ["ACCEPTANCE", "CONSTRAINT", "ACTOR", "PRECONDITION", "TRACEABILITY"]
                        },
                        "payload": { "type": "object" },
                        "spec": spec_schema.clone()
                    }
                }),
                output_schema: out_schema.clone(),
            },
            RequirementCapabilitySpec {
                id: "requirement.element.update",
                title: "更新需求元素",
                purpose: "按 id 命中单元素并整段替换（Precondition/Traceability 属整段替换路径）。",
                risk: RiskLevel::R1,
                permission: "requirement:element-update",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["kind", "elementId", "patch"],
                    "properties": {
                        "kind": {
                            "type": "string",
                            "enum": ["ACCEPTANCE", "CONSTRAINT", "ACTOR", "PRECONDITION", "TRACEABILITY"]
                        },
                        "elementId": { "type": "string", "minLength": 1 },
                        "patch": { "type": "object" },
                        "spec": spec_schema.clone()
                    }
                }),
                output_schema: out_schema,
            },
            // ── P2-2 新增两条 ──
            RequirementCapabilitySpec {
                id: "requirement.source.import",
                title: "导入需求文档源",
                purpose: "按 MLT-05-01 §5~§7 解析 Markdown / 纯文本 / CSV 文档为 RawRequirement 集合（带来源引用 + 幂等去重）。",
                risk: RiskLevel::R1,
                permission: "requirement:source-import",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["sourceKind", "text"],
                    "properties": {
                        "sourceKind": {
                            "type": "string",
                            "enum": ["MARKDOWN", "PLAIN_TEXT", "CSV", "LLM_ASSISTED"]
                        },
                        "sourceId": { "type": "string" },
                        "text": { "type": "string" }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["items"],
                    "properties": { "items": { "type": "array" } }
                }),
            },
            RequirementCapabilitySpec {
                id: "requirement.structure.extract",
                title: "需求识别与原子化分类",
                purpose: "按 MLT-05-02 §5~§7 对 RawRequirement 执行识别/原子化/分类，产出可入库的 RequirementDraft 集合。",
                risk: RiskLevel::R1,
                permission: "requirement:structure-extract",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["items"],
                    "properties": { "items": { "type": "array" } }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["drafts", "rejected"],
                    "properties": {
                        "drafts": { "type": "array" },
                        "rejected": { "type": "array" },
                        "specInputs": { "type": "array" }
                    }
                }),
            },
            // ── P2-3 新增三条 ──
            RequirementCapabilitySpec {
                id: "requirement.analysis.detect",
                title: "需求分析发现",
                purpose: "按 MLT-05-04 §5 四类维度（歧义/冲突/完整性/可验证性）扫描 Requirement Spec 集合，输出 Finding。",
                risk: RiskLevel::R0,
                permission: "requirement:analysis-detect",
                side_effect: SideEffect::ReadOnly,
                idempotency: IdempotencyPolicy::None,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["specs"],
                    "properties": { "specs": { "type": "array" } }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["findings"],
                    "properties": { "findings": { "type": "array" } }
                }),
            },
            RequirementCapabilitySpec {
                id: "requirement.clarification.open",
                title: "开启澄清条目",
                purpose: "从 Finding 开启一条 ClarificationItem（生命周期起点 OPEN）。",
                risk: RiskLevel::R1,
                permission: "requirement:clarification-open",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["finding", "question"],
                    "properties": {
                        "finding": { "type": "object" },
                        "question": { "type": "string", "minLength": 1 }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["item"],
                    "properties": { "item": { "type": "object" } }
                }),
            },
            RequirementCapabilitySpec {
                id: "requirement.clarification.resolve",
                title: "落地澄清决策",
                purpose: "将 DecisionRecord 写入 ClarificationItem 并推进到 RESOLVED / CLOSED。",
                risk: RiskLevel::R1,
                permission: "requirement:clarification-resolve",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["item", "decision"],
                    "properties": {
                        "item": { "type": "object" },
                        "decision": { "type": "object" },
                        "close": { "type": "boolean" }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["item"],
                    "properties": { "item": { "type": "object" } }
                }),
            },
            // ── P2-4 新增一条 ──
            RequirementCapabilitySpec {
                id: "requirement.model.map",
                title: "需求到领域模型映射",
                purpose: "按 MLT-05-07 §4 从 RequirementSpec 集合派生 Domain Model 骨架与 RequirementAssociation 追溯边（自动补全）。",
                risk: RiskLevel::R1,
                permission: "requirement:model-map",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["specs"],
                    "properties": {
                        "specs": { "type": "array", "minItems": 1 },
                        "mode": { "type": "string", "enum": ["single", "batch"] }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["skeleton", "associations"],
                    "properties": {
                        "skeleton": { "type": "object" },
                        "associations": { "type": "array" }
                    }
                }),
            },
        ]
    })
}

/// Handler 分派入口：按 `spec.id` 落到应用服务的五个用例之一。
///
/// **只做契约转换**（IMPL-07 §12）：取字段 → 调用用例 → 拼输出；无 `if status == ...`。
pub struct RequirementModelingHandler {
    spec: &'static RequirementCapabilitySpec,
    service: Arc<RequirementModelingService>,
}

impl RequirementModelingHandler {
    /// 为指定能力规格构造 Handler。
    #[must_use]
    pub fn new(spec: &'static RequirementCapabilitySpec) -> Self {
        Self {
            spec,
            service: Arc::new(RequirementModelingService::new()),
        }
    }

    /// 装配阶段一键构造五条 Handler（`StaticHandlerResolver::with` 的输入）。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all() -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        requirement_catalogue()
            .iter()
            .map(|spec| {
                let id = spec.capability_id().expect("capability ID 字面量必须合法");
                let version = spec.version().expect("契约版本字面量必须合法");
                let handler: Arc<dyn CapabilityHandler> =
                    Arc::new(RequirementModelingHandler::new(spec));
                (id, version, handler)
            })
            .collect()
    }

    fn dispatch(&self, body: &Value) -> Result<Value, CapabilityError> {
        match self.spec.id {
            "requirement.model.create" => {
                let spec = self.service.prepare_create(body).map_err(lift_domain)?;
                Ok(serde_json::json!({ "spec": spec.to_value() }))
            }
            "requirement.model.read" => {
                // 读用例：调用方把已投影的 spec 交回（Handler 侧不查库，见 §33 注释）。
                let model_id = text(body, "modelId").ok_or_else(|| {
                    CapabilityError::invalid_field("/input/modelId", "modelId 必填")
                })?;
                let revision_id = text(body, "revisionId").unwrap_or("0");
                let spec_value = body
                    .get("spec")
                    .cloned()
                    .unwrap_or_else(|| Value::Object(Default::default()));
                let spec = RequirementSpec::from_value(&spec_value).map_err(lift_domain)?;
                let projected = self.service.project_read(
                    parse_model_id_lossy(model_id),
                    parse_id_lossy(revision_id),
                    &spec,
                );
                Ok(projected)
            }
            "requirement.model.update" => {
                let current_head = parse_id_lossy(text(body, "currentRevision").unwrap_or("0"));
                let expected = parse_id_lossy(text(body, "expectedRevision").ok_or_else(|| {
                    CapabilityError::invalid_field(
                        "/input/expectedRevision",
                        "expectedRevision 必填（CAS）",
                    )
                })?);
                let new_content = body.get("spec").cloned().unwrap_or(Value::Null);
                let spec = self
                    .service
                    .prepare_update(current_head, expected, &new_content)
                    .map_err(lift_domain)?;
                Ok(serde_json::json!({ "spec": spec.to_value() }))
            }
            "requirement.element.add" => {
                let kind = parse_kind(body)?;
                let payload = body
                    .get("payload")
                    .cloned()
                    .unwrap_or(Value::Object(Default::default()));
                let current = body.get("spec").cloned().unwrap_or_else(empty_spec_value);
                let spec = RequirementSpec::from_value(&current).map_err(lift_domain)?;
                let next = self
                    .service
                    .prepare_add_element(spec, kind, &payload)
                    .map_err(lift_domain)?;
                Ok(serde_json::json!({ "spec": next.to_value() }))
            }
            "requirement.element.update" => {
                let kind = parse_kind(body)?;
                let element_id = text(body, "elementId").ok_or_else(|| {
                    CapabilityError::invalid_field("/input/elementId", "elementId 必填")
                })?;
                let patch = body
                    .get("patch")
                    .cloned()
                    .unwrap_or(Value::Object(Default::default()));
                let current = body.get("spec").cloned().unwrap_or_else(empty_spec_value);
                let spec = RequirementSpec::from_value(&current).map_err(lift_domain)?;
                let next = self
                    .service
                    .prepare_update_element(spec, kind, element_id, &patch)
                    .map_err(lift_domain)?;
                Ok(serde_json::json!({ "spec": next.to_value() }))
            }
            "requirement.source.import" => {
                let kind = text(body, "sourceKind").ok_or_else(|| {
                    CapabilityError::invalid_field("/input/sourceKind", "sourceKind 必填")
                })?;
                let parsed_kind = parse_source_kind(kind)?;
                let source_text = text(body, "text").unwrap_or_default();
                let source_id = match text(body, "sourceId") {
                    Some(s) => SourceId::new(s),
                    None => SourceId::generate(),
                };
                let items = match parsed_kind {
                    modlattice_requirement::SourceKind::Markdown => {
                        MarkdownParser.parse(&source_id, source_text)
                    }
                    modlattice_requirement::SourceKind::PlainText => {
                        PlainTextParser.parse(&source_id, source_text)
                    }
                    modlattice_requirement::SourceKind::Csv => {
                        CsvParser.parse(&source_id, source_text)
                    }
                    modlattice_requirement::SourceKind::LlmAssisted => {
                        LlmParserStub.parse(&source_id, source_text)
                    }
                }
                .map_err(lift_domain)?;
                let items = dedup_by_digest(items);
                let items_json: Vec<Value> = items
                    .iter()
                    .map(|r| {
                        serde_json::to_value(r).unwrap_or_else(
                            |_| serde_json::json!({ "statement": r.statement.clone() }),
                        )
                    })
                    .collect();
                Ok(serde_json::json!({
                    "items": items_json,
                    "sourceId": source_id.as_str()
                }))
            }
            "requirement.structure.extract" => {
                let items_value = body
                    .get("items")
                    .cloned()
                    .unwrap_or_else(|| Value::Array(Vec::new()));
                let items: Vec<modlattice_requirement::RawRequirement> =
                    serde_json::from_value(items_value).map_err(|e| {
                        CapabilityError::new(
                            CapabilityErrorKind::InvalidInput,
                            format!("items 反序列化失败：{e}"),
                        )
                    })?;
                let report = extract_all(&items);
                let drafts_json: Vec<Value> = report
                    .drafts
                    .iter()
                    .map(|d| {
                        serde_json::to_value(d).unwrap_or_else(
                            |_| serde_json::json!({ "statement": d.statement.clone() }),
                        )
                    })
                    .collect();
                let spec_inputs: Vec<Value> = report.drafts.iter().map(to_spec_input).collect();
                let rejected_json: Vec<Value> = report
                    .rejected
                    .iter()
                    .map(|r| {
                        serde_json::to_value(r).unwrap_or_else(
                            |_| serde_json::json!({ "reason": format!("{:?}", r.reason) }),
                        )
                    })
                    .collect();
                Ok(serde_json::json!({
                    "drafts": drafts_json,
                    "rejected": rejected_json,
                    "specInputs": spec_inputs
                }))
            }
            "requirement.analysis.detect" => {
                let specs_value = body
                    .get("specs")
                    .cloned()
                    .unwrap_or_else(|| Value::Array(Vec::new()));
                let specs: Vec<RequirementSpec> =
                    serde_json::from_value(specs_value).map_err(|e| {
                        CapabilityError::new(
                            CapabilityErrorKind::InvalidInput,
                            format!("specs 反序列化失败：{e}"),
                        )
                    })?;
                let findings = detect_all(&specs);
                let findings_json: Vec<Value> = findings
                    .iter()
                    .map(|f| {
                        serde_json::to_value(f)
                            .unwrap_or_else(|_| serde_json::json!({ "message": f.message.clone() }))
                    })
                    .collect();
                Ok(serde_json::json!({ "findings": findings_json }))
            }
            "requirement.clarification.open" => {
                let finding_value = body.get("finding").cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/finding", "finding 必填")
                })?;
                let finding: Finding = serde_json::from_value(finding_value).map_err(|e| {
                    CapabilityError::new(
                        CapabilityErrorKind::InvalidInput,
                        format!("finding 反序列化失败：{e}"),
                    )
                })?;
                let question = text(body, "question").ok_or_else(|| {
                    CapabilityError::invalid_field("/input/question", "question 必填")
                })?;
                let item = ClarificationItem::open_from(&finding, question);
                Ok(serde_json::json!({ "item": item.to_value() }))
            }
            "requirement.clarification.resolve" => {
                let item_value = body
                    .get("item")
                    .cloned()
                    .ok_or_else(|| CapabilityError::invalid_field("/input/item", "item 必填"))?;
                let mut item: ClarificationItem =
                    serde_json::from_value(item_value).map_err(|e| {
                        CapabilityError::new(
                            CapabilityErrorKind::InvalidInput,
                            format!("item 反序列化失败：{e}"),
                        )
                    })?;
                let decision_value = body.get("decision").cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/decision", "decision 必填")
                })?;
                let record: DecisionRecord =
                    serde_json::from_value(decision_value).map_err(|e| {
                        CapabilityError::new(
                            CapabilityErrorKind::InvalidInput,
                            format!("decision 反序列化失败：{e}"),
                        )
                    })?;
                item.resolve(record).map_err(lift_domain)?;
                if body.get("close").and_then(Value::as_bool).unwrap_or(false) {
                    item.close().map_err(lift_domain)?;
                }
                Ok(serde_json::json!({
                    "item": item.to_value(),
                    "status": item.status.as_str(),
                    "terminal": matches!(item.status, ClarificationStatus::Closed)
                }))
            }
            "requirement.model.map" => {
                let specs_value = body
                    .get("specs")
                    .cloned()
                    .ok_or_else(|| CapabilityError::invalid_field("/input/specs", "specs 必填"))?;
                let specs: Vec<RequirementSpec> =
                    serde_json::from_value(specs_value).map_err(|e| {
                        CapabilityError::new(
                            CapabilityErrorKind::InvalidInput,
                            format!("specs 反序列化失败：{e}"),
                        )
                    })?;
                if specs.is_empty() {
                    return Err(CapabilityError::invalid_field(
                        "/input/specs",
                        "至少一条 RequirementSpec（MLT-05-07 §4）",
                    ));
                }
                let mode = text(body, "mode").unwrap_or("batch");
                let outcome = if mode == "single" {
                    map_requirement(&specs[0])
                } else {
                    map_requirements(&specs)
                };
                let associations: Vec<Value> =
                    outcome.associations.iter().map(|a| a.to_value()).collect();
                let skeleton = serde_json::to_value(&outcome.skeleton).map_err(|e| {
                    CapabilityError::new(
                        CapabilityErrorKind::InternalError,
                        format!("骨架序列化失败：{e}"),
                    )
                })?;
                Ok(serde_json::json!({
                    "skeleton": skeleton,
                    "associations": associations,
                    "mode": mode,
                    "inputCount": specs.len(),
                }))
            }
            other => Err(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                format!("未知能力 ID：{other}"),
            )),
        }
    }
}

impl CapabilityHandler for RequirementModelingHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        // 与 spec.handler_id() 同源；用 Box::leak 不可取，因此每次调用现算并借 static 表。
        static IDS: OnceLock<Vec<(&str, String)>> = OnceLock::new();
        let table = IDS.get_or_init(|| {
            requirement_catalogue()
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
        _context: &modlattice_kernel::ExecutionContext,
        input: CapabilityInput,
    ) -> CapabilityResult<CapabilityOutput> {
        let body = input.as_value();
        let output = self.dispatch(body)?;
        CapabilityOutput::object(output)
    }
}

fn text<'a>(body: &'a Value, key: &str) -> Option<&'a str> {
    body.get(key).and_then(Value::as_str)
}

/// P2-2 新增：按 MLT-05-01 §5 三内置源 + 一类预留解析 `sourceKind` 字段。
fn parse_source_kind(raw: &str) -> Result<SourceKind, CapabilityError> {
    SourceKind::parse(raw).ok_or_else(|| {
        CapabilityError::invalid_field("/input/sourceKind", format!("未知文档源类别：{raw}"))
    })
}

fn parse_kind(body: &Value) -> Result<ElementKind, CapabilityError> {
    let raw = text(body, "kind")
        .ok_or_else(|| CapabilityError::invalid_field("/input/kind", "kind 必填"))?;
    ElementKind::parse(raw).ok_or_else(|| {
        CapabilityError::invalid_field("/input/kind", format!("未知元素 kind：{raw}"))
    })
}

fn empty_spec_value() -> Value {
    Value::Object(serde_json::Map::new())
}

/// `ModelId` / `RevisionId` 的宽松解析：装配侧允许调用方使用非 UUID 文本
/// （测试夹具常用），此处回退到 `EntityId::now_v7` 以保持投影输出可序列化。
fn parse_id_lossy(text: &str) -> modlattice_kernel::RevisionId {
    modlattice_kernel::RevisionId::parse(text).unwrap_or_else(|_| {
        modlattice_kernel::RevisionId::new(modlattice_kernel::EntityId::now_v7())
    })
}

fn parse_model_id_lossy(text: &str) -> modlattice_kernel::ModelId {
    modlattice_kernel::ModelId::parse(text)
        .unwrap_or_else(|_| modlattice_kernel::ModelId::new(modlattice_kernel::EntityId::now_v7()))
}

/// 领域错误抬升为能力错误：保留 L1 分类，冲突/未找到/验证三分类各归其位。
fn lift_domain(err: DomainError) -> CapabilityError {
    match err.category {
        ErrorCategory::Conflict => CapabilityError::conflict(true, err.to_string()),
        ErrorCategory::NotFound => CapabilityError::new(
            CapabilityErrorKind::CapabilityNotFound,
            format!("能力执行的对象不存在：{err}"),
        ),
        ErrorCategory::Validation => {
            CapabilityError::new(CapabilityErrorKind::InvalidInput, err.to_string())
                .with_detail("validation")
        }
        _ => CapabilityError::new(
            CapabilityErrorKind::from_category(err.category),
            err.to_string(),
        ),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// § Validation Rule Set（计划文档 §130~§144 表格 6 条）
// ─────────────────────────────────────────────────────────────────────────────

/// `requirement.identity.stable` — ERROR / Semantic。
pub const RULE_IDENTITY_STABLE: &str = "requirement.identity.stable";
/// `requirement.traceability.source_present` — ERROR / Semantic（§3.2 属性必需）。
pub const RULE_TRACEABILITY_SOURCE_PRESENT: &str = "requirement.traceability.source_present";
/// `requirement.acceptance.observability` — WARNING / Semantic（§8.2）。
pub const RULE_ACCEPTANCE_OBSERVABILITY: &str = "requirement.acceptance.observability";
/// `requirement.constraint.quantified` — WARNING / Semantic（§7.3 六字段齐）。
pub const RULE_CONSTRAINT_QUANTIFIED: &str = "requirement.constraint.quantified";
/// `requirement.behavior.actor_bound` — WARNING / Semantic（§4.3 多主体拆分）。
pub const RULE_BEHAVIOR_ACTOR_BOUND: &str = "requirement.behavior.actor_bound";
/// `requirement.verifiability.vague_term_hint` — INFO / Semantic（§10.2 词表提示）。
pub const RULE_VERIFIABILITY_VAGUE_TERM_HINT: &str = "requirement.verifiability.vague_term_hint";

/// 6 条规则共享的 MLT-05-03 §10.2 模糊词表（提示性，不阻断）。
pub const VAGUE_TERMS: &[&str] = &[
    "尽量",
    "快速",
    "高效",
    "友好",
    "简单",
    "便捷",
    "良好",
    "合理",
    "足够",
    "及时",
    "as much as possible",
    "user friendly",
    "efficient",
    "fast",
    "seamless",
];

/// 声明一条规则（六要素集中在此，避免调用点各写一套字面量）。
fn declare(
    rule_id: &str,
    rule_type: RuleType,
    severity: Severity,
    description: &str,
) -> modlattice_schema::SchemaResult<ValidationRule> {
    ValidationRule::new(
        rule_id,
        REQUIREMENT_RULE_VERSION,
        rule_type,
        severity,
        description,
        // 收集全部问题而非命中即停：一次验证给出完整清单。
        EvaluationStrategy::CollectAll,
    )
}

/// 构造本切片的 6 条 Semantic 规则集（计划文档 §132~§139 表格逐行对应）。
///
/// 全部走 F4 已 VERIFIED 的 `ValidationEngine` + `ValidationRuleSet`；每条 issue 带
/// `RuleIdentity`（6 字段）与 `IssueLocation`（JSON Path）。
pub fn requirement_rules() -> modlattice_schema::SchemaResult<ValidationRuleSet> {
    let mut set = ValidationRuleSet::new();

    // —— 1) requirement.identity.stable ——
    let rule = declare(
        RULE_IDENTITY_STABLE,
        RuleType::DomainInvariant,
        Severity::Error,
        "MLT-05-03 §3.1 requirement_id 存在且形态合法（UUID 或 20+ 字符的稳定业务身份）",
    )?;
    let declared = rule.clone();
    set.register(rule_fn(rule, move |instance, path| {
        let Some(identity) = instance.get("identity") else {
            return vec![declared.issue("缺少 identity 段", &format!("{path}.identity"))];
        };
        let Some(id) = identity.get("requirementId").and_then(Value::as_str) else {
            return vec![declared.issue(
                "identity.requirementId 缺失",
                &format!("{path}.identity.requirementId"),
            )];
        };
        // 稳定形态：长度 ≥ 20 且不含空白（UUID 36 位；业务身份文本 ≥ 20 亦允许）。
        if id.trim().is_empty() || id.len() < 20 || id.chars().any(char::is_whitespace) {
            return vec![declared.issue(
                format!("requirementId `{id}` 形态不合法（要求：非空、无空白、≥ 20 字符）"),
                &format!("{path}.identity.requirementId"),
            )];
        }
        Vec::new()
    }))?;

    // —— 2) requirement.traceability.source_present ——
    let rule = declare(
        RULE_TRACEABILITY_SOURCE_PRESENT,
        RuleType::Reference,
        Severity::Error,
        "MLT-05-03 §3.2 sourceReferences 至少 1 条非空白",
    )?;
    let declared = rule.clone();
    set.register(rule_fn(rule, move |instance, path| {
        let Some(trace) = instance.get("traceability") else {
            return vec![declared.issue("缺少 traceability 段", &format!("{path}.traceability"))];
        };
        let present = trace
            .get("sourceReferences")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .any(|s| !s.trim().is_empty())
            })
            .unwrap_or(false);
        if present {
            Vec::new()
        } else {
            vec![declared.issue(
                "sourceReferences 至少需要 1 条非空白",
                &format!("{path}.traceability.sourceReferences"),
            )]
        }
    }))?;

    // —— 3) requirement.acceptance.observability ——
    let rule = declare(
        RULE_ACCEPTANCE_OBSERVABILITY,
        RuleType::DomainInvariant,
        Severity::Warning,
        "MLT-05-03 §8.2 每条 AC 必须包含可观察 expectedResult 文本",
    )?;
    let declared = rule.clone();
    set.register(rule_fn(rule, move |instance, path| {
        let Some(list) = instance.get("acceptanceCriteria").and_then(Value::as_array) else {
            return Vec::new();
        };
        let mut issues = Vec::new();
        for (idx, ac) in list.iter().enumerate() {
            let observable = ac
                .get("expectedResult")
                .and_then(Value::as_str)
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false);
            if !observable {
                issues.push(declared.issue(
                    format!("AC #{idx} 缺少 expectedResult 文本（§8.2 可观察性要求）"),
                    &format!("{path}.acceptanceCriteria[{idx}].expectedResult"),
                ));
            }
        }
        issues
    }))?;

    // —— 4) requirement.constraint.quantified ——
    let rule = declare(
        RULE_CONSTRAINT_QUANTIFIED,
        RuleType::ValueConstraint,
        Severity::Warning,
        "MLT-05-03 §7.3 NUMERIC 类型 Constraint 的六字段必须齐（value/unit/operator/applicability/testEnvironment/measurementMethod）",
    )?;
    let declared = rule.clone();
    set.register(rule_fn(rule, move |instance, path| {
        let Some(list) = instance.get("constraints").and_then(Value::as_array) else {
            return Vec::new();
        };
        const NUMERIC_FIELDS: &[&str] = &[
            "value",
            "unit",
            "operator",
            "applicability",
            "testEnvironment",
            "measurementMethod",
        ];
        let mut issues = Vec::new();
        for (idx, c) in list.iter().enumerate() {
            if c.get("kind").and_then(Value::as_str) != Some("NUMERIC") {
                continue;
            }
            let Some(numeric) = c.get("numeric") else {
                issues.push(declared.issue(
                    format!("Constraint #{idx} 声明 NUMERIC 但缺 numeric 段"),
                    &format!("{path}.constraints[{idx}].numeric"),
                ));
                continue;
            };
            for field in NUMERIC_FIELDS {
                let ok = numeric
                    .get(*field)
                    .map(|v| match v {
                        Value::String(s) => !s.trim().is_empty(),
                        Value::Null => false,
                        _ => true,
                    })
                    .unwrap_or(false);
                if !ok {
                    issues.push(declared.issue(
                        format!("Constraint #{idx} 的数值六字段缺一：{field}（§7.3 要求全部非空）"),
                        &format!("{path}.constraints[{idx}].numeric.{field}"),
                    ));
                }
            }
        }
        issues
    }))?;

    // —— 5) requirement.behavior.actor_bound ——
    let rule = declare(
        RULE_BEHAVIOR_ACTOR_BOUND,
        RuleType::Relationship,
        Severity::Warning,
        "MLT-05-03 §4.3 每条 Behavior 应关联 Actor 或 Context.actors（多主体拆分依据）",
    )?;
    let declared = rule.clone();
    set.register(rule_fn(rule, move |instance, path| {
        let actors_present = instance
            .get("actors")
            .and_then(Value::as_array)
            .map(|a| !a.is_empty())
            .unwrap_or(false);
        let Some(behaviors) = instance.get("behavior").and_then(Value::as_array) else {
            return Vec::new();
        };
        let mut issues = Vec::new();
        for (idx, b) in behaviors.iter().enumerate() {
            let actor_ref = b
                .get("actor")
                .and_then(Value::as_str)
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false);
            if !actor_ref && !actors_present {
                issues.push(declared.issue(
                    format!("Behavior #{idx} 未关联 actor 且全局 actors 为空（§4.3）"),
                    &format!("{path}.behavior[{idx}].actor"),
                ));
            }
        }
        issues
    }))?;

    // —— 6) requirement.verifiability.vague_term_hint ——
    let rule = declare(
        RULE_VERIFIABILITY_VAGUE_TERM_HINT,
        RuleType::DomainInvariant,
        Severity::Info,
        "MLT-05-03 §10.2 模糊词表命中提示（INFO 级，正式闭环属 P2-3）",
    )?;
    let declared = rule.clone();
    set.register(rule_fn(rule, move |instance, path| {
        let statement = instance
            .get("statement")
            .and_then(|s| s.get("statement"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let hay = statement.to_lowercase();
        let mut issues = Vec::new();
        for term in VAGUE_TERMS {
            if hay.contains(&term.to_lowercase()) {
                issues.push(declared.issue(
                    format!("statement 含模糊词 `{term}`（§10.2），建议替换为可度量描述"),
                    &format!("{path}.statement.statement"),
                ));
            }
        }
        issues
    }))?;

    Ok(set)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn catalogue_has_five_lines_matching_plan_matrix() {
        let cat = requirement_catalogue();
        assert_eq!(cat.len(), 11);
        let ids: Vec<&str> = cat.iter().map(|s| s.id).collect();
        assert_eq!(
            ids,
            vec![
                "requirement.model.create",
                "requirement.model.read",
                "requirement.model.update",
                "requirement.element.add",
                "requirement.element.update",
                "requirement.source.import",
                "requirement.structure.extract",
                "requirement.analysis.detect",
                "requirement.clarification.open",
                "requirement.clarification.resolve",
                "requirement.model.map",
            ]
        );
    }

    #[test]
    fn read_line_is_r0_and_write_lines_are_r1() {
        for spec in requirement_catalogue() {
            if matches!(spec.side_effect, SideEffect::ReadOnly) {
                assert!(matches!(spec.risk, RiskLevel::R0), "{} 应为 R0", spec.id);
                assert!(matches!(spec.idempotency, IdempotencyPolicy::None));
            } else {
                assert!(matches!(spec.risk, RiskLevel::R1), "{} 应为 R1", spec.id);
                assert!(matches!(spec.idempotency, IdempotencyPolicy::RequestKey));
            }
        }
    }

    #[test]
    fn every_definition_builds_clean() {
        for spec in requirement_catalogue() {
            let _ = spec
                .definition()
                .unwrap_or_else(|e| panic!("{} 定义失败：{e}", spec.id));
        }
    }

    #[test]
    fn handler_ids_differ_from_capability_ids() {
        for spec in requirement_catalogue() {
            assert_ne!(spec.handler_id(), spec.id);
            assert!(spec.handler_id().starts_with("requirement.handler."));
        }
    }

    #[test]
    fn ruleset_has_six_semantic_lines() {
        let set = requirement_rules().expect("规则集必须可构造");
        assert_eq!(set.len(), 6);
        for key in [
            RULE_IDENTITY_STABLE,
            RULE_TRACEABILITY_SOURCE_PRESENT,
            RULE_ACCEPTANCE_OBSERVABILITY,
            RULE_CONSTRAINT_QUANTIFIED,
            RULE_BEHAVIOR_ACTOR_BOUND,
            RULE_VERIFIABILITY_VAGUE_TERM_HINT,
        ] {
            assert!(set.find(key).is_some(), "规则 {key} 未登记");
        }
    }
}
