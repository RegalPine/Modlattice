//! P0 收口 B06：工程生成能力侧薄适配与发布（ARCH-006 §8.1、MLT-08-04 §4~§5）。
//!
//! ## 职责边界（IMPL-02 §4.8：装配层不承载业务规则）
//!
//! 本文件只做**契约转换 + 领域引擎委托**，不复制任何生成规则：
//! - `engineering.plan`：把入参反序列化为 [`GenerationRequest`] 与 [`PrototypeMapping`]，
//!   先跑 `request.validate()` 与 [`MappingValidator::validate`]（缺字段、缺映射、目标
//!   重复、模板引用缺失一律拒绝），再委托 [`GenerationPlanner::create_plan`] 产出确定性的
//!   计划投影。**只读、不落盘、不改工程**——真正的写侧由 `taskflow_scene` 的正式生成入口
//!   经 `RootedFs` + `ArtifactWriter` 完成（B06 §2/§4/§7）。
//!
//! 把「造计划」与「落盘」分成两条能力，是为了让计划可被审阅（Dry Run 语义，ADR-008 §Decision 3），
//! 也让「生成前置不满足即不产正式文件」这条 B06 §2 纪律在计划阶段就能被观测到。

use std::sync::{Arc, OnceLock};

use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityError, CapabilityErrorKind,
    CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput, CapabilityProvenance,
    CapabilityResult, CapabilityStatus, CapabilityVersion, ExecutionMode, IdempotencyPolicy,
    RiskLevel, SideEffect,
};
use modlattice_generation::{
    GenerationPlanner, GenerationRequest, MappingValidator, PrototypeMapping,
};
use serde_json::Value;

/// 工程能力契约版本。
pub const ENGINEERING_CAPABILITY_VERSION: &str = "1.0.0";

/// `engineering.*` 能力的静态规格。
pub struct EngineeringCapabilitySpec {
    /// 能力 ID 文本。
    pub id: &'static str,
    /// 一句话名称。
    pub title: &'static str,
    /// 用途说明。
    pub purpose: &'static str,
    /// 风险等级。
    pub risk: RiskLevel,
    /// 权限要求。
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

impl EngineeringCapabilitySpec {
    /// 解析后的能力标识。
    pub fn capability_id(&self) -> CapabilityResult<CapabilityId> {
        CapabilityId::parse(self.id).map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// 解析后的契约版本。
    pub fn version(&self) -> CapabilityResult<CapabilityVersion> {
        CapabilityVersion::parse(ENGINEERING_CAPABILITY_VERSION)
            .map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// Handler 自报身份。
    pub fn handler_id(&self) -> String {
        format!("engineering.handler.{}.v1", self.id.replace('.', "_"))
    }

    /// 派生正式 Definition。
    pub fn definition(&self) -> CapabilityResult<CapabilityDefinition> {
        CapabilityDefinition::builder(
            self.capability_id()?,
            self.title,
            self.purpose,
            CapabilityCategory::Engineering,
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
        .build()
        .map_err(|err| CapabilityError::from_domain_error(&err))
    }
}

/// `engineering.*` 能力登记表。
#[must_use]
pub fn engineering_catalogue() -> &'static [EngineeringCapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<EngineeringCapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        vec![EngineeringCapabilitySpec {
            id: "engineering.plan",
            title: "工程生成计划（Dry Run）",
            purpose: "按 MLT-08-04 §4/§5 校验生成请求与 Mapping，委托 GenerationPlanner 产出确定性计划投影：\
                缺字段、缺映射、目标重复、模板引用缺失一律拒绝且不产计划；只读不落盘（B06 §2/§3）。",
            risk: RiskLevel::R0,
            permission: "engineering:plan",
            side_effect: SideEffect::ReadOnly,
            idempotency: IdempotencyPolicy::None,
            input_schema: serde_json::json!({
                "type": "object",
                "required": ["request", "mapping"],
                "properties": {
                    "request": { "type": "object" },
                    "mapping": { "type": "object" }
                }
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "required": ["planId", "requestId", "planHash", "artifacts"],
                "properties": {
                    "planId": { "type": "string" },
                    "requestId": { "type": "string" },
                    "prototypeVersion": { "type": "string" },
                    "planHash": { "type": "string" },
                    "artifacts": { "type": "array" }
                }
            }),
        }]
    })
}

