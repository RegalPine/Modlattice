//! Project 生命周期状态机（MLT-ARCH-010 §4.1）。
//!
//! P0 实现 ARCH-010 定义的 5 态：CREATED → INITIALIZING → ACTIVE → ARCHIVED / DELETED。
//! MLT-09-01 的 7 态（Draft → … → Retired）留 P1 扩展。
//!
//! ## 词表隔离纪律
//!
//! Project 生命周期五态 vs Execution 十一态（ARCH-014 §8.1）vs Prototype 六态
//! （ARCH-008 §6.3）是三个不同对象的状态词表，不得混用、不得互相扩充。

use serde::{Deserialize, Serialize};

/// Project 生命周期状态（MLT-ARCH-010 §4.1，5 态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProjectLifecycleStatus {
    /// Project 已创建，尚未初始化。
    Created,
    /// 正在初始化 Workspace。
    Initializing,
    /// 可正常使用。
    Active,
    /// 已归档（只读）。
    Archived,
    /// 已逻辑删除。
    Deleted,
}

impl ProjectLifecycleStatus {
    /// 判断从 `from` 到 `self` 的转换是否合法。
    ///
    /// 合法转换图（ARCH-010 §4.1）：
    ///
    /// ```text
    /// CREATED → INITIALIZING → ACTIVE → ARCHIVED
    ///                         ↘ DELETED
    ///           INITIALIZING → DELETED（初始化失败）
    ///           ACTIVE → DELETED
    ///           ARCHIVED → DELETED
    /// ```
    pub fn can_transition_to(self, target: ProjectLifecycleStatus) -> bool {
        use ProjectLifecycleStatus::*;
        matches!(
            (self, target),
            (Created, Initializing)
                | (Initializing, Active)
                | (Initializing, Deleted) // 初始化失败
                | (Active, Archived)
                | (Active, Deleted)
                | (Archived, Deleted)
        )
    }

    /// 尝试执行状态转换，非法时返回错误。
    pub fn transition_to(self, target: ProjectLifecycleStatus) -> Result<Self, TransitionError> {
        if self.can_transition_to(target) {
            Ok(target)
        } else {
            Err(TransitionError {
                from: self,
                to: target,
            })
        }
    }

    /// 是否为终态。
    pub fn is_terminal(self) -> bool {
        matches!(self, ProjectLifecycleStatus::Deleted)
    }

    /// 是否允许破坏性操作（写入/同步/生成）。
    pub fn allows_destructive_operations(self) -> bool {
        matches!(self, ProjectLifecycleStatus::Active)
    }

    /// 人类可读状态名。
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Created => "CREATED",
            Self::Initializing => "INITIALIZING",
            Self::Active => "ACTIVE",
            Self::Archived => "ARCHIVED",
            Self::Deleted => "DELETED",
        }
    }
}

/// 非法状态转换错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionError {
    /// 当前状态。
    pub from: ProjectLifecycleStatus,
    /// 目标状态。
    pub to: ProjectLifecycleStatus,
}

impl std::fmt::Display for TransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "invalid project lifecycle transition: {} → {}",
            self.from.display_name(),
            self.to.display_name()
        )
    }
}

impl std::error::Error for TransitionError {}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn valid_transitions_are_accepted() {
        use ProjectLifecycleStatus::*;
        assert!(Created.can_transition_to(Initializing));
        assert!(Initializing.can_transition_to(Active));
        assert!(Initializing.can_transition_to(Deleted)); // 初始化失败
        assert!(Active.can_transition_to(Archived));
        assert!(Active.can_transition_to(Deleted));
        assert!(Archived.can_transition_to(Deleted));
    }

    #[test]
    fn invalid_transitions_are_rejected() {
        use ProjectLifecycleStatus::*;
        assert!(!Created.can_transition_to(Active));
        assert!(!Created.can_transition_to(Archived));
        assert!(!Created.can_transition_to(Deleted));
        assert!(!Initializing.can_transition_to(Archived));
        assert!(!Archived.can_transition_to(Active));
        assert!(!Archived.can_transition_to(Initializing));
        assert!(!Deleted.can_transition_to(Created));
        assert!(!Deleted.can_transition_to(Active));
    }

    #[test]
    fn transition_to_produces_correct_state() {
        use ProjectLifecycleStatus::*;
        let result = Created.transition_to(Initializing).unwrap();
        assert_eq!(result, Initializing);
        let result = Initializing.transition_to(Active).unwrap();
        assert_eq!(result, Active);
    }

    #[test]
    fn invalid_transition_returns_error() {
        use ProjectLifecycleStatus::*;
        let err = Created.transition_to(Active).unwrap_err();
        assert_eq!(err.from, Created);
        assert_eq!(err.to, Active);
    }

    #[test]
    fn deleted_is_terminal() {
        assert!(ProjectLifecycleStatus::Deleted.is_terminal());
        assert!(!ProjectLifecycleStatus::Active.is_terminal());
        assert!(!ProjectLifecycleStatus::Archived.is_terminal());
    }

    #[test]
    fn only_active_allows_destructive_operations() {
        use ProjectLifecycleStatus::*;
        assert!(Active.allows_destructive_operations());
        assert!(!Created.allows_destructive_operations());
        assert!(!Initializing.allows_destructive_operations());
        assert!(!Archived.allows_destructive_operations());
        assert!(!Deleted.allows_destructive_operations());
    }

    #[test]
    fn lifecycle_full_path() {
        use ProjectLifecycleStatus::*;
        let states = [Created, Initializing, Active, Archived, Deleted];
        for window in states.windows(2) {
            assert!(
                window[0].can_transition_to(window[1]),
                "{} → {} should be valid",
                window[0].display_name(),
                window[1].display_name()
            );
        }
    }

    #[test]
    fn serde_roundtrip() {
        let status = ProjectLifecycleStatus::Active;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"ACTIVE\"");
        let back: ProjectLifecycleStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(back, status);
    }
}
