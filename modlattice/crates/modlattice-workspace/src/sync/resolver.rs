//! 冲突解决策略实现（MLT-ARCH-010 §10.2）。
//!
//! 提供 `ConflictResolver`：根据冲突类型和文件归属决定解决策略。
//! 默认策略：KEEP_USER / MANUAL_RESOLUTION（ARCH-010 §10.2 硬约束）。

use crate::artifact::WorkspaceFileOwnership;
use crate::sync::conflict::{ConflictType, ResolutionStatus, ResolutionStrategy, SyncConflict};

/// 冲突解决器。
///
/// 根据冲突类型和文件归属决定默认解决策略。
/// 5 种策略：KeepUser / Regenerate / Merge / Skip / ManualResolution。
pub struct ConflictResolver;

impl ConflictResolver {
    /// 根据归属和冲突类型决定默认策略（ARCH-010 §10.2）。
    pub fn default_strategy(
        conflict_type: ConflictType,
        ownership: Option<WorkspaceFileOwnership>,
    ) -> ResolutionStrategy {
        match conflict_type {
            // 用户修改 → 保留用户版本。
            ConflictType::UserModified => ResolutionStrategy::KeepUser,
            // 删除冲突 → 需人工处理（DELETE_CANDIDATE ≠ DELETE）。
            ConflictType::DeletionConflict => ResolutionStrategy::ManualResolution,
            // 归属不明 → 人工处理。
            ConflictType::OwnershipUnknown => ResolutionStrategy::ManualResolution,
            // 外部变更 → 人工处理。
            ConflictType::ExternalChange => ResolutionStrategy::ManualResolution,
            // 路径碰撞 → 人工处理。
            ConflictType::PathCollision => ResolutionStrategy::ManualResolution,
            // 模型/映射/原型变更 → 按归属判定。
            ConflictType::ModelChanged
            | ConflictType::MappingChanged
            | ConflictType::PrototypeChanged => match ownership {
                Some(WorkspaceFileOwnership::Generated) => ResolutionStrategy::Regenerate,
                Some(WorkspaceFileOwnership::Shared) => ResolutionStrategy::ManualResolution,
                _ => ResolutionStrategy::KeepUser,
            },
        }
    }

    /// 对单条冲突应用默认策略。
    pub fn resolve_default(conflict: &mut SyncConflict) {
        let strategy = Self::default_strategy(conflict.conflict_type, conflict.ownership);
        conflict.proposed_resolution = strategy;
        match strategy {
            ResolutionStrategy::ManualResolution => {
                conflict.resolution_status = ResolutionStatus::NeedsManual;
            }
            ResolutionStrategy::KeepUser | ResolutionStrategy::Skip => {
                conflict.resolution_status = ResolutionStatus::Resolved;
                conflict.resolved_by = Some("default-policy".into());
            }
            _ => {
                conflict.resolution_status = ResolutionStatus::Unresolved;
            }
        }
    }

    /// 批量应用默认策略。
    pub fn resolve_all_defaults(conflicts: &mut [SyncConflict]) {
        for conflict in conflicts.iter_mut() {
            Self::resolve_default(conflict);
        }
    }

    /// 手动解决冲突：指定策略和解决者。
    pub fn resolve_manual(
        conflict: &mut SyncConflict,
        strategy: ResolutionStrategy,
        resolved_by: String,
    ) {
        conflict.proposed_resolution = strategy;
        conflict.resolution_status = ResolutionStatus::Resolved;
        conflict.resolved_by = Some(resolved_by);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn user_modified_defaults_to_keep_user() {
        let strategy = ConflictResolver::default_strategy(
            ConflictType::UserModified,
            Some(WorkspaceFileOwnership::Generated),
        );
        assert_eq!(strategy, ResolutionStrategy::KeepUser);
    }

    fn make_conflict(ct: ConflictType, own: Option<WorkspaceFileOwnership>) -> SyncConflict {
        SyncConflict {
            conflict_id: "test-conflict".into(),
            sync_id: "sync-1".into(),
            artifact_id: None,
            conflict_type: ct,
            target_path: "file.rs".into(),
            expected_hash: None,
            actual_hash: None,
            ownership: own,
            proposed_resolution: ResolutionStrategy::KeepUser,
            resolution_status: ResolutionStatus::Unresolved,
            resolved_by: None,
        }
    }

    #[test]
    fn resolve_default_sets_resolved_for_keep_user() {
        let mut c = make_conflict(
            ConflictType::UserModified,
            Some(WorkspaceFileOwnership::Generated),
        );
        ConflictResolver::resolve_default(&mut c);
        assert_eq!(c.resolution_status, ResolutionStatus::Resolved);
        assert_eq!(c.resolved_by.as_deref(), Some("default-policy"));
    }

    #[test]
    fn resolve_default_sets_needs_manual_for_deletion() {
        let mut c = make_conflict(
            ConflictType::DeletionConflict,
            Some(WorkspaceFileOwnership::UserOwned),
        );
        ConflictResolver::resolve_default(&mut c);
        assert_eq!(c.resolution_status, ResolutionStatus::NeedsManual);
    }

    #[test]
    fn resolve_manual_overrides_strategy() {
        let mut c = make_conflict(ConflictType::UserModified, None);
        ConflictResolver::resolve_manual(&mut c, ResolutionStrategy::Regenerate, "user".into());
        assert_eq!(c.proposed_resolution, ResolutionStrategy::Regenerate);
        assert_eq!(c.resolved_by.as_deref(), Some("user"));
    }

    #[test]
    fn resolve_all_defaults_batch() {
        let mut conflicts = vec![
            make_conflict(
                ConflictType::UserModified,
                Some(WorkspaceFileOwnership::Generated),
            ),
            make_conflict(
                ConflictType::DeletionConflict,
                Some(WorkspaceFileOwnership::UserOwned),
            ),
        ];
        ConflictResolver::resolve_all_defaults(&mut conflicts);
        assert_eq!(conflicts[0].resolution_status, ResolutionStatus::Resolved);
        assert_eq!(
            conflicts[1].resolution_status,
            ResolutionStatus::NeedsManual
        );
    }
}
