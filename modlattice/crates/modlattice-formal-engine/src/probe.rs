//! 装配期引擎探测：跑一次版本查询命令采集版本指纹，缺环境返回 `None`。
//!
//! 探测走注入的 [`crate::process_port::EngineProcess`] 端口（本 crate 零 `std::process`）。
//! 二进制内容摘要 [`crate::probe::EngineFingerprint::binary_digest`] 只有 runtime 侧（知道 canonicalize
//! 后的真实路径、可读文件）能算，故此处留 `None`，由装配点（local/server）补填或保持缺省。
//! 探测失败（无二进制 / 非零退出 / 版本不可解析）→ [`crate::probe::probe_version`] 返回 `None`
//! → 装配点注入 [`crate::z3::UnavailableEngine`]（保留全部义务行，见计划 D5）。
//! FVP5-01 起指纹与探测命令均语言中立：[`crate::probe::EngineFingerprint`] 由
//! [`crate::probe::probe_version_for`] 按任意 `program` / `version_args` 采集，
//! [`crate::probe::probe_version`] 保留为 Z3 专用便捷包装（行为逐字节不变）。

use std::path::Path;

use crate::process_port::{EngineProcess, ResourceBudget};
use crate::z3::Z3_PROGRAM;

/// 引擎版本指纹（引擎自报版本 + 可选二进制内容摘要），语言中立（Z3/Alloy/Lean/TLA+ 共用）。
///
/// 版本字符串属**非确定性排除项**：canonical 决策投影一律**不含** `version` / `binary_digest`
/// 等引擎自报量（见计划 D5 / FV-P4 计划正文），此结构仅用于诊断与证据留痕。
/// 引擎标识不在此冗余——它由 [`crate::adapter::EngineProgram::program`] 与
/// [`crate::adapter::EngineDescriptor::name`] 承载（单一真源），故本指纹保持两字段。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineFingerprint {
    /// 引擎自报版本（如 `4.12.2`）。
    pub version: String,
    /// 二进制内容摘要 hex（由装配点补填；端口探测本身无法取得真实路径时为 `None`）。
    pub binary_digest: Option<String>,
}

/// 向后兼容别名：旧名 `Z3Fingerprint` 继续可编译（FVP5-01 泛化的零改动保障，见计划 D1）。
pub type Z3Fingerprint = EngineFingerprint;

/// 端口探测用的宽松预算（版本查询是轻量、快速失败的操作）。
pub const PROBE_BUDGET: ResourceBudget = ResourceBudget {
    timeout_ms: 5_000,
    max_stdout_bytes: 4096,
    max_stderr_bytes: 4096,
};

/// 从版本查询命令的 stdout 解析版本串（纯函数，便于单测）。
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

/// 装配期版本探测（语言中立）：跑 `program version_args`，成功返回版本串，缺环境返回 `None`。
#[must_use]
pub fn probe_version_for(
    process: &dyn EngineProcess,
    cwd: &Path,
    program: &str,
    version_args: &[&str],
) -> Option<String> {
    let args: Vec<String> = version_args.iter().map(|a| (*a).to_string()).collect();
    let outcome = process.run(program, &args, cwd, &PROBE_BUDGET);
    if outcome.cancelled || outcome.timed_out {
        return None;
    }
    if !matches!(outcome.exit_code, Some(0)) {
        return None;
    }
    parse_version(&outcome.stdout)
}

/// Z3 便捷包装：等价于 `probe_version_for(process, cwd, Z3_PROGRAM, &["--version"])`，
/// 保留旧签名使既有调用点（如 runtime 装配）零改动（行为逐字节不变，见计划 D1）。
#[must_use]
pub fn probe_version(process: &dyn EngineProcess, cwd: &Path) -> Option<String> {
    probe_version_for(process, cwd, Z3_PROGRAM, &["--version"])
}
