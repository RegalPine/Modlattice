//! 本地恢复能力（ARCH-013 §10）。
//!
//! 中断后检查并恢复未完成的执行，确保数据一致性。

use std::path::Path;

/// 恢复检查结果。
#[derive(Debug)]
pub struct RecoveryReport {
    /// 发现的中断执行数量。
    pub interrupted_count: usize,
    /// 已恢复的执行 ID 列表。
    pub recovered: Vec<String>,
    /// 无法恢复的执行 ID 列表（需要人工介入）。
    pub manual_intervention: Vec<String>,
}

impl RecoveryReport {
    /// 创建空报告。
    #[must_use]
    pub fn empty() -> Self {
        Self {
            interrupted_count: 0,
            recovered: vec![],
            manual_intervention: vec![],
        }
    }

    /// 是否需要人工介入。
    #[must_use]
    pub fn needs_intervention(&self) -> bool {
        !self.manual_intervention.is_empty()
    }
}

/// 检查并恢复中断的执行。
///
/// 扫描执行日志中的非终态记录，尝试恢复或标记为需要人工介入。
///
/// # Errors
///
/// 如果无法读取执行日志目录，返回 `std::io::Error`。
pub fn check_and_recover(data_dir: &Path) -> std::io::Result<RecoveryReport> {
    let executions_dir = data_dir.join("executions");
    if !executions_dir.exists() {
        return Ok(RecoveryReport::empty());
    }

    // 骨架：扫描执行日志，查找 RUNNING/PENDING 状态的记录。
    // 阶段 7 后续迭代中接入真实的 ExecutionJournal 查询。
    let report = RecoveryReport::empty();
    Ok(report)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn empty_report_no_intervention() {
        let report = RecoveryReport::empty();
        assert!(!report.needs_intervention());
        assert_eq!(report.interrupted_count, 0);
    }

    #[test]
    fn check_nonexistent_dir_returns_empty() {
        let report = check_and_recover(Path::new("/tmp/nonexistent-modlattice-recovery")).unwrap();
        assert_eq!(report.interrupted_count, 0);
    }
}
