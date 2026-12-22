//! Alloy 适配器：纯函数按输出分类（`check`/`run` 裁决行）+ [`crate::adapter::VerificationEngineAdapter`] 实现。
//!
//! 红线（MLT-FV-005 §8.2，锚定 `poc/reports/poc08-alloy-spike.md` 实测）：
//! - Alloy CLI 对 `check` **求解否定**——`SAT` = 找到反例（断言在给定 scope 下无效），
//!   `UNSAT` = 无反例（有界内有效）；本分类器**只如实提取引擎吐出的原始 sat/unsat**，
//!   反向语义由 [`modlattice_formal::result_semantics`] 依 `query_semantics` 数据驱动裁决
//!   （适配器不内置反向映射，**不新增 `NativeVerdict` 变体、不改 result-mapping YAML**，计划 D1）；
//! - 只认含 `check`/`run` 令牌的裁决行（逐行、避免告警文本污染，照 poc08 `classify`），
//!   无任何命中（含空输出 / 语法错误 / JVM 报错）保守 [`crate::adapter::NativeVerdict::Malformed`]，
//!   由归一走 `UNKNOWN` 终态而非伪造结论；
//! - 有限 scope「无反例」**≠** 无界证明（BOUNDED_PASS 边界元数据由义务侧 `completeness` 承载，
//!   适配器不自证无界）。
//!
//! 缺 Alloy 环境（无二进制 / 需 `JAVA_HOME` 未配）由装配点注入
//! [`crate::z3::UnavailableEngine::for_program`]（保留全部义务行，见计划 D9）。

use std::path::Path;
use std::sync::Arc;

use modlattice_formal::result_semantics::ResultSemanticEngine;

use crate::adapter::{
    EngineDescriptor, EngineError, EngineGoal, EngineHealth, EngineLanguage, EngineProgram,
    NativeVerdict, NormalizedVerdict, RawRun, SemanticsContext, VerificationEngineAdapter,
};
use crate::probe::EngineFingerprint;
use crate::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};

/// Alloy 可执行程序名（Homebrew `alloy` 包装器，内部经 `java -jar`；非绝对路径）。
pub const ALLOY_PROGRAM: &str = "alloy";
/// 交给 Alloy 的模型相对文件名（落在注入 `cwd` 内；argv 只带此安全令牌，不带内容）。
pub const ALLOY_MODEL_FILE: &str = "fv-model.als";

/// 纯函数：从 Alloy CLI 的输出原始字节（实测裁决行落 stderr，合并流传入）分类出 [`crate::adapter::NativeVerdict`]。
///
/// 逐行找含 `check`/`run` 令牌的裁决行（照 poc08 `classify`，避免告警文本误判），
/// 先判 `unsat`（含 `sat` 子串）再判 `sat`：
/// - `check` 行 `SAT`（找到反例）→ [`crate::adapter::NativeVerdict::Sat`]；
/// - `check` 行 `UNSAT`（无反例）→ [`crate::adapter::NativeVerdict::Unsat`]；
/// - `run` 行 `SAT`（找到实例）→ [`crate::adapter::NativeVerdict::Sat`]；
/// - 其余（无命中 / `run` 无实例 / 畸形）→ [`crate::adapter::NativeVerdict::Malformed`]。
#[must_use]
pub fn classify_alloy(stdout: &[u8]) -> NativeVerdict {
    let text = String::from_utf8_lossy(stdout);
    for line in text.lines() {
        let lower = line.trim_end_matches('\r').to_ascii_lowercase();
        let is_check = lower.contains("check");
        let is_run = !is_check && lower.contains("run");
        if !is_check && !is_run {
            continue;
        }
        // 先判 unsat（其字面含 "sat" 子串），避免误判。
        let unsat = lower.contains("unsat");
        let sat = !unsat && lower.contains("sat");
        if !sat && !unsat {
            continue;
        }
        if is_check {
            return if sat {
                NativeVerdict::Sat
            } else {
                NativeVerdict::Unsat
            };
        }
        return if sat {
            NativeVerdict::Sat
        } else {
            NativeVerdict::Malformed
        };
    }
    NativeVerdict::Malformed
}

/// Alloy 适配器：注入进程端口 + 探测指纹 + formal 结果语义引擎（映射真源不在此）。
pub struct AlloyAdapter {
    process: Arc<dyn EngineProcess>,
    fingerprint: Option<EngineFingerprint>,
    semantics: ResultSemanticEngine,
}

impl AlloyAdapter {
    /// 构造适配器；`fingerprint` 为 `None` 表示探测未成功（此时 `check_compatibility` 为假）。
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

impl VerificationEngineAdapter for AlloyAdapter {
    fn describe(&self) -> EngineDescriptor {
        let mut supported = std::collections::BTreeSet::new();
        supported.insert("PROPERTY_SATISFIABILITY".to_string());
        supported.insert("MODEL_SATISFIABILITY".to_string());
        EngineDescriptor {
            name: ALLOY_PROGRAM.to_string(),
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
        // Alloy 模型即 .als 文本：逐义务体按稳定序拼接（每条以注释分隔可定位），
        // scope 由上层写入义务 body 的 `for N` 子句（Alloy scope 内嵌模型，非命令行）。
        let mut body = String::new();
        for goal in goals {
            body.push_str("// obligation: ");
            body.push_str(&goal.obligation_id);
            body.push('\n');
            body.push_str(goal.body.trim());
            body.push('\n');
        }
        Ok(EngineProgram {
            language: EngineLanguage::Alloy,
            program: ALLOY_PROGRAM,
            args: vec![
                "exec".to_string(),
                "-f".to_string(),
                ALLOY_MODEL_FILE.to_string(),
            ],
            file_name: ALLOY_MODEL_FILE,
            body,
        })
    }

    fn execute(&self, script: &EngineProgram, cwd: &Path, budget: &ResourceBudget) -> RawRun {
        // 模型走文件（不塞 argv、不用重定向符，计划 C5 策略约束）；argv 只带 script.args。
        if let Err(e) = std::fs::write(cwd.join(script.file_name), &script.body) {
            return RawRun {
                native: NativeVerdict::Malformed,
                outcome: ProcessOutcome {
                    exit_code: None,
                    stdout: Vec::new(),
                    stderr: format!("写入 Alloy 模型失败: {e}").into_bytes(),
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
            // 实测 Alloy CLI（`exec -f`）把 `check`/`run` 裁决行写到 **stderr**（stdout 常空），
            // 而既有桩（`StubProcess::with_stdout`）把裁决行喂到 stdout；为兼容两种落点、
            // 不依赖具体 CLI 版本把裁决写哪路，对 **stdout‖stderr 合并流**分类（裁决行只出现一次）。
            let mut combined = Vec::with_capacity(outcome.stdout.len() + outcome.stderr.len() + 1);
            combined.extend_from_slice(&outcome.stdout);
            combined.push(b'\n');
            combined.extend_from_slice(&outcome.stderr);
            classify_alloy(&combined)
        };
        RawRun { native, outcome }
    }

    fn normalize(&self, run: &RawRun, ctx: &SemanticsContext<'_>) -> NormalizedVerdict {
        crate::adapter::normalize_raw(run, ctx, &self.semantics)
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
                reason: Some("Alloy 未探测到（缺二进制或 JAVA_HOME 未配）".to_string()),
            }
        }
    }
}
