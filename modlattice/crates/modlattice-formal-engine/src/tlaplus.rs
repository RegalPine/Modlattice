//! TLA+/TLC 适配器：**诚实不可用**形制（计划 D9，与 POC-09 No-Go 同源）。
//!
//! 规范来源（MLT-FV-005 §8.3，锚定 `poc/reports/poc09-tlaplus-spike.md` 实测分类词）：
//! - TLC 是**有限状态模型检查**——完成仅代表该有限状态空间已穷举，**有限检查完成 ≠ 一般性质
//!   证明**；超限/超时一律保守归 `UNKNOWN`，**绝不以超时/未完成冒充「无缺陷」**（POC-09 §6）；
//! - 分类词取自 tla2tools 标准输出原文（非臆造）：反例/死锁（`is violated` / `deadlock`）→
//!   原始 [`crate::adapter::NativeVerdict::Sat`]（找到失效实例，反向语义由 `result-mapping`
//!   依 `query_semantics` 裁决）；正常穷举无反例（`finished with exit code 0` /
//!   `model checking terminated on`）→ 原始 [`crate::adapter::NativeVerdict::Unsat`]；
//!   状态空间过大 / OOM / 语法错误 / 无命中 → [`crate::adapter::NativeVerdict::Malformed`]
//!   （归一 `UNKNOWN`）；**不新增 `NativeVerdict` 变体、不改 result-mapping YAML**（计划 D1）。
//!
//! 本机 `tla2tools.jar` 不可得（禁用网络下载，POC-09 结论 No-Go/BLOCKED），故 FV-P4/P5
//! **不得将 TLC 计入已验证引擎矩阵**：装配点（`runtime::capability::formal::build_engine_for`）
//! 对 [`crate::adapter::EngineLanguage::TlaPlus`] 探测失败即注入
//! [`crate::z3::UnavailableEngine::for_program`]（逐义务保留行 → 台账 `NOT_EXECUTED`），
//! 且**不设假 `MODLATTICE_REQUIRE_TLC` 开关**冒充可用。本适配器的 `classify_tlc` 已实现并单测，
//! 备 jar 可得环境直接复用（补齐环境无需改分类代码，照 POC-09 §6）。

use std::path::Path;
use std::sync::Arc;

use modlattice_formal::result_semantics::ResultSemanticEngine;

use crate::adapter::{
    EngineDescriptor, EngineError, EngineGoal, EngineHealth, EngineLanguage, EngineProgram,
    NativeVerdict, NormalizedVerdict, RawRun, SemanticsContext, VerificationEngineAdapter,
};
use crate::probe::EngineFingerprint;
use crate::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};

/// TLC 可执行程序名（部分发行版提供裸 `tlc` 启动器；本机无 → 探测失败走诚实缺位）。
pub const TLAPLUS_PROGRAM: &str = "tlc";
/// 交给 TLC 的模型相对文件名（落在注入 `cwd` 内；argv 只带此安全令牌）。
pub const TLAPLUS_MODEL_FILE: &str = "fv-model.tla";

/// 纯函数：从 TLC 的 stdout/stderr 原始字节（+ 是否超时）分类出 [`crate::adapter::NativeVerdict`]。
///
/// 判定顺序严格照 POC-09 `classify`（先资源超限，再死锁/反例，最后完成），避免报错文本里的
/// `states generated` 被误判为完成；解析不到任一判定词保守
/// [`crate::adapter::NativeVerdict::Malformed`]（归一 `UNKNOWN`），绝不伪造「无缺陷」。
#[must_use]
pub fn classify_tlc(stdout: &[u8], timed_out: bool) -> NativeVerdict {
    // 超时/被强杀：状态空间未穷举，不得读成通过 → 保守 Malformed（归一 UNKNOWN）。
    if timed_out {
        return NativeVerdict::Malformed;
    }
    let text = String::from_utf8_lossy(stdout).to_ascii_lowercase();
    // 资源超限（状态空间过大 / OOM）：:845 超时或资源耗尽 ≠ 验证通过 → 保守 UNKNOWN。
    if text.contains("state space is too big") || text.contains("out of memory") {
        return NativeVerdict::Malformed;
    }
    // 死锁 / 不变式违反 / 反例轨迹 = 找到失效实例 → 原始 Sat（反向语义由映射裁决）。
    if text.contains("deadlock") || text.contains("is violated") || text.contains("the behavior") {
        return NativeVerdict::Sat;
    }
    // 正常穷举且无上述：该有限空间内无反例 → 原始 Unsat（有界，非无界证明）。
    if text.contains("finished with exit code 0") || text.contains("model checking terminated on") {
        return NativeVerdict::Unsat;
    }
    // 其余（语法错误 / JVM 报错 / 空输出）保守 UNKNOWN，绝不伪造。
    NativeVerdict::Malformed
}

