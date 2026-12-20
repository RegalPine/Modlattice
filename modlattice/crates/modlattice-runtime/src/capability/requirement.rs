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
//! Handler 不自己拼 `Model + ModelRevision + ModelContent + SchemaReference`：这段序列
//! （Schema 注册／版本固定 → Model 创建 → Revision prepare／write_content／commit → 回读）
//! 属于应用用例，住在 [`modlattice_application::RequirementStore`]（完整 P0 收口 B04 第 1 条）。
//! 本文件只在装配时注入该用例：注入后 `requirement.model.create` 与五类需求事实真的写库
//! 并在输出里给出真实 `modelId`／`revisionId`／`contentDigest`；未注入时写侧保持
//! fail-closed，不以领域投影冒充落库。
//!
//! ## 幂等与并发
//!
//! 写类三条（`model.create` / `model.update` / `element.add` / `element.update`）走
//! `IdempotencyPolicy::ClientToken`；`model.update` / `element.update` 强制 `expected_revision`
//! 并由应用服务给出 `REVISION_CONFLICT` 稳定码（复用 F5/F7 CAS 模式）。

use std::sync::{Arc, OnceLock};

use modlattice_kernel::ExecutionContext;

use modlattice_application::{
    ElementKind, FreezeRequirementBaseline, REQUIREMENT_EXTRACTION_MODEL_TYPE,
    REQUIREMENT_SOURCE_MODEL_TYPE, RequirementAssetWrite, RequirementBaselineMember,
    RequirementBaselineService, RequirementModelingService, RequirementStore,
};
use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityError, CapabilityErrorKind,
    CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput, CapabilityProvenance,
    CapabilityResult, CapabilityStatus, CapabilityVersion, ExecutionMode, IdempotencyPolicy,
    RiskLevel, SideEffect,
};
use modlattice_kernel::{DomainError, ModelId, PrincipalId, RevisionId};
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

/// 十三条 `requirement.*` 能力的静态规格（计划文档 §34~§41 表格 + B04 基线冻结与发现登记）。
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
                // 写侧单独一行：`analysis.detect` 保持 ReadOnly（只算不改），
                // 而「歧义发现以独立内容类型保存」（B04 第 2 条）确实会产生新资产。
                // 两者合并会让只读能力隐式写库，契约与副作用就不再一致。
                id: "requirement.finding.record",
                title: "登记需求分析发现",
                purpose: "把已入库解析结果对应的 Finding 集合写为 `requirement.finding` 资产（GP-E03）。",
                risk: RiskLevel::R1,
                permission: "requirement:finding-record",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["findings", "extractionModelId", "extractionRevisionId"],
                    "properties": {
                        "findings": { "type": "array" },
                        "extractionModelId": { "type": "string", "minLength": 36 },
                        "extractionRevisionId": { "type": "string", "minLength": 36 }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["findingModelId", "findingRevisionId", "findingCount"],
                    "properties": {
                        "findingModelId": { "type": "string" },
                        "findingRevisionId": { "type": "string" },
                        "findingContentDigest": { "type": "string" },
                        "findingCount": { "type": "integer" }
                    }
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
            // ── 完整 P0 收口 B04 §3/§4 新增一条 ──
            // 基线冻结必须由核心能力承载：场景侧 `taskflow.baseline.create` 只能
            // `delegatesTo` 到这里，不得自己拿仓储端口写第二套纪律。
            RequirementCapabilitySpec {
                id: "requirement.baseline.freeze",
                title: "冻结需求基线",
                purpose: "按 MLT-IMPL-06 §10：把一组已确认、来源齐全的需求修订冻结为不可变 Requirement Baseline。",
                risk: RiskLevel::R1,
                permission: "requirement:baseline-freeze",
                side_effect: SideEffect::AssetMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["name", "confirmingPrincipal", "members"],
                    "properties": {
                        "name": { "type": "string" },
                        "confirmingPrincipal": { "type": "string" },
                        "members": {
                            "type": "array",
                            "minItems": 1,
                            "items": {
                                "type": "object",
                                "required": ["requirementId", "modelId", "revisionId"],
                                "properties": {
                                    "requirementId": { "type": "string" },
                                    "modelId": { "type": "string" },
                                    "revisionId": { "type": "string" },
                                    "entryKind": { "type": "string", "enum": ["REQUIREMENT", "DECISION"] }
                                }
                            }
                        }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["baselineModelId", "baselineRevisionId", "contentDigest", "memberCount"],
                    "properties": {
                        "baselineModelId": { "type": "string" },
                        "baselineRevisionId": { "type": "string" },
                        "contentDigest": { "type": "string" },
                        "memberCount": { "type": "integer" }
                    }
                }),
            },
        ]
    })
}