/// 工程能力 Handler：契约转换 + 委托 [`GenerationPlanner`]。
pub struct EngineeringCapabilityHandler {
    spec: &'static EngineeringCapabilitySpec,
}

impl EngineeringCapabilityHandler {
    /// 为指定能力规格构造 Handler。
    #[must_use]
    pub fn new(spec: &'static EngineeringCapabilitySpec) -> Self {
        Self { spec }
    }

    /// 装配阶段一键构造全部 Handler。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all() -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        engineering_catalogue()
            .iter()
            .map(|spec| {
                let id = spec.capability_id().expect("capability ID 字面量必须合法");
                let version = spec.version().expect("契约版本字面量必须合法");
                let handler: Arc<dyn CapabilityHandler> =
                    Arc::new(EngineeringCapabilityHandler::new(spec));
                (id, version, handler)
            })
            .collect()
    }

    fn dispatch(&self, body: &Value) -> Result<Value, CapabilityError> {
        match self.spec.id {
            "engineering.plan" => self.create_plan(body),
            other => Err(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                format!("未知能力 ID：{other}"),
            )),
        }
    }

    fn create_plan(&self, body: &Value) -> Result<Value, CapabilityError> {
        let request: GenerationRequest = parse_field(body, "request")?;
        let mapping: PrototypeMapping = parse_field(body, "mapping")?;

        // B06 §2：生成前逐项验证请求完整性；任一必需项缺失即不产计划。
        let request_errors = request.validate();
        if !request_errors.is_empty() {
            return Err(CapabilityError::invalid_field(
                "/input/request",
                format!("生成请求不完整：{}", request_errors.join("; ")),
            ));
        }
        // B06 §3：Mapping 完整性/目标/模板引用校验（缺映射、模板引用缺失直接拒绝）。
        let mapping_errors = MappingValidator::validate(&mapping);
        if !mapping_errors.is_empty() {
            return Err(CapabilityError::invalid_field(
                "/input/mapping",
                format!("Mapping 校验未过：{}", mapping_errors.join("; ")),
            ));
        }

        let plan = GenerationPlanner::create_plan(&request, &mapping).map_err(lift_domain)?;
        let artifacts: Vec<Value> = plan
            .artifacts
            .iter()
            .map(|artifact| {
                serde_json::json!({
                    "artifactId": artifact.artifact_id,
                    "targetPath": artifact.target_path,
                    "ownership": artifact.ownership,
                    "templateRef": artifact.template_ref,
                    "dependsOn": artifact.depends_on,
                })
            })
            .collect();
        Ok(serde_json::json!({
            "planId": plan.plan_id,
            "requestId": plan.request_id,
            "prototypeVersion": plan.prototype_version.as_str(),
            "planHash": plan.plan_hash,
            "artifacts": artifacts,
        }))
    }
}

