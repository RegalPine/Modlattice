//! Workspace Journal 最小实现（MLT-ARCH-010 §12.2 字段表 + §12.3/§12.4 恢复规则）。
//!
//! 结论属性：预研 spike。目标是回答 §12.3 的两条——「任务执行过程能够审计」与
//! 「执行中断后可以识别和恢复」，因此**刻意不实现回滚**（§12.4 明确禁止无条件回滚用户新修改），
//! 只做「识别 + 标记 NEEDS_RECOVERY + 阻断破坏性操作」。
//!
//! 执行状态一律取 [`ExecutionStatus`]（转录 MLT-ARCH-014 §8.1 十一态），不自造枚举。

use poc01_domain_core::error::{DomainError, DomainResult, ErrorCategory};
use poc03_repo_port::ExecutionStatus;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 恢复状态（ARCH-010 §12.3 末条）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RecoveryStatus {
    /// 已终态或对账完成。
    Clean,
    /// 中断且无法自动确认归属，禁止继续破坏性操作。
    NeedsRecovery,
}

impl RecoveryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            RecoveryStatus::Clean => "CLEAN",
            RecoveryStatus::NeedsRecovery => "NEEDS_RECOVERY",
        }
    }
}

/// 一条 Workspace Journal 记录，字段对齐 ARCH-010 §12.2 建议集的最小子集。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub operation_id: String,
    pub operation_type: String,
    pub target_paths: Vec<String>,
    /// 已完成步骤（用于中断后判断哪些步骤已提交）。
    #[serde(default)]
    pub completed_steps: Vec<String>,
    /// `ExecutionStatus::as_str()` 的稳定字符串。
    pub execution_status: String,
    pub recovery_status: RecoveryStatus,
}

impl JournalEntry {
    /// 新建一条 RUNNING 记录（操作开始前写入，崩溃后可被识别为孤儿）。
    pub fn started(
        operation_id: impl Into<String>,
        operation_type: impl Into<String>,
        target_paths: Vec<String>,
    ) -> Self {
        Self {
            operation_id: operation_id.into(),
            operation_type: operation_type.into(),
            target_paths,
            completed_steps: Vec::new(),
            execution_status: ExecutionStatus::Running.as_str().to_string(),
            recovery_status: RecoveryStatus::Clean,
        }
    }

    /// 收尾为终态。
    pub fn finish(&mut self, status: ExecutionStatus, recovery: RecoveryStatus) {
        self.execution_status = status.as_str().to_string();
        self.recovery_status = recovery;
    }

    /// 是否属于「已开始但未落终态」——即崩溃孤儿。
    pub fn is_orphan(&self) -> bool {
        matches!(
            self.execution_status.as_str(),
            "RUNNING" | "CANCEL_REQUESTED" | "ACCEPTED" | "AUTHORIZED"
        )
    }
}

/// JSONL 追加式日志读取结果。`torn_lines` 是关键证据：崩溃可能留下半行，
/// 半行**必须被计数**而非静默丢弃，否则审计链会假装一切正常。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalRead {
    pub entries: Vec<JournalEntry>,
    pub torn_lines: usize,
}

/// 以 JSONL 落在工作区内的 Journal 文件句柄。
#[derive(Debug, Clone)]
pub struct Journal {
    path: PathBuf,
}

fn io_err(op: &str, e: std::io::Error) -> DomainError {
    DomainError::new(
        ErrorCategory::Dependency,
        "WORKSPACE_JOURNAL_IO",
        format!("{op} 失败：{e}"),
    )
}

