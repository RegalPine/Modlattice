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
use modlattice_formal_engine::alloy::{ALLOY_PROGRAM, AlloyAdapter};
use modlattice_formal_engine::lean::{LEAN_PROGRAM, LeanAdapter};
use modlattice_formal_engine::probe::{EngineFingerprint, probe_version_for};
use modlattice_formal_engine::z3::{UnavailableEngine, Z3_PROGRAM, Z3Adapter};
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
                    "engineVersion": { "type": ["string", "null"] },
                    "extensions": { "type": "object" }
                }
            }),
        }]
    })
}

/// 形式化引擎种类（FVP5-01b/c 多引擎装配，计划 D2）。
///
/// 各种类绑各自**独立** [`WorkerEngineProcess`] 策略 + 适配器；探测失败一律降级
/// [`UnavailableEngine`]（保留全部义务行，计划 D9）。绝不污染
/// [`crate::worker::command_policy::CommandPolicy::default_for`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineKind {
    /// Z3（SMT2）。
    Z3,
    /// Alloy（有界模型查找，`java -jar` 包装需 `JAVA_HOME`）。
    Alloy,
    /// Lean（定理证明）。
    Lean,
    /// TLA+/TLC（有限模型检查）——本机无 `tlc`，诚实不可用（见 [`UnavailableEngine`]）。
    TlaPlus,
}

impl EngineKind {
    /// 引擎裸程序名（探测与缺位替身自报用）。
    #[must_use]
    pub fn program(self) -> &'static str {
        match self {
            Self::Z3 => Z3_PROGRAM,
            Self::Alloy => ALLOY_PROGRAM,
            Self::Lean => LEAN_PROGRAM,
            Self::TlaPlus => "tlc",
        }
    }

    /// 版本探测参数（TLA+ 无真适配器，留 C3；此处不会被调用）。
    ///
    /// 实测各引擎自报口径不同：Z3/Lean 认 `--version`（版本落 stdout）；Alloy CLI
    /// 把 `--version` 当作非法选项（usage 落 stderr、stdout 空），版本串只在裸 `version`
    /// 子命令的 stdout（本机 `alloy version` → `6.2.0`），故 Alloy 用 `version` 探测。
    #[must_use]
    pub fn version_args(self) -> &'static [&'static str] {
        match self {
            Self::Z3 | Self::Lean => &["--version"],
            Self::Alloy => &["version"],
            Self::TlaPlus => &["--version"],
        }
    }

    /// 该引擎是否拥有真适配器（TLA+ 本阶段无真跑形制 → 诚实不可用）。
    #[must_use]
    pub fn has_real_adapter(self) -> bool {
        !matches!(self, Self::TlaPlus)
    }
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

    /// 装配期构造 Z3 适配器（等价 [`Self::build_engine_for`] 传 [`EngineKind::Z3`]，零行为变化）。
    #[must_use]
    pub fn build_engine(work_root: &Path) -> Arc<dyn VerificationEngineAdapter> {
        Self::build_engine_for(work_root, EngineKind::Z3)
    }

    /// 装配期按引擎种类构造适配器（FVP5-01b 多引擎，计划 D2）：探测 `<program> --version`，
    /// 成功 → 对应 [`Z3Adapter`]/[`AlloyAdapter`]/[`LeanAdapter`]，缺环境/契约加载失败/
    /// 无真适配器（TLA+）→ [`UnavailableEngine`]（保留全部义务行，绝不伪造结论）。
    #[must_use]
    pub fn build_engine_for(
        work_root: &Path,
        kind: EngineKind,
    ) -> Arc<dyn VerificationEngineAdapter> {
        // 无真适配器（TLA+）：诚实缺位，早返回，不探测、不写盘。
        if !kind.has_real_adapter() {
            return Arc::new(UnavailableEngine::for_program(kind.program()))
                as Arc<dyn VerificationEngineAdapter>;
        }
        let process: Arc<dyn modlattice_formal_engine::process_port::EngineProcess> = match kind {
            EngineKind::Z3 => Arc::new(WorkerEngineProcess::z3_policy(work_root)),
            EngineKind::Alloy => Arc::new(WorkerEngineProcess::alloy_policy(work_root)),
            EngineKind::Lean => Arc::new(WorkerEngineProcess::lean_policy(work_root)),
            EngineKind::TlaPlus => unreachable!("TLA+ 已在上方早返回"),
        };
        let version = probe_version_for(
            process.as_ref(),
            work_root,
            kind.program(),
            kind.version_args(),
        );
        let fingerprint = version.map(|v| EngineFingerprint {
            version: v,
            binary_digest: None,
        });
        let semantics = match ResultSemanticEngine::load() {
            Ok(s) => s,
            // 契约加载异常也降级为诚实缺位（同 build_engine 纪律）。
            Err(_) => {
                return Arc::new(UnavailableEngine::for_program(kind.program()))
                    as Arc<dyn VerificationEngineAdapter>;
            }
        };
        match (fingerprint, kind) {
            (Some(fp), EngineKind::Z3) => {
                Arc::new(Z3Adapter::new(process, Some(fp), semantics)) as _
            }
            (Some(fp), EngineKind::Alloy) => {
                Arc::new(AlloyAdapter::new(process, Some(fp), semantics)) as _
            }
            (Some(fp), EngineKind::Lean) => {
                Arc::new(LeanAdapter::new(process, Some(fp), semantics)) as _
            }
            // 探测缺位：诚实 UnavailableEngine（逐义务 NOT_EXECUTED，保留行）。
            (None, _) => Arc::new(UnavailableEngine::for_program(kind.program())) as _,
            (Some(_), EngineKind::TlaPlus) => {
                Arc::new(UnavailableEngine::for_program(kind.program())) as _
            }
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
        Ok(receipt_to_value(&receipt, &command))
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
///
/// `extensions.governanceMetrics` 携 FVP5-05 四维治理度量（覆盖率/充分性/可信度/风险），
/// 复用 [`modlattice_application::verification::metrics`] 联表命令语义前置与回执逐义务结论——
/// 属既有 `extensions` 自由对象的附加呈现，**不进 decisionDigest、非第二套门禁**（计划 D7）。
fn receipt_to_value(
    receipt: &modlattice_application::verification::VerificationReceipt,
    command: &VerificationCommand,
) -> Value {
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
    let governance_metrics =
        modlattice_application::verification::metrics::extensions_value(command, receipt);
    serde_json::json!({
        "tallyStatus": receipt.tally_status,
        "outcomes": outcomes,
        "diagnostics": receipt.diagnostics,
        "decisionDigest": receipt.decision_digest,
        "engineVersion": receipt.engine_version,
        "evidenceRefs": receipt.evidence_refs,
        "extensions": { "governanceMetrics": governance_metrics },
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
