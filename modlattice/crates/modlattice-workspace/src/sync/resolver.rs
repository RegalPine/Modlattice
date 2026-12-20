//! 冲突解决策略实现（MLT-ARCH-010 §10.2）。
//!
//! 提供 `ConflictResolver`：根据冲突类型和文件归属决定解决策略。
//! 默认策略：KEEP_USER / MANUAL_RESOLUTION（ARCH-010 §10.2 硬约束）。
//!
//! ## B07 §2：无授权不自动覆盖
//!
//! 破坏性策略（REGENERATE / MERGE 会改写磁盘内容）**绝不得在无有效授权时自动落盘**。
//! [`ConflictResolver::apply`] 是唯一的落盘判定入口：只有非破坏性策略（KEEP_USER /
//! SKIP）或携带与冲突一一对应、签署人非空的 [`ResolutionGrant`] 时才可标记已应用；
//! 否则一律挂起等待人工决定，绝不悄悄覆盖。

use modlattice_kernel::Timestamp;

use crate::artifact::WorkspaceFileOwnership;
use crate::sync::conflict::{ConflictType, ResolutionStatus, ResolutionStrategy, SyncConflict};

/// 对某条冲突的显式解决授权（一次人工决定）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolutionGrant {
    /// 针对的冲突 ID（必须与冲突一一对应，不得跨冲突复用）。
    pub conflict_id: String,
    /// 授权采用的策略。
    pub strategy: ResolutionStrategy,
    /// 签署人（空签署视为无效授权）。
    pub granted_by: String,
    /// 授权时间。
    pub granted_at: Timestamp,
}

impl ResolutionGrant {
    /// 授权是否有效：针对该冲突、签署人非空。
    fn is_valid_for(&self, conflict: &SyncConflict) -> bool {
        self.conflict_id == conflict.conflict_id && !self.granted_by.trim().is_empty()
    }
}

