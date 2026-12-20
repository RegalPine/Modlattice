//! Workspace Journal：追加式 JSONL 日志（MLT-ARCH-010 §12.2）。
//!
//! 每次文件操作自动记录 Journal 条目，支撑中断恢复。
//! Journal 采用只追加语义，容忍自身被崩溃截断（ADR-009 已验证机制）。

use std::io::Write;
use std::path::{Path, PathBuf};

use modlattice_kernel::{ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

/// Journal 操作类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JournalOperationType {
    /// 文件写入。
    FileWrite,
    /// 文件删除。
    FileDelete,
    /// 文件移动。
    FileMove,
    /// 目录创建。
    DirectoryCreate,
    /// 快照创建。
    SnapshotCreate,
    /// 同步开始。
    SyncBegin,
    /// 同步完成。
    SyncComplete,
}

/// 执行状态（Journal 内部）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JournalExecutionStatus {
    /// 已启动。
    Started,
    /// 已完成。
    Completed,
    /// 失败。
    Failed,
}

/// Journal 条目（ARCH-010 §12.2）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    /// 操作 ID。
    pub operation_id: String,
    /// 所属 Project。
    pub project_id: ProjectId,
    /// 所属 Workspace。
    pub workspace_id: WorkspaceId,
    /// 操作类型。
    pub operation_type: JournalOperationType,
    /// 目标路径。
    pub target_paths: Vec<String>,
    /// 前一状态哈希。
    pub previous_state: Option<String>,
    /// 目标状态哈希。
    pub intended_state: Option<String>,
    /// 已完成步骤。
    pub completed_steps: u32,
    /// 执行状态。
    pub execution_status: JournalExecutionStatus,
    /// 记录时间。
    pub recorded_at: Timestamp,
}

/// Workspace Journal。
///
/// 追加式 JSONL 文件，每行一条 JournalEntry。
pub struct WorkspaceJournal {
    /// Journal 文件路径。
    path: PathBuf,
    /// Project ID。
    project_id: ProjectId,
    /// Workspace ID。
    workspace_id: WorkspaceId,
    /// 操作计数器。
    op_counter: u64,
}

