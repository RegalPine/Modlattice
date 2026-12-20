//! 集成测试：Project 生命周期（P5-1）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_workspace::{ProjectLifecycleStatus, ProjectService, WorkspaceFailure};

#[test]
fn create_project_returns_created_status() {
    let mut svc = ProjectService::new();
    let meta = svc
        .create_project("demo".into(), "A demo project".into())
        .unwrap();
    assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Created);
    assert!(!meta.project_id.to_text().is_empty());
}

#[test]
fn full_lifecycle_created_to_deleted() {
    let mut svc = ProjectService::new();
    let meta = svc
        .create_project("lifecycle".into(), "test".into())
        .unwrap();
    let id = meta.project_id;

    let meta = svc.begin_initialization(id).unwrap();
    assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Initializing);

    let meta = svc.activate_project(id).unwrap();
    assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Active);

    let meta = svc.archive_project(id).unwrap();
    assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Archived);

    let meta = svc.delete_project(id).unwrap();
    assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Deleted);
}

#[test]
fn cannot_skip_initialization_to_active() {
    let mut svc = ProjectService::new();
    let meta = svc.create_project("skip".into(), "test".into()).unwrap();
    let err = svc.activate_project(meta.project_id).unwrap_err();
    assert!(matches!(
        err,
        WorkspaceFailure::InvalidLifecycleTransition { .. }
    ));
}

#[test]
fn fail_initialization_marks_deleted() {
    let mut svc = ProjectService::new();
    let meta = svc.create_project("fail".into(), "test".into()).unwrap();
    let id = meta.project_id;

    svc.begin_initialization(id).unwrap();
    let meta = svc.fail_initialization(id).unwrap();
    assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Deleted);
}

#[test]
fn cannot_operate_on_deleted_project() {
    let mut svc = ProjectService::new();
    let meta = svc.create_project("dead".into(), "test".into()).unwrap();
    let id = meta.project_id;

    svc.begin_initialization(id).unwrap();
    svc.fail_initialization(id).unwrap();

    let err = svc.activate_project(id).unwrap_err();
    assert!(matches!(
        err,
        WorkspaceFailure::InvalidLifecycleTransition { .. }
    ));
}

#[test]
fn list_projects_returns_all_created() {
    let mut svc = ProjectService::new();
    svc.create_project("a".into(), "".into()).unwrap();
    svc.create_project("b".into(), "".into()).unwrap();
    svc.create_project("c".into(), "".into()).unwrap();
    assert_eq!(svc.list_projects().len(), 3);
}

#[test]
fn get_nonexistent_project_returns_not_found() {
    let svc = ProjectService::new();
    let fake_id = modlattice_workspace::ProjectId::generate();
    let err = svc.get_project(fake_id).unwrap_err();
    assert!(matches!(err, WorkspaceFailure::ArtifactNotFound { .. }));
}

#[test]
fn project_metadata_has_expected_name() {
    let mut svc = ProjectService::new();
    let meta = svc
        .create_project("my-project".into(), "description".into())
        .unwrap();
    assert_eq!(meta.name, "my-project");
    assert_eq!(meta.description, "description");
}
