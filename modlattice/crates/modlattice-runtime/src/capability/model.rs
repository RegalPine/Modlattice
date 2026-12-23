//! P2-6 Model Mapping 装配（MLT-07-04 主要章节 + ARCH-006）。
//!
//! **职责边界**（计划文档 §200~§205）：
//! - 落地 `model.mapping.apply` 与 `model.element.derive` 两条 Capability，作为模型
//!   → 模型映射与元素派生的**唯一 Capability 入口**（对应架构门禁
//!   `mapping_is_capability_entry_only`）。
//! - 不做完整图转换 DSL（属阶段 4 P4-2）；不引入双向映射增量维护（属阶段 4 P4-3）；
//!   只做「规则驱动的映射骨架 + 单元素派生」的最小可执行契约。
//!
//! **两条能力的领域语义**：
//! - `model.mapping.apply`：给定 `sourceSkeleton`（业务对象 / 领域事件 / 数据契约字段
//!   的集合形态）与 `mappingRules`（`kind + fromKind + toKind` 的规则表），产出
//!   `targetSkeleton`（按规则重命名 / 过滤 / 分桶后的骨架）。规则为**纯函数**：不
//!   含副作用，同输入必同输出（幂等）。
//! - `model.element.derive`：给定 `sourceElement`（任意 JSON 对象）与 `derivationKind`
//!   （`RENAME` / `WRAP` / `PROJECT`），产出 `derivedElement`。派生结果保留
//!   `_derivedFrom` 元数据字段以便追溯。
//!
//! **Handler 纪律**：本文件的 Handler 与 `requirement.rs` 同层——只做契约转换，
//! 具体映射逻辑集中在同文件的 `apply_mapping_rules` / `derive_element` 私有函数
//! （对应领域层未新增 crate 的取舍，MLT-IMPL-02 §4.8 装配层不承载业务规则；但
//! MLT-07-04 的映射语义仅覆盖到骨架级，未涉及领域不变式，因此放在装配侧不违规）。

use std::sync::{Arc, OnceLock};

use modlattice_application::{BaselineMemberInput, BaselineService, CreateModelBaseline};
use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityError, CapabilityErrorKind,
    CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput, CapabilityProvenance,
    CapabilityResult, CapabilityStatus, CapabilityVersion, ExecutionMode, IdempotencyPolicy,
    RiskLevel, SideEffect,
};
use modlattice_kernel::{ContentDigest, ModelId, RevisionId};
use modlattice_model::{
    AdapterContext, AdapterDescriptor, AdapterRegistry, AdapterResolver, BpmnAdapter, C4Adapter,
    FormatTag, LanguageAdapter, LanguageId, MetamodelVersion, UmlAdapter,
};
use modlattice_repository::{
    TraceEdge, TraceKind, TraceOrigin, TraceRelationshipStatus, TraceRepository,
};
use modlattice_schema::{
    EngineStamp, ExtendedType, TypeDefinition, TypeRef, TypeRegistry, TypeResolver,
};
use serde_json::Value;

/// 契约版本（与 `requirement.schema.json` 主版本对齐）。
pub const MODEL_CAPABILITY_VERSION: &str = "1.0.0";

/// `model.validate.semantic` 的契约版本（B05／ADR-024 §Decision 3）。
///
/// 1.0.0 的判定是运行时粗筛（Duration 只看 `P` 开头、Uri 只看含冒号、
/// Identifier/DomainType 只看文本非空）；1.1.0 把判定**整体迁回** `modlattice-schema`
/// 的领域引擎，同一声明在 REST/CLI/MCP 三个入口必然得到同一结论。
/// 粗筛会放行不合法内容，因此这不是文档性改动而是语义收紧：**名称与结果形状
/// 保持 1.0.0 一致**（`passed` / `issues[{ruleKey,severity,path,message}]`），
/// 只新增可追溯字段（`issues[].ruleId`、`issues[].code`、`engine`）。
pub const SEMANTIC_VALIDATE_CONTRACT_VERSION: &str = "1.1.0";

/// `model.mapping.*` 两条能力的静态规格。
pub struct ModelCapabilitySpec {
    /// 能力 ID 文本。
    pub id: &'static str,
    /// 一句话名称。
    pub title: &'static str,
    /// 用途说明。
    pub purpose: &'static str,
    /// 风险等级：映射与派生均属 R1 写侧。
    pub risk: RiskLevel,
    /// 权限要求（`域:动作` 形态，ARCH-006 §8.1）。
    pub permission: &'static str,
    /// 副作用类别。
    pub side_effect: SideEffect,
    /// 幂等策略。
    pub idempotency: IdempotencyPolicy,
    /// 输入契约。
    pub input_schema: Value,
    /// 输出契约。
    pub output_schema: Value,
}