impl WorkspaceJournal {
    /// 打开或创建 Journal。
    pub fn open(
        journal_path: &Path,
        project_id: ProjectId,
        workspace_id: WorkspaceId,
    ) -> Result<Self, std::io::Error> {
        // 确保父目录存在。
        if let Some(parent) = journal_path.parent()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent)?;
        }

        // 读取现有条目数以继续计数。
        let existing = Self::read_entries(journal_path).unwrap_or_default();
        let op_counter = existing.len() as u64;

        Ok(Self {
            path: journal_path.to_path_buf(),
            project_id,
            workspace_id,
            op_counter,
        })
    }

    /// 记录操作开始。
    pub fn record_start(
        &mut self,
        operation_type: JournalOperationType,
        target_paths: Vec<String>,
        previous_hash: Option<String>,
        intended_hash: Option<String>,
    ) -> Result<String, std::io::Error> {
        self.op_counter += 1;
        let operation_id = format!("op-{}", self.op_counter);

        let entry = JournalEntry {
            operation_id: operation_id.clone(),
            project_id: self.project_id,
            workspace_id: self.workspace_id,
            operation_type,
            target_paths,
            previous_state: previous_hash,
            intended_state: intended_hash,
            completed_steps: 0,
            execution_status: JournalExecutionStatus::Started,
            recorded_at: Timestamp::now_utc(),
        };

        self.append_entry(&entry)?;
        Ok(operation_id)
    }

    /// 记录操作完成。
    ///
    /// B07 §4：主记录用**同一 `operation_id`** 串联 Started/Completed/Failed，
    /// 靠 `execution_status` 区分阶段；不再写 `{id}-complete` 后缀（旧后缀仅兼容读取）。
    pub fn record_complete(&mut self, operation_id: &str) -> Result<(), std::io::Error> {
        let entry = JournalEntry {
            operation_id: operation_id.to_string(),
            project_id: self.project_id,
            workspace_id: self.workspace_id,
            operation_type: JournalOperationType::SyncComplete,
            target_paths: Vec::new(),
            previous_state: None,
            intended_state: None,
            completed_steps: 1,
            execution_status: JournalExecutionStatus::Completed,
            recorded_at: Timestamp::now_utc(),
        };

        self.append_entry(&entry)
    }

    /// 记录操作失败。
    ///
    /// 同 [`WorkspaceJournal::record_complete`]：复用同一 `operation_id`，以
    /// `execution_status = Failed` 串联（B07 §4）。
    pub fn record_failure(
        &mut self,
        operation_id: &str,
        _reason: &str,
    ) -> Result<(), std::io::Error> {
        let entry = JournalEntry {
            operation_id: operation_id.to_string(),
            project_id: self.project_id,
            workspace_id: self.workspace_id,
            operation_type: JournalOperationType::SyncComplete,
            target_paths: Vec::new(),
            previous_state: None,
            intended_state: None,
            completed_steps: 0,
            execution_status: JournalExecutionStatus::Failed,
            recorded_at: Timestamp::now_utc(),
        };

        self.append_entry(&entry)
    }

    /// 追加条目到 Journal 文件。
    fn append_entry(&self, entry: &JournalEntry) -> Result<(), std::io::Error> {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;

        let json = serde_json::to_string(entry)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
        writeln!(file, "{json}")?;
        Ok(())
    }

    /// 读取所有 Journal 条目。
    pub fn read_entries(path: &Path) -> Result<Vec<JournalEntry>, std::io::Error> {
        Ok(Self::read_with_report(path)?.entries)
    }

    /// 带诊断地读取 Journal：区分**末尾撕裂行**（崩溃截断，可诊断）与
    /// **中部坏行**（完整性问题，不应静默丢弃）（B07 §4）。
    pub fn read_with_report(path: &Path) -> Result<JournalReadReport, std::io::Error> {
        if !path.exists() {
            return Ok(JournalReadReport::default());
        }

        let content = std::fs::read_to_string(path)?;
        // 收集非空行的 (索引, 文本)。
        let lines: Vec<&str> = content.lines().filter(|l| !l.trim().is_empty()).collect();
        let last_index = lines.len().saturating_sub(1);

        let mut entries = Vec::new();
        let mut torn_tail = 0usize;
        let mut corrupt_middle = 0usize;

        for (idx, line) in lines.iter().enumerate() {
            match serde_json::from_str::<JournalEntry>(line.trim()) {
                Ok(entry) => entries.push(entry),
                Err(_) => {
                    // 仅末尾（最后一个物理行）的不可解析视为崩溃撕裂尾部；
                    // 中部坏行意味着日志完整性受损。
                    if idx == last_index {
                        torn_tail += 1;
                    } else {
                        corrupt_middle += 1;
                    }
                }
            }
        }

        Ok(JournalReadReport {
            entries,
            torn_tail,
            corrupt_middle,
        })
    }

    /// 获取 Journal 文件路径。
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// [`WorkspaceJournal::read_with_report`] 的诊断结果（B07 §4）。
#[derive(Debug, Clone, Default)]
pub struct JournalReadReport {
    /// 成功解析的条目。
    pub entries: Vec<JournalEntry>,
    /// 末尾撕裂行数（崩溃截断，可诊断）。
    pub torn_tail: usize,
    /// 中部坏行数（完整性问题）。
    pub corrupt_middle: usize,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// 同一测试进程内并行线程可能拿到相同的 `SystemTime` 读数，
    /// 仅靠 pid+时间戳会得到同名 Journal 而互相截断；序列号消除碰撞。
    fn temp_journal_path() -> PathBuf {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "modlattice-journal-{}-{}-{}.jsonl",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        ))
    }

    #[test]
    fn journal_append_and_read() {
        let path = temp_journal_path();
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();

        {
            let mut journal = WorkspaceJournal::open(&path, pid, wid).unwrap();
            journal
                .record_start(
                    JournalOperationType::FileWrite,
                    vec!["src/main.rs".into()],
                    None,
                    Some("hash123".into()),
                )
                .unwrap();
            journal.record_complete("op-1").unwrap();
        }

        let entries = WorkspaceJournal::read_entries(&path).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].execution_status, JournalExecutionStatus::Started);
        assert_eq!(
            entries[1].execution_status,
            JournalExecutionStatus::Completed
        );

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn journal_tolerates_torn_lines() {
        let path = temp_journal_path();
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();

        // 手动写入一条完整行和一条截断行。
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
            let json = serde_json::to_string(&entry).unwrap();
            writeln!(file, "{json}").unwrap();
            // 写入截断行（模拟崩溃）。
            write!(file, "{{\"operation_id\":\"op-2\",\"torn").unwrap();
        }

        let entries = WorkspaceJournal::read_entries(&path).unwrap();
        assert_eq!(entries.len(), 1); // 截断行被跳过。

        let _ = std::fs::remove_file(&path);
    }
}