/// TLA+/TLC 适配器：注入进程端口 + 探测指纹 + formal 结果语义引擎（映射真源不在此）。
///
/// 本机缺 `tlc`/jar → 探测失败 → 装配点注入 [`crate::z3::UnavailableEngine`]，本类型不被构造；
/// 仅当环境暴露可探测的 TLC 时由 `build_engine_for` 实例化（诚实计入的前提是**真跑取证**）。
pub struct TlaPlusAdapter {
    process: Arc<dyn EngineProcess>,
    fingerprint: Option<EngineFingerprint>,
    semantics: ResultSemanticEngine,
}

impl TlaPlusAdapter {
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

impl VerificationEngineAdapter for TlaPlusAdapter {
    fn describe(&self) -> EngineDescriptor {
        let mut supported = std::collections::BTreeSet::new();
        supported.insert("SAFETY_INVARIANT".to_string());
        supported.insert("LIVENESS_CHECKED".to_string());
        EngineDescriptor {
            name: TLAPLUS_PROGRAM.to_string(),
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
        // TLA+ 模块即 .tla 文本：逐义务体按稳定序拼接（每条注释分隔可定位），
        // 不变式/属性由义务 body 自带（`INVARIANT`/`PROPERTY` 在 .cfg 侧，此处保守只落 .tla）。
        let mut body = String::new();
        for goal in goals {
            body.push_str("\\* obligation: ");
            body.push_str(&goal.obligation_id);
            body.push('\n');
            body.push_str(goal.body.trim());
            body.push('\n');
        }
        Ok(EngineProgram {
            language: EngineLanguage::TlaPlus,
            program: TLAPLUS_PROGRAM,
            args: vec![TLAPLUS_MODEL_FILE.to_string()],
            file_name: TLAPLUS_MODEL_FILE,
            body,
        })
    }

    fn execute(&self, script: &EngineProgram, cwd: &Path, budget: &ResourceBudget) -> RawRun {
        if let Err(e) = std::fs::write(cwd.join(script.file_name), &script.body) {
            return RawRun {
                native: NativeVerdict::Malformed,
                outcome: ProcessOutcome {
                    exit_code: None,
                    stdout: Vec::new(),
                    stderr: format!("写入 TLA+ 模型失败: {e}").into_bytes(),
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
        } else {
            classify_tlc(&outcome.stdout, outcome.timed_out)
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
                reason: Some(
                    "TLA+/TLC 未探测到（缺 tlc 或 tla2tools.jar，POC-09 因环境 No-Go）".to_string(),
                ),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 分类词回归（锚定 POC-09 `classify_maps_words` 实测文本，非臆造）：
    /// 完成 / 反例 / 死锁 / 超限 / 报错 / 超时各得预期原始词。
    #[test]
    fn classify_tlc_maps_anchored_words_never_fabricates_pass() {
        // 正常穷举无反例 → 原始 Unsat（有界，非无界证明）。
        let done = "Model checking terminated on 5 states.\nFinished with exit code 0\n";
        assert_eq!(classify_tlc(done.as_bytes(), false), NativeVerdict::Unsat);
        // 不变式违反（含反例轨迹）→ 原始 Sat（找到失效）。
        let viol = "Error: Invariant Inv is violated.\nThe behavior...\n";
        assert_eq!(classify_tlc(viol.as_bytes(), false), NativeVerdict::Sat);
        // 死锁 → Sat（失效实例）。
        let dl = "Error: Deadlock reached at state:\n";
        assert_eq!(classify_tlc(dl.as_bytes(), false), NativeVerdict::Sat);
        // 状态空间过大 → Malformed（:845 资源耗尽 ≠ 通过），即便文本含 terminated。
        let big = "Model checking terminated on 5 states.\nThe state space is too big.\n";
        assert_eq!(
            classify_tlc(big.as_bytes(), false),
            NativeVerdict::Malformed
        );
        // 语法错误（含 states generated 但整体失败）→ Malformed，不误判 Unsat。
        let err = "*** MCError: line 3, column 5\n79 states generated\n";
        assert_eq!(
            classify_tlc(err.as_bytes(), false),
            NativeVerdict::Malformed
        );
        // 超时 → Malformed（未完成不得读成通过）。
        assert_eq!(
            classify_tlc(b"Finished with exit code 0\n", true),
            NativeVerdict::Malformed
        );
        // 空输出 → Malformed。
        assert_eq!(classify_tlc(b"", false), NativeVerdict::Malformed);
    }
}