/// Handler 分派入口：按 `spec.id` 落到应用用例之一。
///
/// **只做契约转换**（IMPL-07 §12）：取字段 → 调用用例 → 拼输出；无 `if status == ...`。
/// 资产写入与基线冻结一律经 [`RequirementStore`] / [`RequirementBaselineService`]
/// （完整 P0 收口 B04 §1）；未注入时写侧能力保持 fail-closed，不以投影冒充落库。
pub struct RequirementModelingHandler {
    spec: &'static RequirementCapabilitySpec,
    service: Arc<RequirementModelingService>,
    store: Option<Arc<RequirementStore>>,
    baseline: Option<Arc<RequirementBaselineService>>,
}

impl RequirementModelingHandler {
    /// 为指定能力规格构造 Handler（纯领域用例，无仓储注入）。
    #[must_use]
    pub fn new(spec: &'static RequirementCapabilitySpec) -> Self {
        Self {
            spec,
            service: Arc::new(RequirementModelingService::new()),
            store: None,
            baseline: None,
        }
    }

    /// 注入资产仓储用例与基线冻结用例。
    #[must_use]
    pub fn with_store(
        spec: &'static RequirementCapabilitySpec,
        store: Arc<RequirementStore>,
        baseline: Arc<RequirementBaselineService>,
    ) -> Self {
        Self {
            spec,
            service: Arc::new(RequirementModelingService::new()),
            store: Some(store),
            baseline: Some(baseline),
        }
    }