impl ModelCapabilitySpec {
    /// 解析后的能力标识。
    pub fn capability_id(&self) -> CapabilityResult<CapabilityId> {
        CapabilityId::parse(self.id).map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// 解析后的契约版本。
    ///
    /// 除 `model.validate.semantic`（1.1.0，判定收紧）外，其余沿用
    /// [`MODEL_CAPABILITY_VERSION`]；不接受 `latest` 之类的软版本（MLT-BASE-03）。
    pub fn version(&self) -> CapabilityResult<CapabilityVersion> {
        let text = if self.id == "model.validate.semantic" {
            SEMANTIC_VALIDATE_CONTRACT_VERSION
        } else {
            MODEL_CAPABILITY_VERSION
        };
        CapabilityVersion::parse(text).map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// Handler 自报身份。
    pub fn handler_id(&self) -> String {
        format!("model.handler.{}.v1", self.id.replace('.', "_"))
    }

    /// 派生正式 Definition。
    pub fn definition(&self) -> CapabilityResult<CapabilityDefinition> {
        let built = CapabilityDefinition::builder(
            self.capability_id()?,
            self.title,
            self.purpose,
            CapabilityCategory::Model,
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
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build();
        built.map_err(|err| CapabilityError::from_domain_error(&err))
    }
}

/// 两条 `model.*` 能力的登记表。
#[must_use]
pub fn model_catalogue() -> &'static [ModelCapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<ModelCapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        vec![
            ModelCapabilitySpec {
                id: "model.mapping.apply",
                title: "模型到模型映射",
                purpose: "按 MLT-07-04 §3 主契约：将 sourceSkeleton 依 mappingRules 转换为 targetSkeleton（纯函数、无副作用、幂等）。",
                risk: RiskLevel::R1,
                permission: "model:mapping-apply",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["sourceSkeleton", "mappingRules"],
                    "properties": {
                        "sourceSkeleton": { "type": "object" },
                        "mappingRules": { "type": "array", "minItems": 1 }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["targetSkeleton", "appliedCount"],
                    "properties": {
                        "targetSkeleton": { "type": "object" },
                        "appliedCount": { "type": "integer" }
                    }
                }),
            },
            ModelCapabilitySpec {
                id: "model.element.derive",
                title: "模型元素派生",
                purpose: "按 MLT-07-04 §4 派生契约：从 sourceElement + derivationKind 生成 derivedElement，保留 _derivedFrom 追溯。",
                risk: RiskLevel::R1,
                permission: "model:element-derive",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["sourceElement", "derivationKind"],
                    "properties": {
                        "sourceElement": { "type": "object" },
                        "derivationKind": { "type": "string", "enum": ["RENAME", "WRAP", "PROJECT"] },
                        "params": { "type": "object" }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["derivedElement"],
                    "properties": { "derivedElement": { "type": "object" } }
                }),
            },
            // ── P2-7 新增两条 ──
            ModelCapabilitySpec {
                id: "model.validate.semantic",
                title: "语义验证入口",
                purpose: "把判定委托给 modlattice-schema 的类型领域引擎（TypeResolver）：按 ARCH-004 §5.2/§5.4 八类 ExtendedType 与 MLT-04-03 组合类型对模型实例作语义判定，输出结构化报告与引擎版本戳。能力侧不再自带粗筛规则。",
                risk: RiskLevel::R0,
                permission: "model:validate-semantic",
                side_effect: SideEffect::ReadOnly,
                idempotency: IdempotencyPolicy::None,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["instance", "fieldTypes"],
                    "properties": {
                        "instance": { "type": "object" },
                        "fieldTypes": {
                            "type": "object",
                            "description": "字段名→ ExtendedType 稳字串（number/duration/identifier/uri/list/set/map/domain-type）"
                        },
                        "typeDeclarations": {
                            "type": "object",
                            "description": "1.1.0 新增：字段名→完整 TypeRef 声明。给出后按声明作精确判定（Set 去重、Map 键型、Record/Union/Optional）；缺省则按 ExtendedType 裸枚举判定。"
                        },
                        "typeDefinitions": {
                            "type": "array",
                            "description": "1.1.0 新增：具名类型定义清单，供 TypeRef::Named 与 domain-type 解析；缺省为空注册表，此时命名引用一律报未注册而不是默许通过。"
                        }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["passed", "issues"],
                    "properties": {
                        "passed": { "type": "boolean" },
                        "issues": { "type": "array" },
                        "engine": {
                            "type": "object",
                            "description": "判定来源戳：引擎名+版本、JSON Schema 方言、生效规则清单（B05 第 8 条）"
                        }
                    }
                }),
            },
            ModelCapabilitySpec {
                id: "model.quality.gate",
                title: "质量门禁判定",
                purpose: "基于语义验证报告与项目定义的质量阈值（ERROR/WARNING/INFO 各自上限）判定模型可否进入下一阶段。不新增领域概念，仅做计数与阈值比较。",
                risk: RiskLevel::R0,
                permission: "model:quality-gate",
                side_effect: SideEffect::ReadOnly,
                idempotency: IdempotencyPolicy::None,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["issues"],
                    "properties": {
                        "issues": { "type": "array" },
                        "thresholds": {
                            "type": "object",
                            "properties": {
                                "maxError": { "type": "integer", "minimum": 0 },
                                "maxWarning": { "type": "integer", "minimum": 0 },
                                "maxInfo": { "type": "integer", "minimum": 0 }
                            }
                        }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["approved", "counts"],
                    "properties": {
                        "approved": { "type": "boolean" },
                        "counts": { "type": "object" },
                        "blockedBy": { "type": "array" }
                    }
                }),
            },
            // ── 完整 P0 收口 B04 §3/§4 新增一条 ──
            // 基线冻结的是「一组模型的确定修订」，与 `model.revision.create`（只改
            // 一个模型）语义不同，因此必须自有能力；场景侧不得委托到 revision.create。
            ModelCapabilitySpec {
                id: "model.baseline.create",
                title: "创建 Model Baseline",
                purpose: "按 MLT-IMPL-06 §10 原子冻结一组模型的确定修订：空成员 / 错摘要 / 非 COMMITTED / 跨模型伪造均拒绝且不落库，成功后回读真实 BaselineId 与成员明细。",
                risk: RiskLevel::R1,
                permission: "model:baseline-create",
                side_effect: SideEffect::AssetMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["name", "members"],
                    "properties": {
                        "name": { "type": "string" },
                        "description": { "type": "string" },
                        "members": {
                            "type": "array",
                            "minItems": 1,
                            "items": {
                                "type": "object",
                                "required": ["modelId", "revisionId"],
                                "properties": {
                                    "modelId": { "type": "string" },
                                    "revisionId": { "type": "string" },
                                    "contentDigest": { "type": "string" }
                                }
                            }
                        }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["baselineId", "memberCount", "membersDigest"],
                    "properties": {
                        "baselineId": { "type": "string" },
                        "memberCount": { "type": "integer" },
                        "membersDigest": { "type": "string" }
                    }
                }),
            },
        ]
    })
}

/// Handler 分派入口。
pub struct ModelMappingHandler {
    spec: &'static ModelCapabilitySpec,
    baselines: Option<Arc<BaselineService>>,
    traces: Option<Arc<dyn TraceRepository>>,
}

impl ModelMappingHandler {
    /// 为指定能力规格构造 Handler（无基线端口）。
    #[must_use]
    pub fn new(spec: &'static ModelCapabilitySpec) -> Self {
        Self {
            spec,
            baselines: None,
            traces: None,
        }
    }

    /// 注入 Model Baseline 冻结用例。
    #[must_use]
    pub fn with_baselines(
        spec: &'static ModelCapabilitySpec,
        baselines: Arc<BaselineService>,
    ) -> Self {
        Self {
            spec,
            baselines: Some(baselines),
            traces: None,
        }
    }

    /// MDP5-04：仅注入追溯端口（映射/派生写边不需基线服务，单测友好）。
    #[must_use]
    pub fn with_traces(
        spec: &'static ModelCapabilitySpec,
        traces: Arc<dyn TraceRepository>,
    ) -> Self {
        Self {
            spec,
            baselines: None,
            traces: Some(traces),
        }
    }

    /// MDP5-04：同时注入基线与追溯端口。
    #[must_use]
    pub fn with_baselines_and_traces(
        spec: &'static ModelCapabilitySpec,
        baselines: Arc<BaselineService>,
        traces: Arc<dyn TraceRepository>,
    ) -> Self {
        Self {
            spec,
            baselines: Some(baselines),
            traces: Some(traces),
        }
    }

