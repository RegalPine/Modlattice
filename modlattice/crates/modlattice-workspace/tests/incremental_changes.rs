//! 集成测试（B07 §1）：ChangeSet 真实比较、显式路径与重命名识别。
//!
//! 计划 §1 的硬约束：
//! - 路径是**明确字段**，绝不从 `change_id` 后缀推断；
//! - 支持新增／修改／删除／重命名；
//! - 内容相同且能唯一配对的删除+新增折叠为重命名候选；
//! - 无法可靠识别的重命名（歧义配对）保留为删除＋新增，不猜用户意图。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use modlattice_kernel::{ProjectId, WorkspaceId};
use modlattice_workspace::scanner::ScannedFile;
use modlattice_workspace::snapshot::diff::{ChangeType, DiffAnalyzer};
use modlattice_workspace::snapshot::manager::{SnapshotType, WorkspaceSnapshot};
use modlattice_workspace::sync::change::WorkspaceChangeDetector;

fn snapshot_of(files: &[(&str, &str)]) -> WorkspaceSnapshot {
    let scanned = files
        .iter()
        .map(|(path, hash)| ScannedFile {
            relative_path: PathBuf::from(path),
            size: 12,
            content_hash: (*hash).to_string(),
            is_binary: false,
            modified_at: None,
        })
        .collect::<Vec<_>>();
    WorkspaceSnapshot::from_scan(
        ProjectId::generate(),
        WorkspaceId::generate(),
        SnapshotType::PostGeneration,
        &scanned,
    )
}

fn scan_of(files: &[(&str, &str)]) -> Vec<ScannedFile> {
    files
        .iter()
        .map(|(path, hash)| ScannedFile {
            relative_path: PathBuf::from(path),
            size: 12,
            content_hash: (*hash).to_string(),
            is_binary: false,
            modified_at: None,
        })
        .collect()
}

/// 内容相同的一对删除+新增被识别为重命名候选，且携带明确的来源/目标路径。
#[test]
fn rename_is_detected_from_content_match() {
    let old = snapshot_of(&[("src/a.txt", "hash-shared")]);
    let current = scan_of(&[("src/b.txt", "hash-shared")]);

    let diff = DiffAnalyzer::diff_with_scan(&old, &current);

    assert_eq!(diff.renamed_count, 1, "应识别出一个重命名: {diff:?}");
    assert_eq!(diff.added_count, 0, "重命名不得同时计为新增: {diff:?}");
    assert_eq!(diff.deleted_count, 0, "重命名不得同时计为删除: {diff:?}");

    let rename = diff
        .entries
        .iter()
        .find(|e| e.change_type == ChangeType::RenameCandidate)
        .expect("必须有 RenameCandidate");
    // 路径是明确字段，不是后缀推断。
    assert_eq!(rename.relative_path, "src/b.txt");
    assert_eq!(rename.renamed_from.as_deref(), Some("src/a.txt"));
}

/// 内容不同的删除+新增是各自独立的变化，不得误判为重命名。
#[test]
fn content_change_is_not_a_rename() {
    let old = snapshot_of(&[("src/a.txt", "hash-old")]);
    let current = scan_of(&[("src/b.txt", "hash-brand-new")]);

    let diff = DiffAnalyzer::diff_with_scan(&old, &current);

    assert_eq!(diff.renamed_count, 0);
    assert_eq!(diff.deleted_count, 1);
    assert_eq!(diff.added_count, 1);
}

/// 歧义配对（多个同内容删除来路）不得猜测重命名，保留删除＋新增（§1）。
#[test]
fn ambiguous_rename_is_not_guessed() {
    // 两个旧文件内容相同，一个新文件与之相同 → 无法可靠判定哪个被重命名。
    let old = snapshot_of(&[("src/a.txt", "hash-x"), ("src/c.txt", "hash-x")]);
    let current = scan_of(&[("src/b.txt", "hash-x")]);

    let diff = DiffAnalyzer::diff_with_scan(&old, &current);

    assert_eq!(
        diff.renamed_count, 0,
        "歧义内容不得自动折叠为重命名: {diff:?}"
    );
    // 报告为删除 + 新增（不猜意图）。
    assert_eq!(diff.deleted_count, 2);
    assert_eq!(diff.added_count, 1);
}

/// detect_changes 产出的 WorkspaceChange.path 是明确路径，且不等于由 change_id 反推。
#[test]
fn workspace_change_carries_explicit_path() {
    let old = snapshot_of(&[("src/keep.rs", "h1"), ("src/gone.rs", "h2")]);
    let current = scan_of(&[("src/keep.rs", "h1-modified"), ("src/new.rs", "h3")]);

    let changes = WorkspaceChangeDetector::detect_changes(
        ProjectId::generate(),
        WorkspaceId::generate(),
        &old,
        &current,
    );

    // 每个变化都带明确的、快照里出现过的路径。
    for change in &changes {
        assert!(
            matches!(
                change.path.as_str(),
                "src/keep.rs" | "src/gone.rs" | "src/new.rs"
            ),
            "path 必须是真实相对路径，实际得到 {:?}",
            change.path
        );
        // change_id 是 chg-<uuid>，绝不能把它的后缀当成路径。
        assert!(
            !change.path.contains("chg-"),
            "path 不得来自 change_id 后缀"
        );
    }

    // 修改的 keep.rs 路径明确为 src/keep.rs。
    let modified = changes
        .iter()
        .find(|c| c.change_type == ChangeType::Modified)
        .expect("应有修改项");
    assert_eq!(modified.path, "src/keep.rs");
    assert_eq!(modified.previous_hash.as_deref(), Some("h1"));
    assert_eq!(modified.current_hash.as_deref(), Some("h1-modified"));
}
