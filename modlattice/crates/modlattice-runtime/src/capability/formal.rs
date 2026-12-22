//! `model.verify.formal` 能力装配（FVP4-05/06，三入口同源）。
//!
//! 注册**唯一**一条能力 [`formal_catalogue`]：`model.verify.formal`（R0 / [`CapabilityCategory::Model`]
//! / [`ExecutionMode::Synchronous`] / 契约 `1.0.0`）。REST/CLI/MCP 经既有 `CapabilityExecutionService`
//! 自动同源（FV-P4 计划 D3）——本 Handler 只做 JSON ↔ [`VerificationCommand`] 契约转换并转调注入的
//! [`VerificationService`]，判定逻辑一律在应用层，Handler 不重述规则（对齐 `capability/model.rs` 纪律）。

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use modlattice_application::verification::budget::EngineGate;
use modlattice_application::verification::{
    ObligationInput, VerificationCommand, VerificationService,
};
use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityError, CapabilityHandler, CapabilityId,
    CapabilityInput, CapabilityOutput, CapabilityProvenance, CapabilityResult, CapabilityStatus,
    CapabilityVersion, ExecutionMode, IdempotencyPolicy, RiskLevel, SideEffect,
};
use modlattice_formal::result_semantics::ResultSemanticEngine;
use modlattice_formal_engine::adapter::VerificationEngineAdapter;
use modlattice_formal_engine::probe::Z3Fingerprint;
use modlattice_formal_engine::z3::{UnavailableEngine, Z3Adapter};
use serde_json::Value;

use crate::worker::WorkerEngineProcess;

/// FV 能力契约版本（`model.verify.formal`）。
pub const FORMAL_CAPABILITY_VERSION: &str = "1.0.0";

/// `model.verify.formal` 的静态规格。
pub struct FormalCapabilitySpec {
    /// 能力 ID 文本。
    pub id: &'static str,
    /// 一句话名称。
    pub title: &'static str,
    /// 用途说明。
    pub purpose: &'static str,
    /// 输入契约。
    pub input_schema: Value,
    /// 输出契约。
    pub output_schema: Value,
}

impl FormalCapabilitySpec {
    /// 解析后的能力标识。
    pub fn capability_id(&self) -> CapabilityResult<CapabilityId> {
        CapabilityId::parse(self.id).map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// 解析后的契约版本。
    pub fn version(&self) -> CapabilityResult<CapabilityVersion> {
        CapabilityVersion::parse(FORMAL_CAPABILITY_VERSION)
            .map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// Handler 自报身份。
    pub fn handler_id(&self) -> String {
        format!("formal.handler.{}.v1", self.id.replace('.', "_"))
    }

    /// 派生正式 Definition（R0 / Model / Synchronous / 无副作用面）。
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
        .risk_level(RiskLevel::R0)
        .permission_requirement("model:verify-formal")
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(IdempotencyPolicy::RequestKey)
        .timeout_millis(120_000)
        .status(CapabilityStatus::Draft)
        .side_effect(SideEffect::ReadOnly)
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build();
        built.map_err(|err| CapabilityError::from_domain_error(&err))
    }
}

/// FV 能力登记表（唯一一条 `model.verify.formal`）。
#[must_use]
pub fn formal_catalogue() -> &'static [FormalCapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<FormalCapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        vec![FormalCapabilitySpec {
            id: "model.verify.formal",
            title: "形式化验证（首个引擎 Z3）",
            purpose: "把模型当前修订的证明义务交给受控引擎（Z3）执行，经 formal::result_semantics 归一为逻辑结论并落台账；缺引擎环境诚实 NOT_EXECUTED，绝不删义务行。",
            input_schema: serde_json::json!({
                "type": "object",
                "required": ["modelId", "revisionId", "obligations"],
                "properties": {
                    "modelId": { "type": "string" },
                    "revisionId": { "type": "string" },
                    "contentDigest": { "type": ["string", "null"] },
                    "workDir": { "type": ["string", "null"] },
                    "obligations": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "required": ["obligationId", "querySemantics", "smt2Body"],
                            "properties": {
                                "obligationId": { "type": "string" },
                                "querySemantics": { "type": "string" },
                                "logic": { "type": "string" },
                                "smt2Body": { "type": "string" },
                                "completeness": { "type": "string" },
                                "semanticTranslation": { "type": "string" },
                                "assumptionStatus": { "type": "string" },
                                "evidenceStatus": { "type": "string" },
                                "applicability": { "type": "string" },
                                "attestedConditions": { "type": "array", "items": { "type": "string" } }
                            }
                        }
                    }
                }
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "required": ["tallyStatus", "outcomes", "decisionDigest"],
                "properties": {
                    "tallyStatus": { "type": "string" },
                    "outcomes": { "type": "array" },
                    "diagnostics": { "type": "array", "items": { "type": "string" } },
                    "decisionDigest": { "type": "string" },
                    "engineVersion": { "type": ["string", "null"] }
                }
            }),
        }]
    })
}