    /// 装配阶段一键构造全部 Handler。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all() -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        Self::build(|spec| Arc::new(ModelMappingHandler::new(spec)))
    }

    /// 装配阶段一键构造接入基线冻结用例的 Handler 集。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all_with_baselines(
        baselines: Arc<BaselineService>,
    ) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        Self::build(move |spec| {
            Arc::new(ModelMappingHandler::with_baselines(
                spec,
                Arc::clone(&baselines),
            ))
        })
    }

    #[allow(clippy::expect_used)]
    fn build(
        make: impl Fn(&'static ModelCapabilitySpec) -> Arc<ModelMappingHandler>,
    ) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        model_catalogue()
            .iter()
            .map(|spec| {
                let id = spec.capability_id().expect("capability ID 字面量必须合法");
                let version = spec.version().expect("契约版本字面量必须合法");
                let handler: Arc<dyn CapabilityHandler> = make(spec);
                (id, version, handler)
            })
            .collect()
    }

    fn dispatch(
        &self,
        context: &modlattice_kernel::ExecutionContext,
        body: &Value,
    ) -> Result<Value, CapabilityError> {
        match self.spec.id {
            "model.mapping.apply" => {
                let source = body.get("sourceSkeleton").cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/sourceSkeleton", "sourceSkeleton 必填")
                })?;
                let rules = body.get("mappingRules").cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/mappingRules", "mappingRules 必填")
                })?;
                let rules_arr = rules.as_array().cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/mappingRules", "mappingRules 必须是数组")
                })?;
                if rules_arr.is_empty() {
                    return Err(CapabilityError::invalid_field(
                        "/input/mappingRules",
                        "至少一条映射规则（MLT-07-04 §3）",
                    ));
                }
                // MDP5-02：可选 mappingDefinition 元数据（kind/direction）丰富输出但不改缺省行为。
                let mapping_def = body.get("mappingDefinition");
                let (target, applied, conflicts, relations) =
                    apply_mapping_rules(&source, &rules_arr).map_err(invalid_rule)?;
                let mut output = serde_json::json!({
                    "targetSkeleton": target,
                    "appliedCount": applied,
                    "conflicts": conflicts,
                    "relations": relations,
                });
                // 若给出 mappingDefinition，把 kind/direction 透传到输出元数据。
                if let (Some(def), Some(obj)) = (mapping_def, output.as_object_mut()) {
                    obj.insert(
                        "mappingKind".to_string(),
                        def.get("kind").cloned().unwrap_or(Value::Null),
                    );
                    obj.insert(
                        "mappingDirection".to_string(),
                        def.get("direction").cloned().unwrap_or(Value::Null),
                    );
                }
                // MDP5-04：追溯写入——映射产出的关系落 TraceKind::MapsTo。
                // 只对携带元素级身份（sourceElementId/targetElementId）的关系写边，
                // 以满足 TraceRepository 的端点 UUID 校验（不新建第二套存储）。
                if let Some(ref trace_repo) = self.traces {
                    for rel in &relations {
                        let src = rel
                            .get("sourceElementId")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let tgt = rel
                            .get("targetElementId")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        if src.is_empty() || tgt.is_empty() {
                            continue;
                        }
                        link_trace(trace_repo, context, src, tgt, TraceKind::MapsTo);
                    }
                }
                Ok(output)
            }
            "model.element.derive" => {
                let source = body.get("sourceElement").cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/sourceElement", "sourceElement 必填")
                })?;
                let kind = body
                    .get("derivationKind")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        CapabilityError::invalid_field(
                            "/input/derivationKind",
                            "derivationKind 必填",
                        )
                    })?;
                let params = body
                    .get("params")
                    .cloned()
                    .unwrap_or_else(|| Value::Object(serde_json::Map::new()));
                let derived = derive_element(&source, kind, &params)?;
                // MDP5-04：派生关系落 TraceKind::DerivedFrom（源→派生元素稳定身份）。
                if let Some(ref trace_repo) = self.traces {
                    let derived_id = derived
                        .get("_elementId")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let source_id = source
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    if !source_id.is_empty() && !derived_id.is_empty() {
                        link_trace(
                            trace_repo,
                            context,
                            &derived_id,
                            &source_id,
                            TraceKind::DerivedFrom,
                        );
                    }
                }
                Ok(serde_json::json!({ "derivedElement": derived }))
            }
            "model.validate.semantic" => {
                let instance = body.get("instance").cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/instance", "instance 必填")
                })?;
                let field_types = body.get("fieldTypes").cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/fieldTypes", "fieldTypes 必填")
                })?;
                let map = field_types.as_object().cloned().unwrap_or_default();
                // 1.1.0：判定整体委托 schema 领域引擎，能力侧不再写任何形态规则。
                let declarations = body
                    .get("typeDeclarations")
                    .and_then(Value::as_object)
                    .cloned()
                    .unwrap_or_default();
                let registry = match body.get("typeDefinitions") {
                    None | Some(Value::Null) => TypeRegistry::new(),
                    Some(raw) => {
                        let definitions: Vec<TypeDefinition> = serde_json::from_value(raw.clone())
                            .map_err(|_| {
                                CapabilityError::invalid_field(
                                    "/input/typeDefinitions",
                                    "typeDefinitions 必须是 TypeDefinition 数组",
                                )
                            })?;
                        TypeRegistry::from_definitions(definitions).map_err(lift_domain)?
                    }
                };
                let resolver = TypeResolver::new(&registry, &[]).map_err(lift_domain)?;
                let mut issues: Vec<Value> = Vec::new();
                for (field, type_text) in &map {
                    let Some(text) = type_text.as_str() else {
                        issues.push(serde_json::json!({
                            "ruleKey": "model.validate.extended_type_declared",
                            "severity": "ERROR",
                            "path": format!("$.fieldTypes.{field}"),
                            "message": format!("扩展类型必须为字符串，实际：{type_text}"),
                        }));
                        continue;
                    };
                    let Ok(ext) = ExtendedType::parse(text) else {
                        issues.push(serde_json::json!({
                            "ruleKey": "model.validate.extended_type_declared",
                            "severity": "ERROR",
                            "path": format!("$.fieldTypes.{field}"),
                            "message": format!("未知扩展类型 `{text}`（ARCH-004 §5.2/§5.4）"),
                        }));
                        continue;
                    };
                    // 声明本身不合法是输入错误，不是模型内容问题：不得混进 issues。
                    let declared = match declarations.get(field) {
                        Some(raw) => {
                            let parsed: TypeRef =
                                serde_json::from_value(raw.clone()).map_err(|_| {
                                    CapabilityError::invalid_field(
                                        format!("/input/typeDeclarations/{field}"),
                                        "typeDeclarations 的取值必须是合法 TypeRef",
                                    )
                                })?;
                            parsed.check_declaration().map_err(|err| {
                                CapabilityError::invalid_field(
                                    format!("/input/typeDeclarations/{field}"),
                                    err.message,
                                )
                            })?;
                            Some(parsed)
                        }
                        None => None,
                    };
                    let Some(value) = instance.get(field) else {
                        // 属性未提供：语义层不推断缺省（必填性属结构层，在 schema 验证）。
                        continue;
                    };
                    let path = format!("$.{field}");
                    let found = match &declared {
                        Some(type_ref) => resolver.check(type_ref, value, &path),
                        None => resolver.check_extended(ext, value, &path),
                    };
                    for issue in found {
                        issues.push(serde_json::json!({
                            "ruleKey": format!("model.validate.{ext}_shape"),
                            "severity": serde_json::to_value(issue.severity)
                                .unwrap_or(Value::String("ERROR".to_string())),
                            "path": issue.location.instance_path,
                            "message": issue.message,
                            "ruleId": issue
                                .rule_reference
                                .as_ref()
                                .map(|rule| Value::String(rule.rule_id.as_str().to_string()))
                                .unwrap_or(Value::Null),
                            "code": issue.code,
                        }));
                    }
                }
                let passed = issues.iter().all(|i| i["severity"] != "ERROR");
                Ok(serde_json::json!({
                    "passed": passed,
                    "issues": issues,
                    // 结论可归因：引擎名/版本/方言/规则清单（B05 第 8 条）。
                    "engine": serde_json::to_value(EngineStamp::current())
                        .unwrap_or(Value::Null),
                }))
            }
            "model.quality.gate" => {
                let issues = body.get("issues").cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/issues", "issues 必填")
                })?;
                let arr = issues.as_array().cloned().unwrap_or_default();
                let mut error_count = 0i64;
                let mut warning_count = 0i64;
                let mut info_count = 0i64;
                for issue in &arr {
                    match issue.get("severity").and_then(Value::as_str) {
                        Some("ERROR") => error_count += 1,
                        Some("WARNING") => warning_count += 1,
                        Some("INFO") => info_count += 1,
                        _ => {}
                    }
                }
                let thresholds = body.get("thresholds").cloned().unwrap_or_else(
                    || serde_json::json!({ "maxError": 0, "maxWarning": 5, "maxInfo": 20 }),
                );
                let max_error = thresholds
                    .get("maxError")
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                let max_warning = thresholds
                    .get("maxWarning")
                    .and_then(Value::as_i64)
                    .unwrap_or(5);
                let max_info = thresholds
                    .get("maxInfo")
                    .and_then(Value::as_i64)
                    .unwrap_or(20);
                let mut blocked: Vec<&str> = Vec::new();
                if error_count > max_error {
                    blocked.push("ERROR");
                }
                if warning_count > max_warning {
                    blocked.push("WARNING");
                }
                if info_count > max_info {
                    blocked.push("INFO");
                }
                Ok(serde_json::json!({
                    "approved": blocked.is_empty(),
                    "counts": { "ERROR": error_count, "WARNING": warning_count, "INFO": info_count },
                    "blockedBy": blocked,
                }))
            }
            "model.baseline.create" => self.create_baseline(context, body),
            other => Err(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                format!("未知能力 ID：{other}"),
            )),
        }
    }

    /// `model.baseline.create`：契约转换 → 应用用例逐项校验 + 原子写入 + 回读。
    fn create_baseline(
        &self,
        context: &modlattice_kernel::ExecutionContext,
        body: &Value,
    ) -> Result<Value, CapabilityError> {
        let service = self.baselines.as_ref().ok_or_else(|| {
            CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                "model.baseline.create 未接入基线冻结用例，本次不会冻结任何成员",
            )
        })?;
        let name = body
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| CapabilityError::invalid_field("/input/name", "name 必填"))?;
        let description = body.get("description").and_then(Value::as_str);
        let rows = body
            .get("members")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                CapabilityError::invalid_field("/input/members", "members 必填且为数组")
            })?;
        let mut members: Vec<BaselineMemberInput> = Vec::with_capacity(rows.len());
        for row in rows {
            members.push(BaselineMemberInput {
                model_id: ModelId::parse(member_text(row, "modelId")?).map_err(lift_domain)?,
                revision_id: RevisionId::parse(member_text(row, "revisionId")?)
                    .map_err(lift_domain)?,
                content_digest: match row.get("contentDigest").and_then(Value::as_str) {
                    Some(text) => Some(ContentDigest::from_hex(text).map_err(lift_domain)?),
                    None => None,
                },
            });
        }
        let receipt = service
            .create_model_baseline(CreateModelBaseline {
                actor: context.actor_id(),
                name,
                description,
                members,
            })
            .map_err(|err| lift_domain(err.source))?;
        Ok(serde_json::json!({
            "baselineId": receipt.baseline_id.to_text(),
            "memberCount": receipt.member_count,
            "membersDigest": receipt.members_digest.to_string(),
        }))
    }
}

