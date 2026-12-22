//! 形式化验证服务（FVP4-02，三入口共用的编排真源）。
//!
//! [`crate::verification::VerificationService`] 是 REST/CLI/MCP 三侧唯一的编排点（计划 D3）：
//! 它只依赖高层引擎适配端口 [`modlattice_formal_engine::adapter::VerificationEngineAdapter`]
//! （由 runtime 注入真 Z3 或缺位替身），复用 `formal::tally` 的台账单一真源与
//! `formal::audit::IdempotencyLedger` 的幂等判定，产出 [`crate::verification::outcome::VerificationReceipt`]。
//!
//! 红线（计划 D5）：
//! - **缺引擎环境** → 健康态不可用 → 逐义务 [`crate::verification::VerificationService`] 记 skip 保留行 →
//!   台账 `NOT_EXECUTED`，绝不删行、绝不伪造通过；
//! - 单条结论一律经适配器 **委托** `formal::result_semantics` 映射，服务不自带映射表；
//! - `decision_digest` 走 canonical 投影且**排除**版本/耗时/进程号等非确定量 → 同 Revision 两次调用相等。

use std::sync::{Arc, Mutex, MutexGuard};

pub mod budget;
pub mod metrics;
pub mod outcome;
pub mod port;

mod cache;

pub use budget::{EngineBudget, EngineGate, EnginePermit};
pub use outcome::{
    ModelBaselineSummary, ObligationInput, ObligationOutcome, VerificationCommand,
    VerificationFiveTuple, VerificationReceipt,
};
pub use port::VerificationBaselineSource;

use modlattice_formal::audit::{IdempotencyLedger, IdempotencyOutcome};
use modlattice_formal::tally::{Tally, TallySeverity};
use modlattice_formal_engine::adapter::{
    EngineGoal, NativeVerdict, NormalizedVerdict, SemanticsContext, VerificationEngineAdapter,
};
use modlattice_kernel::{DomainError, ErrorCategory, canonical};

use self::cache::VerificationCache;
use self::outcome::{attested_set, decision_projection};
use crate::error::{ApplicationError, ApplicationResult};

/// 用例名（错误定位 / ExecutionRecord）。
const USE_CASE: &str = "model.verify.formal";

/// 形式化验证服务。
pub struct VerificationService {
    engine: Arc<dyn VerificationEngineAdapter>,
    ledger: Mutex<IdempotencyLedger>,
    gate: EngineGate,
    baseline_source: Option<Arc<dyn VerificationBaselineSource>>,
    /// FVP5-04 验证结果缓存（进程内有界，`new()` 内部初始化→签名不变、7 调用点零 diff）。
    cache: VerificationCache,
}

impl VerificationService {
    /// 装配：注入引擎适配器（真 Z3 或 [`modlattice_formal_engine::z3::UnavailableEngine`]）+
    /// 并发闸门（`cap≤2`）+ 可选基线读侧端口。
    #[must_use]
    pub fn new(
        engine: Arc<dyn VerificationEngineAdapter>,
        gate: EngineGate,
        baseline_source: Option<Arc<dyn VerificationBaselineSource>>,
    ) -> Self {
        Self {
            engine,
            ledger: Mutex::new(IdempotencyLedger::new()),
            gate,
            baseline_source,
            cache: VerificationCache::new(),
        }
    }

    /// 引擎是否可用（供上层决定是否走 BLOCKED/NOT_EVALUATED 早路径）。
    #[must_use]
    pub fn engine_available(&self) -> bool {
        self.engine.health_check().available
    }