    /// 装配阶段一键构造全部 Handler（无仓储注入，写侧 fail-closed）。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all() -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        Self::build(|spec| Arc::new(RequirementModelingHandler::new(spec)))
    }

    /// 装配阶段一键构造接入真实仓储的 Handler 集。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all_with_store(
        store: Arc<RequirementStore>,
        baseline: Arc<RequirementBaselineService>,
    ) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        Self::build(move |spec| {
            Arc::new(RequirementModelingHandler::with_store(
                spec,
                Arc::clone(&store),
                Arc::clone(&baseline),
            ))
        })
    }

    #[allow(clippy::expect_used)]
    fn build(
        make: impl Fn(&'static RequirementCapabilitySpec) -> Arc<RequirementModelingHandler>,
    ) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        requirement_catalogue()
            .iter()
            .map(|spec| {
                let id = spec.capability_id().expect("capability ID 字面量必须合法");
                let version = spec.version().expect("契约版本字面量必须合法");
                let handler: Arc<dyn CapabilityHandler> = make(spec);
                (id, version, handler)
            })
            .collect()
    }

    fn dispatch(&self, context: &ExecutionContext, body: &Value) -> Result<Value, CapabilityError> {
        match self.spec.id {
            "requirement.model.create" => {
                let spec = self.service.prepare_create(body).map_err(lift_domain)?;
                let Some(store) = self.store.as_ref() else {
                    // 创建能力不得以结构投影冒充落库：没端口就是依赖不可用。
                    return Err(CapabilityError::new(
                        CapabilityErrorKind::DependencyUnavailable,
                        "requirement.model.create 未接入资产仓储用例，本次不会创建 Requirement Model",
                    ));
                };
                // 真实落库：Schema 固定 → Model + 首条 COMMITTED 修订 → 回读。
                let write = store
                    .create_requirement(context.actor_id(), spec.display_name(), &spec)
                    .map_err(lift_app)?;
                Ok(serde_json::json!({
                    "spec": spec.to_value(),
                    "modelId": write.model_id.to_text(),
                    "revisionId": write.revision_id.to_text(),
                    "contentDigest": write.content_digest.to_string(),
                    "modelType": write.model_type,
                }))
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
                let mut out = serde_json::Map::new();
                out.insert("spec".to_string(), spec.to_value());
                // 注入仓储后真的追加一条 COMMITTED 修订；未注入只回领域投影，不声称已落库。
                if let Some(store) = self.store.as_ref() {
                    let model_id = ModelId::parse(text(body, "modelId").ok_or_else(|| {
                        CapabilityError::invalid_field("/input/modelId", "modelId 必填")
                    })?)
                    .map_err(lift_domain)?;
                    let write = store
                        .update_requirement(context.actor_id(), model_id, expected, &spec)
                        .map_err(lift_app)?;
                    out.insert(
                        "modelId".to_string(),
                        serde_json::json!(write.model_id.to_text()),
                    );
                    out.insert(
                        "revisionId".to_string(),
                        serde_json::json!(write.revision_id.to_text()),
                    );
                    out.insert(
                        "contentDigest".to_string(),
                        serde_json::json!(write.content_digest.to_string()),
                    );
                }
                Ok(Value::Object(out))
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
                let mut out = serde_json::Map::new();
                out.insert("items".to_string(), Value::Array(items_json));
                out.insert(
                    "sourceId".to_string(),
                    serde_json::json!(source_id.as_str()),
                );
                // 来源事实以独立内容类型入库，保留 SourceId／定位／摘要（B04 第 2 条）。
                if let Some(store) = self.store.as_ref() {
                    let write = store
                        .record_source(
                            context.actor_id(),
                            &source_id,
                            parsed_kind,
                            source_text,
                            &items,
                        )
                        .map_err(lift_app)?;
                    out.insert(
                        "sourceModelId".to_string(),
                        serde_json::json!(write.model_id.to_text()),
                    );
                    out.insert(
                        "sourceRevisionId".to_string(),
                        serde_json::json!(write.revision_id.to_text()),
                    );
                    out.insert(
                        "sourceContentDigest".to_string(),
                        serde_json::json!(write.content_digest.to_string()),
                    );
                }
                Ok(Value::Object(out))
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
                let mut out = serde_json::Map::new();
                out.insert("drafts".to_string(), Value::Array(drafts_json));
                out.insert("rejected".to_string(), Value::Array(rejected_json));
                out.insert("specInputs".to_string(), Value::Array(spec_inputs));
                // 解析结果单独入库：草稿保持未确认，定位与上游摘要一起留存。
                if let (Some(store), Some(source)) = (
                    self.store.as_ref(),
                    self.upstream_asset(
                        body,
                        "sourceModelId",
                        "sourceRevisionId",
                        REQUIREMENT_SOURCE_MODEL_TYPE,
                    )?,
                ) {
                    let write = store
                        .record_extraction(context.actor_id(), &source, &report)
                        .map_err(lift_app)?;
                    out.insert(
                        "extractionModelId".to_string(),
                        serde_json::json!(write.model_id.to_text()),
                    );
                    out.insert(
                        "extractionRevisionId".to_string(),
                        serde_json::json!(write.revision_id.to_text()),
                    );
                    out.insert(
                        "extractionContentDigest".to_string(),
                        serde_json::json!(write.content_digest.to_string()),
                    );
                }
                Ok(Value::Object(out))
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
            "requirement.finding.record" => {
                let Some(store) = self.store.as_ref() else {
                    return Err(CapabilityError::new(
                        CapabilityErrorKind::DependencyUnavailable,
                        "requirement.finding.record 未接入资产仓储用例，本次不会登记发现资产",
                    ));
                };
                let findings_value = body.get("findings").cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/findings", "findings 必填")
                })?;
                let findings: Vec<Finding> =
                    serde_json::from_value(findings_value).map_err(|e| {
                        CapabilityError::new(
                            CapabilityErrorKind::InvalidInput,
                            format!("findings 反序列化失败：{e}"),
                        )
                    })?;
                let Some(extraction) = self.upstream_asset(
                    body,
                    "extractionModelId",
                    "extractionRevisionId",
                    REQUIREMENT_EXTRACTION_MODEL_TYPE,
                )?
                else {
                    return Err(CapabilityError::invalid_field(
                        "/input/extractionModelId",
                        "发现必须挂在已入库的解析结果上（否则无法回溯到来源）",
                    ));
                };
                let write = store
                    .record_findings(context.actor_id(), &extraction, &findings)
                    .map_err(lift_app)?;
                Ok(serde_json::json!({
                    "findingModelId": write.model_id.to_text(),
                    "findingRevisionId": write.revision_id.to_text(),
                    "findingContentDigest": write.content_digest.to_string(),
                    "findingCount": findings.len(),
                }))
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
                let mut out = serde_json::Map::new();
                out.insert("item".to_string(), item.to_value());
                if let Some(store) = self.store.as_ref() {
                    let write = store
                        .record_clarification(context.actor_id(), &item)
                        .map_err(lift_app)?;
                    out.insert(
                        "clarificationModelId".to_string(),
                        serde_json::json!(write.model_id.to_text()),
                    );
                    out.insert(
                        "clarificationRevisionId".to_string(),
                        serde_json::json!(write.revision_id.to_text()),
                    );
                }
                Ok(Value::Object(out))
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
                let mut out = serde_json::Map::new();
                out.insert("item".to_string(), item.to_value());
                out.insert(
                    "status".to_string(),
                    serde_json::json!(item.status.as_str()),
                );
                out.insert(
                    "terminal".to_string(),
                    serde_json::json!(matches!(item.status, ClarificationStatus::Closed)),
                );
                // 已落地决策的条目才生成可追溯的确认记录资产（未决策不得伪称已确认）。
                if let (Some(store), Some(decision)) = (self.store.as_ref(), item.decision.as_ref())
                {
                    let item_write = store
                        .record_clarification(context.actor_id(), &item)
                        .map_err(lift_app)?;
                    let decision_write = store
                        .record_decision(context.actor_id(), &item, decision)
                        .map_err(lift_app)?;
                    out.insert(
                        "clarificationModelId".to_string(),
                        serde_json::json!(item_write.model_id.to_text()),
                    );
                    out.insert(
                        "decisionModelId".to_string(),
                        serde_json::json!(decision_write.model_id.to_text()),
                    );
                    out.insert(
                        "decisionRevisionId".to_string(),
                        serde_json::json!(decision_write.revision_id.to_text()),
                    );
                    out.insert(
                        "decisionContentDigest".to_string(),
                        serde_json::json!(decision_write.content_digest.to_string()),
                    );
                }
                Ok(Value::Object(out))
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
            "requirement.baseline.freeze" => self.freeze_requirement_baseline(context, body),
            other => Err(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                format!("未知能力 ID：{other}"),
            )),
        }
    }

    /// 把入参里的上游模型／修订身份重建为一次已核对的资产写入结论。
    ///
    /// 为什么不让调用方直接传 `contentDigest`：上游摘要必须以库内事实为准，
    /// 否则「声称的上游」与「真实入库的上游」可以不一样（伪造引用）。
    /// 未注入仓储或未传上游身份时返回 `None`，调用方因此跳过登记而不是谎报。
    fn upstream_asset(
        &self,
        body: &Value,
        model_key: &str,
        revision_key: &str,
        model_type: &'static str,
    ) -> Result<Option<RequirementAssetWrite>, CapabilityError> {
        let Some(store) = self.store.as_ref() else {
            return Ok(None);
        };
        let (Some(model_text), Some(revision_text)) =
            (text(body, model_key), text(body, revision_key))
        else {
            return Ok(None);
        };
        let model_id = ModelId::parse(model_text).map_err(lift_domain)?;
        let revision_id = RevisionId::parse(revision_text).map_err(lift_domain)?;
        let revision = store
            .assets()
            .load_revision(revision_id)
            .map_err(lift_app)?
            .ok_or_else(|| {
                CapabilityError::new(
                    CapabilityErrorKind::DependencyUnavailable,
                    format!("上游修订 {revision_text} 不在库内，无法登记派生资产"),
                )
            })?;
        if revision.model_id() != model_id {
            return Err(CapabilityError::invalid_field(
                "/input/modelId",
                "上游修订不属于声称的上游模型",
            ));
        }
        Ok(Some(RequirementAssetWrite {
            model_id,
            revision_id,
            content_digest: revision.content_digest(),
            model_type,
        }))
    }

    /// `requirement.baseline.freeze`：把入参成员交由应用用例逐项校验后冻结。
    fn freeze_requirement_baseline(
        &self,
        context: &ExecutionContext,
        body: &Value,
    ) -> Result<Value, CapabilityError> {
        let service = self.baseline.as_ref().ok_or_else(|| {
            CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                "requirement.baseline.freeze 未接入基线冻结用例，本次不会冻结任何成员",
            )
        })?;
        let name = text(body, "name")
            .ok_or_else(|| CapabilityError::invalid_field("/input/name", "name 必填"))?;
        let principal = text(body, "confirmingPrincipal").ok_or_else(|| {
            CapabilityError::invalid_field(
                "/input/confirmingPrincipal",
                "confirmingPrincipal 必填（确认主体必须留痕）",
            )
        })?;
        let confirming_principal = PrincipalId::parse(principal).map_err(lift_domain)?;
        let rows = body
            .get("members")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                CapabilityError::invalid_field("/input/members", "members 必填且为数组")
            })?;
        let mut members: Vec<RequirementBaselineMember> = Vec::with_capacity(rows.len());
        for row in rows {
            let requirement_id = row
                .get("requirementId")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    CapabilityError::invalid_field(
                        "/input/members/requirementId",
                        "requirementId 必填",
                    )
                })?
                .to_string();
            let model_id =
                ModelId::parse(row.get("modelId").and_then(Value::as_str).ok_or_else(|| {
                    CapabilityError::invalid_field("/input/members/modelId", "modelId 必填")
                })?)
                .map_err(lift_domain)?;
            let revision_id =
                RevisionId::parse(row.get("revisionId").and_then(Value::as_str).ok_or_else(
                    || {
                        CapabilityError::invalid_field(
                            "/input/members/revisionId",
                            "revisionId 必填",
                        )
                    },
                )?)
                .map_err(lift_domain)?;
            let entry_kind = match row.get("entryKind").and_then(Value::as_str) {
                None | Some("REQUIREMENT") => modlattice_application::ENTRY_REQUIREMENT,
                Some("DECISION") => modlattice_application::ENTRY_DECISION,
                Some(other) => {
                    return Err(CapabilityError::invalid_field(
                        "/input/members/entryKind",
                        format!("未知条目类型：{other}"),
                    ));
                }
            };
            members.push(RequirementBaselineMember {
                requirement_id,
                model_id,
                revision_id,
                entry_kind,
            });
        }
        let receipt = service
            .freeze(FreezeRequirementBaseline {
                actor: context.actor_id(),
                confirming_principal,
                name,
                members,
            })
            .map_err(lift_app)?;
        Ok(serde_json::json!({
            "baselineModelId": receipt.model_id.to_text(),
            "baselineRevisionId": receipt.revision_id.to_text(),
            "contentDigest": receipt.content_digest.to_string(),
            "memberCount": receipt.member_count,
        }))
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
        context: &modlattice_kernel::ExecutionContext,
        input: CapabilityInput,
    ) -> CapabilityResult<CapabilityOutput> {
        let body = input.as_value();
        let output = self.dispatch(context, body)?;
        CapabilityOutput::object(output)
    }
}

