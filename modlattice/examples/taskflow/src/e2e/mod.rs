//! 阶段 8 E2E 工作流编排（BASE-04 §9 Golden MCP Workflow）。
//!
//! ## 职责
//!
//! 将 Phase 2-7 已验证的 crate 能力在 TaskFlow 示例工程中装配成 BASE-04 定义的
//! 5 阶段工作流，并收集 18 类证据（GP-E01~E18）。
//!
//! ## 编排流程
//!
//! ```text
//! GoldenProjectE2E::run()
//!   ├── phase1_requirement()     → GP-E01~E04（真实资产 + 需求基线）
//!   ├── phase2_modeling()        → GP-E05~E08（三层模型修订 + Model Baseline）
//!   ├── phase3_prototype()       → GP-E09~E10
//!   ├── phase4_generation()      → GP-E11~E13
//!   ├── phase5_verification()    → GP-E14~E16
//!   └── collect_traceability()   → GP-E17
//! ```
//!
//! 阶段之间经 [`run_context::RunContext`] 传递资产坐标（来源／需求基线／各模型修订／
//! 模型基线），而不是只传 `project_id` 后各阶段自造资产（完整 P0 收口 B04 第 6 条）。
//! 核心资产链（phase1→4）严格串联，任一未过即短路其全部下游；phase5／traceability／
//! incremental 三个尾阶段只消费 phase1→4 的真实资产、彼此独立，故 phase5 对尚未接入的
//! 真实 Worker Build/Test 诚实 fail-closed 时，仍不影响 §3 追踪与 §8 增量真实执行。

#![allow(missing_docs)]

pub mod core_host;
pub mod evidence;
pub mod evidence_audit;
pub mod gt_report;
pub mod incremental;
pub mod phase1_requirement;
pub mod phase2_modeling;
pub mod phase3_prototype;
pub mod phase3_registry;
pub mod phase4_generation;
pub mod phase5_verification;
pub mod run_context;
pub mod traceability;

use std::path::{Path, PathBuf};

use modlattice_capability::ExecutionStatus;
use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, EntityId, ExecutionId, PrincipalId, Timestamp,
};
use modlattice_repository::{
    EvidenceRecord as PlatformEvidenceRecord, EvidenceRepository, ExecutionRecord,
    ExecutionRepository, ExecutionType, RepositoryError,
};
use serde::{Deserialize, Serialize};

use self::core_host::CoreHost;
use self::evidence::EvidenceCollector;
use self::run_context::RunContext;

type PhaseRunner = fn(&mut GoldenProjectE2E) -> Result<PhaseResult, Box<dyn std::error::Error>>;

/// E2E 执行结果。
#[derive(Debug, Serialize, Deserialize)]
pub struct E2EResult {
    pub execution_id: String,
    pub project_id: String,
    pub timestamp: String,
    pub phases: Vec<PhaseResult>,
    pub evidence_count: usize,
    /// 跨阶段传递的真实资产总数（B04 第 6 条的可核对面）。
    pub asset_count: usize,
    pub success: bool,
}

/// 单阶段结果。
#[derive(Debug, Serialize, Deserialize)]
pub struct PhaseResult {
    pub phase: String,
    pub success: bool,
    pub evidence_ids: Vec<String>,
    pub details: serde_json::Value,
}

/// 平台证据台账登记结果（阶段 8 C1：GP 证据入 `execution_evidence` 表的真实副作用可核对面）。
#[derive(Debug, Clone, Serialize)]
pub struct LedgerOutcome {
    /// 平台执行身份（合法 UUID，即 `execution_evidence.execution_id` 的 FK 目标行）。
    pub execution_id: String,
    /// golden 运行的展示身份（`EXEC-E2E-<uuid>`），与平台身份同源（剥离前缀即 UUID 段）。
    pub golden_execution_ref: String,
    /// 本次登记的证据条数（与磁盘 `GP-Exx.json` 数一致）。
    pub registered: usize,
    /// 已登记的证据类型（本次运行实际落库者，升序）。
    pub evidence_types: Vec<String>,
}