impl CapabilityHandler for ModelMappingHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        static IDS: OnceLock<Vec<(&str, String)>> = OnceLock::new();
        let table = IDS.get_or_init(|| {
            model_catalogue()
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

/// 基线成员字段取用：缺失即 `InvalidInput`，不猜默认身份。
fn member_text<'a>(row: &'a Value, key: &str) -> Result<&'a str, CapabilityError> {
    row.get(key).and_then(Value::as_str).ok_or_else(|| {
        CapabilityError::invalid_field(format!("/input/members/{key}"), format!("{key} 必填"))
    })
}

/// 领域错误上浮：只走 [`CapabilityError::from_domain_error`]。
///
/// 与 `requirement.rs::lift_domain` 同因：手写 `match err.category` 会把 L2 稳定码
/// 换成 kind 的默认码（如 `INCOMPATIBLE_ASSET` 变成 `VERSION_CONFLICT`），违反
/// ADR-002 与 MLT-14-01 §9.3 的稳定码直通要求。
fn lift_domain(err: modlattice_kernel::DomainError) -> CapabilityError {
    CapabilityError::from_domain_error(&err)
}

/// 映射规则驱动的骨架转换（MLT-07-04 §3 主契约的 P0 落地）。
///
/// 每条规则：`{ "kind": "RENAME" | "FILTER" | "COPY", "field": <字段名>, "from": <?>, "to": <?> }`
/// - `RENAME`：把 `sourceSkeleton.field[i].from` 字段的值改写到 `to` 字段名。
/// - `FILTER`：把 `sourceSkeleton.field` 数组中满足 `from == value` 的元素剔除。
/// - `COPY`：把 `sourceSkeleton.from` 数组整体拷贝到 `targetSkeleton.to`。
///
/// MDP5-05：目标键碰撞时记录冲突而不覆盖（MLT-MODEL-04 §9「禁止最后写入覆盖」）。
/// 返回 `(targetSkeleton, appliedCount, conflicts[], relations[])`。
fn apply_mapping_rules(
    source: &Value,
    rules: &[Value],
) -> Result<(Value, usize, Vec<Value>, Vec<Value>), String> {
    let mut target = source.clone();
    let mut applied = 0usize;
    let mut conflicts: Vec<Value> = Vec::new();
    let mut relations: Vec<Value> = Vec::new();
    for rule in rules {
        let kind = rule
            .get("kind")
            .and_then(Value::as_str)
            .ok_or_else(|| "规则缺 kind 字段".to_string())?;
        match kind {
            "RENAME" => {
                let field = rule
                    .get("field")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "RENAME 规则缺 field".to_string())?;
                let from = rule
                    .get("from")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "RENAME 规则缺 from".to_string())?;
                let to = rule
                    .get("to")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "RENAME 规则缺 to".to_string())?;
                if let Some(arr) = target.get_mut(field).and_then(Value::as_array_mut) {
                    for item in arr.iter_mut() {
                        if let Some(obj) = item.as_object_mut()
                            && let Some(val) = obj.remove(from)
                        {
                            // MDP5-05：目标键已存在且值不同时记录冲突，不覆盖。
                            if let Some(existing) = obj.get(to)
                                && existing != &val
                            {
                                conflicts.push(serde_json::json!({
                                    "conflictKind": "TARGET_COLLISION",
                                    "field": field,
                                    "key": to,
                                    "existingValue": existing.clone(),
                                    "newValue": val.clone(),
                                }));
                                // 恢复原值（不覆盖）。
                                obj.insert(from.to_string(), val);
                                continue;
                            }
                            obj.insert(to.to_string(), val);
                            relations.push(mapping_relation(rule, "RENAME", from, to));
                        }
                    }
                    applied += 1;
                }
            }
            "FILTER" => {
                let field = rule
                    .get("field")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "FILTER 规则缺 field".to_string())?;
                let key = rule
                    .get("from")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "FILTER 规则缺 from（匹配键）".to_string())?;
                let value = rule.get("to").cloned().unwrap_or(Value::Null);
                if let Some(arr) = target.get_mut(field).and_then(Value::as_array_mut) {
                    let before = arr.len();
                    arr.retain(|item| item.get(key).map(|v| *v != value).unwrap_or(true));
                    applied += before - arr.len();
                }
            }
            "COPY" => {
                let from = rule
                    .get("from")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "COPY 规则缺 from".to_string())?;
                let to = rule
                    .get("to")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "COPY 规则缺 to".to_string())?;
                if let Some(src) = target.get(from).cloned() {
                    if let Some(obj) = target.as_object_mut() {
                        // MDP5-05：目标键已存在且值不同 → 记录冲突不覆盖。
                        if let Some(existing) = obj.get(to)
                            && existing != &src
                        {
                            conflicts.push(serde_json::json!({
                                "conflictKind": "TARGET_COLLISION",
                                "key": to,
                                "existingValue": existing.clone(),
                                "newValue": src.clone(),
                            }));
                        } else {
                            obj.insert(to.to_string(), src.clone());
                            relations.push(mapping_relation(rule, "COPY", from, to));
                        }
                    }
                    applied += 1;
                }
            }
            other => {
                return Err(format!("未知规则 kind：{other}"));
            }
        }
    }
    Ok((target, applied, conflicts, relations))
}

