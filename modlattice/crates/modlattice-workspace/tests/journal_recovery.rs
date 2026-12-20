//! 集成测试：Journal 恢复（P5-6）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_kernel::{ProjectId, Timestamp, WorkspaceId};
use modlattice_workspace::{
    JournalEntry, JournalExecutionStatus, JournalOperationType, RecoveryManager, WorkspaceJournal,
    WorkspaceRecoveryStatus,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_journal_path() -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "modlattice-integ-journal-{}-{}-{}.jsonl",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        id
    ))
}

#[test]
fn healthy_journal_no_recovery_needed() {
    let path = temp_journal_path();
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();

    {
        let mut journal = WorkspaceJournal::open(&path, pid, wid).unwrap();
        let op_id = journal
            .record_start(
                JournalOperationType::FileWrite,
                vec!["file.txt".into()],
                None,
                Some("hash123".into()),
            )
            .unwrap();
        journal.record_complete(&op_id).unwrap();
    }

    let assessment = RecoveryManager::assess(&path);
    assert_eq!(assessment.status, WorkspaceRecoveryStatus::Healthy);
    assert_eq!(assessment.unclosed_operations, 0);
    assert_eq!(assessment.torn_lines, 0);

    let _ = std::fs::remove_file(&path);
}

#[test]
fn unclosed_operation_triggers_needs_recovery() {
    let path = temp_journal_path();
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();

    {
        let mut journal = WorkspaceJournal::open(&path, pid, wid).unwrap();
        // Start but never complete.
        journal
            .record_start(
                JournalOperationType::FileWrite,
                vec!["incomplete.txt".into()],
                None,
                None,
            )
            .unwrap();
    }

    let assessment = RecoveryManager::assess(&path);
    assert_eq!(assessment.status, WorkspaceRecoveryStatus::NeedsRecovery);
    assert!(assessment.unclosed_operations > 0);
    assert!(RecoveryManager::should_block_destructive_operations(
        &assessment
    ));

    let _ = std::fs::remove_file(&path);
}

#[test]
fn torn_journal_triggers_needs_recovery() {
    let path = temp_journal_path();
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();

    {
        let mut file = std::fs::File::create(&path).unwrap();
        let entry = JournalEntry {
            operation_id: "op-1".into(),
            project_id: pid,
            workspace_id: wid,
            operation_type: JournalOperationType::FileWrite,
            target_paths: vec!["file.txt".into()],
            previous_state: None,
            intended_state: None,
            completed_steps: 0,
            execution_status: JournalExecutionStatus::Started,
            recorded_at: Timestamp::now_utc(),
        };
        writeln!(file, "{}", serde_json::to_string(&entry).unwrap()).unwrap();
        // Write torn line (simulates crash).
        write!(file, "{{\"torn_line").unwrap();
    }

    let assessment = RecoveryManager::assess(&path);
    assert_eq!(assessment.status, WorkspaceRecoveryStatus::NeedsRecovery);
    // Either torn lines or unclosed operations (the started entry is unclosed).
    assert!(
        assessment.torn_lines > 0 || assessment.unclosed_operations > 0,
        "expected recovery signal: torn_lines={}, unclosed={}",
        assessment.torn_lines,
        assessment.unclosed_operations
    );

    let _ = std::fs::remove_file(&path);
}

#[test]
fn nonexistent_journal_is_healthy() {
    let path = temp_journal_path();
    // Ensure file doesn't exist.
    let _ = std::fs::remove_file(&path);

    let assessment = RecoveryManager::assess(&path);
    assert_eq!(assessment.status, WorkspaceRecoveryStatus::Healthy);
}

#[test]
fn verify_file_before_restore_detects_modification() {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let txt_path = std::env::temp_dir().join(format!(
        "modlattice-restore-check-{}-{}-{}.txt",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        id
    ));

    std::fs::write(&txt_path, b"current content").unwrap();

    // Hash mismatch → ModifiedSinceSnapshot.
    let safety = RecoveryManager::verify_file_before_restore(&txt_path, Some("wrong_hash"));
    assert!(matches!(
        safety,
        modlattice_workspace::RestoreSafety::ModifiedSinceSnapshot { .. }
    ));

    // Hash match → SafeToRestore.
    let correct_hash = modlattice_workspace::ContentHasher::hash_bytes(b"current content");
    let safety = RecoveryManager::verify_file_before_restore(&txt_path, Some(&correct_hash));
    assert!(matches!(
        safety,
        modlattice_workspace::RestoreSafety::SafeToRestore
    ));

    let _ = std::fs::remove_file(&txt_path);
}

#[test]
fn journal_record_failure_is_captured() {
    let path = temp_journal_path();
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();

    {
        let mut journal = WorkspaceJournal::open(&path, pid, wid).unwrap();
        let op_id = journal
            .record_start(JournalOperationType::SyncBegin, vec![], None, None)
            .unwrap();
        journal.record_failure(&op_id, "simulated error").unwrap();
    }

    let entries = WorkspaceJournal::read_entries(&path).unwrap();
    assert!(!entries.is_empty(), "should have at least 1 entry");
    // At least one entry should have Failed status.
    let has_failed = entries
        .iter()
        .any(|e| e.execution_status == JournalExecutionStatus::Failed);
    assert!(has_failed, "should have a Failed entry");

    // Failed counts as closed → healthy.
    let assessment = RecoveryManager::assess(&path);
    assert_eq!(assessment.status, WorkspaceRecoveryStatus::Healthy);

    let _ = std::fs::remove_file(&path);
}