impl CapabilityHandler for EngineeringCapabilityHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        static IDS: OnceLock<Vec<(&str, String)>> = OnceLock::new();
        let table = IDS.get_or_init(|| {
            engineering_catalogue()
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

/// 取一个必填对象字段并反序列化为目标类型；缺失或形状不符即 `InvalidInput`。
fn parse_field<T>(body: &Value, field: &str) -> Result<T, CapabilityError>
where
    T: serde::de::DeserializeOwned,
{
    let raw = body.get(field).cloned().ok_or_else(|| {
        CapabilityError::invalid_field(format!("/input/{field}"), format!("{field} 必填"))
    })?;
    serde_json::from_value(raw).map_err(|err| {
        CapabilityError::invalid_field(
            format!("/input/{field}"),
            format!("{field} 反序列化失败：{err}"),
        )
    })
}

/// 领域错误上浮：只走 [`CapabilityError::from_domain_error`]（稳定码直通，ADR-002）。
fn lift_domain(err: modlattice_kernel::DomainError) -> CapabilityError {
    CapabilityError::from_domain_error(&err)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn valid_request() -> GenerationRequest {
        GenerationRequest {
            request_id: "req-1".into(),
            project_id: "proj-1".into(),
            prototype_id: "com.example.web".into(),
            prototype_version: "1.0.0".into(),
            model_baseline_ref: "baseline-1".into(),
            mapping_ref: "map-1".into(),
            output_root: "/tmp/out".into(),
            dry_run: true,
            overwrite_policy: "SAFE_UPDATE".into(),
            parameters: Default::default(),
        }
    }

    fn valid_mapping() -> PrototypeMapping {
        PrototypeMapping {
            mapping_id: "map-1".into(),
            prototype_id: "com.example.web".into(),
            version: "1.0".into(),
            rules: vec![modlattice_generation::MappingRule {
                rule_id: "r-1".into(),
                name: "main".into(),
                input: modlattice_generation::InputSelector::ModelLayer {
                    layer: "implementation".into(),
                },
                target_type: modlattice_generation::TargetType::SourceFile,
                target_pattern: "src/main.rs".into(),
                transformation: None,
                template_ref: None,
                priority: 100,
                optional: false,
                condition: None,
            }],
            template_refs: Default::default(),
        }
    }

    fn body(request: &GenerationRequest, mapping: &PrototypeMapping) -> Value {
        serde_json::json!({
            "request": serde_json::to_value(request).unwrap(),
            "mapping": serde_json::to_value(mapping).unwrap(),
        })
    }

    #[test]
    fn catalogue_has_engineering_plan() {
        let cat = engineering_catalogue();
        assert_eq!(cat.len(), 1);
        assert_eq!(cat[0].id, "engineering.plan");
    }

    #[test]
    fn definition_builds_clean() {
        for spec in engineering_catalogue() {
            let def = spec
                .definition()
                .unwrap_or_else(|e| panic!("{} 定义失败：{e}", spec.id));
            assert_eq!(def.category(), CapabilityCategory::Engineering);
        }
    }

    #[test]
    fn plan_is_deterministic_and_projects_artifacts() {
        let handler = EngineeringCapabilityHandler::new(&engineering_catalogue()[0]);
        let first = handler
            .dispatch(&body(&valid_request(), &valid_mapping()))
            .unwrap();
        let second = handler
            .dispatch(&body(&valid_request(), &valid_mapping()))
            .unwrap();
        // 同输入必得同 planHash（B06 验收：确定输入 → 确定字节/确定计划）。
        assert_eq!(first["planHash"], second["planHash"]);
        assert_eq!(first["artifacts"].as_array().unwrap().len(), 1);
        assert_eq!(first["artifacts"][0]["artifactId"], "req-1-r-1");
    }

    #[test]
    fn incomplete_request_is_rejected_before_planning() {
        let handler = EngineeringCapabilityHandler::new(&engineering_catalogue()[0]);
        let mut req = valid_request();
        req.prototype_version.clear(); // §4.3：版本必填，不得隐式取最新。
        let err = handler
            .dispatch(&body(&req, &valid_mapping()))
            .expect_err("缺版本必须拒绝");
        assert!(matches!(err.kind(), CapabilityErrorKind::InvalidInput));
    }

    #[test]
    fn empty_mapping_rules_are_rejected() {
        let handler = EngineeringCapabilityHandler::new(&engineering_catalogue()[0]);
        let mut mapping = valid_mapping();
        mapping.rules.clear();
        let err = handler
            .dispatch(&body(&valid_request(), &mapping))
            .expect_err("缺映射规则必须拒绝");
        assert!(matches!(err.kind(), CapabilityErrorKind::InvalidInput));
    }

    #[test]
    fn missing_fields_are_rejected() {
        let handler = EngineeringCapabilityHandler::new(&engineering_catalogue()[0]);
        let err = handler
            .dispatch(&serde_json::json!({ "request": {} }))
            .expect_err("缺 mapping 必须拒绝");
        assert!(matches!(err.kind(), CapabilityErrorKind::InvalidInput));
    }
}