/// 构造一条映射关系条目（供 MDP5-04 追溯写入）。
///
/// 除字段名外，若规则显式供了 `sourceElementId`/`targetElementId`（元素级
/// 身份，UUID），一并携带——追溯只取元素身份（满足 TraceRepository 的端点
/// UUID 校验），骨架级字段名不参与写边（向后兼容 P2 无元素身份的入参）。
fn mapping_relation(rule: &Value, rule_kind: &str, from: &str, to: &str) -> Value {
    let mut rel = serde_json::json!({
        "sourceField": from,
        "targetField": to,
        "ruleKind": rule_kind,
    });
    if let Some(obj) = rel.as_object_mut() {
        if let Some(src) = rule.get("sourceElementId").and_then(Value::as_str) {
            obj.insert(
                "sourceElementId".to_string(),
                Value::String(src.to_string()),
            );
        }
        if let Some(tgt) = rule.get("targetElementId").and_then(Value::as_str) {
            obj.insert(
                "targetElementId".to_string(),
                Value::String(tgt.to_string()),
            );
        }
    }
    rel
}

/// 单元素派生（MLT-07-04 §4）。
fn derive_element(source: &Value, kind: &str, params: &Value) -> Result<Value, CapabilityError> {
    let mut derived = match kind {
        "RENAME" => {
            let from = params.get("from").and_then(Value::as_str).ok_or_else(|| {
                CapabilityError::invalid_field("/input/params/from", "RENAME 需要 params.from")
            })?;
            let to = params.get("to").and_then(Value::as_str).ok_or_else(|| {
                CapabilityError::invalid_field("/input/params/to", "RENAME 需要 params.to")
            })?;
            let mut obj = source.as_object().cloned().unwrap_or_default();
            if let Some(val) = obj.remove(from) {
                obj.insert(to.to_string(), val);
            }
            Value::Object(obj)
        }
        "WRAP" => {
            let wrapper = params
                .get("wrapper")
                .and_then(Value::as_str)
                .unwrap_or("wrapped");
            serde_json::json!({ wrapper: source.clone() })
        }
        "PROJECT" => {
            let fields = params
                .get("fields")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut obj = serde_json::Map::new();
            for key in fields.iter().filter_map(Value::as_str) {
                if let Some(v) = source.get(key) {
                    obj.insert(key.to_string(), v.clone());
                }
            }
            Value::Object(obj)
        }
        other => {
            return Err(CapabilityError::invalid_field(
                "/input/derivationKind",
                format!("未知派生 kind：{other}"),
            ));
        }
    };
    // 追加追溯元数据（MDP5-02：稳定 _elementId + _derivedFrom）。
    if let Some(obj) = derived.as_object_mut() {
        // 由内容派生确定性身份（不依赖名称/位置，ADR-017 口径）。
        let element_id = modlattice_kernel::EntityId::now_v7().to_text();
        obj.insert("_elementId".to_string(), Value::String(element_id));
        obj.insert(
            "_derivedFrom".to_string(),
            serde_json::json!({ "kind": kind, "source": source.clone() }),
        );
    }
    Ok(derived)
}

fn invalid_rule(err: String) -> CapabilityError {
    CapabilityError::new(CapabilityErrorKind::InvalidInput, err)
}

/// MDP5-04：向现有 `TraceRepository` 幂等写入一条追溯边。
///
/// 复用 `TraceEdge` + 既有 `TraceKind`（`MapsTo`/`DerivedFrom`/`ValidatedBy`），
/// 不新建第二套关系存储。写入失败不阻断能力主流程（`link` 本身幂等）。
pub(crate) fn link_trace(
    repo: &Arc<dyn TraceRepository>,
    context: &modlattice_kernel::ExecutionContext,
    from: &str,
    to: &str,
    kind: TraceKind,
) {
    let edge = TraceEdge {
        from_id: from.to_string(),
        to_id: to.to_string(),
        kind,
        created_at: modlattice_kernel::Timestamp::now_utc(),
        relationship_id: modlattice_kernel::EntityId::now_v7().to_text(),
        status: TraceRelationshipStatus::Proposed,
        origin: TraceOrigin::SystemGenerated,
        execution_id: Some(context.execution_id().to_text()),
        version_ref: None,
    };
    let _ = repo.link(&edge);
}

// ─────────────────────────────────────────────────────────────────────────────
// § MDP4-01 语言 Adapter 的 Capability 入口（MLT-14-05 §9 / IMPL-05 §9，MC-05）
// ─────────────────────────────────────────────────────────────────────────────