    /// 执行一次形式化验证编排。
    ///
    /// # Errors
    ///
    /// 幂等键冲突（同键不同输入）→ [`ErrorCategory::Conflict`]；并发超额 → 快速 `Conflict`（不排队）。
    pub fn verify_formal(
        &self,
        cmd: &VerificationCommand,
    ) -> ApplicationResult<VerificationReceipt> {
        // 幂等判定：同键不同输入不得静默复用（复用 formal 判定口径，本阶段不建结果缓存）。
        let input_canonical = command_canonical(cmd)?;
        match lock(&self.ledger).check(&cmd.idempotency_key, &input_canonical) {
            IdempotencyOutcome::Conflict => {
                return Err(ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Conflict,
                        "IDEMPOTENCY_CONFLICT",
                        "同一幂等键携不同输入，拒绝静默复用",
                    ),
                    USE_CASE,
                ));
            }
            IdempotencyOutcome::Fresh | IdempotencyOutcome::Reuse => {}
        }

        // FVP5-04 结果缓存：幂等判定后、许可前查询（计划 D5）。引擎自报版本才参与缓存（无版本→
        // 不缓存，无法检测场景 F 版本击穿）。命中且 §13.4 七检通过 → 复用（不占引擎许可）；
        // 未命中/失效 → 落空至正常执行路径。
        let engine_id = self.engine.describe().name;
        let engine_version = self.engine.describe().version;
        if let Some(receipt) = self
            .cache
            .lookup(cmd, &engine_id, engine_version.as_deref())
        {
            return Ok(receipt);
        }

        // 并发许可：超额立即 BLOCKED，不排队（计划 R8）。
        let Some(_permit) = self.gate.try_acquire() else {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Conflict,
                    "ENGINE_BUSY",
                    "引擎并发已达上界，快速拒绝（不排队）",
                ),
                USE_CASE,
            ));
        };

        let mut tally = Tally::new();
        let mut outcomes: Vec<ObligationOutcome> = Vec::new();

        // 稳定序编排：按 obligation_id 排序，保证两次调用逐字节可比。
        let mut ordered: Vec<&ObligationInput> = cmd.obligations.iter().collect();
        ordered.sort_by(|a, b| a.obligation_id.cmp(&b.obligation_id));

        if !self.engine.health_check().available {
            // 缺引擎环境：逐义务记 skip 保留行，台账必为 NOT_EXECUTED（类型层保证，绝不删行）。
            for ob in &ordered {
                tally.record_skip("引擎不可用，未执行", Some(ob.obligation_id.clone()));
                outcomes.push(ObligationOutcome {
                    obligation_id: ob.obligation_id.clone(),
                    query_semantics: ob.query_semantics.clone(),
                    native: "NOT_EXECUTED".to_string(),
                    logical_result: "NOT_EVALUATED".to_string(),
                    mapping_rule_id: None,
                    decision_trace: vec!["ENGINE_UNAVAILABLE".to_string()],
                });
            }
            return Ok(self.finish(tally, outcomes, engine_id, engine_version, cmd));
        }

        for ob in &ordered {
            let goals = [EngineGoal {
                obligation_id: ob.obligation_id.clone(),
                logic: ob.logic.clone(),
                body: ob.smt2_body.clone(),
            }];
            match self.engine.translate(&goals) {
                Err(e) => {
                    tally.record_error(format!("义务 {} 编码失败: {e}", ob.obligation_id));
                    outcomes.push(ObligationOutcome {
                        obligation_id: ob.obligation_id.clone(),
                        query_semantics: ob.query_semantics.clone(),
                        native: "ERROR".to_string(),
                        logical_result: "NOT_EVALUATED".to_string(),
                        mapping_rule_id: None,
                        decision_trace: vec!["TRANSLATE_FAILED".to_string()],
                    });
                }
                Ok(script) => {
                    let budget = self::budget::EngineBudget::STANDARD.to_resource_budget();
                    let run = self.engine.execute(&script, &cmd.work_dir, &budget);
                    let native_code = native_code(run.native);
                    let attested = attested_set(&ob.attested_conditions);
                    let ctx = SemanticsContext {
                        query_semantics: &ob.query_semantics,
                        completeness: &ob.completeness,
                        semantic_translation: &ob.semantic_translation,
                        assumption_status: &ob.assumption_status,
                        evidence_status: &ob.evidence_status,
                        applicability: &ob.applicability,
                        attested_conditions: &attested,
                    };
                    match self.engine.normalize(&run, &ctx) {
                        NormalizedVerdict::Mapped {
                            logical_result,
                            mapping_rule_id,
                            decision_trace,
                            ..
                        } => {
                            tally.record_executed();
                            outcomes.push(ObligationOutcome {
                                obligation_id: ob.obligation_id.clone(),
                                query_semantics: ob.query_semantics.clone(),
                                native: native_code.to_string(),
                                logical_result,
                                mapping_rule_id: Some(mapping_rule_id),
                                decision_trace,
                            });
                        }
                        NormalizedVerdict::Undetermined {
                            logical_result,
                            reason,
                        } => {
                            // 运行时终态（取消/畸形）：已执行但不可判定，计入 executed，记 WARNING 行。
                            tally.record_executed();
                            tally.push_issue(
                                TallySeverity::Warning,
                                format!("义务 {} 不可判定: {reason}", ob.obligation_id),
                            );
                            outcomes.push(ObligationOutcome {
                                obligation_id: ob.obligation_id.clone(),
                                query_semantics: ob.query_semantics.clone(),
                                native: native_code.to_string(),
                                logical_result,
                                mapping_rule_id: None,
                                decision_trace: vec!["RUNTIME_TERMINAL_UNDETERMINED".to_string()],
                            });
                        }
                        NormalizedVerdict::Rejected {
                            error_code,
                            reason,
                            decision_trace,
                        } => {
                            // 映射被拒（含 §9.3 冲突禁令）：记 ERROR，台账收敛必为 FAILED。
                            tally.record_error(format!(
                                "义务 {} 映射拒绝 {error_code}: {reason}",
                                ob.obligation_id
                            ));
                            outcomes.push(ObligationOutcome {
                                obligation_id: ob.obligation_id.clone(),
                                query_semantics: ob.query_semantics.clone(),
                                native: native_code.to_string(),
                                logical_result: error_code,
                                mapping_rule_id: None,
                                decision_trace,
                            });
                        }
                    }
                }
            }
        }

        let cache_engine_id = engine_id.clone();
        let cache_engine_version = engine_version.clone();
        let receipt = self.finish(tally, outcomes, engine_id, engine_version, cmd);
        // FVP5-04 miss 回填：仅收纳真实执行的结果（store 内部拒 NOT_EXECUTED/空行）。
        self.cache.store(
            cmd,
            &cache_engine_id,
            cache_engine_version.as_deref(),
            &receipt,
        );
        Ok(receipt)
    }

    /// `get_baseline` 读侧：转调注入的基线端口；未装配 → `Ok(None)`（REST 记 503，不伪造）。
    ///
    /// # Errors
    ///
    /// 端口透传的仓储错误。
    pub fn model_baseline(
        &self,
        model_id: &str,
    ) -> ApplicationResult<Option<ModelBaselineSummary>> {
        match &self.baseline_source {
            Some(source) => source.baseline_summary(model_id),
            None => Ok(None),
        }
    }

    /// 收敛台账 + 计算决策摘要，组装回执。
    fn finish(
        &self,
        tally: Tally,
        mut outcomes: Vec<ObligationOutcome>,
        engine_id: String,
        engine_version: Option<String>,
        cmd: &VerificationCommand,
    ) -> VerificationReceipt {
        outcomes.sort_by(|a, b| a.obligation_id.cmp(&b.obligation_id));
        let (status, issues) = tally.into_status();
        let diagnostics: Vec<String> = issues.into_iter().map(|i| i.message).collect();
        let five_tuple = VerificationFiveTuple {
            model_id: cmd.model_id.clone(),
            revision_id: cmd.revision_id.clone(),
            content_digest: cmd.content_digest.clone(),
            engine_id,
            engine_version: engine_version.clone(),
        };
        let mut receipt = VerificationReceipt {
            tally_status: status.as_code().to_string(),
            outcomes,
            diagnostics,
            decision_digest: String::new(),
            engine_version,
            evidence_refs: Vec::new(),
            five_tuple,
        };
        // 决策摘要：canonical 投影（已排除版本/耗时/进程号），同输入两次调用逐字节相等。
        receipt.decision_digest = canonical::digest(&decision_projection(&receipt))
            .map(|d| d.to_hex())
            .unwrap_or_default();
        receipt
    }
}

