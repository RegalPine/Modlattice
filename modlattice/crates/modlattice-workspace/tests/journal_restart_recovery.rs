//! 集成测试（B07 §4/§5/§6）：Journal 主记录 operation_id 串联、崩溃重启恢复、
//! 撕裂/中部坏行区分、以及旧后缀兼容读取。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_kernel::{ProjectId, Timestamp, WorkspaceId};
use modlattice_workspace::{
    JournalEntry, JournalExecutionStatus, JournalOperationType, RecoveryManager, WorkspaceJournal,
    WorkspaceRecoveryStatus,
};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_path(tag: &str, ext: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "modlattice-b07-{}-{}-{}-{}.{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        n,
        ext
    ))
}

/// §4：Started / Completed 复用同一 operation_id（主记录形式），重启后判定健康。
#[test]
fn completed_operation_chains_by_same_operation_id() {
    let path = temp_path("chain", "jsonl");
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();

    {
        let mut journal = WorkspaceJournal::open(&path, pid, wid).unwrap();
        let op_id = journal
            .record_start(
                JournalOperationType::FileWrite,
                vec!["src/a.rs".into()],
                None,
                Some("hash-intended".into()),
            )
            .unwrap();
        journal.record_complete(&op_id).unwrap();
    }

    // 重启后重新打开读取。
    let entries = WorkspaceJournal::read_entries(&path).unwrap();
    assert_eq!(entries.len(), 2);
    // 两条记录共享同一 operation_id（不再是 `-complete` 后缀）。
    assert_eq!(entries[0].operation_id, entries[1].operation_id);
    assert_eq!(entries[0].execution_status, JournalExecutionStatus::Started);
    assert_eq!(
        entries[1].execution_status,
        JournalExecutionStatus::Completed
    );
    assert!(
        !entries[1].operation_id.ends_with("-complete"),
        "新形式不得再写后缀: {}",
        entries[1].operation_id
    );

    let assessment = RecoveryManager::assess(&path);
    assert_eq!(assessment.status, WorkspaceRecoveryStatus::Healthy);
    assert_eq!(assessment.unclosed_operations, 0);

    let _ = std::fs::remove_file(&path);
}

/// §6：崩溃（Started 后进程终止，无 Completed）重启 → NEEDS_RECOVERY，阻断破坏性操作。
#[test]
fn crash_after_start_requires_recovery_and_blocks() {
    let path = temp_path("crash", "jsonl");
    {
        let mut journal =
            WorkspaceJournal::open(&path, ProjectId::generate(), WorkspaceId::generate()).unwrap();
        journal
            .record_start(
                JournalOperationType::FileWrite,
                vec!["src/half.rs".into()],
                None,
                Some("hash-x".into()),
            )
            .unwrap();
        // 不调用 record_complete：模拟进程在两步之间崩溃。
    }

    let assessment = RecoveryManager::assess(&path);
    assert_eq!(assessment.status, WorkspaceRecoveryStatus::NeedsRecovery);
    assert!(assessment.unclosed_operations >= 1);
    assert!(RecoveryManager::should_block_destructive_operations(
        &assessment
    ));

    let _ = std::fs::remove_file(&path);
}

/// §6：恢复判定幂等——反复 assess 结果一致（重放不叠加副作用）。
#[test]
fn assess_is_idempotent_across_replays() {
    let path = temp_path("idempotent", "jsonl");
    {
        let mut journal =
            WorkspaceJournal::open(&path, ProjectId::generate(), WorkspaceId::generate()).unwrap();
        let op = journal
            .record_start(JournalOperationType::SyncBegin, vec![], None, None)
            .unwrap();
        journal.record_complete(&op).unwrap();
    }

    let first = RecoveryManager::assess(&path);
    let second = RecoveryManager::assess(&path);
    let third = RecoveryManager::assess(&path);
    assert_eq!(first.status, second.status);
    assert_eq!(second.unclosed_operations, third.unclosed_operations);
    assert_eq!(first.status, WorkspaceRecoveryStatus::Healthy);

    let _ = std::fs::remove_file(&path);
}

