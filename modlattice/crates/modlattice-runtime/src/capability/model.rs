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
}

impl ModelMappingHandler {
    /// 为指定能力规格构造 Handler（无基线端口）。
    #[must_use]
    pub fn new(spec: &'static ModelCapabilitySpec) -> Self {
        Self {
            spec,
            baselines: None,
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
                let (target, applied) =
                    apply_mapping_rules(&source, &rules_arr).map_err(invalid_rule)?;
                Ok(serde_json::json!({
                    "targetSkeleton": target,
                    "appliedCount": applied,
                }))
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
fn apply_mapping_rules(source: &Value, rules: &[Value]) -> Result<(Value, usize), String> {
    let mut target = source.clone();
    let mut applied = 0usize;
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
                            obj.insert(to.to_string(), val);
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
                        obj.insert(to.to_string(), src);
                    }
                    applied += 1;
                }
            }
            other => {
                return Err(format!("未知规则 kind：{other}"));
            }
        }
    }
    Ok((target, applied))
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
    // 追加追溯元数据。
    if let Some(obj) = derived.as_object_mut() {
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
        let (target, applied) = apply_mapping_rules(&source, &rules).unwrap();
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
        let (target, applied) = apply_mapping_rules(&source, &rules).unwrap();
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
        let (target, applied) = apply_mapping_rules(&source, &rules).unwrap();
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
}
