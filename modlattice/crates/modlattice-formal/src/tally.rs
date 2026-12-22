//! 台账纪律（FVP4-03）。
//!
//! 把 [`crate::result_semantics`] 之外的「执行覆盖记账」收敛为单一真源。移植自
//! `modlattice-schema/src/validation/engine.rs:5-23` 的两条推导规则，并完整照抄
//! `engine.rs` 的 `Tally::into_layer`（实测 `:568-614`）四段优先级裁决，使「未执行的
//! 检查不得记为通过」（MLT-IMPL-05 §9.2）不依赖各处小心维护，而由此唯一入口保证：
//!
//! 1. `executed == 0` → [`crate::tally::TallyStatus::NotExecuted`]（并追加一条 [`crate::tally::TallySeverity::Error`]
//!    说明，且 `executed_checks` 保持 0——省略会让调用方误读为「无问题」）；
//! 2. 含 [`crate::tally::TallySeverity::Error`] 问题 → [`crate::tally::TallyStatus::Failed`]；
//! 3. 无跳过项 → [`crate::tally::TallyStatus::Passed`]；
//! 4. `executed > 0 && skipped > 0` → [`crate::tally::TallyStatus::Partial`]。
//!
//! 纪律：一个检查只有在**真的判定过**时才 [`crate::tally::Tally::record_executed`]；目标定位不到、
//! 引擎缺位、不可判定的约束一律 [`crate::tally::Tally::record_skip`] 并保留一条说明行，**绝不静默计入
//! 通过、绝不删行**。这是 FVP4-04/07「缺 Z3 环境保留全部义务行」的类型层地基。
//!
//! 状态词 `NOT_EXECUTED / FAILED / PASSED / PARTIAL` 复用 MLT-IMPL-05 §9.1 验证层既有
//! 集合（与 `engine.rs` 同源），不新造第四套划域词表（MLT-PLAN-FV-001 §1.3）。

/// 台账问题的严重级别（对齐 MLT-IMPL-05 §9.1 验证层用词，非新造词表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TallySeverity {
    /// 说明性信息（如「未执行的检查」留痕）。
    Info,
    /// 告警（不阻断，但需在验收表呈现）。
    Warning,
    /// 错误（判定失败或本层未执行）。
    Error,
}

impl TallySeverity {
    /// 稳定 SCREAMING 码字符串。
    #[must_use]
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warning => "WARNING",
            Self::Error => "ERROR",
        }
    }
}

/// 一条被跳过（未执行）的检查：保留原因与可选定位节点，供「保留行不删」核对。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedCheck {
    /// 跳过原因（人类可读，收敛时转成 [`crate::tally::TallySeverity::Info`] 说明行）。
    pub reason: String,
    /// 模型内定位节点（如义务 ID / 字段路径），定位不到时为 `None`。
    pub node: Option<String>,
}

/// 收敛后随状态产出的一条台账问题。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TallyIssue {
    /// 严重级别。
    pub severity: TallySeverity,
    /// 诊断消息。
    pub message: String,
}

/// 台账收敛状态（唯一裁决词，复用 MLT-IMPL-05 §9.1 验证层既有四态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TallyStatus {
    /// 一次检查都没真正执行：不得被读成「通过」。
    NotExecuted,
    /// 执行了且存在 [`crate::tally::TallySeverity::Error`] 判定。
    Failed,
    /// 全部计划检查均执行且无跳过。
    Passed,
    /// 执行了部分检查，仍有未执行/跳过项。
    Partial,
}

impl TallyStatus {
    /// 稳定 SCREAMING 码字符串（对外表述一律用此，禁自造）。
    #[must_use]
    pub fn as_code(self) -> &'static str {
        match self {
            Self::NotExecuted => "NOT_EXECUTED",
            Self::Failed => "FAILED",
            Self::Passed => "PASSED",
            Self::Partial => "PARTIAL",
        }
    }
}