/// 命令的 canonical 输入（幂等判定用；含义务集合稳定序）。
fn command_canonical(cmd: &VerificationCommand) -> ApplicationResult<String> {
    let obligations: Vec<serde_json::Value> = cmd
        .obligations
        .iter()
        .map(|o| {
            serde_json::json!({
                "id": o.obligation_id,
                "query": o.query_semantics,
                "logic": o.logic,
                "body": o.smt2_body,
            })
        })
        .collect();
    let value = serde_json::json!({
        "model_id": cmd.model_id,
        "revision_id": cmd.revision_id,
        "obligations": obligations,
    });
    canonical::serialize(&value).map_err(|e| ApplicationError::new(e, USE_CASE))
}

/// 引擎原始裁决的稳定码。
fn native_code(native: NativeVerdict) -> &'static str {
    match native {
        NativeVerdict::Sat => "SAT",
        NativeVerdict::Unsat => "UNSAT",
        NativeVerdict::Unknown => "UNKNOWN",
        NativeVerdict::Timeout => "TIMEOUT",
        NativeVerdict::Cancelled => "CANCELLED",
        NativeVerdict::Malformed => "MALFORMED",
    }
}

/// 锁定账本，中毒时取内部值（不 panic，规避 `-D clippy::unwrap_used`）。
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
