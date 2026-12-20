//! 集成测试：快照与差异分析（P5-3）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use modlattice_workspace::{
    ChangeType, DiffAnalyzer, ProjectId, ScannedFile, SnapshotManager, SnapshotType, WorkspaceId,
    WorkspaceSnapshot,
};

fn make_scanned_file(path: &str, hash: &str) -> ScannedFile {
    ScannedFile {
        relative_path: PathBuf::from(path),
        size: hash.len() as u64,
        content_hash: hash.into(),
        is_binary: false,
        modified_at: None,
    }
}

#[test]
fn create_snapshot_from_scan_results() {
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    let files = vec![
        make_scanned_file("src/main.rs", "hash1"),
        make_scanned_file("README.md", "hash2"),
    ];

    let snapshot = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::Initial, &files);
    assert_eq!(snapshot.file_count(), 2);
    assert!(snapshot.find_file("src/main.rs").is_some());
    assert!(snapshot.find_file("nonexistent.txt").is_none());
    assert!(!snapshot.workspace_hash.is_empty());
}

#[test]
fn snapshot_manager_save_and_retrieve() {
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    let mut mgr = SnapshotManager::new();

    let snap = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::PostGeneration, &[]);
    let id = mgr.save(snap);

    assert!(mgr.get(&id).is_some());
    assert_eq!(mgr.len(), 1);
    assert!(!mgr.is_empty());
}

#[test]
fn diff_detects_added_files() {
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    let old_files = vec![make_scanned_file("existing.rs", "hash1")];
    let new_files = vec![
        make_scanned_file("existing.rs", "hash1"),
        make_scanned_file("new_file.rs", "hash2"),
    ];

    let snapshot = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::PreGeneration, &old_files);
    let diff = DiffAnalyzer::diff_with_scan(&snapshot, &new_files);

    let added: Vec<_> = diff
        .entries
        .iter()
        .filter(|e| e.change_type == ChangeType::Added)
        .collect();
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].relative_path, "new_file.rs");
}

#[test]
fn diff_detects_modified_files() {
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    let old_files = vec![make_scanned_file("file.rs", "old_hash")];
    let new_files = vec![make_scanned_file("file.rs", "new_hash")];

    let snapshot = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::Manual, &old_files);
    let diff = DiffAnalyzer::diff_with_scan(&snapshot, &new_files);

    let modified: Vec<_> = diff
        .entries
        .iter()
        .filter(|e| e.change_type == ChangeType::Modified)
        .collect();
    assert_eq!(modified.len(), 1);
    assert_eq!(modified[0].relative_path, "file.rs");
}

#[test]
fn diff_detects_deleted_files() {
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    let old_files = vec![
        make_scanned_file("keep.rs", "hash1"),
        make_scanned_file("remove.rs", "hash2"),
    ];
    let new_files = vec![make_scanned_file("keep.rs", "hash1")];

    let snapshot = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::PreSync, &old_files);
    let diff = DiffAnalyzer::diff_with_scan(&snapshot, &new_files);

    let deleted: Vec<_> = diff
        .entries
        .iter()
        .filter(|e| e.change_type == ChangeType::Deleted)
        .collect();
    assert_eq!(deleted.len(), 1);
    assert_eq!(deleted[0].relative_path, "remove.rs");
}

#[test]
fn diff_no_changes_when_identical() {
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    let files = vec![make_scanned_file("stable.rs", "same_hash")];

    let snapshot = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::Verification, &files);
    let diff = DiffAnalyzer::diff_with_scan(&snapshot, &files);

    assert!(diff.entries.is_empty());
}

#[test]
fn workspace_hash_is_deterministic() {
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    let files = vec![make_scanned_file("a.txt", "hash_a")];

    let s1 = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::Manual, &files);
    let s2 = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::Manual, &files);
    assert_eq!(s1.workspace_hash, s2.workspace_hash);
}

#[test]
fn snapshot_manager_latest_for_workspace() {
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    let mut mgr = SnapshotManager::new();

    mgr.save(WorkspaceSnapshot::from_scan(
        pid,
        wid,
        SnapshotType::Initial,
        &[],
    ));
    mgr.save(WorkspaceSnapshot::from_scan(
        pid,
        wid,
        SnapshotType::PostGeneration,
        &[],
    ));

    let latest = mgr.latest_for_workspace(&wid).unwrap();
    assert_eq!(latest.snapshot_type, SnapshotType::PostGeneration);
}