/// §4：末尾撕裂行诊断为可截断（torn_tail），不计为中部坏行。
#[test]
fn torn_tail_is_diagnosed_as_truncation() {
    let path = temp_path("torn-tail", "jsonl");
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    {
        let mut file = std::fs::File::create(&path).unwrap();
        let started = JournalEntry {
            operation_id: "op-1".into(),
            project_id: pid,
            workspace_id: wid,
            operation_type: JournalOperationType::FileWrite,
            target_paths: vec!["f.txt".into()],
            previous_state: None,
            intended_state: None,
            completed_steps: 0,
            execution_status: JournalExecutionStatus::Started,
            recorded_at: Timestamp::now_utc(),
        };
        writeln!(file, "{}", serde_json::to_string(&started).unwrap()).unwrap();
        // 崩溃截断的尾行。
        write!(file, "{{\"operation_id\":\"op-2\",\"torn").unwrap();
    }

    let report = WorkspaceJournal::read_with_report(&path).unwrap();
    assert_eq!(report.torn_tail, 1);
    assert_eq!(report.corrupt_middle, 0);

    let assessment = RecoveryManager::assess(&path);
    assert_eq!(assessment.status, WorkspaceRecoveryStatus::NeedsRecovery);
    assert_eq!(assessment.torn_lines, 1);
    assert_eq!(assessment.corrupt_middle_lines, 0);

    let _ = std::fs::remove_file(&path);
}

/// §4：中部坏行视为完整性问题（corrupt_middle），与末尾撕裂区分。
#[test]
fn middle_corrupt_line_is_integrity_problem() {
    let path = temp_path("middle-corrupt", "jsonl");
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    {
        let mut file = std::fs::File::create(&path).unwrap();
        let good = |id: &str| {
            let e = JournalEntry {
                operation_id: id.into(),
                project_id: pid,
                workspace_id: wid,
                operation_type: JournalOperationType::FileWrite,
                target_paths: vec![],
                previous_state: None,
                intended_state: None,
                completed_steps: 0,
                execution_status: JournalExecutionStatus::Started,
                recorded_at: Timestamp::now_utc(),
            };
            serde_json::to_string(&e).unwrap()
        };
        writeln!(file, "{}", good("op-1")).unwrap();
        // 中部坏行（后面还有正常行）。
        writeln!(file, "{{this is not valid json}}").unwrap();
        writeln!(file, "{}", good("op-2")).unwrap();
    }

    let report = WorkspaceJournal::read_with_report(&path).unwrap();
    assert_eq!(report.corrupt_middle, 1, "中部坏行须计入完整性问题");
    assert_eq!(report.torn_tail, 0);

    let assessment = RecoveryManager::assess(&path);
    assert_eq!(assessment.status, WorkspaceRecoveryStatus::NeedsRecovery);
    assert_eq!(assessment.corrupt_middle_lines, 1);

    let _ = std::fs::remove_file(&path);
}

/// §4：旧 `{id}-complete` 后缀形式仍可兼容读取为已闭合。
#[test]
fn legacy_suffix_form_is_read_compatible() {
    let path = temp_path("legacy", "jsonl");
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    {
        let mut file = std::fs::File::create(&path).unwrap();
        let mk = |id: &str, status: JournalExecutionStatus| {
            let e = JournalEntry {
                operation_id: id.into(),
                project_id: pid,
                workspace_id: wid,
                operation_type: JournalOperationType::FileWrite,
                target_paths: vec![],
                previous_state: None,
                intended_state: None,
                completed_steps: 0,
                execution_status: status,
                recorded_at: Timestamp::now_utc(),
            };
            serde_json::to_string(&e).unwrap()
        };
        // 旧形式：op-1 Started + op-1-complete Completed（后缀）。
        writeln!(file, "{}", mk("op-1", JournalExecutionStatus::Started)).unwrap();
        writeln!(
            file,
            "{}",
            mk("op-1-complete", JournalExecutionStatus::Completed)
        )
        .unwrap();
    }

    let assessment = RecoveryManager::assess(&path);
    // 旧后缀应被识别为 op-1 的闭合，健康。
    assert_eq!(
        assessment.status,
        WorkspaceRecoveryStatus::Healthy,
        "旧后缀形式应兼容读取为已闭合: {:?}",
        assessment.diagnostics
    );
    assert_eq!(assessment.unclosed_operations, 0);

    let _ = std::fs::remove_file(&path);
}