impl Journal {
    pub fn at(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 追加一条记录并 `flush`。刻意不做 fsync——fsync 策略属阶段 5 的持久化调优，
    /// 但**半行可检测**这一前提由「每次写入以 `\n` 结尾的单条完整 JSON」保证。
    ///
    /// 崩溃可能留下不带换行的半行；若直接追加，新记录会与残片粘成一行而**一并丢掉审计线索**。
    /// 因此追加前先探测文件末尾是否为 `\n`，必要时补一个分隔符（不改动已有字节，保持只追加语义）。
    pub fn append(&self, entry: &JournalEntry) -> DomainResult<()> {
        use std::io::Write;
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| io_err("创建 Journal 目录", e))?;
        }
        let line = serde_json::to_string(entry).map_err(|e| {
            DomainError::new(
                ErrorCategory::Internal,
                "WORKSPACE_JOURNAL_ENCODE",
                e.to_string(),
            )
        })?;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            // 额外申请读权限，仅用于探测末尾字节（写仍固定落在文件尾部）。
            .read(true)
            .open(&self.path)
            .map_err(|e| io_err("打开 Journal", e))?;
        if !Self::ends_with_newline(&mut file)? {
            file.write_all(b"\n")
                .map_err(|e| io_err("修复 Journal 行边界", e))?;
        }
        writeln!(file, "{line}").map_err(|e| io_err("写入 Journal", e))?;
        file.flush().map_err(|e| io_err("刷新 Journal", e))
    }

    /// 空文件视为「无需补分隔符」；非空则回看最后一个字节。
    fn ends_with_newline(file: &mut std::fs::File) -> DomainResult<bool> {
        use std::io::{Read, Seek, SeekFrom};
        let len = file
            .seek(SeekFrom::End(0))
            .map_err(|e| io_err("定位 Journal 末尾", e))?;
        if len == 0 {
            return Ok(true);
        }
        file.seek(SeekFrom::End(-1))
            .map_err(|e| io_err("定位 Journal 末尾", e))?;
        let mut last = [0u8; 1];
        file.read_exact(&mut last)
            .map_err(|e| io_err("读取 Journal 末尾", e))?;
        Ok(last[0] == b'\n')
    }

    /// 读取全部记录。无法解析的行计入 `torn_lines`（不 panic、不静默丢弃）。
    pub fn read(&self) -> DomainResult<JournalRead> {
        let raw = match std::fs::read_to_string(&self.path) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(io_err("读取 Journal", e)),
        };
        let mut entries = Vec::new();
        let mut torn_lines = 0usize;
        for line in raw.lines() {
            if line.trim().is_empty() {
                continue;
            }
            match serde_json::from_str::<JournalEntry>(line) {
                Ok(e) => entries.push(e),
                Err(_) => torn_lines += 1,
            }
        }
        Ok(JournalRead {
            entries,
            torn_lines,
        })
    }
}

/// 恢复判定结论（ARCH-010 §12.3 末条 + §12.4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryDecision {
    pub needs_recovery: bool,
    pub orphan_operations: Vec<String>,
    pub torn_lines: usize,
    /// 阻断标志：为 true 时上层必须拒绝一切破坏性操作（覆盖/删除/同步）。
    pub destructive_ops_forbidden: bool,
}

/// 根据 Journal 判定工作区是否处于「需人工恢复」状态。
///
/// 判定规则（本 spike 固定，正式口径留阶段 5）：
/// 1. **同一操作的多条追加记录以最后一条为准**（否则正常收尾的操作会被误判为孤儿）；
/// 2. 存在孤儿记录（最后状态仍为已开始未终态）→ `NEEDS_RECOVERY`；
/// 3. 存在半行（崩溃写中断）→ 同样进入恢复态，因为审计链不完整不得继续破坏性操作；
/// 4. 本函数**只判定不回滚**——回滚前必须逐文件重新核对摘要（见 `ownership::guard_external_edit`）。
pub fn classify_recovery(read: &JournalRead) -> RecoveryDecision {
    use std::collections::HashMap;
    let mut latest: HashMap<&str, &JournalEntry> = HashMap::new();
    for entry in &read.entries {
        latest.insert(entry.operation_id.as_str(), entry);
    }
    let mut orphan_operations: Vec<String> = latest
        .values()
        .filter(|e| e.is_orphan())
        .map(|e| e.operation_id.clone())
        .collect();
    orphan_operations.sort();
    let needs_recovery = !orphan_operations.is_empty() || read.torn_lines > 0;
    RecoveryDecision {
        needs_recovery,
        torn_lines: read.torn_lines,
        destructive_ops_forbidden: needs_recovery,
        orphan_operations,
    }
}

/// 把恢复判定写回 Journal（追加一条 RECOVERY 记录，保持只追加语义）。
pub fn record_recovery(journal: &Journal, decision: &RecoveryDecision) -> DomainResult<()> {
    let mut entry = JournalEntry::started(
        "recovery-scan",
        "workspace.recovery.classify",
        decision.orphan_operations.clone(),
    );
    entry.finish(
        if decision.needs_recovery {
            ExecutionStatus::NeedsRecovery
        } else {
            ExecutionStatus::Succeeded
        },
        if decision.needs_recovery {
            RecoveryStatus::NeedsRecovery
        } else {
            RecoveryStatus::Clean
        },
    );
    journal.append(&entry)
}