/// 应用层错误上浮：分类与稳定码由内部 [`modlattice_kernel::DomainError`] 承载，
/// 装配层不就近改判（ADR-002）。
fn lift_app(err: modlattice_application::ApplicationError) -> CapabilityError {
    lift_domain(err.source)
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

/// 领域错误上浮：只走 [`CapabilityError::from_domain_error`] 这一个入口。
///
/// 以前这里手写 `match err.category` 并拿 `err.to_string()` 当消息，稳定码因此
/// 被降级成默认的 `INVALID_ARGUMENT` / `VERSION_CONFLICT`：同为「未确认需求被拒」
/// 与「修订冲突」在调用方看起来一模一样，直接违反 ADR-002 与 MLT-14-01 §9.3
/// 「L1 分类唯一权威、L2 稳定码直通」。`from_domain_error` 保留原码并把
/// `BUSINESS_RULE_VIOLATION` / `DEPENDENCY_NOT_SATISFIED` 等映射到对应 kind，
/// 同时已经把 `error.path` 写进 detail，本处不再重复补。
fn lift_domain(err: DomainError) -> CapabilityError {
    CapabilityError::from_domain_error(&err)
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
        assert_eq!(cat.len(), 13);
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
                "requirement.finding.record",
                "requirement.clarification.open",
                "requirement.clarification.resolve",
                "requirement.model.map",
                "requirement.baseline.freeze",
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
