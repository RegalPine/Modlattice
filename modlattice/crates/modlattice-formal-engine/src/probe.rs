//! 装配期引擎探测：跑一次 `z3 --version` 采集版本指纹，缺环境返回 `None`。
//!
//! 探测走注入的 [`crate::process_port::EngineProcess`] 端口（本 crate 零 `std::process`）。
//! 二进制内容摘要 [`crate::probe::Z3Fingerprint::binary_digest`] 只有 runtime 侧（知道 canonicalize
//! 后的真实路径、可读文件）能算，故此处留 `None`，由装配点（local/server）补填或保持缺省。
//! 探测失败（无二进制 / 非零退出 / 版本不可解析）→ [`crate::probe::probe_version`] 返回 `None`
//! → 装配点注入 [`crate::z3::UnavailableEngine`]（保留全部义务行，见计划 D5）。

use std::path::Path;

use crate::process_port::{EngineProcess, ResourceBudget};
use crate::z3::Z3_PROGRAM;

/// Z3 版本指纹（引擎自报版本 + 可选二进制内容摘要）。
///
/// 版本字符串属**非确定性排除项**：canonical 决策投影一律**不含** `version` / `binary_digest`
/// 等引擎自报量（见计划 D5 / FV-P4 计划正文），此结构仅用于诊断与证据留痕。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Z3Fingerprint {
    /// 引擎自报版本（如 `4.12.2`）。
    pub version: String,
    /// 二进制内容摘要 hex（由装配点补填；端口探测本身无法取得真实路径时为 `None`）。
    pub binary_digest: Option<String>,
}

/// 端口探测用的宽松预算（版本查询是轻量、快速失败的操作）。
pub const PROBE_BUDGET: ResourceBudget = ResourceBudget {
    timeout_ms: 5_000,
    max_stdout_bytes: 4096,
    max_stderr_bytes: 4096,
};

/// 从 `z3 --version` 的 stdout 解析版本串（纯函数，便于单测）。
///
/// 取形如 `X.Y[.Z]` 的首个数字段 token；解析不到返回 `None`（诚实缺位，不猜）。
#[must_use]
pub fn parse_version(stdout: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stdout);
    for token in text.split_whitespace() {
        let core = token.trim_matches(|c: char| !(c.is_ascii_digit() || c == '.'));
        let has_digit = core.chars().next().is_some_and(|c| c.is_ascii_digit());
        let dotted = core.contains('.') && core.chars().all(|c| c.is_ascii_digit() || c == '.');
        if has_digit && dotted {
            return Some(core.to_string());
        }
    }
    None
}

/// 装配期一次版本探测：跑 `z3 --version`，成功返回版本串，缺环境返回 `None`。
pub fn probe_version(process: &dyn EngineProcess, cwd: &Path) -> Option<String> {
    let args = vec!["--version".to_string()];
    let outcome = process.run(Z3_PROGRAM, &args, cwd, &PROBE_BUDGET);
    if outcome.cancelled || outcome.timed_out {
        return None;
    }
    if !matches!(outcome.exit_code, Some(0)) {
        return None;
    }
    parse_version(&outcome.stdout)
}
