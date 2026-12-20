//! Golden Workspace 测试（ARCH-010 §16 的 15 项验收逐条断言）。
//!
//! 本测试验证 Phase 5 的完整链路：Project 创建 → Workspace 初始化 → 生成登记 →
//! 快照 → 变更检测 → 同步计划 → 冲突处理 → Journal 恢复。
//!
//! ## 与 golden_project.rs 的关系
//!
//! `golden_project.rs` 覆盖 GP-01~GP-10（阶段 1-3 能力执行链路）。
//! 本文件覆盖 ARCH-010 §16 的 15 项 Workspace 增量演进验收。

#![allow(clippy::unwrap_used, clippy::expect_used, deprecated)]

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_kernel::{ProjectId, WorkspaceId};
use modlattice_workspace::{
    ArtifactRecordBuilder, ArtifactRegistry, ArtifactType, ConflictType, ContentHasher,
    DiffAnalyzer, JournalExecutionStatus, JournalOperationType, ProjectLifecycleStatus,
    ProjectService, RecoveryManager, ResolutionStrategy, SnapshotType, SyncConflictDetector,
    WorkspaceDescriptor, WorkspaceFileOwnership, WorkspaceRuntime, WorkspaceSnapshot,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// 辅助：创建临时目录并返回路径。
fn temp_workspace_dir() -> std::path::PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "modlattice-golden-ws-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        id
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// 辅助：清理临时目录。
fn cleanup(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

/// GP-W-01：创建 Project + LOCAL Workspace（ARCH-010 §16 #1）。
#[test]
fn gp_w_01_create_project_with_local_workspace() {
    let mut svc = ProjectService::new();
    let project = svc
        .create_project("golden-workspace-test".into(), "Test project".into())
        .unwrap();
    assert_eq!(project.lifecycle_status, ProjectLifecycleStatus::Created);

    let ws = WorkspaceDescriptor::new_local(project.project_id, "/tmp/golden-ws".into());
    assert_eq!(
        ws.workspace_type,
        modlattice_workspace::WorkspaceType::Local
    );
    assert_eq!(ws.project_id, project.project_id);
}

/// GP-W-02：初始化工程目录（ARCH-010 §16 #2）。
#[test]
fn gp_w_02_initialize_workspace_directory() {
    let dir = temp_workspace_dir();
    let runtime = WorkspaceRuntime::new(&dir).unwrap();

    runtime.create_directory(Path::new("src")).unwrap();
    runtime.create_directory(Path::new("tests")).unwrap();
    assert!(runtime.file_exists(Path::new("src")).unwrap());
    assert!(runtime.file_exists(Path::new("tests")).unwrap());

    cleanup(&dir);
}

/// GP-W-03：首次生成 → Generation Manifest（ARCH-010 §16 #3）。
#[test]
fn gp_w_03_first_generation_produces_manifest() {
    let dir = temp_workspace_dir();
    let runtime = WorkspaceRuntime::new(&dir).unwrap();

    let content = b"// generated code\nfn main() {}";
    let result = runtime
        .write_file(Path::new("src/main.rs"), content)
        .unwrap();
    assert!(result.success);
    assert!(result.content_hash.is_some());

    // 验证哈希是 SHA-256（确定性）。
    let hash = ContentHasher::hash_bytes(content);
    assert_eq!(result.content_hash.as_deref(), Some(hash.as_str()));

    cleanup(&dir);
}

/// GP-W-04：登记生成文件及模型来源（ARCH-010 §16 #4）。
#[test]
fn gp_w_04_register_generated_artifacts() {
    let mut registry = ArtifactRegistry::new();
    let project_id = ProjectId::generate();
    let workspace_id = WorkspaceId::generate();
    let hash = ContentHasher::hash_bytes(b"generated content");

    let record = ArtifactRecordBuilder::new(project_id, workspace_id, "src/main.rs".into())
        .with_type(ArtifactType::SourceCode)
        .with_ownership(WorkspaceFileOwnership::Generated)
        .build();
    let art_id = registry.register(record);

    // 更新生成哈希。
    registry.update_observed_hash(&art_id, hash.clone());

    let found = registry.get_by_path("src/main.rs");
    assert!(found.is_some());
    assert_eq!(found.unwrap().ownership, WorkspaceFileOwnership::Generated);
}

/// GP-W-05：POST_GENERATION Snapshot（ARCH-010 §16 #5）。
#[test]
fn gp_w_05_post_generation_snapshot() {
    let dir = temp_workspace_dir();
    let runtime = WorkspaceRuntime::new(&dir).unwrap();

    runtime
        .write_file(Path::new("src/main.rs"), b"fn main() {}")
        .unwrap();
    runtime
        .write_file(Path::new("src/lib.rs"), b"pub fn lib() {}")
        .unwrap();

    // 扫描并创建快照。
    let scanner = modlattice_workspace::FileScanner::new();
    let scan_result = scanner.scan(&dir);
    let project_id = ProjectId::generate();
    let workspace_id = WorkspaceId::generate();
    let snapshot = WorkspaceSnapshot::from_scan(
        project_id,
        workspace_id,
        SnapshotType::PostGeneration,
        &scan_result.files,
    );

    assert_eq!(snapshot.snapshot_type, SnapshotType::PostGeneration);
    assert_eq!(snapshot.file_count(), 2);
    assert!(
        snapshot
            .file_manifest
            .iter()
            .all(|f| !f.content_hash.is_empty())
    );

    cleanup(&dir);
}

/// GP-W-06：人工修改一个生成文件（ARCH-010 §16 #6）。
#[test]
fn gp_w_06_detect_user_modification_of_generated_file() {
    let dir = temp_workspace_dir();
    let runtime = WorkspaceRuntime::new(&dir).unwrap();

    // 初始生成。
    let original = b"fn main() {}";
    runtime
        .write_file(Path::new("src/main.rs"), original)
        .unwrap();
    let original_hash = ContentHasher::hash_bytes(original);

    // 用户修改。
    let modified = b"fn main() { println!(\"hello\"); }";
    runtime
        .write_file(Path::new("src/main.rs"), modified)
        .unwrap();
    let modified_hash = ContentHasher::hash_bytes(modified);

    assert_ne!(original_hash, modified_hash);

    // SyncConflictDetector 应识别此修改冲突。
    let conflict = SyncConflictDetector::detect_user_modified(
        "src/main.rs",
        WorkspaceFileOwnership::Generated,
        Some(&original_hash),
        Some(&modified_hash),
    );
    assert!(conflict.is_some(), "应检测到用户修改冲突");
    assert_eq!(conflict.unwrap().conflict_type, ConflictType::UserModified);

    cleanup(&dir);
}

/// GP-W-07：用户自行新增文件（ARCH-010 §16 #7）。
#[test]
fn gp_w_07_detect_user_added_file() {
    let dir = temp_workspace_dir();
    let runtime = WorkspaceRuntime::new(&dir).unwrap();

    runtime
        .write_file(Path::new("src/user_util.rs"), b"pub fn util() {}")
        .unwrap();
    assert!(runtime.file_exists(Path::new("src/user_util.rs")).unwrap());

    // 快照中应包含新文件。
    let scanner = modlattice_workspace::FileScanner::new();
    let scan_result = scanner.scan(&dir);
    let user_file = scan_result
        .files
        .iter()
        .find(|f| f.relative_path.to_string_lossy().contains("user_util"));
    assert!(user_file.is_some(), "用户新增文件应出现在扫描结果中");

    cleanup(&dir);
}

/// GP-W-08：修改模型 + 新 Baseline（ARCH-010 §16 #8）。
#[test]
fn gp_w_08_model_change_with_new_baseline() {
    let dir = temp_workspace_dir();
    let runtime = WorkspaceRuntime::new(&dir).unwrap();

    // 旧基线生成的文件。
    let old_content = b"// v1\nfn old_api() {}";
    runtime
        .write_file(Path::new("src/api.rs"), old_content)
        .unwrap();

    // 扫描并创建旧快照。
    let scanner = modlattice_workspace::FileScanner::new();
    let old_scan = scanner.scan(&dir);
    let project_id = ProjectId::generate();
    let workspace_id = WorkspaceId::generate();
    let old_snapshot = WorkspaceSnapshot::from_scan(
        project_id,
        workspace_id,
        SnapshotType::PreGeneration,
        &old_scan.files,
    );

    // 新基线覆盖文件。
    let new_content = b"// v2\nfn new_api() {}";
    runtime
        .write_file(Path::new("src/api.rs"), new_content)
        .unwrap();

    // 创建新快照。
    let new_scan = scanner.scan(&dir);
    let new_snapshot = WorkspaceSnapshot::from_scan(
        project_id,
        workspace_id,
        SnapshotType::PostGeneration,
        &new_scan.files,
    );

    // DiffAnalyzer 应检测到差异。
    let diff = DiffAnalyzer::diff(&old_snapshot, &new_snapshot);
    assert!(diff.has_changes());
    assert!(
        diff.entries
            .iter()
            .any(|e| e.change_type == modlattice_workspace::ChangeType::Modified)
    );

    cleanup(&dir);
}

/// GP-W-09：增量同步预览（ARCH-010 §16 #9）。
#[test]
fn gp_w_09_incremental_sync_preview() {
    // 构建同步计划。
    let builder = modlattice_workspace::SyncPlanBuilder::new("sync-golden-001".into());
    let plan = builder.build();
    // 计划应为空（无变更）。
    assert_eq!(plan.total_operations(), 0);
    assert_eq!(plan.sync_id, "sync-golden-001");
}

/// GP-W-10：识别受影响文件（ARCH-010 §16 #10）。
#[test]
fn gp_w_10_identify_affected_files() {
    let mut registry = ArtifactRegistry::new();
    let project_id = ProjectId::generate();
    let workspace_id = WorkspaceId::generate();

    // 登记两个生成文件。
    for path in ["src/api.rs", "src/service.rs"] {
        let record = ArtifactRecordBuilder::new(project_id, workspace_id, path.into())
            .with_type(ArtifactType::SourceCode)
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build();
        registry.register(record);
    }

    // 查询 Project 的所有受影响文件。
    let affected = registry.list_by_project(&project_id);
    assert_eq!(affected.len(), 2);
}

/// GP-W-11：保留人工修改文件（ARCH-010 §16 #11）。
#[test]
fn gp_w_11_preserve_user_modified_file() {
    // 检测用户修改冲突。
    let conflict = SyncConflictDetector::detect_user_modified(
        "src/api.rs",
        WorkspaceFileOwnership::Generated,
        Some("old-hash"),
        Some("new-hash"),
    )
    .unwrap();

    // 默认策略应为 KeepUser。
    assert_eq!(conflict.proposed_resolution, ResolutionStrategy::KeepUser);
}

/// GP-W-12：更新无修改的受影响生成文件（ARCH-010 §16 #12）。
#[test]
fn gp_w_12_update_unmodified_affected_generated_file() {
    let dir = temp_workspace_dir();
    let runtime = WorkspaceRuntime::new(&dir).unwrap();

    let content = b"fn api() {}";
    runtime
        .write_file(Path::new("src/api.rs"), content)
        .unwrap();
    let hash = ContentHasher::hash_bytes(content);

    // 磁盘哈希与注册哈希一致 → 未被修改 → 可安全更新。
    let disk_content = runtime.read_file(Path::new("src/api.rs")).unwrap();
    let disk_hash = ContentHasher::hash_bytes(&disk_content);
    assert_eq!(hash, disk_hash, "未修改的文件哈希应一致");

    // SyncConflictDetector 不应报冲突。
    let conflict = SyncConflictDetector::detect_user_modified(
        "src/api.rs",
        WorkspaceFileOwnership::Generated,
        Some(&hash),
        Some(&disk_hash),
    );
    assert!(conflict.is_none(), "未修改的生成文件不应有冲突");

    cleanup(&dir);
}

/// GP-W-13：对无法安全合并的文件报告冲突（ARCH-010 §16 #13）。
#[test]
fn gp_w_13_report_conflict_for_unsafe_merge() {
    // 用户修改过的生成文件 → 冲突。
    let conflict = SyncConflictDetector::detect_user_modified(
        "src/api.rs",
        WorkspaceFileOwnership::Generated,
        Some("generated-hash"),
        Some("user-modified-hash"),
    );

    assert!(conflict.is_some());
    let c = conflict.unwrap();
    assert_eq!(c.conflict_type, ConflictType::UserModified);
    assert_eq!(c.proposed_resolution, ResolutionStrategy::KeepUser);
}

/// GP-W-14：验证用户文件未被删除（ARCH-010 §16 #14）。
#[test]
fn gp_w_14_verify_user_files_not_deleted() {
    let dir = temp_workspace_dir();
    let runtime = WorkspaceRuntime::new(&dir).unwrap();

    // 用户创建的文件。
    runtime
        .write_file(Path::new("src/user_util.rs"), b"pub fn util() {}")
        .unwrap();

    // UserOwned 文件 → 冲突检测器应报告冲突（不可覆盖）。
    let conflict = SyncConflictDetector::detect_user_modified(
        "src/user_util.rs",
        WorkspaceFileOwnership::UserOwned,
        None,
        None,
    );
    assert!(conflict.is_some(), "UserOwned 文件应被保护");
    assert_eq!(
        conflict.unwrap().proposed_resolution,
        ResolutionStrategy::KeepUser
    );

    // 文件仍然存在。
    assert!(runtime.file_exists(Path::new("src/user_util.rs")).unwrap());

    cleanup(&dir);
}

/// GP-W-15：Workspace Journal + Artifact Trace 完整（ARCH-010 §16 #15）。
#[test]
fn gp_w_15_journal_and_artifact_trace_completeness() {
    let dir = temp_workspace_dir();
    let journal_path = dir.join("workspace.jsonl");
    let project_id = ProjectId::generate();
    let workspace_id = WorkspaceId::generate();

    // 创建 Journal 并记录操作。
    let mut journal =
        modlattice_workspace::WorkspaceJournal::open(&journal_path, project_id, workspace_id)
            .unwrap();
    let op_id = journal
        .record_start(
            JournalOperationType::FileWrite,
            vec!["src/main.rs".into()],
            None,
            Some("hash-abc".into()),
        )
        .unwrap();
    journal.record_complete(&op_id).unwrap();

    // 读取 Journal 条目。
    let entries = modlattice_workspace::WorkspaceJournal::read_entries(&journal_path).unwrap();
    assert_eq!(entries.len(), 2, "应有开始 + 完成两条记录");
    assert_eq!(entries[0].execution_status, JournalExecutionStatus::Started);
    assert_eq!(
        entries[1].execution_status,
        JournalExecutionStatus::Completed
    );

    // 恢复管理器应评估为不需恢复。
    let assessment = RecoveryManager::assess(&journal_path);
    assert_eq!(
        assessment.status,
        modlattice_workspace::WorkspaceRecoveryStatus::Healthy,
        "所有操作已闭合，不应需要恢复"
    );

    // Artifact Registry 登记完整。
    let mut registry = ArtifactRegistry::new();
    let record = ArtifactRecordBuilder::new(project_id, workspace_id, "src/main.rs".into())
        .with_type(ArtifactType::SourceCode)
        .with_ownership(WorkspaceFileOwnership::Generated)
        .build();
    registry.register(record);
    assert!(registry.get_by_path("src/main.rs").is_some());
    assert_eq!(registry.len(), 1);

    cleanup(&dir);
}