/// 单层执行台账（记账核心）。
///
/// 只有 [`crate::tally::Tally::record_executed`] / [`crate::tally::Tally::record_error`] 会推进 `executed`；
/// [`crate::tally::Tally::record_skip`] 只保留行、绝不计入执行数，因此「定位不到」不可能被写成「通过」。
#[derive(Debug, Clone, Default)]
pub struct Tally {
    executed: u32,
    skipped: Vec<SkippedCheck>,
    issues: Vec<TallyIssue>,
}

impl Tally {
    /// 新建空台账（`executed == 0`，收敛必为 [`crate::tally::TallyStatus::NotExecuted`]）。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 记一次真正判定过的检查（结果可为通过）。
    pub fn record_executed(&mut self) {
        self.executed += 1;
    }

    /// 记 `n` 次真正判定过的检查。
    pub fn record_executed_n(&mut self, n: u32) {
        self.executed += n;
    }

    /// 记一次判定过但失败（ERROR）的检查：计入 `executed`，并追加一条 ERROR 问题。
    pub fn record_error(&mut self, message: impl Into<String>) {
        self.executed += 1;
        self.issues.push(TallyIssue {
            severity: TallySeverity::Error,
            message: message.into(),
        });
    }

    /// 追加一条非失败问题（如 WARNING），不改变 `executed`。
    pub fn push_issue(&mut self, severity: TallySeverity, message: impl Into<String>) {
        self.issues.push(TallyIssue {
            severity,
            message: message.into(),
        });
    }

    /// 记一次未执行/跳过（定位不到、引擎缺位等），**保留行、不去重、绝不静默计通过**。
    pub fn record_skip(&mut self, reason: impl Into<String>, node: Option<String>) {
        self.skipped.push(SkippedCheck {
            reason: reason.into(),
            node,
        });
    }

    /// 已判定执行的检查数。
    #[must_use]
    pub fn executed(&self) -> u32 {
        self.executed
    }

    /// 未执行/跳过的检查行（用于核对「保留行不删」）。
    #[must_use]
    pub fn skipped(&self) -> &[SkippedCheck] {
        &self.skipped
    }

    /// 跳过行数（义务行保留性的机器判据）。
    #[must_use]
    pub fn skipped_count(&self) -> usize {
        self.skipped.len()
    }

    /// 收敛为（状态, 问题清单）——唯一裁决入口。
    ///
    /// 四段优先级（逐字照抄 `engine.rs:569-607` 的 `into_layer`）：
    /// `executed==0 → NotExecuted`（追加 ERROR 说明行）→ 含 ERROR → `Failed` →
    /// 无跳过 → `Passed` → 否则 `Partial`。每条跳过都转一条 INFO 说明，**不省行**。
    #[must_use]
    pub fn into_status(self) -> (TallyStatus, Vec<TallyIssue>) {
        // 先为每条 skip 生成一条 INFO 说明行（保留行不删），再并入既有 issues。
        let mut out = Vec::with_capacity(self.issues.len() + self.skipped.len());
        for skip in &self.skipped {
            let node = skip
                .node
                .as_ref()
                .map_or_else(String::new, |n| format!("（{n}）"));
            out.push(TallyIssue {
                severity: TallySeverity::Info,
                message: format!("未执行的检查：{}{node}", skip.reason),
            });
        }
        out.extend(self.issues.iter().cloned());

        if self.executed == 0 {
            let reason = self.skipped.first().map_or_else(
                || "没有可执行的检查".to_string(),
                |skip| skip.reason.clone(),
            );
            out.push(TallyIssue {
                severity: TallySeverity::Error,
                message: format!("台账未执行：{reason}"),
            });
            return (TallyStatus::NotExecuted, out);
        }

        let status = if self
            .issues
            .iter()
            .any(|issue| issue.severity == TallySeverity::Error)
        {
            TallyStatus::Failed
        } else if self.skipped.is_empty() {
            TallyStatus::Passed
        } else {
            TallyStatus::Partial
        };
        (status, out)
    }
}
