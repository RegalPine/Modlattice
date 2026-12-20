//! Prototype 生命周期状态（MLT-ARCH-008 §6.3）。
//!
//! ## 词表来源与隔离纪律
//!
//! 本枚举描述 **Prototype 资产**的生命周期五态，与 `ModelStatus` 六态和 `ExecutionStatus`
//! 十一态是三个不同对象的状态词表，不得混用、不得互相扩充。交叉断言落在
//! `modlattice-runtime/tests/architecture.rs`。
//!
//! ## 转换必须由领域操作执行
//!
//! 状态变更只能经 [`PrototypeLifecycleStatus::transition_to`]，不提供 setter。

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::PrototypeFailure;

/// Prototype 生命周期五态（ARCH-008 §6.3 状态图）。
///
/// ```text
/// DRAFT → VALIDATING → VALIDATED → PUBLISHED → DEPRECATED → RETIRED
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PrototypeLifecycleStatus {
    /// 正在开发。
    Draft,
    /// 正在执行验证。
    Validating,
    /// 验证通过。
    Validated,
    /// 可以被正式使用（只有此状态的 Prototype Version 可作为生成输入）。
    Published,
    /// 不建议新项目使用。
    Deprecated,
    /// 停止使用。
    Retired,
}

impl PrototypeLifecycleStatus {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Validating => "VALIDATING",
            Self::Validated => "VALIDATED",
            Self::Published => "PUBLISHED",
            Self::Deprecated => "DEPRECATED",
            Self::Retired => "RETIRED",
        }
    }

    /// 全词表。
    pub const ALL: [Self; 6] = [
        Self::Draft,
        Self::Validating,
        Self::Validated,
        Self::Published,
        Self::Deprecated,
        Self::Retired,
    ];

    /// 从标识串还原。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().find(|s| s.as_str() == text).copied()
    }

    /// 初始状态。
    pub fn initial() -> Self {
        Self::Draft
    }

    /// 从本状态可以进入的目标状态集合（ARCH-008 §6.3 状态图逐边一致）。
    pub fn allowed_targets(self) -> &'static [Self] {
        match self {
            Self::Draft => &[Self::Validating],
            Self::Validating => &[Self::Draft, Self::Validated],
            Self::Validated => &[Self::Published, Self::Draft],
            Self::Published => &[Self::Deprecated],
            Self::Deprecated => &[Self::Retired, Self::Published],
            Self::Retired => &[],
        }
    }

    /// 是否允许该转换。
    pub fn can_transition_to(self, target: Self) -> bool {
        self.allowed_targets().contains(&target)
    }

    /// 执行状态转换，非法时返回错误。
    ///
    /// # Errors
    ///
    /// 目标状态不在允许集合中时返回 `PrototypeFailure::InvalidState`。
    pub fn transition_to(&mut self, target: Self) -> DomainResult<()> {
        if self.can_transition_to(target) {
            *self = target;
            Ok(())
        } else {
            Err(PrototypeFailure::InvalidState.error(
                "PrototypeLifecycleStatus",
                format!(
                    "cannot transition from {} to {}",
                    self.as_str(),
                    target.as_str()
                ),
            ))
        }
    }

    /// 只有 `Published` 状态的 Prototype Version 可以作为常规工程生成输入（ARCH-008 §6.3）。
    pub fn can_be_used_for_generation(self) -> bool {
        self == Self::Published
    }

    /// 是否处于可编辑状态（`Draft`）。
    pub fn is_editable(self) -> bool {
        self == Self::Draft
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn all_has_six_states() {
        assert_eq!(PrototypeLifecycleStatus::ALL.len(), 6);
    }

    #[test]
    fn parse_round_trip() {
        for status in PrototypeLifecycleStatus::ALL {
            let parsed = PrototypeLifecycleStatus::parse(status.as_str()).unwrap();
            assert_eq!(parsed, status);
        }
    }

    #[test]
    fn parse_rejects_unknown() {
        assert!(PrototypeLifecycleStatus::parse("UNKNOWN").is_none());
        assert!(PrototypeLifecycleStatus::parse("").is_none());
    }

    #[test]
    fn initial_is_draft() {
        assert_eq!(
            PrototypeLifecycleStatus::initial(),
            PrototypeLifecycleStatus::Draft
        );
    }

    #[test]
    fn valid_transitions() {
        // Draft → Validating
        assert!(
            PrototypeLifecycleStatus::Draft.can_transition_to(PrototypeLifecycleStatus::Validating)
        );
        // Validating → Validated
        assert!(
            PrototypeLifecycleStatus::Validating
                .can_transition_to(PrototypeLifecycleStatus::Validated)
        );
        // Validating → Draft (回退)
        assert!(
            PrototypeLifecycleStatus::Validating.can_transition_to(PrototypeLifecycleStatus::Draft)
        );
        // Validated → Published
        assert!(
            PrototypeLifecycleStatus::Validated
                .can_transition_to(PrototypeLifecycleStatus::Published)
        );
        // Published → Deprecated
        assert!(
            PrototypeLifecycleStatus::Published
                .can_transition_to(PrototypeLifecycleStatus::Deprecated)
        );
        // Deprecated → Retired
        assert!(
            PrototypeLifecycleStatus::Deprecated
                .can_transition_to(PrototypeLifecycleStatus::Retired)
        );
        // Deprecated → Published (重新启用)
        assert!(
            PrototypeLifecycleStatus::Deprecated
                .can_transition_to(PrototypeLifecycleStatus::Published)
        );
    }

    #[test]
    fn invalid_transitions() {
        // Draft 不能直接到 Published
        assert!(
            !PrototypeLifecycleStatus::Draft.can_transition_to(PrototypeLifecycleStatus::Published)
        );
        // Retired 是终态
        assert!(
            !PrototypeLifecycleStatus::Retired.can_transition_to(PrototypeLifecycleStatus::Draft)
        );
        assert!(
            !PrototypeLifecycleStatus::Retired
                .can_transition_to(PrototypeLifecycleStatus::Published)
        );
        // Published 不能直接回 Draft
        assert!(
            !PrototypeLifecycleStatus::Published.can_transition_to(PrototypeLifecycleStatus::Draft)
        );
    }

    #[test]
    fn transition_to_mutates_state() {
        let mut status = PrototypeLifecycleStatus::Draft;
        status
            .transition_to(PrototypeLifecycleStatus::Validating)
            .unwrap();
        assert_eq!(status, PrototypeLifecycleStatus::Validating);
    }

    #[test]
    fn transition_to_rejects_illegal() {
        let mut status = PrototypeLifecycleStatus::Draft;
        let result = status.transition_to(PrototypeLifecycleStatus::Published);
        assert!(result.is_err());
        // 状态不变
        assert_eq!(status, PrototypeLifecycleStatus::Draft);
    }

    #[test]
    fn full_lifecycle_path() {
        let mut status = PrototypeLifecycleStatus::initial();
        status
            .transition_to(PrototypeLifecycleStatus::Validating)
            .unwrap();
        status
            .transition_to(PrototypeLifecycleStatus::Validated)
            .unwrap();
        status
            .transition_to(PrototypeLifecycleStatus::Published)
            .unwrap();
        assert!(status.can_be_used_for_generation());
        status
            .transition_to(PrototypeLifecycleStatus::Deprecated)
            .unwrap();
        status
            .transition_to(PrototypeLifecycleStatus::Retired)
            .unwrap();
    }

    #[test]
    fn only_published_can_be_used_for_generation() {
        for status in PrototypeLifecycleStatus::ALL {
            assert_eq!(
                status.can_be_used_for_generation(),
                status == PrototypeLifecycleStatus::Published
            );
        }
    }

    #[test]
    fn serde_round_trip() {
        let s = PrototypeLifecycleStatus::Published;
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(json, "\"PUBLISHED\"");
        let s2: PrototypeLifecycleStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(s, s2);
    }
}
