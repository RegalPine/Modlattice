//! 恢复管理（MLT-ARCH-010 §12.3~§12.4）。
//!
//! NEEDS_RECOVERY 是 Workspace 状态，不是 Execution 状态（关键区分）。
//! 恢复不无条件回滚（ARCH-010 §12.4）。

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::writer::{JournalExecutionStatus, WorkspaceJournal};

/// Workspace 恢复状态。
///
/// **注意**：这是 Workspace 级别的恢复状态，与 ARCH-014 §8.1 的
/// Execution `NeedsRecovery` 是不同对象的不同状态，不得混用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkspaceRecoveryStatus {
    /// 正常状态。
    Healthy,
    /// 需要恢复。
    NeedsRecovery,
    /// 正在恢复。
    Recovering,
    /// 已恢复。
    Recovered,
}

/// 恢复分类结果。
#[derive(Debug, Clone)]
pub struct RecoveryAssessment {
    /// 当前恢复状态。
    pub status: WorkspaceRecoveryStatus,
    /// 未闭合的操作数。
    pub unclosed_operations: usize,
    /// 撕裂行数。
    pub torn_lines: usize,
    /// 诊断信息。
    pub diagnostics: Vec<String>,
}

/// 恢复管理器。
pub struct RecoveryManager;

impl RecoveryManager {
    /// 评估 Journal 状态，判定是否需要恢复。
    ///
    /// 判定逻辑（对齐 ADR-009 已验证机制 + ARCH-010 §12.3）：
    /// - 存在未闭合操作（Started 但无对应的 Complete/Failed）→ NEEDS_RECOVERY
    /// - 存在撕裂行 → NEEDS_RECOVERY
    /// - 以上均无 → Healthy
    pub fn assess(journal_path: &Path) -> RecoveryAssessment {
        let entries = match WorkspaceJournal::read_entries(journal_path) {
            Ok(e) => e,
            Err(_) => {
                return RecoveryAssessment {
                    status: WorkspaceRecoveryStatus::NeedsRecovery,
                    unclosed_operations: 0,
                    torn_lines: 0,
                    diagnostics: vec!["无法读取 Journal 文件".into()],
                };
            }
        };

        // 统计撕裂行：读取原始文件行数与解析成功行数之差。
        let raw_line_count = if journal_path.exists() {
            std::fs::read_to_string(journal_path)
                .map(|c| c.lines().filter(|l| !l.trim().is_empty()).count())
                .unwrap_or(0)
        } else {
            0
        };
        let torn_lines = raw_line_count.saturating_sub(entries.len());

        // 统计未闭合操作。
        let started_ops: Vec<&str> = entries
            .iter()
            .filter(|e| e.execution_status == JournalExecutionStatus::Started)
            .map(|e| e.operation_id.as_str())
            .collect();

        let completed_ops: Vec<String> = entries
            .iter()
            .filter(|e| {
                e.execution_status == JournalExecutionStatus::Completed
                    || e.execution_status == JournalExecutionStatus::Failed
            })
            .map(|e| e.operation_id.clone())
            .collect();

        let unclosed: Vec<&&str> = started_ops
            .iter()
            .filter(|op_id| {
                let complete_id = format!("{}-complete", op_id);
                let failed_id = format!("{}-failed", op_id);
                !completed_ops.contains(&complete_id) && !completed_ops.contains(&failed_id)
            })
            .collect();

        let unclosed_count = unclosed.len();
        let needs_recovery = unclosed_count > 0 || torn_lines > 0;

        let mut diagnostics = Vec::new();
        if unclosed_count > 0 {
            diagnostics.push(format!(
                "{unclosed_count} 个操作未闭合（Started 但无 Complete/Failed）"
            ));
        }
        if torn_lines > 0 {
            diagnostics.push(format!("{torn_lines} 行撕裂（Journal 被截断）"));
        }

        RecoveryAssessment {
            status: if needs_recovery {
                WorkspaceRecoveryStatus::NeedsRecovery
            } else {
                WorkspaceRecoveryStatus::Healthy
            },
            unclosed_operations: unclosed_count,
            torn_lines,
            diagnostics,
        }
    }

