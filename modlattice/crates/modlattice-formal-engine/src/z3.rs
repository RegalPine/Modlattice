//! Z3 适配器：纯函数 stdout 分类 + [`crate::adapter::VerificationEngineAdapter`] 实现 + 缺位替身。
//!
//! 红线（MLT-FV-005 §8.1/§10.3，照 `poc/poc-07-z3-spike.md`）：
//! - [`crate::z3::classify`] 只认 **stdout 独占一行** 的 `sat`/`unsat`/`unknown`，stderr 绝不参与
//!   verdict 解析（避免报错文本误判）；
//! - `classify` 只描述引擎吐了什么，**不产 `PROVED`**；SAT/UNSAT/UNKNOWN/TIMEOUT 一律经
//!   [`crate::adapter::VerificationEngineAdapter::normalize`] 委托 `formal::result_semantics` 映射，`TIMEOUT` 不升 `DISPROVED`；
//! - 缺 Z3 环境由 [`crate::z3::UnavailableEngine`] 承接：健康态不可用、执行返回未跑哨兵，服务层据此
//!   记 `NOT_EXECUTED` 并保留全部义务行（类型层保证，见 FV-P4 计划 D5）。

use std::path::Path;
use std::sync::Arc;

use modlattice_formal::result_semantics::{MappingOutcome, RawInput, ResultSemanticEngine};

use crate::adapter::{
    EngineDescriptor, EngineError, EngineGoal, EngineHealth, EngineLanguage, EngineProgram,
    NativeVerdict, NormalizedVerdict, RawRun, SemanticsContext, VerificationEngineAdapter,
};
use crate::probe::EngineFingerprint;
use crate::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};

/// Z3 可执行程序名（非绝对路径，遵循 runtime `ProgramId` 约束）。
pub const Z3_PROGRAM: &str = "z3";
/// 交给 Z3 的脚本相对文件名（落在注入的 `cwd` 内，argv 只带此安全令牌，不带内容/重定向符）。
pub const Z3_SCRIPT_FILE: &str = "fv-model.smt2";

/// 纯函数：从 Z3 的 stdout 原始字节分类出 [`crate::adapter::NativeVerdict`]。
///
/// 只接受「独占一行」的 verdict（trim 行尾 `\r` 后整行等于 `sat`/`unsat`/`unknown`），
/// 首个命中即返回；无任何命中（含空输出 / 仅告警 / 畸形）保守返回
/// [`crate::adapter::NativeVerdict::Malformed`]，由 normalize 走 `UNKNOWN` 终态而非伪造结论。
#[must_use]
pub fn classify(stdout: &[u8]) -> NativeVerdict {
    let text = String::from_utf8_lossy(stdout);
    for line in text.lines() {
        match line.trim_end_matches('\r').trim() {
            "sat" => return NativeVerdict::Sat,
            "unsat" => return NativeVerdict::Unsat,
            "unknown" => return NativeVerdict::Unknown,
            _ => {}
        }
    }
    NativeVerdict::Malformed
}

/// Z3 适配器：注入进程端口 + 探测指纹 + formal 结果语义引擎（映射真源不在此）。
pub struct Z3Adapter {
    process: Arc<dyn EngineProcess>,
    fingerprint: Option<EngineFingerprint>,
    semantics: ResultSemanticEngine,
}

impl Z3Adapter {
    /// 构造适配器；`fingerprint` 为 `None` 表示探测未成功（此时 [`crate::z3::Z3Adapter::check_compatibility`] 为假）。
    #[must_use]
    pub fn new(
        process: Arc<dyn EngineProcess>,
        fingerprint: Option<EngineFingerprint>,
        semantics: ResultSemanticEngine,
    ) -> Self {
        Self {
            process,
            fingerprint,
            semantics,
        }
    }
}

impl VerificationEngineAdapter for Z3Adapter {
    fn describe(&self) -> EngineDescriptor {
        let mut supported = std::collections::BTreeSet::new();
        supported.insert("MODEL_SATISFIABILITY".to_string());
        supported.insert("PROPERTY_SATISFIABILITY".to_string());
        supported.insert("IMPLICATION_COUNTEREXAMPLE".to_string());
        EngineDescriptor {
            name: Z3_PROGRAM.to_string(),
            version: self.fingerprint.as_ref().map(|f| f.version.clone()),
            binary_digest: self
                .fingerprint
                .as_ref()
                .and_then(|f| f.binary_digest.clone()),
            supported_query_semantics: supported,
        }
    }

    fn check_compatibility(&self) -> bool {
        self.fingerprint.is_some()
    }

    fn translate(&self, goals: &[EngineGoal]) -> Result<EngineProgram, EngineError> {
        if goals.is_empty() {
            return Err(EngineError::EmptyGoals);
        }
        // set-logic 取自首目标（旧调用方单目标逐字节等价；多目标共享同一逻辑）。
        let logic = &goals[0].logic;
        let mut body = String::new();
        body.push_str("(set-logic ");
        body.push_str(logic);
        body.push_str(")\n");
        for goal in goals {
            // 逐目标 push / check-sat / pop 定界，保证一义务一行、互不污染，回填台账可定位。
            body.push_str("(push 1)\n; obligation: ");
            body.push_str(&goal.obligation_id);
            body.push('\n');
            body.push_str(goal.body.trim());
            body.push_str("\n(check-sat)\n(pop 1)\n");
        }
        Ok(EngineProgram {
            language: EngineLanguage::Smt2,
            program: Z3_PROGRAM,
            args: vec!["-smt2".to_string(), Z3_SCRIPT_FILE.to_string()],
            file_name: Z3_SCRIPT_FILE,
            body,
        })
    }