/// 落盘判定结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionOutcome {
    /// 可安全落盘（非破坏性，或破坏性但已获有效授权）。
    Applied(ResolutionStrategy),
    /// 破坏性且无有效授权 → 挂起等待人工决定，不落盘。
    HeldPendingAuthorization,
    /// 需人工处理（默认策略即要求 ManualResolution）。
    NeedsManual,
}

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

    /// 策略是否会改写磁盘内容（破坏性）。
    ///
    /// KEEP_USER / SKIP 不改动用户现有字节；REGENERATE / MERGE 会覆盖，须授权。
    #[must_use]
    pub const fn is_destructive(strategy: ResolutionStrategy) -> bool {
        matches!(
            strategy,
            ResolutionStrategy::Regenerate | ResolutionStrategy::Merge
        )
    }

    /// 落盘判定：无有效授权不得自动覆盖（B07 §2）。
    ///
    /// 目标策略取自授权（若有效）否则取冲突的建议策略。破坏性策略只有在
    /// 携带针对本冲突、签署人非空的有效授权时才可落盘；否则挂起，冲突状态
    /// 退回 `Unresolved` 且不清空 `resolved_by`，绝不静默覆盖用户内容。
    pub fn apply(
        conflict: &mut SyncConflict,
        grant: Option<&ResolutionGrant>,
    ) -> ResolutionOutcome {
        // 默认策略已判定需人工 → 直接返回，不进入落盘。
        if conflict.resolution_status == ResolutionStatus::NeedsManual {
            return ResolutionOutcome::NeedsManual;
        }
        let valid = grant.filter(|g| g.is_valid_for(conflict));
        let strategy = valid.map_or(conflict.proposed_resolution, |g| g.strategy);

        if Self::is_destructive(strategy) {
            match valid {
                Some(g) => {
                    conflict.proposed_resolution = strategy;
                    conflict.resolution_status = ResolutionStatus::Resolved;
                    conflict.resolved_by = Some(g.granted_by.clone());
                    ResolutionOutcome::Applied(strategy)
                }
                // 破坏性且无授权：挂起，绝不落盘。
                None => {
                    conflict.proposed_resolution = strategy;
                    conflict.resolution_status = ResolutionStatus::Unresolved;
                    ResolutionOutcome::HeldPendingAuthorization
                }
            }
        } else if strategy == ResolutionStrategy::ManualResolution {
            conflict.resolution_status = ResolutionStatus::NeedsManual;
            ResolutionOutcome::NeedsManual
        } else {
            // KEEP_USER / SKIP 非破坏性，可安全落盘。
            conflict.proposed_resolution = strategy;
            conflict.resolution_status = ResolutionStatus::Resolved;
            conflict
                .resolved_by
                .get_or_insert_with(|| "policy-safe".to_string());
            ResolutionOutcome::Applied(strategy)
        }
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

    // ---- B07 §2：无授权不自动覆盖 ----

    /// 构造一条建议重生成（破坏性）但未授权的冲突。
    fn regenerate_conflict() -> SyncConflict {
        SyncConflict {
            conflict_id: "conflict-regen".into(),
            sync_id: "sync-1".into(),
            artifact_id: None,
            conflict_type: ConflictType::ModelChanged,
            target_path: "src/main.rs".into(),
            expected_hash: None,
            actual_hash: None,
            ownership: Some(WorkspaceFileOwnership::Generated),
            proposed_resolution: ResolutionStrategy::Regenerate,
            resolution_status: ResolutionStatus::Unresolved,
            resolved_by: None,
        }
    }

    fn grant(strategy: ResolutionStrategy, conflict_id: &str, granted_by: &str) -> ResolutionGrant {
        ResolutionGrant {
            conflict_id: conflict_id.into(),
            strategy,
            granted_by: granted_by.into(),
            granted_at: Timestamp::now_utc(),
        }
    }

    #[test]
    fn destructive_without_grant_is_held_not_applied() {
        let mut c = regenerate_conflict();
        let outcome = ConflictResolver::apply(&mut c, None);
        assert_eq!(outcome, ResolutionOutcome::HeldPendingAuthorization);
        assert_eq!(c.resolution_status, ResolutionStatus::Unresolved);
        assert!(c.resolved_by.is_none(), "无授权不得记录落盘人");
    }

    #[test]
    fn destructive_with_valid_grant_applies() {
        let mut c = regenerate_conflict();
        let g = grant(ResolutionStrategy::Regenerate, "conflict-regen", "alice");
        let outcome = ConflictResolver::apply(&mut c, Some(&g));
        assert_eq!(
            outcome,
            ResolutionOutcome::Applied(ResolutionStrategy::Regenerate)
        );
        assert_eq!(c.resolution_status, ResolutionStatus::Resolved);
        assert_eq!(c.resolved_by.as_deref(), Some("alice"));
    }

    #[test]
    fn grant_with_empty_signer_is_invalid() {
        let mut c = regenerate_conflict();
        let g = grant(ResolutionStrategy::Regenerate, "conflict-regen", "   ");
        let outcome = ConflictResolver::apply(&mut c, Some(&g));
        assert_eq!(
            outcome,
            ResolutionOutcome::HeldPendingAuthorization,
            "空签署不构成授权"
        );
    }

    #[test]
    fn grant_for_other_conflict_is_rejected() {
        let mut c = regenerate_conflict();
        let g = grant(ResolutionStrategy::Regenerate, "other-conflict", "alice");
        let outcome = ConflictResolver::apply(&mut c, Some(&g));
        assert_eq!(
            outcome,
            ResolutionOutcome::HeldPendingAuthorization,
            "授权不得跨冲突复用"
        );
    }

    #[test]
    fn keep_user_is_safe_without_grant() {
        let mut c = make_conflict(
            ConflictType::UserModified,
            Some(WorkspaceFileOwnership::UserOwned),
        );
        c.proposed_resolution = ResolutionStrategy::KeepUser;
        let outcome = ConflictResolver::apply(&mut c, None);
        assert_eq!(
            outcome,
            ResolutionOutcome::Applied(ResolutionStrategy::KeepUser)
        );
        assert_eq!(c.resolution_status, ResolutionStatus::Resolved);
    }

    #[test]
    fn needs_manual_short_circuits_before_apply() {
        let mut c = make_conflict(
            ConflictType::DeletionConflict,
            Some(WorkspaceFileOwnership::UserOwned),
        );
        ConflictResolver::resolve_default(&mut c);
        assert_eq!(c.resolution_status, ResolutionStatus::NeedsManual);
        let outcome = ConflictResolver::apply(&mut c, None);
        assert_eq!(outcome, ResolutionOutcome::NeedsManual);
    }

    #[test]
    fn destructive_classification() {
        assert!(ConflictResolver::is_destructive(
            ResolutionStrategy::Regenerate
        ));
        assert!(ConflictResolver::is_destructive(ResolutionStrategy::Merge));
        assert!(!ConflictResolver::is_destructive(
            ResolutionStrategy::KeepUser
        ));
        assert!(!ConflictResolver::is_destructive(ResolutionStrategy::Skip));
    }
}
