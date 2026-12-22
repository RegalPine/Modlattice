//! Lean 适配器：纯函数 `#print axioms` 公理审计 + [`crate::adapter::VerificationEngineAdapter`] 实现。
//!
//! 红线（MLT-FV-005 §8.4，锚定 `poc/reports/poc10-lean4-spike.md` 实测）：
//! - Lean 无原生 sat/unsat，结论由 **`#print axioms` 公理集派生**（定理证明器）：
//!   `sorryAx` 出现即「未证」→ 保守 [`crate::adapter::NativeVerdict::Malformed`]（归一走 `UNKNOWN`，
//!   **绝不伪造为已证**）；含核心之外公理（未登记）→ 同保守 `Malformed`；仅核心公理 / 无公理 →
//!   定理在可信基座上证成，映射为 [`crate::adapter::NativeVerdict::Unsat`]（等价「无反例 / 无失效」，
//!   与 check 式义务一致；**不新增 `NativeVerdict` 变体、不改 result-mapping YAML**，计划 D1）；
//! - 只认 `#print axioms` 派生行，编译告警（`declaration uses 'sorry'`）**不污染**判定（照 poc10）；
//! - 兼容现代 `'decl' depends on axioms: [ … ]` / `'decl' does not depend on any axioms` 与
//!   早期 `axioms for <decl>: …` 两形制。
//!
//! 能力边界（如实声明，不以 UNKNOWN 冒充）：本轨道**无 mathlib**，可用引理受限，
//! 超出核心基座且未登记的构造按「未证」处理（`Malformed`→`UNKNOWN`），FV-001 §6.6 V3 不支持。
//! 缺 Lean 环境由装配点注入 [`crate::z3::UnavailableEngine::for_program`]（见计划 D9）。

use std::path::Path;
use std::sync::Arc;

use modlattice_formal::result_semantics::ResultSemanticEngine;

use crate::adapter::{
    EngineDescriptor, EngineError, EngineGoal, EngineHealth, EngineLanguage, EngineProgram,
    NativeVerdict, NormalizedVerdict, RawRun, SemanticsContext, VerificationEngineAdapter,
};
use crate::probe::EngineFingerprint;
use crate::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};

/// Lean 可执行程序名（`elan` 装的裸名 `lean`；非绝对路径）。
pub const LEAN_PROGRAM: &str = "lean";
/// 交给 Lean 的模型相对文件名（落在注入 `cwd` 内；argv 只带此安全令牌）。
pub const LEAN_MODEL_FILE: &str = "fv-model.lean";

/// Lean 4 核心逻辑一致公理（无需额外登记即可视为可信基座，照 poc10 `CORE_AXIOMS`）。
pub const CORE_AXIOMS: &[&str] = &[
    "propext",
    "Classical.choice",
    "Quot.sound",
    "funext",
    "ofReduceBool",
];

/// 纯函数：从 Lean 的 stdout 原始字节经 `#print axioms` 审计分类出 [`crate::adapter::NativeVerdict`]。
///
/// 解析不到任何 axioms 派生行（编译失败 / 缺 `#print axioms`）保守
/// [`crate::adapter::NativeVerdict::Malformed`]（归一 `UNKNOWN`），绝不伪造证成。
#[must_use]
pub fn classify_lean(stdout: &[u8]) -> NativeVerdict {
    let text = String::from_utf8_lossy(stdout);
    match extract_axioms(&text) {
        Some(axioms) => classify_axioms(&axioms),
        None => NativeVerdict::Malformed,
    }
}

/// 纯函数：给定公理名集合归类（便于单测，不需装 lean）。
#[must_use]
pub fn classify_axioms(axioms: &[String]) -> NativeVerdict {
    // sorryAx / 含 sorry → 未证：保守 UNKNOWN，绝不升为已证。
    if axioms
        .iter()
        .any(|a| a.contains("sorryAx") || a.contains("sorry"))
    {
        return NativeVerdict::Malformed;
    }
    // 仅核心公理 / 空集 → 定理在可信基座上证成（映射 Unsat = 无失效）。
    if axioms.iter().all(|a| CORE_AXIOMS.contains(&a.as_str())) {
        return NativeVerdict::Unsat;
    }
    // 含核心之外未登记公理 → 不可采信，保守 UNKNOWN。
    NativeVerdict::Malformed
}

/// 解析 `#print axioms` 输出为公理名列表（取首个命中行；单义务文件典型一 decl）。
///
/// 兼容两形制（照 poc10 `parse_axioms`，去 decl 过滤）：
/// - 现代：`'<decl>' depends on axioms: [a, b]` / `'<decl>' does not depend on any axioms`；
/// - 早期：`axioms for <decl>: a, b` / `axioms for <decl>: No axioms!`。
fn extract_axioms(text: &str) -> Option<Vec<String>> {
    for line in text.lines() {
        let l = line.trim();
        if let Some(pos) = l.find("depends on axioms:") {
            return Some(parse_axiom_list(&l[pos + "depends on axioms:".len()..]));
        }
        if l.contains("does not depend on any axioms") {
            return Some(Vec::new());
        }
        if let Some(after) = l.strip_prefix("axioms for")
            && let Some(colon) = after.find(':')
        {
            return Some(parse_axiom_list(&after[colon + 1..]));
        }
    }
    None
}

/// 解析公理列表文本：去 `[]`、逗号切分；`No axioms!` / 空 → 空集（照 poc10）。
fn parse_axiom_list(raw: &str) -> Vec<String> {
    let body = raw
        .trim()
        .trim_matches(|c| c == '[' || c == ']' || c == ' ');
    if body.eq_ignore_ascii_case("no axioms!") || body.is_empty() {
        return Vec::new();
    }
    body.split(',')
        .map(|s| s.trim().trim_matches(|c| c == '[' || c == ']').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Lean 适配器：注入进程端口 + 探测指纹 + formal 结果语义引擎（映射真源不在此）。
pub struct LeanAdapter {
    process: Arc<dyn EngineProcess>,
    fingerprint: Option<EngineFingerprint>,
    semantics: ResultSemanticEngine,
}

impl LeanAdapter {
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

impl VerificationEngineAdapter for LeanAdapter {
    fn describe(&self) -> EngineDescriptor {
        let mut supported = std::collections::BTreeSet::new();
        supported.insert("THEOREM_PROVEN".to_string());
        supported.insert("PROPERTY_SATISFIABILITY".to_string());
        EngineDescriptor {
            name: LEAN_PROGRAM.to_string(),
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
        // Lean 源即 .lean 文本：逐义务体按稳定序拼接（每条注释分隔可定位），
        // 义务 body 须自带 `theorem … := …` 与 `#print axioms …`（证成审计入口）。
        let mut body = String::new();
        for goal in goals {
            body.push_str("-- obligation: ");
            body.push_str(&goal.obligation_id);
            body.push('\n');
            body.push_str(goal.body.trim());
            body.push('\n');
        }
        Ok(EngineProgram {
            language: EngineLanguage::Lean,
            program: LEAN_PROGRAM,
            args: vec![LEAN_MODEL_FILE.to_string()],
            file_name: LEAN_MODEL_FILE,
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
                    stderr: format!("写入 Lean 模型失败: {e}").into_bytes(),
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
            classify_lean(&outcome.stdout)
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
                reason: Some("Lean 未探测到（缺二进制或 elan 工具链未就绪）".to_string()),
            }
        }
    }
}