    fn execute(&self, script: &EngineProgram, cwd: &Path, budget: &ResourceBudget) -> RawRun {
        // 引擎内容走文件（不塞 argv、不用重定向符，见计划 C5 策略约束）；argv 只带 script.args。
        if let Err(e) = std::fs::write(cwd.join(script.file_name), &script.body) {
            // 写盘失败：不伪造，交回未跑哨兵（native=Malformed），normalize 记 UNKNOWN 终态。
            return RawRun {
                native: NativeVerdict::Malformed,
                outcome: ProcessOutcome {
                    exit_code: None,
                    stdout: Vec::new(),
                    stderr: format!("写入 SMT2 脚本失败: {e}").into_bytes(),
                    timed_out: false,
                    cancelled: false,
                    stdout_truncated: false,
                    stderr_truncated: false,
                },
            };
        }
        let outcome = self.process.run(script.program, &script.args, cwd, budget);
        let native = if outcome.cancelled {
            NativeVerdict::Cancelled
        } else if outcome.timed_out {
            NativeVerdict::Timeout
        } else {
            classify(&outcome.stdout)
        };
        RawRun { native, outcome }
    }

    fn normalize(&self, run: &RawRun, ctx: &SemanticsContext<'_>) -> NormalizedVerdict {
        // 运行时终态优先：取消 / 畸形（含写盘失败）无对应引擎原始词，保守记 UNKNOWN，绝不伪造。
        if run.outcome.cancelled || run.native == NativeVerdict::Cancelled {
            return NormalizedVerdict::Undetermined {
                logical_result: "UNKNOWN".to_string(),
                reason: "引擎执行被取消".to_string(),
            };
        }
        let Some(raw) = run.native.raw_result_key() else {
            return NormalizedVerdict::Undetermined {
                logical_result: "UNKNOWN".to_string(),
                reason: "stdout 无被识别的独占行 verdict（畸形/空输出）".to_string(),
            };
        };
        let input = RawInput {
            query_semantics: ctx.query_semantics,
            raw_engine_result: raw,
            completeness: ctx.completeness,
            semantic_translation: ctx.semantic_translation,
            assumption_status: ctx.assumption_status,
            evidence_status: ctx.evidence_status,
            applicability: ctx.applicability,
            attested_conditions: ctx.attested_conditions,
        };
        match self.semantics.map(&input) {
            MappingOutcome::Mapped {
                logical_result,
                mapping_rule_id,
                mapping_rule_version,
                decision_trace,
            } => NormalizedVerdict::Mapped {
                logical_result,
                mapping_rule_id,
                mapping_rule_version,
                decision_trace,
            },
            MappingOutcome::Rejected {
                error,
                reason,
                decision_trace,
                ..
            } => NormalizedVerdict::Rejected {
                error_code: error.as_code().to_string(),
                reason,
                decision_trace,
            },
        }
    }

    fn health_check(&self) -> EngineHealth {
        if self.fingerprint.is_some() {
            EngineHealth {
                available: true,
                reason: None,
            }
        } else {
            EngineHealth {
                available: false,
                reason: Some("Z3 未探测到（缺二进制或版本解析失败）".to_string()),
            }
        }
    }
}

/// 缺 Z3 环境的诚实替身：健康态不可用、执行返回未跑哨兵、normalize 记 UNKNOWN。
///
/// 服务层应先 [`crate::adapter::VerificationEngineAdapter::check_compatibility`] /
/// [`crate::adapter::VerificationEngineAdapter::health_check`] 判不可用并记 `NOT_EXECUTED`
/// 保留全部义务行；本替身保证即便被调用也**绝不伪造成功结论**（反装饰性第四道闸）。
pub struct UnavailableEngine;

impl UnavailableEngine {
    /// 新建缺位替身。
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Default for UnavailableEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl VerificationEngineAdapter for UnavailableEngine {
    fn describe(&self) -> EngineDescriptor {
        EngineDescriptor {
            name: Z3_PROGRAM.to_string(),
            version: None,
            binary_digest: None,
            supported_query_semantics: std::collections::BTreeSet::new(),
        }
    }

    fn check_compatibility(&self) -> bool {
        false
    }

    fn translate(&self, _goals: &[EngineGoal]) -> Result<EngineProgram, EngineError> {
        Err(EngineError::UnsafeEncoding(
            "引擎不可用，拒绝编码（义务行应由台账记 NOT_EXECUTED）".to_string(),
        ))
    }

    fn execute(&self, _script: &EngineProgram, _cwd: &Path, _budget: &ResourceBudget) -> RawRun {
        RawRun {
            native: NativeVerdict::Malformed,
            outcome: ProcessOutcome {
                exit_code: None,
                stdout: Vec::new(),
                stderr: b"engine unavailable: not executed".to_vec(),
                timed_out: false,
                cancelled: false,
                stdout_truncated: false,
                stderr_truncated: false,
            },
        }
    }

    fn normalize(&self, _run: &RawRun, _ctx: &SemanticsContext<'_>) -> NormalizedVerdict {
        NormalizedVerdict::Undetermined {
            logical_result: "UNKNOWN".to_string(),
            reason: "引擎不可用，未执行".to_string(),
        }
    }

    fn health_check(&self) -> EngineHealth {
        EngineHealth {
            available: false,
            reason: Some("Z3 环境缺位（未装配真引擎）".to_string()),
        }
    }
}