/// `model.verify.formal` 的 Handler：契约转换 + 转调 [`VerificationService`]。
pub struct FormalVerificationHandler {
    spec: &'static FormalCapabilitySpec,
    service: Arc<VerificationService>,
    work_root: PathBuf,
}

impl FormalVerificationHandler {
    /// 注入验证服务与工作根。
    #[must_use]
    pub fn with_service(
        spec: &'static FormalCapabilitySpec,
        service: Arc<VerificationService>,
        work_root: impl Into<PathBuf>,
    ) -> Self {
        Self {
            spec,
            service,
            work_root: work_root.into(),
        }
    }

    /// 装配期构造引擎适配器：探测 `z3 --version`，成功 → [`Z3Adapter`]，缺环境 → [`UnavailableEngine`]。
    ///
    /// 契约加载失败（异常）也降级为 [`UnavailableEngine`]，让能力入口仍返回诚实 `NOT_EVALUATED`，
    /// 而非 panic 或伪造结论。
    #[must_use]
    pub fn build_engine(work_root: &Path) -> Arc<dyn VerificationEngineAdapter> {
        let process = Arc::new(WorkerEngineProcess::z3_policy(work_root));
        let version = modlattice_formal_engine::probe::probe_version(process.as_ref(), work_root);
        let fingerprint = version.map(|v| Z3Fingerprint {
            version: v,
            binary_digest: None,
        });
        match (fingerprint, ResultSemanticEngine::load()) {
            (Some(fp), Ok(semantics)) => Arc::new(Z3Adapter::new(process, Some(fp), semantics))
                as Arc<dyn VerificationEngineAdapter>,
            _ => Arc::new(UnavailableEngine::new()) as Arc<dyn VerificationEngineAdapter>,
        }
    }

    /// 装配期一键构造（真引擎缺位时用 [`UnavailableEngine`]，能力仍 Active 且诚实返回 NOT_EVALUATED）。
    // catalogue/版本均为编译期字面量，parse 必成功（对齐 engineering::all 惯例）。
    #[allow(clippy::expect_used)]
    #[must_use]
    pub fn all_with_service(
        service: Arc<VerificationService>,
        work_root: impl Into<PathBuf>,
    ) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        let root = work_root.into();
        formal_catalogue()
            .iter()
            .map(|spec| {
                let handler: Arc<dyn CapabilityHandler> =
                    Arc::new(Self::with_service(spec, Arc::clone(&service), root.clone()));
                (
                    spec.capability_id().expect("capability ID 字面量必须合法"),
                    spec.version().expect("契约版本字面量必须合法"),
                    handler,
                )
            })
            .collect()
    }

    fn dispatch(&self, body: &Value) -> CapabilityResult<Value> {
        let command = parse_command(body, &self.work_root)?;
        // 真实引擎路径需先把工作目录建好（Z3Adapter::execute 向 work_dir 写 fv-model.smt2）；
        // 缺引擎时 service 早于 execute 返回，此目录仅留空壳，不影响诚实 NOT_EXECUTED。
        std::fs::create_dir_all(&command.work_dir).map_err(|err| {
            CapabilityError::invalid_field(
                "/input/workDir",
                format!("无法创建引擎工作目录 {}: {err}", command.work_dir.display()),
            )
        })?;
        let receipt = self
            .service
            .verify_formal(&command)
            .map_err(|err| CapabilityError::from_domain_error(&err.source))?;
        Ok(receipt_to_value(&receipt))
    }
}

