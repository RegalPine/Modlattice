//! 任务中断与恢复识别（ARCH-015 §12.2 第 8 项，§12.3 第 6/7 条；MLT-ARCH-010 §12.2~§12.4）。
//!
//! 关键立场：**只识别、只标记、只阻断，不做无条件回滚**（§12.4 明令禁止）。

#![allow(clippy::unwrap_used)]

mod support;

use poc03_repo_port::ExecutionStatus;
use poc06_workspace_exec_spike::journal::{RecoveryStatus, classify_recovery, record_recovery};
use poc06_workspace_exec_spike::{Journal, JournalEntry};
use support::TempWorkspace;

#[test]
fn fully_finished_operations_leave_a_clean_journal() {
    let ws = TempWorkspace::new("jr-clean");
    let journal = Journal::at(ws.journal_path());
    let mut entry = JournalEntry::started(
        "op-1",
        "workspace.write",
        vec!["src/generated/a.rs".to_string()],
    );
    journal.append(&entry).expect("追加 RUNNING 记录");
    entry.finish(ExecutionStatus::Succeeded, RecoveryStatus::Clean);
    journal.append(&entry).expect("追加终态记录");

    let read = journal.read().expect("读取 Journal");
    assert_eq!(read.entries.len(), 2);
    assert_eq!(read.torn_lines, 0);
    let decision = classify_recovery(&read);
    assert!(!decision.needs_recovery, "已落终态不应判为需恢复");
    assert!(!decision.destructive_ops_forbidden);
    assert!(decision.orphan_operations.is_empty());
}

#[test]
fn non_terminal_entries_are_recognised_as_orphans() {
    // 崩溃/断电后 Journal 里只剩开始记录：必须被识别为孤儿并阻断破坏性操作。
    let ws = TempWorkspace::new("jr-orphan");
    let journal = Journal::at(ws.journal_path());
    for (id, status) in [
        ("op-running", ExecutionStatus::Running),
        ("op-cancelreq", ExecutionStatus::CancelRequested),
        ("op-accepted", ExecutionStatus::Accepted),
        ("op-authorized", ExecutionStatus::Authorized),
    ] {
        let mut entry = JournalEntry::started(id, "workspace.sync", vec!["src/b.rs".to_string()]);
        entry.execution_status = status.as_str().to_string();
        journal.append(&entry).expect("追加");
    }
    let read = journal.read().expect("读取");
    let decision = classify_recovery(&read);
    assert!(decision.needs_recovery);
    assert!(
        decision.destructive_ops_forbidden,
        "存在孤儿操作时不得继续覆盖/删除/同步"
    );
    let mut ids = decision.orphan_operations.clone();
    ids.sort();
    assert_eq!(
        ids,
        vec!["op-accepted", "op-authorized", "op-cancelreq", "op-running"]
    );
}

#[test]
fn terminal_and_not_yet_started_states_are_not_orphans() {
    // 口径显式固定，避免阶段 5 误判：FAILED / CANCELLED / TIMED_OUT / NEEDS_RECOVERY /
    // REJECTED 均为已终态；PENDING 尚未开始，无「中断现场」需要识别。
    let ws = TempWorkspace::new("jr-terminal");
    let journal = Journal::at(ws.journal_path());
    for status in [
        ExecutionStatus::Failed,
        ExecutionStatus::Cancelled,
        ExecutionStatus::TimedOut,
        ExecutionStatus::NeedsRecovery,
        ExecutionStatus::Rejected,
        ExecutionStatus::Pending,
        ExecutionStatus::Succeeded,
    ] {
        let mut entry = JournalEntry::started(
            format!("op-{}", status.as_str()),
            "workspace.sync",
            vec!["src/c.rs".to_string()],
        );
        entry.execution_status = status.as_str().to_string();
        journal.append(&entry).expect("追加");
    }
    let decision = classify_recovery(&journal.read().expect("读取"));
    assert!(
        !decision.needs_recovery,
        "孤儿判定集合过大：{:?}",
        decision.orphan_operations
    );
}