/// GT 逐条事件入平台链的登记结果（阶段 8 C6：GT verdict 入 `execution_evidence`）。
#[derive(Debug, Clone, Serialize)]
pub struct GtLedgerOutcome {
    /// GT 台账专用平台执行身份（合法 UUID，FK 目标行）。
    pub execution_id: String,
    /// 登记的 GT 条数（与传入 verdicts 数一致）。
    pub registered: usize,
    /// 已登记的 GT 编号（升序）。
    pub gt_ids: Vec<String>,
}

/// Phase 8 E2E 编排器。
pub struct GoldenProjectE2E {
    data_dir: PathBuf,
    evidence: EvidenceCollector,
    /// 真实核心运行时宿主：装配失败时为 `None`，此时任何阶段都不得执行（fail-closed）。
    host: Option<CoreHost>,
    /// 装配失败原因：必须留成可核对的失败信息，不允许退回到「各阶段自造资产」。
    bootstrap_error: Option<String>,
    /// 类型化运行上下文：阶段间的唯一事实来源。
    run: RunContext,
}

impl GoldenProjectE2E {
    /// 创建 E2E 编排器：打开真实仓储、装配三组能力并建立运行上下文。
    ///
    /// 宿主装配失败不 panic：把原因记入 [`Self::bootstrap_error`]，`run()` 会把首个
    /// 阶段判为 `FAILED` 并短路下游，从而「装配不上」与「装配上但产物不对」在证据
    /// 上是两件事，而两者都不会产生伪造资产。
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        let actor = ActorId::new(EntityId::now_v7());
        let execution_id = format!("EXEC-E2E-{}", EntityId::now_v7());
        let project_id = format!("GP-TASKFLOW-{}", EntityId::now_v7());
        let run = RunContext::new(
            data_dir,
            project_id,
            execution_id,
            actor,
            PrincipalId::new(EntityId::now_v7()),
        );
        let (host, bootstrap_error) = match CoreHost::open(data_dir, actor) {
            Ok(host) => (Some(host), None),
            Err(error) => (None, Some(error.to_string())),
        };
        Self {
            data_dir: data_dir.to_path_buf(),
            evidence: EvidenceCollector::new(&data_dir.join("evidence")),
            host,
            bootstrap_error,
            run,
        }
    }

    /// 要求装配成功的入口：装配失败直接上抛，供需要硬前置的验收测试使用。
    pub fn try_new(data_dir: &Path) -> Result<Self, String> {
        let e2e = Self::new(data_dir);
        match &e2e.bootstrap_error {
            Some(error) => Err(error.clone()),
            None => Ok(e2e),
        }
    }

    /// 类型化运行上下文（阶段产物的资产坐标）。
    #[must_use]
    pub fn run_context(&self) -> &RunContext {
        &self.run
    }

    /// 真实宿主（回读资产与核对证据用）；`None` 表示装配未成功。
    #[must_use]
    pub fn host(&self) -> Option<&CoreHost> {
        self.host.as_ref()
    }

    /// 宿主装配失败原因（成功时为 `None`）。
    #[must_use]
    pub fn bootstrap_error(&self) -> Option<&str> {
        self.bootstrap_error.as_deref()
    }

    /// 执行完整 5 阶段工作流。
    pub fn run(&mut self) -> E2EResult {
        let execution_id = self.run.execution_id.clone();
        let project_id = self.run.project_id.clone();
        let timestamp = Timestamp::now_utc().to_string();

        self.evidence.begin_run();
        let mut phases = Vec::new();
        let stages: [(&str, PhaseRunner); 7] = [
            ("phase1_requirement", Self::run_phase1),
            ("phase2_modeling", Self::run_phase2),
            ("phase3_prototype", Self::run_phase3),
            ("phase4_generation", Self::run_phase4),
            ("phase5_verification", Self::run_phase5),
            ("traceability", Self::collect_traceability),
            ("incremental", Self::run_incremental),
        ];
        // 核心资产链 phase1→4 严格串联：任一未过即短路其全部下游（下游都消费这些真实资产）。
        // 尾阶段 phase5 / traceability / incremental 只消费 phase1→4 落下的真实资产、彼此独立；
        // phase5 对尚未接入的真实 Worker Build/Test 诚实 fail-closed，不得连带压制 §3 追踪与 §8 增量。
        const CORE_CHAIN_LEN: usize = 4;
        let mut core_ok = true;
        for (phase, execute) in stages.into_iter().take(CORE_CHAIN_LEN) {
            if !core_ok {
                phases.push(PhaseResult {
                    phase: phase.into(),
                    success: false,
                    evidence_ids: vec![],
                    details: serde_json::json!({"status": "NOT_EXECUTED", "reason": "前置阶段未通过"}),
                });
                continue;
            }
            match execute(self) {
                Ok(result) => {
                    core_ok = result.success;
                    phases.push(result);
                }
                Err(error) => {
                    core_ok = false;
                    phases.push(PhaseResult {
                        phase: phase.into(),
                        success: false,
                        evidence_ids: vec![],
                        details: serde_json::json!({"status": "FAILED", "error": error.to_string()}),
                    });
                }
            }
        }
        for (phase, execute) in stages.into_iter().skip(CORE_CHAIN_LEN) {
            if !core_ok {
                phases.push(PhaseResult {
                    phase: phase.into(),
                    success: false,
                    evidence_ids: vec![],
                    details: serde_json::json!({"status": "NOT_EXECUTED", "reason": "核心资产链未通过"}),
                });
                continue;
            }
            match execute(self) {
                Ok(result) => phases.push(result),
                Err(error) => phases.push(PhaseResult {
                    phase: phase.into(),
                    success: false,
                    evidence_ids: vec![],
                    details: serde_json::json!({"status": "FAILED", "error": error.to_string()}),
                }),
            }
        }
        let evidence_count = self.evidence.collected_count();
        let all_evidence_present =
            (1..=18).all(|index| self.evidence.has_evidence(&format!("GP-E{index:02}")));
        let asset_count = self.run.asset_count();
        let all_stages_ok = phases.iter().all(|phase| phase.success);

        E2EResult {
            execution_id,
            project_id,
            timestamp,
            phases,
            evidence_count,
            asset_count,
            success: all_stages_ok && all_evidence_present,
        }
    }

    /// 只跑 Phase 1：需求理解与需求基线。
    ///
    /// 对外可见是为了让验收测试能「跑到资产与基线就停」并重开数据库回读，
    /// 而不是依赖 Phase 5 是否已接入真实构建（B04 验收面）。
    pub fn run_phase1(&mut self) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let Self {
            host,
            bootstrap_error,
            run,
            ..
        } = self;
        let Some(host) = host.as_ref() else {
            return Err(std::io::Error::other(format!(
                "核心宿主未装配，Phase 1 无资产可写：{}",
                bootstrap_error.as_deref().unwrap_or("未知原因")
            ))
            .into());
        };
        let project_id = run.project_id.clone();
        let result = phase1_requirement::execute(host, run)?;
        // 收集证据 GP-E01~E04
        self.evidence
            .collect("GP-E01", &project_id, &result.raw_requirement)?;
        self.evidence
            .collect("GP-E02", &project_id, &result.extraction_report)?;
        self.evidence
            .collect("GP-E03", &project_id, &result.findings)?;
        self.evidence
            .collect("GP-E04", &project_id, &result.baseline_id)?;
        Ok(PhaseResult {
            phase: "phase1_requirement".into(),
            success: true,
            evidence_ids: vec![
                "GP-E01".into(),
                "GP-E02".into(),
                "GP-E03".into(),
                "GP-E04".into(),
            ],
            details: serde_json::to_value(&result)?,
        })
    }

    /// 只跑 Phase 2：三层模型修订与 Model Baseline（前置是 Phase 1 的真实资产）。
    pub fn run_phase2(&mut self) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let Self {
            host,
            bootstrap_error,
            run,
            ..
        } = self;
        let Some(host) = host.as_ref() else {
            return Err(std::io::Error::other(format!(
                "核心宿主未装配，Phase 2 无需求基线可引用：{}",
                bootstrap_error.as_deref().unwrap_or("未知原因")
            ))
            .into());
        };
        let project_id = run.project_id.clone();
        let result = phase2_modeling::execute(host, run)?;
        self.evidence
            .collect("GP-E05", &project_id, &result.domain_model)?;
        self.evidence
            .collect("GP-E06", &project_id, &result.software_model)?;
        self.evidence
            .collect("GP-E07", &project_id, &result.implementation_model)?;
        self.evidence
            .collect("GP-E08", &project_id, &result.validation_report)?;
        Ok(PhaseResult {
            phase: "phase2_modeling".into(),
            success: true,
            evidence_ids: vec![
                "GP-E05".into(),
                "GP-E06".into(),
                "GP-E07".into(),
                "GP-E08".into(),
            ],
            details: serde_json::to_value(&result)?,
        })
    }

    fn run_phase3(&mut self) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let project_id = self.run.project_id.clone();
        let execution_id = self.run.execution_id.clone();
        // A7 起 Phase 3 不再只在源码目录读一遍 Manifest：装载要从 Prototype Registry
        // 取包并按登记的 package_hash 比对，因此必须有真实宿主仓储可发布（fail-closed）。
        let host = self
            .host
            .as_ref()
            .ok_or("核心宿主未装配，Phase 3 无 Prototype Registry 可发布与取包")?;
        let result = phase3_prototype::execute(host, &self.data_dir, &project_id, &execution_id)?;
        self.evidence
            .collect("GP-E09", &project_id, &result.manifest)?;
        self.evidence
            .collect("GP-E10", &project_id, &result.compatibility_report)?;
        Ok(PhaseResult {
            phase: "phase3_prototype".into(),
            success: true,
            evidence_ids: vec!["GP-E09".into(), "GP-E10".into()],
            details: serde_json::to_value(&result)?,
        })
    }

    fn run_phase4(&mut self) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let project_id = self.run.project_id.clone();
        let execution_id = self.run.execution_id.clone();
        // GP-E13 的主记录必须是平台持久事实：JSONL 之外还要有一条指向它的
        // `generation_records` 索引，而索引受 FK 约束、得挂在真实 Project 行上。
        let host = self
            .host
            .as_ref()
            .ok_or("核心宿主未装配，Phase 4 无平台仓储可登记生成索引")?;
        let index_project = phase4_generation::ensure_index_project(
            host.runtime().projects().as_ref(),
            &format!("GP-E13 生成索引归属 {project_id}"),
        )?;
        let generations = host.runtime().generations();
        let index = phase4_generation::GenerationIndex {
            repository: generations.as_ref(),
            project_id: index_project,
        };
        let result = phase4_generation::execute_indexed(
            &self.data_dir,
            &project_id,
            &execution_id,
            Some(&index),
        )?;
        self.evidence
            .collect("GP-E11", &project_id, &result.generation_plan)?;
        self.evidence
            .collect("GP-E12", &project_id, &result.execution_record)?;
        // GP-E13（BASE-04 §13「生成产物」证据）：A5 起旧摘要的权威来源换成平台持久
        // Journal 主记录，故同一条证据同时携带产物清单与 Journal 落点事实。
        // 证据 ID 基线保持 18 类不扩容——新增事实并进既有 ID，而不是造新 ID 绕开基线校验。
        let gp_e13 = serde_json::json!({
            "artifacts": result.generated_files,
            "journal": result.journal,
        });
        self.evidence.collect("GP-E13", &project_id, &gp_e13)?;
        Ok(PhaseResult {
            phase: "phase4_generation".into(),
            success: true,
            evidence_ids: vec!["GP-E11".into(), "GP-E12".into(), "GP-E13".into()],
            details: serde_json::to_value(&result)?,
        })
    }

    fn run_phase5(&mut self) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let project_id = self.run.project_id.clone();
        let execution_id = self.run.execution_id.clone();
        let result = phase5_verification::execute(&self.data_dir, &project_id, &execution_id)?;
        self.evidence
            .collect("GP-E14", &project_id, &result.build_test_results)?;
        self.evidence
            .collect("GP-E15", &project_id, &result.verification_report)?;
        self.evidence
            .collect("GP-E16", &project_id, &result.project_baseline)?;
        Ok(PhaseResult {
            phase: "phase5_verification".into(),
            success: true,
            evidence_ids: vec!["GP-E14".into(), "GP-E15".into(), "GP-E16".into()],
            details: serde_json::to_value(&result)?,
        })
    }

    /// 只跑增量演进（BASE-04 §12 十三步）：前置是 Phase 1/2 的真实资产与基线。
    ///
    /// 对外可见是为了让 B07 §8 验收测试能「跑到增量就停」并重开数据库回读旧数据是否
    /// 全部保留，而不依赖 Phase 3~5 是否已接入真实 Worker Build/Test。
    pub fn run_incremental(&mut self) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let Self {
            host,
            bootstrap_error,
            run,
            ..
        } = self;
        let Some(host) = host.as_ref() else {
            return Err(std::io::Error::other(format!(
                "核心宿主未装配，增量阶段无上游资产可消费：{}",
                bootstrap_error.as_deref().unwrap_or("未知原因")
            ))
            .into());
        };
        let project_id = run.project_id.clone();
        let result = incremental::execute(host, run)?;
        if result.incremental_evidence["all_steps_completed"] != true {
            return Err(std::io::Error::other("增量演进尚未完成，拒绝 GP-E18 成功证据").into());
        }
        self.evidence
            .collect("GP-E18", &project_id, &result.incremental_evidence)?;
        Ok(PhaseResult {
            phase: "incremental".into(),
            success: true,
            evidence_ids: vec!["GP-E18".into()],
            details: serde_json::to_value(&result)?,
        })
    }

    fn collect_traceability(&mut self) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let Self {
            host,
            bootstrap_error,
            run,
            ..
        } = self;
        let Some(host) = host.as_ref() else {
            return Err(std::io::Error::other(format!(
                "核心宿主未装配，追踪阶段无仓储可查：{}",
                bootstrap_error.as_deref().unwrap_or("未知原因")
            ))
            .into());
        };
        let project_id = run.project_id.clone();
        let result = traceability::execute(host, run)?;
        self.evidence
            .collect("GP-E17", &project_id, &result.traceability_report)?;
        Ok(PhaseResult {
            phase: "traceability".into(),
            success: true,
            evidence_ids: vec!["GP-E17".into()],
            details: serde_json::to_value(&result)?,
        })
    }

    /// 把本次 golden 运行已收集的证据登记进平台 `execution_evidence` 表（阶段 8 C1 真实副作用）。
    ///
    /// ## 为什么单列一步而不是塞进 [`EvidenceCollector::collect`]
    ///
    /// `execution_evidence.execution_id` 受 FK 约束指向 `executions(execution_id)`
    /// （migration 0001，`PRAGMA foreign_keys = ON`），而 `collect` 只落盘交付件、没有
    /// 仓储句柄。本步先把 golden 运行本身登记成一条真实 [`ExecutionRecord`]（Succeeded
    /// 终态），再逐份读取磁盘上的 `GP-Exx.json` 原文按 [`ContentDigest::of_bytes`] 求摘要后
    /// `register`——摘要有据可查（磁盘字节），而不是取自被测代码自返回字段（§14 可证伪）。
    ///
    /// `evidence_type` 取证据 ID（GP-E01~E18）作分类标签，使「按 execution_id 回读得 N 类
    /// 齐」可直接对账。默认 golden 运行 phase5 fail-closed 只产 15 份，18 类齐需 real-build
    /// （属 C2）；本方法只保证「磁盘有几份，表里就有几份且摘要一致」的 1:1 保真。
    pub fn persist_evidence_ledger(&self) -> Result<LedgerOutcome, Box<dyn std::error::Error>> {
        let host = self.host.as_ref().ok_or_else(|| {
            std::io::Error::other(format!(
                "核心宿主未装配，无法登记平台证据台账：{}",
                self.bootstrap_error.as_deref().unwrap_or("未知原因")
            ))
        })?;
        let runtime = host.runtime();
        // golden 展示身份 EXEC-E2E-<uuid> → 剥离前缀取 UUID 段作平台 ExecutionId。
        let uuid_text = self.run.execution_id.strip_prefix("EXEC-E2E-").ok_or_else(|| {
            std::io::Error::other(format!(
                "golden 执行身份形制非预期：{}",
                self.run.execution_id
            ))
        })?;
        let execution_id = ExecutionId::parse(uuid_text)
            .map_err(|error| {
                std::io::Error::other(format!("golden UUID 非法：{}", error.message))
            })?;
        let now = Timestamp::now_utc();

        // 1. 先登记真实执行行（FK 目标）。同键重放：golden UUID 每次运行都是新 v7，
        //    正常不冲突；若已存在说明同一数据目录重跑，按幂等放行不覆盖既有事实。
        let record = ExecutionRecord {
            execution_id,
            capability_id: "golden.project.e2e".to_string(),
            capability_version: "1.0.0".to_string(),
            actor_id: host.actor(),
            actor_type: ActorType::User,
            workspace_id: host.workspace(),
            project_id: None,
            tenant_id: None,
            correlation_id: CorrelationId::new(EntityId::now_v7()),
            started_at: now,
            completed_at: Some(now),
            status: ExecutionStatus::Succeeded,
            error_code: None,
            input_digest: None,
            output_digest: None,
            idempotency_key: None,
            trace_context: None,
            execution_type: ExecutionType::Verification,
            parent_execution_id: None,
            handler_id: None,
        };
        if let Err(error) = ExecutionRepository::insert(runtime.executions().as_ref(), &record)
            && !matches!(error, RepositoryError::AlreadyExists { .. })
        {
            return Err(std::io::Error::other(format!(
                "登记 golden 执行行失败：{error}"
            ))
            .into());
        }

        // 2. 逐份证据：读磁盘原文求摘要 → register（FK 已满足）。
        //    register 对「同 ID + 同字节」幂等，对「同 ID + 异字节」以 AlreadyExists 拒绝，
        //    该拒绝是完整性信号，必须上浮而不是吞掉。
        let evidence_dir = self.data_dir.join("evidence");
        let mut registered: Vec<String> = Vec::new();
        for rec in self.evidence.records() {
            let file = evidence_dir.join(format!("{}.json", rec.evidence_id));
            let bytes = std::fs::read(&file).map_err(|error| {
                std::io::Error::other(format!(
                    "读取证据原文失败 {}：{error}",
                    file.display()
                ))
            })?;
            let platform = PlatformEvidenceRecord {
                evidence_id: rec.evidence_id.clone(),
                evidence_type: rec.evidence_id.clone(),
                execution_id,
                subject_id: rec.project_id.clone(),
                subject_revision_id: None,
                artifact_reference: format!("evidence/{}.json", rec.evidence_id),
                content_digest: ContentDigest::of_bytes(&bytes),
                created_at: now,
                created_by: host.actor(),
            };
            EvidenceRepository::register(runtime.evidences().as_ref(), &platform).map_err(
                |error| {
                    std::io::Error::other(format!(
                        "登记证据 {} 失败：{error}",
                        rec.evidence_id
                    ))
                },
            )?;
            registered.push(rec.evidence_id.clone());
        }
        registered.sort();
        Ok(LedgerOutcome {
            execution_id: execution_id.to_text(),
            golden_execution_ref: self.run.execution_id.clone(),
            registered: registered.len(),
            evidence_types: registered,
        })
    }

    /// 把逐条 GT 判定事件登记进平台 `execution_evidence` 表（阶段 8 C6：GT 事件入平台链）。
    ///
    /// 与 [`Self::persist_evidence_ledger`] 同理：先建一条真实 `ExecutionRecord`
    /// （`ExecutionType::ModelValidation`）作 FK 目标，再把每条 [`GtVerdict`] 的 canonical
    /// 载荷（[`gt_report::verdict_payload`]）按 `ContentDigest::of_canonical` 求摘要 register，
    /// `evidence_type` 取 `GOLDEN_TEST::<gt>` 使「逐条事件」可按编号回读。返回登记结果供集成测试
    /// 另开 store 回读与 `verify` 往返。
    ///
    /// **口径**：本方法只把「已发成、已由 [`gt_report::adjudicate`] 定论的判定」落平台链；
    /// GT 观测本身来自生成工程真跑（属 C2 环境门控），未真跑时上层传入的 verdicts 为
    /// NOT_EXECUTED，不伪装成 PASSED。
    pub fn persist_gt_verdicts(
        &self,
        gt_run_ref: &str,
        verdicts: &[gt_report::GtVerdict],
    ) -> Result<GtLedgerOutcome, Box<dyn std::error::Error>> {
        let host = self.host.as_ref().ok_or_else(|| {
            std::io::Error::other(format!(
                "核心宿主未装配，无法登记 GT 平台链：{}",
                self.bootstrap_error.as_deref().unwrap_or("未知原因")
            ))
        })?;
        let runtime = host.runtime();
        let uuid_text = gt_run_ref.strip_prefix("EXEC-").unwrap_or(gt_run_ref);
        let execution_id = if let Ok(parsed) = ExecutionId::parse(uuid_text) {
            parsed
        } else {
            // 调用方未提供合法 UUID（如生成工程自带非 UUID 身份），另钉一个平台执行身份，
            // 并把原始引用留在 subject，不伪造。
            ExecutionId::new(EntityId::now_v7())
        };
        let now = Timestamp::now_utc();
        let record = ExecutionRecord {
            execution_id,
            capability_id: "golden.test.gt".to_string(),
            capability_version: "1.0.0".to_string(),
            actor_id: host.actor(),
            actor_type: ActorType::User,
            workspace_id: host.workspace(),
            project_id: None,
            tenant_id: None,
            correlation_id: CorrelationId::new(EntityId::now_v7()),
            started_at: now,
            completed_at: Some(now),
            status: ExecutionStatus::Succeeded,
            error_code: None,
            input_digest: None,
            output_digest: None,
            idempotency_key: None,
            trace_context: None,
            execution_type: ExecutionType::ModelValidation,
            parent_execution_id: None,
            handler_id: None,
        };
        if let Err(error) = ExecutionRepository::insert(runtime.executions().as_ref(), &record)
            && !matches!(error, RepositoryError::AlreadyExists { .. })
        {
            return Err(std::io::Error::other(format!("登记 GT 执行行失败：{error}")).into());
        }

        let mut gt_ids: Vec<String> = Vec::new();
        for verdict in verdicts {
            let payload = gt_report::verdict_payload(verdict);
            let canonical = serde_json::to_string(&payload)
                .map_err(|error| std::io::Error::other(format!("GT 载荷不可序列化：{error}")))?;
            let platform = PlatformEvidenceRecord {
                evidence_id: format!("GT-EV-{}", verdict.gt),
                evidence_type: format!("GOLDEN_TEST::{}", verdict.gt),
                execution_id,
                subject_id: verdict.test.clone(),
                subject_revision_id: None,
                artifact_reference: format!("gt-report/{}.json", verdict.gt),
                content_digest: ContentDigest::of_canonical(&canonical),
                created_at: now,
                created_by: host.actor(),
            };
            EvidenceRepository::register(runtime.evidences().as_ref(), &platform).map_err(
                |error| {
                    std::io::Error::other(format!(
                        "登记 GT 证据 {} 失败：{error}",
                        verdict.gt
                    ))
                },
            )?;
            gt_ids.push(verdict.gt.clone());
        }
        gt_ids.sort();
        Ok(GtLedgerOutcome {
            execution_id: execution_id.to_text(),
            registered: gt_ids.len(),
            gt_ids,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn e2e_result_is_serializable() {
        let result = E2EResult {
            execution_id: "test".into(),
            project_id: "test".into(),
            timestamp: "2026-01-01T00:00:00Z".into(),
            phases: vec![],
            evidence_count: 0,
            asset_count: 0,
            success: true,
        };
        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("test"));
    }

    #[test]
    fn e2e_result_deserializable() {
        let json = r#"{"execution_id":"e","project_id":"p","timestamp":"t","phases":[],"evidence_count":0,"asset_count":0,"success":true}"#;
        let result: E2EResult = serde_json::from_str(json).unwrap();
        assert!(result.success);
    }
}