impl CapabilityHandler for FormalVerificationHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        static IDS: OnceLock<Vec<(&'static str, String)>> = OnceLock::new();
        let table = IDS.get_or_init(|| {
            formal_catalogue()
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

/// FV 引擎的默认工作根（install 期宿主未显式指定时使用）。
///
/// 仅真实 Z3 可用时才会向其中写 `fv-model.smt2`；缺引擎时 `UnavailableEngine` 早返回，不触碰此目录。
#[must_use]
pub fn default_work_root() -> PathBuf {
    std::env::temp_dir().join("modlattice-fv-work")
}

/// 用装配期构造的引擎 + 服务，产出可直接注册的 Handler 集（供 `install_platform_capabilities` 调用）。
#[must_use]
pub fn build_formal_handlers(
    work_root: &Path,
) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
    let engine = FormalVerificationHandler::build_engine(work_root);
    let service = Arc::new(VerificationService::new(engine, EngineGate::new(2), None));
    FormalVerificationHandler::all_with_service(service, work_root)
}

/// 从 JSON 输入解析 [`VerificationCommand`]。
fn parse_command(body: &Value, work_root: &Path) -> CapabilityResult<VerificationCommand> {
    let model_id = text(body, "modelId")?;
    let revision_id = text(body, "revisionId")?;
    let content_digest = body
        .get("contentDigest")
        .and_then(Value::as_str)
        .map(str::to_string);
    let work_dir = body
        .get("workDir")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| work_root.join(format!("fv-{model_id}-{revision_id}")));
    let idempotency_key = body
        .get("idempotencyKey")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("fv-{model_id}-{revision_id}"));
    let obligations = body
        .get("obligations")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            CapabilityError::invalid_field("/input/obligations", "obligations 必填数组")
        })?;
    let mut parsed = Vec::with_capacity(obligations.len());
    for (idx, ob) in obligations.iter().enumerate() {
        parsed.push(ObligationInput {
            obligation_id: field_text(ob, "obligationId", idx)?,
            query_semantics: field_text(ob, "querySemantics", idx)?,
            logic: optional_text(ob, "logic").unwrap_or_else(|| "QF_LIA".to_string()),
            smt2_body: field_text(ob, "smt2Body", idx)?,
            completeness: optional_text(ob, "completeness")
                .unwrap_or_else(|| "COMPLETE".to_string()),
            semantic_translation: optional_text(ob, "semanticTranslation")
                .unwrap_or_else(|| "EXACT".to_string()),
            assumption_status: optional_text(ob, "assumptionStatus")
                .unwrap_or_else(|| "RESOLVED".to_string()),
            evidence_status: optional_text(ob, "evidenceStatus")
                .unwrap_or_else(|| "VALID".to_string()),
            applicability: optional_text(ob, "applicability")
                .unwrap_or_else(|| "APPLICABLE".to_string()),
            attested_conditions: ob
                .get("attestedConditions")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
        });
    }
    Ok(VerificationCommand {
        model_id,
        revision_id,
        content_digest,
        work_dir,
        idempotency_key,
        obligations: parsed,
    })
}

/// 回执投影为对外 JSON（只读呈现，不改形状；FV 结论与 T 级只在 diagnostics/outcomes）。
fn receipt_to_value(receipt: &modlattice_application::verification::VerificationReceipt) -> Value {
    let outcomes: Vec<Value> = receipt
        .outcomes
        .iter()
        .map(|o| {
            serde_json::json!({
                "obligationId": o.obligation_id,
                "querySemantics": o.query_semantics,
                "native": o.native,
                "logicalResult": o.logical_result,
                "mappingRuleId": o.mapping_rule_id,
                "decisionTrace": o.decision_trace,
            })
        })
        .collect();
    serde_json::json!({
        "tallyStatus": receipt.tally_status,
        "outcomes": outcomes,
        "diagnostics": receipt.diagnostics,
        "decisionDigest": receipt.decision_digest,
        "engineVersion": receipt.engine_version,
        "evidenceRefs": receipt.evidence_refs,
    })
}

fn text(body: &Value, key: &str) -> CapabilityResult<String> {
    body.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| {
            CapabilityError::invalid_field(format!("/input/{key}"), format!("{key} 必填"))
        })
}

fn field_text(ob: &Value, key: &str, idx: usize) -> CapabilityResult<String> {
    ob.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| {
            CapabilityError::invalid_field(
                format!("/input/obligations/{idx}/{key}"),
                format!("{key} 必填"),
            )
        })
}

fn optional_text(ob: &Value, key: &str) -> Option<String> {
    ob.get(key).and_then(Value::as_str).map(str::to_string)
}
