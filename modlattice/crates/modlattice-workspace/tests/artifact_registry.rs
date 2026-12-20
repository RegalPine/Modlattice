//! 集成测试：Artifact Registry（P5-2）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_workspace::{
    ArtifactRecordBuilder, ArtifactRegistry, ArtifactType, ProjectId, WorkspaceFileOwnership,
    WorkspaceId,
};

fn test_ids() -> (ProjectId, WorkspaceId) {
    (ProjectId::generate(), WorkspaceId::generate())
}

#[test]
fn register_and_retrieve_by_id() {
    let (pid, wid) = test_ids();
    let mut registry = ArtifactRegistry::new();
    let record = ArtifactRecordBuilder::new(pid, wid, "src/main.rs".into())
        .with_type(ArtifactType::SourceCode)
        .with_ownership(WorkspaceFileOwnership::Generated)
        .build();
    let id = registry.register(record);

    let fetched = registry.get(&id).unwrap();
    assert_eq!(fetched.relative_path, "src/main.rs");
    assert_eq!(fetched.ownership, WorkspaceFileOwnership::Generated);
    assert_eq!(fetched.artifact_type, ArtifactType::SourceCode);
}

#[test]
fn retrieve_by_path() {
    let (pid, wid) = test_ids();
    let mut registry = ArtifactRegistry::new();
    let record = ArtifactRecordBuilder::new(pid, wid, "src/lib.rs".into())
        .with_type(ArtifactType::SourceCode)
        .with_ownership(WorkspaceFileOwnership::Generated)
        .build();
    registry.register(record);

    let fetched = registry.get_by_path("src/lib.rs").unwrap();
    assert_eq!(fetched.artifact_type, ArtifactType::SourceCode);
}

#[test]
fn detect_user_modification_via_hash_mismatch() {
    let (pid, wid) = test_ids();
    let mut registry = ArtifactRegistry::new();
    let mut record = ArtifactRecordBuilder::new(pid, wid, "file.rs".into())
        .with_ownership(WorkspaceFileOwnership::Generated)
        .build();
    record.last_generated_hash = Some("aaa".into());
    record.last_observed_hash = Some("bbb".into());
    let id = registry.register(record);

    assert!(registry.has_user_modification(&id));
}

#[test]
fn no_user_modification_when_hashes_match() {
    let (pid, wid) = test_ids();
    let mut registry = ArtifactRegistry::new();
    let mut record = ArtifactRecordBuilder::new(pid, wid, "file.rs".into())
        .with_ownership(WorkspaceFileOwnership::Generated)
        .build();
    record.last_generated_hash = Some("same".into());
    record.last_observed_hash = Some("same".into());
    let id = registry.register(record);

    assert!(!registry.has_user_modification(&id));
}

#[test]
fn remove_artifact_clears_both_indexes() {
    let (pid, wid) = test_ids();
    let mut registry = ArtifactRegistry::new();
    let record = ArtifactRecordBuilder::new(pid, wid, "removable.rs".into())
        .with_ownership(WorkspaceFileOwnership::UserOwned)
        .build();
    let id = registry.register(record);
    assert_eq!(registry.len(), 1);

    registry.remove(&id);
    assert!(registry.is_empty());
    assert!(registry.get_by_path("removable.rs").is_none());
}

#[test]
fn list_by_project_filters_correctly() {
    let (pid1, wid) = test_ids();
    let pid2 = ProjectId::generate();
    let mut registry = ArtifactRegistry::new();

    registry.register(
        ArtifactRecordBuilder::new(pid1, wid, "a.rs".into())
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build(),
    );
    registry.register(
        ArtifactRecordBuilder::new(pid2, wid, "b.rs".into())
            .with_ownership(WorkspaceFileOwnership::UserOwned)
            .build(),
    );

    let project1_artifacts = registry.list_by_project(&pid1);
    assert_eq!(project1_artifacts.len(), 1);
    assert_eq!(project1_artifacts[0].relative_path, "a.rs");
}

#[test]
fn list_all_returns_everything() {
    let (pid, wid) = test_ids();
    let mut registry = ArtifactRegistry::new();
    registry.register(
        ArtifactRecordBuilder::new(pid, wid, "a.rs".into())
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build(),
    );
    registry.register(
        ArtifactRecordBuilder::new(pid, wid, "b.rs".into())
            .with_ownership(WorkspaceFileOwnership::UserOwned)
            .build(),
    );
    assert_eq!(registry.list_all().len(), 2);
}