#[test]
fn a_real_crash_leaves_a_countable_torn_record_and_later_appends_survive_it() {
    // 真实的崩溃注入：子进程写完半行后 abort()，父进程随后继续追加——
    // 残片必须被计数，且不得吞掉后续记录（否则追溯链静默断裂，风险 R-5）。
    let ws = TempWorkspace::new("jr-torn");
    let path = ws.journal_path();
    std::fs::create_dir_all(path.parent().expect("有父目录")).expect("创建 .modlattice");

    let status = std::process::Command::new(TempWorkspace::hog())
        .args(["torn", &path.display().to_string()])
        .current_dir(ws.path())
        .status()
        .expect("启动夹具");
    assert!(!status.success(), "夹具应以 abort 结束，实际 {status:?}");
    let raw = std::fs::read_to_string(&path).expect("读到 Journal");
    assert!(
        !raw.ends_with('\n'),
        "崩溃应当留下不带换行的半行，实际 {:?}",
        raw
    );

    let journal = Journal::at(&path);
    let read = journal.read().expect("读取");
    assert_eq!(read.torn_lines, 1, "半行必须被计数而不是静默丢弃");
    assert!(read.entries.is_empty());
    let decision = classify_recovery(&read);
    assert!(decision.needs_recovery, "审计链不完整时禁止继续破坏性操作");
    assert_eq!(decision.torn_lines, 1);

    // 恢复扫描结论写回后，Journal 仍保持只追加、后续记录仍可解析。
    record_recovery(&journal, &decision).expect("记录恢复结论");
    let after = journal.read().expect("再次读取");
    assert_eq!(after.torn_lines, 1, "残片应持续可见，不被覆写掩盖");
    assert_eq!(after.entries.len(), 1, "新记录必须可独立解析");
    let scan = &after.entries[0];
    assert_eq!(scan.operation_id, "recovery-scan");
    assert_eq!(
        scan.execution_status,
        ExecutionStatus::NeedsRecovery.as_str()
    );
    assert_eq!(scan.recovery_status, RecoveryStatus::NeedsRecovery);
    assert!(
        std::fs::read_to_string(&path)
            .expect("读文件")
            .starts_with(&raw),
        "只追加语义：已有字节不得被改写"
    );
}

#[test]
fn a_clean_journal_records_a_clean_recovery_verdict() {
    let ws = TempWorkspace::new("jr-recovery-clean");
    let journal = Journal::at(ws.journal_path());
    let mut entry = JournalEntry::started("op-ok", "workspace.read", vec!["README.md".to_string()]);
    entry.finish(ExecutionStatus::Succeeded, RecoveryStatus::Clean);
    journal.append(&entry).expect("追加");
    let read = journal.read().expect("读取");
    let decision = classify_recovery(&read);
    record_recovery(&journal, &decision).expect("记录");
    let after = journal.read().expect("再读");
    let scan = after
        .entries
        .iter()
        .find(|e| e.operation_id == "recovery-scan")
        .expect("应有恢复扫描记录");
    assert_eq!(scan.execution_status, ExecutionStatus::Succeeded.as_str());
    assert_eq!(scan.recovery_status, RecoveryStatus::Clean);
    assert!(!decision.needs_recovery);
}

#[test]
fn untrusted_text_in_paths_cannot_forge_journal_lines() {
    // §5.5 恶意输入：路径/操作名里夹带换行与 JSON 片段，不得伪造出额外记录。
    let ws = TempWorkspace::new("jr-inject");
    let journal = Journal::at(ws.journal_path());
    let hostile = "{\"operation_id\":\"fake\"}\n{\"operation_id\":\"fake2\"}";
    let mut entry = JournalEntry::started("op-inject", hostile, vec![hostile.to_string()]);
    entry.finish(ExecutionStatus::Succeeded, RecoveryStatus::Clean);
    journal.append(&entry).expect("追加");

    let read = journal.read().expect("读取");
    assert_eq!(read.entries.len(), 1, "注入文本不得产生第二条记录");
    assert_eq!(read.torn_lines, 0, "serde 转义后仍是合法单行 JSON");
    assert_eq!(read.entries[0].operation_id, "op-inject");
    assert_eq!(read.entries[0].operation_type, hostile, "原文必须完整保留");
}

#[test]
fn missing_journal_file_reads_as_empty_instead_of_failing() {
    let ws = TempWorkspace::new("jr-missing");
    let journal = Journal::at(ws.journal_path());
    let read = journal.read().expect("无 Journal 应视为空历史");
    assert!(read.entries.is_empty());
    assert_eq!(read.torn_lines, 0);
    assert!(!classify_recovery(&read).needs_recovery);
    // 首次追加要能自建目录。
    journal
        .append(&JournalEntry::started(
            "op-first",
            "workspace.init",
            Vec::new(),
        ))
        .expect("自建目录并追加");
    assert!(journal.path().exists());
}