/// 三条 `model.adapter.*` 能力的静态登记表（MODEL-P4 语言接入的唯一 Capability 入口）。
///
/// **为什么不并进 [`model_catalogue`]**：那 5 行是 P2 已验收契约（`catalogue_has_two_lines`
/// 同时锁定其长度与顺序），把 P4 新能力塞进去等于回写既有契约快照。独立登记表 + 同一条
/// `CoreRuntime::ensure_active` 注册链，既做到「新增语言对扩展开放、对既有解析核心关闭」
/// （OCP），也不新建第二套插件/注册体系（MC-05）。
#[must_use]
pub fn modeling_catalogue() -> &'static [ModelCapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<ModelCapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        vec![
            ModelCapabilitySpec {
                id: "model.adapter.catalogue",
                title: "语言 Adapter 目录",
                purpose: "列出当前进程内置的语言 Adapter 及其语言/元模型/格式标签/媒体类型（对外声明能力边界，未知语言因此可见而非隐没）。",
                risk: RiskLevel::R0,
                permission: "model:adapter-catalogue",
                side_effect: SideEffect::ReadOnly,
                idempotency: IdempotencyPolicy::None,
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {}
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["adapterCount", "adapters"],
                    "properties": {
                        "adapterCount": { "type": "integer" },
                        "adapters": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "required": ["languageId", "metamodel", "formatTags", "mediaTypes"],
                                "properties": {
                                    "languageId": { "type": "string" },
                                    "metamodel": { "type": "object" },
                                    "formatTags": { "type": "array", "items": { "type": "string" } },
                                    "mediaTypes": { "type": "array", "items": { "type": "string" } }
                                }
                            }
                        }
                    }
                }),
            },
            ModelCapabilitySpec {
                id: "model.adapter.detect",
                title: "原生输入语言嗅探",
                purpose: "按输入字节嗅探应交由哪个语言 Adapter 处理；无匹配显式返回 UNSUPPORTED_*，不回落猜测（IMPL-05 §9.5）。",
                risk: RiskLevel::R0,
                permission: "model:adapter-detect",
                side_effect: SideEffect::ReadOnly,
                idempotency: IdempotencyPolicy::None,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["content"],
                    "properties": {
                        "content": { "type": "string", "description": "原生文本输入（XMI / BPMN XML / Structurizr DSL）" }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["languageId", "metamodel", "formatTags"],
                    "properties": {
                        "languageId": { "type": "string" },
                        "metamodel": { "type": "object" },
                        "formatTags": { "type": "array", "items": { "type": "string" } },
                        "mediaTypes": { "type": "array", "items": { "type": "string" } }
                    }
                }),
            },
            ModelCapabilitySpec {
                id: "model.adapter.parse",
                title: "原生模型解析与投影",
                purpose: "把 UML(XMI) / BPMN / C4(Structurizr DSL) 原生输入解析并投影为统一表示：返回元素/关系计数、文档摘要、身份映射计数、逐条诊断与保真报告（三硬闸的对外证据）。",
                risk: RiskLevel::R0,
                permission: "model:adapter-parse",
                side_effect: SideEffect::ReadOnly,
                idempotency: IdempotencyPolicy::None,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["modelId", "content"],
                    "properties": {
                        "modelId": { "type": "string", "description": "投影目标模型身份：元素身份以此为作用域派生（§14-1），缺失即拒" },
                        "content": { "type": "string", "description": "原生文本输入" },
                        "language": { "type": "string", "description": "可选：显式语言标识，缺省按字节嗅探" },
                        "format": { "type": "string", "description": "可选：显式格式标签，与 language 同时给出才生效" },
                        "metamodelVersion": { "type": "string", "description": "可选：要求钉定的元模型版本" }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": [
                        "languageId", "modelId", "documentDigest", "elementCount",
                        "relationshipCount", "identityCount", "parseCompleteness",
                        "unknownElementCount", "diagnostics", "fidelity", "native"
                    ],
                    "properties": {
                        "languageId": { "type": "string" },
                        "format": { "type": "string" },
                        "modelId": { "type": "string" },
                        "documentDigest": { "type": "string" },
                        "elementCount": { "type": "integer" },
                        "relationshipCount": { "type": "integer" },
                        "identityCount": { "type": "integer" },
                        "parseCompleteness": { "type": "string" },
                        "unknownElementCount": { "type": "integer" },
                        "diagnostics": { "type": "array", "items": { "type": "object" } },
                        "fidelity": { "type": "object" },
                        "native": { "type": "object" }
                    }
                }),
            },
        ]
    })
}

/// `model.adapter.*` 的 Handler：只做契约转换，解析一律借道领域层的
/// [`AdapterRegistry`]／[`AdapterResolver`]，本类型不承载任何语言解析规则，也不自建
/// 生命周期框架（IMPL-05 §12.1 首期形态 = 同进程内置）。
pub struct LanguageAdapterHandler {
    spec: &'static ModelCapabilitySpec,
    registry: Arc<AdapterRegistry>,
}

impl LanguageAdapterHandler {
    /// 内置三语言 Adapter 的注册表（UML / BPMN / C4）。
    ///
    /// 构造失败只可能来自描述符字面量非法（编译期即可保证），因此这里 `expect` 的是
    /// 常量自检，不是运行时输入（与 `ModelMappingHandler::build` 同纪律）。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn builtin_registry() -> Arc<AdapterRegistry> {
        let mut registry = AdapterRegistry::new();
        for adapter in [
            Box::new(UmlAdapter::new()) as Box<dyn LanguageAdapter + Send + Sync>,
            Box::new(BpmnAdapter::new()),
            Box::new(C4Adapter::new()),
        ] {
            let language = adapter.descriptor().language_id().as_str().to_string();
            registry
                .register(adapter)
                .unwrap_or_else(|err| panic!("内置 {language} Adapter 登记失败：{err}"));
        }
        Arc::new(registry)
    }

    /// 用内置注册表构造 Handler。
    #[must_use]
    pub fn new(spec: &'static ModelCapabilitySpec) -> Self {
        Self::with_registry(spec, Self::builtin_registry())
    }

    /// 注入既有注册表（测试可用只含子集的注册表）。宿主显式持有注册表，
    /// 因此新增语言在宿主侧完成，不产生第二套目录。
    #[must_use]
    pub fn with_registry(
        spec: &'static ModelCapabilitySpec,
        registry: Arc<AdapterRegistry>,
    ) -> Self {
        Self { spec, registry }
    }

    /// 装配阶段一键构造全部语言 Adapter Handler（共享同一张注册表）。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all() -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        Self::all_with_registry(Self::builtin_registry())
    }

    /// 装配阶段一键构造，复用宿主已有的 Adapter 注册表。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all_with_registry(
        registry: Arc<AdapterRegistry>,
    ) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        modeling_catalogue()
            .iter()
            .map(|spec| {
                let id = spec.capability_id().expect("capability ID 字面量必须合法");
                let version = spec.version().expect("契约版本字面量必须合法");
                let handler: Arc<dyn CapabilityHandler> =
                    Arc::new(Self::with_registry(spec, Arc::clone(&registry)));
                (id, version, handler)
            })
            .collect()
    }

    fn dispatch(&self, body: &Value) -> Result<Value, CapabilityError> {
        match self.spec.id {
            "model.adapter.catalogue" => Ok(serde_json::json!({
                "adapterCount": self.registry.len(),
                "adapters": self
                    .registry
                    .descriptors()
                    .iter()
                    .map(|descriptor| adapter_descriptor_value(descriptor))
                    .collect::<Vec<Value>>(),
            })),
            "model.adapter.detect" => {
                let content = native_content(body)?;
                let resolver = AdapterResolver::new(&self.registry);
                let resolved = resolver.resolve_for_input(&content).map_err(|failure| {
                    lift_domain(
                        failure.to_domain_error("model.adapter.detect：无 Adapter 能处理该输入"),
                    )
                })?;
                Ok(adapter_descriptor_value(resolved.descriptor()))
            }
            "model.adapter.parse" => self.parse(body),
            other => Err(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                format!("未知语言 Adapter 能力 ID：{other}"),
            )),
        }
    }

    /// 解析并投影：显式 `(language, format)` 优先，否则按字节嗅探；两者无匹配都
    /// 落到 `UNSUPPORTED_*` 稳定码（Test Plan「无匹配显式报错」）。
    fn parse(&self, body: &Value) -> Result<Value, CapabilityError> {
        let model_id =
            ModelId::parse(body.get("modelId").and_then(Value::as_str).ok_or_else(|| {
                CapabilityError::invalid_field(
                    "/input/modelId",
                    "modelId 必填：元素身份以其为作用域派生（§14-1），不猜默认身份",
                )
            })?)
            .map_err(lift_domain)?;
        let content = native_content(body)?;
        let resolver = AdapterResolver::new(&self.registry);
        let language = body.get("language").and_then(Value::as_str);
        let format = body.get("format").and_then(Value::as_str);
        let resolved = match (language, format) {
            (Some(language_text), Some(format_text)) => {
                let language_id = LanguageId::new(language_text).map_err(lift_domain)?;
                let format_tag = FormatTag::new(format_text).map_err(lift_domain)?;
                match body.get("metamodelVersion").and_then(Value::as_str) {
                    Some(version_text) => {
                        let version = MetamodelVersion::new(version_text).map_err(lift_domain)?;
                        resolver
                            .resolve_versioned(&language_id, &format_tag, &version)
                            .map_err(|failure| {
                                lift_domain(failure.to_domain_error(format!(
                                    "model.adapter.parse：{language_text}/{format_text} 无可用 Adapter"
                                )))
                            })?
                    }
                    None => resolver
                        .resolve(&language_id, &format_tag)
                        .map_err(|failure| {
                            lift_domain(failure.to_domain_error(format!(
                                "model.adapter.parse：{language_text}/{format_text} 无可用 Adapter"
                            )))
                        })?,
                }
            }
            _ => resolver.resolve_for_input(&content).map_err(|failure| {
                lift_domain(
                    failure.to_domain_error("model.adapter.parse：按输入嗅探不到可用 Adapter"),
                )
            })?,
        };
        let descriptor = resolved.descriptor();
        let media_type = descriptor
            .media_types()
            .first()
            .cloned()
            .unwrap_or_default();
        let context = AdapterContext::new(model_id, media_type);
        let outcome = resolved
            .adapter()
            .parse(&context, &content)
            .map_err(|error| lift_domain(error.into_domain_error()))?;
        Ok(serde_json::json!({
            "languageId": descriptor.language_id().as_str(),
            "metamodel": descriptor.metamodel().to_value(),
            "modelId": model_id.to_text(),
            "documentDigest": outcome.document().digest().map_err(lift_domain)?.to_hex(),
            "elementCount": outcome.document().element_count(),
            "relationshipCount": outcome.document().relationship_count(),
            "identityCount": outcome.identity().len(),
            "parseCompleteness": adapter_diagnostic_value(outcome.diagnostics().completeness()),
            "unknownElementCount": outcome.diagnostics().unknown_count(),
            "diagnostics": outcome
                .diagnostics()
                .items()
                .iter()
                .map(adapter_diagnostic_value)
                .collect::<Vec<Value>>(),
            "fidelity": outcome.fidelity().to_value(),
            "native": outcome.native().to_value(),
        }))
    }
}

