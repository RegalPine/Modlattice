//! 集成测试：同步计划与 SynchronizationEngine（P5-4）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use modlattice_workspace::{
    ArtifactRecordBuilder, ImpactAnalyzer, ImpactDirection, ProjectId, ScannedFile, SnapshotType,
    SyncOperationType, SyncPlanBuilder, SynchronizationEngine, WorkspaceFileOwnership, WorkspaceId,
    WorkspaceSnapshot,
};

fn test_ids() -> (ProjectId, WorkspaceId) {
    (ProjectId::generate(), WorkspaceId::generate())
}

#[test]
fn sync_plan_builder_creates_operations() {
    let mut builder = SyncPlanBuilder::new("sync-1".into());
    builder.add_operation(
        "src/main.rs".into(),
        SyncOperationType::Update,
        "model changed".into(),
    );
    builder.add_operation(
        "src/new.rs".into(),
        SyncOperationType::Create,
        "new element".into(),
    );
    builder.add_operation(
        "old_file.rs".into(),
        SyncOperationType::DeleteCandidate,
        "element removed".into(),
    );

    let plan = builder.build();
    assert_eq!(plan.update_operations.len(), 1);
    assert_eq!(plan.create_operations.len(), 1);
    assert_eq!(plan.delete_candidates.len(), 1);
    assert_eq!(plan.total_operations(), 3);
    assert!(plan.needs_confirmation()); // delete candidates require confirmation.
}

#[test]
fn empty_plan_has_no_conflicts() {
    let plan = modlattice_workspace::SynchronizationPlan::new("sync-0".into());
    assert!(!plan.has_conflicts());
    assert_eq!(plan.total_operations(), 0);
}

#[test]
fn conflict_in_plan_detected() {
    let mut builder = SyncPlanBuilder::new("sync-c".into());
    builder.add_operation(
        "shared.rs".into(),
        SyncOperationType::Conflict,
        "user modified".into(),
    );

    let plan = builder.build();
    assert!(plan.has_conflicts());
}

#[test]
fn impact_analyzer_forward_direction() {
    let (pid, wid) = test_ids();
    let mut registry = modlattice_workspace::ArtifactRegistry::new();
    registry.register(
        ArtifactRecordBuilder::new(pid, wid, "src/main.rs".into())
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build(),
    );

    let report = ImpactAnalyzer::analyze_forward(
        "cr-1",
        &["src/main.rs".into(), "unknown.txt".into()],
        &registry,
    );
    assert_eq!(report.direction, ImpactDirection::Forward);
    assert_eq!(report.items.len(), 2);
    // Registered path → I2Local.
    assert_eq!(
        report.items[0].level,
        modlattice_workspace::ImpactLevel::I2Local
    );
    // Unregistered path → I1Minor.
    assert_eq!(
        report.items[1].level,
        modlattice_workspace::ImpactLevel::I1Minor
    );
}

#[test]
fn impact_analyzer_reverse_direction() {
    let (pid, wid) = test_ids();
    let mut registry = modlattice_workspace::ArtifactRegistry::new();
    registry.register(
        ArtifactRecordBuilder::new(pid, wid, "gen.rs".into())
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build(),
    );
    registry.register(
        ArtifactRecordBuilder::new(pid, wid, "user.rs".into())
            .with_ownership(WorkspaceFileOwnership::UserOwned)
            .build(),
    );

    let report = ImpactAnalyzer::analyze_reverse("cr-2", &registry);
    assert_eq!(report.direction, ImpactDirection::Reverse);
    assert_eq!(report.items.len(), 2);
}

#[test]
fn impact_analyzer_cross_direction() {
    let (pid, wid) = test_ids();
    let mut registry = modlattice_workspace::ArtifactRegistry::new();
    registry.register(
        ArtifactRecordBuilder::new(pid, wid, "other.rs".into())
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build(),
    );

    let report = ImpactAnalyzer::analyze_cross("cr-3", &["changed.rs".into()], &registry);
    assert_eq!(report.direction, ImpactDirection::Cross);
    // Direct + indirect.
    assert!(report.items.len() >= 2);
}

#[test]
fn synchronization_engine_creation() {
    let (pid, wid) = test_ids();
    let engine =
        SynchronizationEngine::new(pid, wid, modlattice_workspace::ArtifactRegistry::new());
    assert_eq!(*engine.project_id(), pid);
    assert_eq!(*engine.workspace_id(), wid);
}

#[test]
fn synchronization_engine_creates_context() {
    let (pid, wid) = test_ids();
    let engine =
        SynchronizationEngine::new(pid, wid, modlattice_workspace::ArtifactRegistry::new());
    let ctx = engine.create_context("sync-test".into(), None, None);
    assert_eq!(ctx.sync_id, "sync-test");
    assert_eq!(ctx.project_id, pid);
    assert_eq!(ctx.workspace_id, wid);
}

#[test]
fn synchronization_engine_builds_plan() {
    let (pid, wid) = test_ids();
    let mut registry = modlattice_workspace::ArtifactRegistry::new();
    registry.register(
        ArtifactRecordBuilder::new(pid, wid, "src/main.rs".into())
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build(),
    );

    let engine = SynchronizationEngine::new(pid, wid, registry);
    let ctx = engine.create_context("sync-plan".into(), None, None);

    let old_files = vec![ScannedFile {
        relative_path: PathBuf::from("src/main.rs"),
        size: 100,
        content_hash: "old_hash".into(),
        is_binary: false,
        modified_at: None,
    }];
    let new_files = vec![ScannedFile {
        relative_path: PathBuf::from("src/main.rs"),
        size: 120,
        content_hash: "new_hash".into(),
        is_binary: false,
        modified_at: None,
    }];

    let snapshot = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::PreSync, &old_files);
    let plan = engine.build_sync_plan(&ctx, &["src/main.rs".into()], &snapshot, &new_files);
    assert!(plan.total_operations() > 0);
}