    /// 判断是否应阻断破坏性操作。
    ///
    /// NEEDS_RECOVERY 状态下所有破坏性操作（写入/删除/同步）必须被阻断
    /// （ARCH-010 §12.3 第 6 条）。
    pub fn should_block_destructive_operations(assessment: &RecoveryAssessment) -> bool {
        assessment.status == WorkspaceRecoveryStatus::NeedsRecovery
    }

    /// 恢复前逐文件核对摘要，确保不用历史快照覆盖新数据
    /// （ARCH-010 §12.4）。
    pub fn verify_file_before_restore(
        file_path: &Path,
        expected_hash: Option<&str>,
    ) -> RestoreSafety {
        match expected_hash {
            None => RestoreSafety::SafeToRestore,
            Some(expected) => {
                if !file_path.exists() {
                    return RestoreSafety::SafeToRestore;
                }
                match crate::scanner::ContentHasher::hash_file(file_path) {
                    Ok(current_hash) => {
                        if current_hash == expected {
                            RestoreSafety::SafeToRestore
                        } else {
                            RestoreSafety::ModifiedSinceSnapshot {
                                expected: expected.into(),
                                actual: current_hash,
                            }
                        }
                    }
                    Err(_) => RestoreSafety::Unreadable,
                }
            }
        }
    }
}

/// 恢复安全性判定。
#[derive(Debug, Clone)]
pub enum RestoreSafety {
    /// 可安全恢复。
    SafeToRestore,
    /// 文件自快照后已被修改（不可用快照覆盖）。
    ModifiedSinceSnapshot {
        /// 预期哈希。
        expected: String,
        /// 实际哈希。
        actual: String,
    },
    /// 文件不可读。
    Unreadable,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::super::writer::{JournalEntry, JournalOperationType};
    use super::*;
    use modlattice_kernel::{ProjectId, Timestamp, WorkspaceId};
    use std::io::Write;

    #[test]
    fn healthy_journal_no_recovery_needed() {
        let path = std::env::temp_dir().join(format!(
            "modlattice-recovery-healthy-{}-{}.jsonl",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        // 写入完整的开始+完成对。
        {
            let mut journal =
                WorkspaceJournal::open(&path, ProjectId::generate(), WorkspaceId::generate())
                    .unwrap();
            let op_id = journal
                .record_start(
                    super::super::writer::JournalOperationType::FileWrite,
                    vec!["file.txt".into()],
                    None,
                    None,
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
    fn torn_journal_triggers_needs_recovery() {
        let path = std::env::temp_dir().join(format!(
            "modlattice-recovery-torn-{}-{}.jsonl",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        // 写入一条完整行和一条截断行。
        {
            let mut file = std::fs::File::create(&path).unwrap();
            let entry = JournalEntry {
                operation_id: "op-1".into(),
                project_id: ProjectId::generate(),
                workspace_id: WorkspaceId::generate(),
                operation_type: JournalOperationType::FileWrite,
                target_paths: vec!["file.txt".into()],
                previous_state: None,
                intended_state: None,
                completed_steps: 0,
                execution_status: JournalExecutionStatus::Started,
                recorded_at: Timestamp::now_utc(),
            };
            writeln!(file, "{}", serde_json::to_string(&entry).unwrap()).unwrap();
            write!(file, "{{\"torn_line").unwrap(); // 截断
        }

        let assessment = RecoveryManager::assess(&path);
        assert_eq!(assessment.status, WorkspaceRecoveryStatus::NeedsRecovery);
        assert!(RecoveryManager::should_block_destructive_operations(
            &assessment
        ));

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn verify_file_before_restore_detects_modification() {
        let path = std::env::temp_dir().join(format!(
            "modlattice-restore-check-{}-{}.txt",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        std::fs::write(&path, b"current content").unwrap();

        // 哈希不匹配 → ModifiedSinceSnapshot。
        let safety = RecoveryManager::verify_file_before_restore(&path, Some("wrong_hash"));
        assert!(matches!(
            safety,
            RestoreSafety::ModifiedSinceSnapshot { .. }
        ));

        // 哈希匹配 → SafeToRestore。
        let correct_hash = crate::scanner::ContentHasher::hash_bytes(b"current content");
        let safety = RecoveryManager::verify_file_before_restore(&path, Some(&correct_hash));
        assert!(matches!(safety, RestoreSafety::SafeToRestore));

        let _ = std::fs::remove_file(&path);
    }
}