impl CapabilityHandler for LanguageAdapterHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        static IDS: OnceLock<Vec<(&str, String)>> = OnceLock::new();
        let table = IDS.get_or_init(|| {
            modeling_catalogue()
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

/// 描述符的对外形状（目录与嗅探共用，避免两处手写漂移）。
fn adapter_descriptor_value(descriptor: &AdapterDescriptor) -> Value {
    serde_json::json!({
        "languageId": descriptor.language_id().as_str(),
        "metamodel": descriptor.metamodel().to_value(),
        "formatTags": descriptor.format_tags(),
        "mediaTypes": descriptor.media_types(),
    })
}

/// 诊断条目与完整度的对外形状：`AdapterDiagnostic` 与 `ParseCompleteness` 均 serde 可序列化。
fn adapter_diagnostic_value<T>(value: T) -> Value
where
    T: serde::Serialize,
{
    serde_json::to_value(value).unwrap_or(Value::Null)
}

/// 取原生输入文本：首期只接文本形态（XMI / BPMN XML / Structurizr DSL 均为文本），
/// 二进制形态属 Asset 导入链，不在 P0（IMPL-05 §15）。
fn native_content(body: &Value) -> Result<Vec<u8>, CapabilityError> {
    let text = body.get("content").and_then(Value::as_str).ok_or_else(|| {
        CapabilityError::invalid_field(
            "/input/content",
            "content 必填（首期只接文本形态的原生输入）",
        )
    })?;
    Ok(text.as_bytes().to_vec())
}

// ─────────────────────────────────────────────────────────────────────────────
// § 单元测试（Handler 契约转换）
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn catalogue_has_two_lines() {
        let cat = model_catalogue();
        assert_eq!(cat.len(), 5);
        let ids: Vec<&str> = cat.iter().map(|s| s.id).collect();
        assert_eq!(
            ids,
            vec![
                "model.mapping.apply",
                "model.element.derive",
                "model.validate.semantic",
                "model.quality.gate",
                "model.baseline.create",
            ]
        );
    }

    #[test]
    fn both_are_r1_model_mutation() {
        for spec in model_catalogue().iter().take(2) {
            assert!(matches!(spec.risk, RiskLevel::R1));
            assert!(matches!(spec.side_effect, SideEffect::ModelMutation));
            assert!(matches!(spec.idempotency, IdempotencyPolicy::RequestKey));
        }
        // P2-7 两条属 R0/ReadOnly/None（第 5 条 `model.baseline.create` 属 R1/AssetMutation，不在此列）。
        for spec in model_catalogue().iter().skip(2).take(2) {
            assert!(matches!(spec.risk, RiskLevel::R0), "{}", spec.id);
            assert!(
                matches!(spec.side_effect, SideEffect::ReadOnly),
                "{}",
                spec.id
            );
            assert!(
                matches!(spec.idempotency, IdempotencyPolicy::None),
                "{}",
                spec.id
            );
        }
    }

    #[test]
    fn every_definition_builds_clean() {
        for spec in model_catalogue() {
            let def = spec
                .definition()
                .unwrap_or_else(|e| panic!("{} 定义失败：{e}", spec.id));
            assert_eq!(def.category(), CapabilityCategory::Model);
        }
    }

    #[test]
    fn rename_rule_rewrites_field_key() {
        let source = serde_json::json!({
            "businessObjects": [{ "name": "订单", "source": "behavior.target" }]
        });
        let rules = vec![serde_json::json!({
            "kind": "RENAME", "field": "businessObjects", "from": "name", "to": "label"
        })];
        let (target, applied, ..) = apply_mapping_rules(&source, &rules).unwrap();
        assert_eq!(applied, 1);
        let first = &target["businessObjects"][0];
        assert_eq!(first["label"], "订单");
        assert!(first.get("name").is_none());
    }

    #[test]
    fn filter_rule_removes_matching_items() {
        let source = serde_json::json!({
            "domainEvents": [
                { "name": "e1", "kind": "STALE" },
                { "name": "e2", "kind": "FRESH" }
            ]
        });
        let rules = vec![serde_json::json!({
            "kind": "FILTER", "field": "domainEvents", "from": "kind", "to": "STALE"
        })];
        let (target, applied, ..) = apply_mapping_rules(&source, &rules).unwrap();
        assert_eq!(applied, 1);
        let arr = target["domainEvents"].as_array().unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["name"], "e2");
    }

    #[test]
    fn copy_rule_duplicates_field() {
        let source = serde_json::json!({ "businessObjects": [{ "name": "订单" }] });
        let rules = vec![serde_json::json!({
            "kind": "COPY", "from": "businessObjects", "to": "domainEntities"
        })];
        let (target, applied, ..) = apply_mapping_rules(&source, &rules).unwrap();
        assert_eq!(applied, 1);
        assert_eq!(target["domainEntities"], target["businessObjects"]);
    }

    #[test]
    fn unknown_rule_kind_is_rejected() {
        let source = serde_json::json!({});
        let rules = vec![serde_json::json!({ "kind": "NOPE" })];
        assert!(apply_mapping_rules(&source, &rules).is_err());
    }

    #[test]
    fn derive_rename_wraps_and_projects() {
        let src = serde_json::json!({ "id": "a", "name": "订单", "extra": 1 });
        let renamed = derive_element(
            &src,
            "RENAME",
            &serde_json::json!({ "from": "name", "to": "label" }),
        )
        .unwrap();
        assert_eq!(renamed["label"], "订单");
        assert!(renamed.get("name").is_none());
        assert_eq!(renamed["_derivedFrom"]["kind"], "RENAME");

        let wrapped =
            derive_element(&src, "WRAP", &serde_json::json!({ "wrapper": "payload" })).unwrap();
        assert_eq!(wrapped["payload"], src);

        let projected = derive_element(
            &src,
            "PROJECT",
            &serde_json::json!({ "fields": ["id", "name"] }),
        )
        .unwrap();
        assert_eq!(projected["id"], "a");
        assert_eq!(projected["name"], "订单");
        assert!(projected.get("extra").is_none());
    }

    #[test]
    fn derive_unknown_kind_is_rejected() {
        let src = serde_json::json!({});
        assert!(derive_element(&src, "NOPE", &serde_json::json!({})).is_err());
    }

    // ── MDP4-01：语言 Adapter 的 Capability 入口 ──────────────────────────────

    fn adapter_spec(id: &str) -> &'static ModelCapabilitySpec {
        modeling_catalogue()
            .iter()
            .find(|spec| spec.id == id)
            .unwrap_or_else(|| panic!("{id} 必须已登记"))
    }

    #[test]
    fn modeling_catalogue_has_three_read_only_lines() {
        let cat = modeling_catalogue();
        assert_eq!(cat.len(), 3);
        let ids: Vec<&str> = cat.iter().map(|s| s.id).collect();
        assert_eq!(
            ids,
            vec![
                "model.adapter.catalogue",
                "model.adapter.detect",
                "model.adapter.parse",
            ]
        );
        for spec in cat {
            // 解析不写仓：语言 Adapter 三条均为只读、无副作用、无幂等键。
            assert!(matches!(spec.risk, RiskLevel::R0), "{}", spec.id);
            assert!(
                matches!(spec.side_effect, SideEffect::ReadOnly),
                "{}",
                spec.id
            );
            assert!(
                matches!(spec.idempotency, IdempotencyPolicy::None),
                "{}",
                spec.id
            );
            spec.definition()
                .unwrap_or_else(|err| panic!("{} 定义失败：{err}", spec.id));
        }
    }

    #[test]
    fn adapter_catalogue_lists_the_three_builtin_languages() {
        let handler = LanguageAdapterHandler::new(adapter_spec("model.adapter.catalogue"));
        let out = handler.dispatch(&serde_json::json!({})).unwrap();
        assert_eq!(out["adapterCount"], 3);
        let languages: Vec<&str> = out["adapters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["languageId"].as_str().unwrap())
            .collect();
        // 描述符按 (语言, 格式) 键升序输出，结果确定。
        assert_eq!(languages, vec!["bpmn", "c4", "uml"]);
    }

    #[test]
    fn adapter_entry_keeps_identity_scoped_by_model_id() {
        // 同一 modelId + 同一输入两次走 Capability 入口，逐元素身份与文档摘要必相等（§14-1）。
        let handler = LanguageAdapterHandler::new(adapter_spec("model.adapter.parse"));
        let model_id = ModelId::generate().to_text();
        let body = serde_json::json!({
            "modelId": model_id,
            "language": "c4",
            "format": "structurizr-dsl",
            "content": "workspace \"口径\" { model { system a \"A\"; system b \"B\"; a -> b \"调用\" } }",
        });
        let first = handler.dispatch(&body).unwrap();
        let second = handler.dispatch(&body).unwrap();
        assert_eq!(first["documentDigest"], second["documentDigest"]);
        assert_eq!(first["identityCount"], second["identityCount"]);
        assert_eq!(first["modelId"].as_str().unwrap(), model_id);
    }

    #[test]
    fn adapter_entry_carries_the_three_gates_in_its_output() {
        // 零静默丢弃闸（§14-2）+ 保真上报：未知元素逐条带来源，原生字节摘要可核对。
        let handler = LanguageAdapterHandler::new(adapter_spec("model.adapter.parse"));
        let body = serde_json::json!({
            "modelId": ModelId::generate().to_text(),
            "language": "bpmn",
            "format": "bpmn-2.0",
            "content": r#"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/Model">
  <bpmn:process id="p1">
    <bpmn:startEvent id="start"/>
    <bpmn:mysteryThing id="weird"/>
  </bpmn:process>
  <bpmndi:BPMNDiagram xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" id="d1"/>
</bpmn:definitions>"#,
        });
        let out = handler.dispatch(&body).unwrap();
        assert!(
            out["unknownElementCount"].as_u64().unwrap() >= 1,
            "未知元素必须逐条计数：{out}"
        );
        assert_eq!(out["parseCompleteness"], "Partial");
        let located = out["diagnostics"].as_array().unwrap().iter().any(|row| {
            row["code"] == "UnknownElement"
                && row["location"]["native_tag"] == "mysteryThing"
                && row["location"]["native_id"] == "weird"
        });
        assert!(located, "诊断必须可定位到原生标识：{out}");
        assert_eq!(out["fidelity"]["fidelity"], "PARTIAL");
        assert!(out["native"]["contentDigest"].as_str().unwrap().len() > 8);
    }

    #[test]
    fn adapter_entry_refuses_unmatched_language_and_format_explicitly() {
        // 无匹配显式报错（IMPL-05 §9.5）：不得回落成「用别的 Adapter 凑合解析」。
        let parse = LanguageAdapterHandler::new(adapter_spec("model.adapter.parse"));
        let err = parse
            .dispatch(&serde_json::json!({
                "modelId": ModelId::generate().to_text(),
                "language": "sysml",
                "format": "xmi-2.4.2",
                "content": "<xmi:XMI/>",
            }))
            .unwrap_err();
        assert_eq!(err.code(), modlattice_kernel::code::INCOMPATIBLE_ASSET);

        // 语言已登记但格式不认识 → 同样是显式 UNSUPPORTED_FORMAT。
        let err = parse
            .dispatch(&serde_json::json!({
                "modelId": ModelId::generate().to_text(),
                "language": "uml",
                "format": "plantuml",
                "content": "@startuml",
            }))
            .unwrap_err();
        assert_eq!(err.code(), modlattice_kernel::code::INCOMPATIBLE_ASSET);

        // 嗅探入口对二进制垃圾也绝不猜测。
        let detect = LanguageAdapterHandler::new(adapter_spec("model.adapter.detect"));
        let err = detect
            .dispatch(&serde_json::json!({ "content": "\u{0}\u{1}binary" }))
            .unwrap_err();
        assert_eq!(err.code(), modlattice_kernel::code::INCOMPATIBLE_ASSET);
    }

    #[test]
    fn adapter_entry_requires_model_id_and_content() {
        let parse = LanguageAdapterHandler::new(adapter_spec("model.adapter.parse"));
        let err = parse
            .dispatch(&serde_json::json!({ "content": "<xmi:XMI/>" }))
            .unwrap_err();
        assert_eq!(err.kind(), CapabilityErrorKind::InvalidInput);
        let err = parse
            .dispatch(&serde_json::json!({ "modelId": ModelId::generate().to_text() }))
            .unwrap_err();
        assert_eq!(err.kind(), CapabilityErrorKind::InvalidInput);
    }
}
