//! 集成测试：冲突检测与解决（P5-4）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_workspace::{
    ConflictResolver, ConflictType, ResolutionStatus, ResolutionStrategy, SyncConflictDetector,
    WorkspaceFileOwnership,
};

#[test]
fn detect_user_modified_conflict() {
    let conflict = SyncConflictDetector::detect_user_modified(
        "src/main.rs",
        WorkspaceFileOwnership::Generated,
        Some("hash_gen"),
        Some("hash_user"),
    );
    assert!(conflict.is_some());
    let c = conflict.unwrap();
    assert_eq!(c.conflict_type, ConflictType::UserModified);
    assert_eq!(c.proposed_resolution, ResolutionStrategy::KeepUser);
}

#[test]
fn no_conflict_when_hashes_match() {
    let conflict = SyncConflictDetector::detect_user_modified(
        "src/main.rs",
        WorkspaceFileOwnership::Generated,
        Some("same_hash"),
        Some("same_hash"),
    );
    assert!(conflict.is_none());
}

#[test]
fn user_owned_always_conflicts() {
    let conflict = SyncConflictDetector::detect_user_modified(
        "notes.txt",
        WorkspaceFileOwnership::UserOwned,
        None,
        None,
    );
    assert!(conflict.is_some());
    assert_eq!(
        conflict.unwrap().proposed_resolution,
        ResolutionStrategy::KeepUser
    );
}

#[test]
fn deletion_conflict_for_user_owned() {
    let conflict = SyncConflictDetector::detect_deletion_conflict(
        "user_file.txt",
        WorkspaceFileOwnership::UserOwned,
    );
    assert!(conflict.is_some());
    assert_eq!(
        conflict.unwrap().proposed_resolution,
        ResolutionStrategy::ManualResolution
    );
}

#[test]
fn no_deletion_conflict_for_generated() {
    let conflict = SyncConflictDetector::detect_deletion_conflict(
        "generated.rs",
        WorkspaceFileOwnership::Generated,
    );
    assert!(conflict.is_none());
}

#[test]
fn resolver_default_strategy_for_user_modified() {
    let strategy = ConflictResolver::default_strategy(
        ConflictType::UserModified,
        Some(WorkspaceFileOwnership::Generated),
    );
    assert_eq!(strategy, ResolutionStrategy::KeepUser);
}

#[test]
fn resolver_default_strategy_for_deletion() {
    let strategy = ConflictResolver::default_strategy(
        ConflictType::DeletionConflict,
        Some(WorkspaceFileOwnership::UserOwned),
    );
    assert_eq!(strategy, ResolutionStrategy::ManualResolution);
}

#[test]
fn resolver_default_strategy_for_model_changed_generated() {
    let strategy = ConflictResolver::default_strategy(
        ConflictType::ModelChanged,
        Some(WorkspaceFileOwnership::Generated),
    );
    assert_eq!(strategy, ResolutionStrategy::Regenerate);
}

#[test]
fn resolver_default_strategy_for_model_changed_user_owned() {
    let strategy = ConflictResolver::default_strategy(
        ConflictType::ModelChanged,
        Some(WorkspaceFileOwnership::UserOwned),
    );
    assert_eq!(strategy, ResolutionStrategy::KeepUser);
}

#[test]
fn resolver_default_strategy_for_model_changed_shared() {
    let strategy = ConflictResolver::default_strategy(
        ConflictType::ModelChanged,
        Some(WorkspaceFileOwnership::Shared),
    );
    assert_eq!(strategy, ResolutionStrategy::ManualResolution);
}

#[test]
fn resolver_resolve_default_applies_policy() {
    let mut conflict = SyncConflictDetector::detect_user_modified(
        "file.rs",
        WorkspaceFileOwnership::Generated,
        Some("old"),
        Some("new"),
    )
    .unwrap();
    assert_eq!(conflict.resolution_status, ResolutionStatus::Unresolved);

    ConflictResolver::resolve_default(&mut conflict);
    assert_eq!(conflict.resolution_status, ResolutionStatus::Resolved);
    assert_eq!(conflict.resolved_by.as_deref(), Some("default-policy"));
}

#[test]
fn resolver_resolve_manual_overrides() {
    let mut conflict = SyncConflictDetector::detect_user_modified(
        "file.rs",
        WorkspaceFileOwnership::Generated,
        Some("old"),
        Some("new"),
    )
    .unwrap();

    ConflictResolver::resolve_manual(&mut conflict, ResolutionStrategy::Merge, "developer".into());
    assert_eq!(conflict.proposed_resolution, ResolutionStrategy::Merge);
    assert_eq!(conflict.resolution_status, ResolutionStatus::Resolved);
    assert_eq!(conflict.resolved_by.as_deref(), Some("developer"));
}
