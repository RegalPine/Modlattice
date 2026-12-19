//! 执行状态机（MLT-ARCH-014 §8.1 —— 全系统 Execution 状态的唯一定义来源）。
//!
//! MLT-IMPL-07 的示例形状与本词表在语义上一致，差异仅在同步 trait 签名（ADR-016）。
//! 未定义的迁移不得发生；终态记录不得通过普通更新重新打开，需要再次执行时必须创建
//! 新的 Execution。

use modlattice_kernel::error::{DomainError, ErrorCategory, code};

/// 执行状态十一态（ARCH-014 §8.1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExecutionStatus {
    /// 异步请求已受理并回执，Execution 已创建。
    Accepted,
    /// Execution 已创建，等待调度。
    Pending,
    /// 已通过执行前置与授权检查。
    Authorized,
    /// 未通过执行前置或授权检查（终态，须保留拒绝原因）。
    Rejected,
    /// 正在执行。
    Running,
    /// 已请求取消，取消尚未完成。
    CancelRequested,
    /// 已取消（终态）。
    Cancelled,
    /// 执行超时（终态）。
    TimedOut,
    /// 执行中断，需完成恢复检查后才能继续或终止。
    NeedsRecovery,
    /// 执行成功（终态）。
    Succeeded,
    /// 执行失败（终态）。
    Failed,
}

impl ExecutionStatus {
    /// 稳定标识串，与 ARCH-014 §8.1 表格逐字一致。
    pub fn as_str(self) -> &'static str {
        match self {
            ExecutionStatus::Accepted => "ACCEPTED",
            ExecutionStatus::Pending => "PENDING",
            ExecutionStatus::Authorized => "AUTHORIZED",
            ExecutionStatus::Rejected => "REJECTED",
            ExecutionStatus::Running => "RUNNING",
            ExecutionStatus::CancelRequested => "CANCEL_REQUESTED",
            ExecutionStatus::Cancelled => "CANCELLED",
            ExecutionStatus::TimedOut => "TIMED_OUT",
            ExecutionStatus::NeedsRecovery => "NEEDS_RECOVERY",
            ExecutionStatus::Succeeded => "SUCCEEDED",
            ExecutionStatus::Failed => "FAILED",
        }
    }

    /// 十一态词表，顺序与 ARCH-014 §8.1 表格一致。
    pub const ALL: [ExecutionStatus; 11] = [
        ExecutionStatus::Accepted,
        ExecutionStatus::Pending,
        ExecutionStatus::Authorized,
        ExecutionStatus::Rejected,
        ExecutionStatus::Running,
        ExecutionStatus::CancelRequested,
        ExecutionStatus::Cancelled,
        ExecutionStatus::TimedOut,
        ExecutionStatus::NeedsRecovery,
        ExecutionStatus::Succeeded,
        ExecutionStatus::Failed,
    ];

    /// 终态集合：SUCCEEDED、FAILED、CANCELLED、REJECTED、TIMED_OUT。
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            ExecutionStatus::Succeeded
                | ExecutionStatus::Failed
                | ExecutionStatus::Cancelled
                | ExecutionStatus::Rejected
                | ExecutionStatus::TimedOut
        )
    }

    /// 从持久化列值还原（与 [`ExecutionStatus::as_str`] 严格互逆）。
    ///
    /// 供 F5 的执行记录读回路径使用：未知取值返回 `None`，由调用方（适配器）
    /// 转成完整性错误，而不是默默当成某个已有状态——否则「库里写着未定义状态」
    /// 会被当成合法执行事实（ARCH-014 §8.1）。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|status| status.as_str() == text)
    }

    /// ARCH-014 §8.1 规范迁移表的后继集合。
    pub fn allowed_next(self) -> &'static [ExecutionStatus] {
        use ExecutionStatus::*;
        match self {
            Accepted => &[Pending],
            Pending => &[Rejected, Authorized],
            Authorized => &[Rejected, Running],
            Running => &[CancelRequested, TimedOut, NeedsRecovery, Succeeded, Failed],
            CancelRequested => &[Cancelled],
            NeedsRecovery => &[Running, Failed],
            // 终态无后继：改写必须由调用方转为 Conflict。
            Rejected | Cancelled | TimedOut | Succeeded | Failed => &[],
        }
    }

    /// 迁移是否合法（自迁移与终态改写一律非法）。
    pub fn can_transition_to(self, next: ExecutionStatus) -> bool {
        self.allowed_next().contains(&next)
    }

    /// 状态词表是否为本规范的十一态（防第四套状态混入，RISK-LEDGER R-1）。
    pub fn vocabulary_is_arch014() -> bool {
        const WANT: [&str; 11] = [
            "ACCEPTED",
            "PENDING",
            "AUTHORIZED",
            "REJECTED",
            "RUNNING",
            "CANCEL_REQUESTED",
            "CANCELLED",
            "TIMED_OUT",
            "NEEDS_RECOVERY",
            "SUCCEEDED",
            "FAILED",
        ];
        ExecutionStatus::ALL
            .iter()
            .map(|s| s.as_str())
            .eq(WANT.iter().copied())
    }
}

/// 校验并返回终态锁定错误，供 F6 的执行记录更新路径复用。
pub fn ensure_transition(from: ExecutionStatus, to: ExecutionStatus) -> Result<(), DomainError> {
    if from.can_transition_to(to) {
        return Ok(());
    }
    Err(DomainError::new(
        ErrorCategory::Conflict,
        code::EXECUTION_TERMINAL_LOCKED,
        format!(
            "执行状态迁移 {from} -> {to} 未在 MLT-ARCH-014 §8.1 定义（终态记录不得重新打开）",
            from = from.as_str(),
            to = to.as_str()
        ),
    ))
}

impl std::fmt::Display for ExecutionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn status_vocabulary_is_reused_not_invented() {
        assert!(ExecutionStatus::vocabulary_is_arch014());
        assert_eq!(ExecutionStatus::ALL.len(), 11);
        // 第四套状态（ARCH-011 §7.3）不得出现在词表里。
        for forbidden in ["PARTIAL", "RECOVERING", "RECOVERED"] {
            assert!(
                ExecutionStatus::ALL.iter().all(|s| s.as_str() != forbidden),
                "词表混入未裁决状态 {forbidden}"
            );
        }
    }

    #[test]
    fn terminal_states_have_no_successors() {
        for status in ExecutionStatus::ALL {
            if status.is_terminal() {
                assert!(
                    status.allowed_next().is_empty(),
                    "{} 是终态却仍有后继迁移",
                    status.as_str()
                );
                // 终态改写一律非法（含自迁移）。
                assert!(!status.can_transition_to(status));
            }
        }
    }

    #[test]
    fn rejected_terminal_lock_reports_conflict() {
        let err = ensure_transition(ExecutionStatus::Rejected, ExecutionStatus::Running)
            .expect_err("REJECTED -> RUNNING 必须被拒");
        assert_eq!(err.category, ErrorCategory::Conflict);
        assert_eq!(err.code, code::EXECUTION_TERMINAL_LOCKED);
    }

    #[test]
    fn authorized_denied_never_becomes_handler_failure() {
        // 授权检查失败必须记录为 REJECTED，不得伪装成 Handler 失败（ARCH-014 §8.1）。
        assert!(ExecutionStatus::Authorized.can_transition_to(ExecutionStatus::Rejected));
        assert!(!ExecutionStatus::Authorized.is_terminal());
        assert!(ExecutionStatus::Rejected.is_terminal());
    }
}
