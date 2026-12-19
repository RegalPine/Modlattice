//! 修订写入状态机（ADR-004 §3 两阶段写入协议）。
//!
//! `prepare` 写入 `PREPARED` 并记录 `base_revision` → `write_content` 内容寻址原子落地
//! → `commit` 在单事务内以 CAS 推进为 `COMMITTED`。协议之所以**难逆**，在于中断后必须
//! 能区分「可续提交」「必须判失败」「需要恢复检查」三种事实，本模块把该判定固化为可测试
//! 的纯逻辑，供 F5 的 SQLite adapter 复用，避免各适配器各写一套。

use serde::{Deserialize, Serialize};

/// 修订写入状态。持久化为 `model_revisions.write_state` 列值。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RevisionState {
    /// 已 prepare，内容尚未确认提交。
    Prepared,
    /// 已 commit，成为当前修订。
    Committed,
    /// 提交被拒绝或回滚，终态；不得被 `recover()` 复活。
    Failed,
}

impl RevisionState {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            RevisionState::Prepared => "PREPARED",
            RevisionState::Committed => "COMMITTED",
            RevisionState::Failed => "FAILED",
        }
    }

    /// 词表（供测试断言未增删）。
    pub const ALL: [RevisionState; 3] = [
        RevisionState::Prepared,
        RevisionState::Committed,
        RevisionState::Failed,
    ];

    /// 仅 `PREPARED` 可被提交（ADR-004 §3 第 3 步）。
    pub fn can_commit(self) -> bool {
        matches!(self, RevisionState::Prepared)
    }

    /// 终态判定：`FAILED` 与 `COMMITTED` 均不得再次参与提交流转。
    pub fn is_terminal(self) -> bool {
        !matches!(self, RevisionState::Prepared)
    }

    /// 从 `model_revisions.write_state` 列值还原（与 [`RevisionState::as_str`] 互逆）。
    ///
    /// 未知列值返回 `None`：库里出现未定义的写入状态属数据完整性异常，
    /// 必须由适配器报错而不是猜一个（MLT-IMPL-06 §9.2）。
    pub fn from_storage(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|state| state.as_str() == text)
    }
}

/// `recover()` 的三种结论（ADR-004 §5）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveryOutcome {
    /// 内容缺失：需恢复检查，返回 `RECOVERY_REQUIRED`。
    ContentMissing,
    /// `base_revision` 与当前修订不一致：判失败，不得复活。
    BaseMismatch,
    /// 内容与摘要一致：按 `(revision_id, content_digest)` 幂等续提交。
    IdempotentCommit,
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn only_prepared_can_commit() {
        assert!(RevisionState::Prepared.can_commit());
        assert!(!RevisionState::Committed.can_commit());
        assert!(!RevisionState::Failed.can_commit());
    }

    #[test]
    fn rejected_revision_is_terminal() {
        // 被拒修订必须立即进入 FAILED，且 FAILED 是终态（不得被 recover() 复活）。
        assert!(RevisionState::Failed.is_terminal());
        assert!(!RevisionState::Failed.can_commit());
    }

    #[test]
    fn state_vocabulary_is_stable() {
        let rendered: Vec<&str> = RevisionState::ALL
            .iter()
            .copied()
            .map(|s| s.as_str())
            .collect();
        assert_eq!(rendered, vec!["PREPARED", "COMMITTED", "FAILED"]);
    }

    #[test]
    fn storage_text_round_trips_and_rejects_unknown() {
        for state in RevisionState::ALL {
            assert_eq!(RevisionState::from_storage(state.as_str()), Some(state));
        }
        // RECOVERY_REQUIRED 是 PoC 阶段的第四态：产品端只允许三态 + 结论枚举，
        // 因此未定义列值必须被拒（不得静默归入 Prepared）。
        assert_eq!(RevisionState::from_storage("RECOVERY_REQUIRED"), None);
        assert_eq!(RevisionState::from_storage("prepared"), None);
    }
}
