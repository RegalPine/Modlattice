//! 冲突检测器（MLT-08-04 §12、ARCH-009 §8.5）。
//!
//! 检测路径冲突、内容冲突和所有权冲突。

use std::collections::{HashMap, HashSet};
use std::path::Path;

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::GenerationFailure;
use crate::io::RootedFs;

/// 冲突类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConflictType {
    /// 路径冲突（两个产物写入同一路径）。
    PathCollision(String),
    /// 内容冲突（用户修改了生成器拥有的文件）。
    ContentModified(String),
    /// 所有权冲突（生成器试图修改用户拥有的文件）。
    OwnershipViolation(String),
}

/// 冲突检测结果。
#[derive(Debug)]
pub struct ConflictReport {
    /// 是否存在冲突。
    pub has_conflicts: bool,
    /// 冲突列表。
    pub conflicts: Vec<ConflictType>,
}

/// 冲突检测器。
pub struct ConflictDetector;

impl ConflictDetector {
    /// 检测路径冲突（多个产物写入同一路径）。
    pub fn detect_path_collisions(paths: &[String]) -> Vec<ConflictType> {
        let mut seen: HashMap<&str, usize> = HashMap::new();
        let mut conflicts = Vec::new();

        for path in paths {
            let count = seen.entry(path.as_str()).or_insert(0);
            *count += 1;
            if *count == 2 {
                conflicts.push(ConflictType::PathCollision(path.clone()));
            }
        }

        conflicts
    }

    /// 检测所有权冲突。
    pub fn detect_ownership_violations(
        target_paths: &[String],
        user_owned_paths: &HashSet<String>,
    ) -> Vec<ConflictType> {
        target_paths
            .iter()
            .filter(|p| user_owned_paths.contains(p.as_str()))
            .map(|p| ConflictType::OwnershipViolation(p.clone()))
            .collect()
    }

    /// 综合冲突检测。
    pub fn detect(
        target_paths: &[String],
        user_owned_paths: &HashSet<String>,
        modified_paths: &[&Path],
    ) -> ConflictReport {
        let mut conflicts = Vec::new();

        // 路径冲突
        conflicts.extend(Self::detect_path_collisions(target_paths));

        // 所有权冲突
        conflicts.extend(Self::detect_ownership_violations(
            target_paths,
            user_owned_paths,
        ));

        // 内容冲突
        for path in modified_paths {
            conflicts.push(ConflictType::ContentModified(path.display().to_string()));
        }

        ConflictReport {
            has_conflicts: !conflicts.is_empty(),
            conflicts,
        }
    }
}

/// Generation Journal 条目（MLT-08-04 §12.4）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    /// 操作 ID。
    pub operation_id: String,
    /// 文件路径。
    pub path: String,
    /// 内容哈希。
    pub content_hash: String,
    /// 操作结果。
    pub result: JournalResult,
}

/// Journal 操作结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JournalResult {
    /// 创建。
    Created,
    /// 更新。
    Updated,
    /// 跳过。
    Skipped,
    /// 失败。
    Failed,
}

/// Generation Journal（B06 第 10 条）。
///
/// 内存 `entries` 只是**待写缓冲**：真正的持久化事实是追加式 JSONL 主记录
/// （[`GenerationJournal::flush_to`]），DB 侧的 `generation_records` 索引由上层
/// 经 `GenerationRepository` 写入并指向同一 JSONL。本结构**不声称** Vec 本身
/// 就是权威存储——权威是落到磁盘的 journal 文件。
#[derive(Debug, Default)]
pub struct GenerationJournal {
    entries: Vec<JournalEntry>,
    flushed: usize,
}

impl GenerationJournal {
    /// 创建空 journal。
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加条目。
    pub fn record(&mut self, entry: JournalEntry) {
        self.entries.push(entry);
    }

    /// 条目数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 迭代条目。
    pub fn entries(&self) -> &[JournalEntry] {
        &self.entries
    }

    /// 把尚未落盘的条目渲染为 JSONL 字节（每行一个 JSON 对象，行尾 `\n`）。
    ///
    /// 仅序列化 `[flushed..]` 之后的条目：journal 是追加式序列，重复 flush 不得
    /// 把已写过的行再写一遍。
    pub fn pending_jsonl(&self) -> DomainResult<Vec<u8>> {
        let mut out = Vec::new();
        for entry in &self.entries[self.flushed..] {
            let line = serde_json::to_string(entry).map_err(|error| {
                GenerationFailure::InvariantViolation.error(
                    "GenerationJournal",
                    format!("journal 条目序列化失败：{error}"),
                )
            })?;
            out.extend_from_slice(line.as_bytes());
            out.push(b'\n');
        }
        Ok(out)
    }

    /// 追加写入持久化 JSONL 主记录（B06 第 10 条：不能仅保存在内存 Vec）。
    ///
    /// 目标为根内相对路径；返回本次落盘的条目数。写入经 [`RootedFs`] 根约束，
    /// 越界目标在 IO 前即被拒绝。
    pub fn flush_to(&mut self, fs: &RootedFs, relative: &Path) -> DomainResult<usize> {
        let bytes = self.pending_jsonl()?;
        if bytes.is_empty() {
            return Ok(0);
        }
        if let Some(parent) = relative.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs.create_dir_all(parent).map_err(|error| {
                GenerationFailure::WriteConflict.error(
                    "GenerationJournal",
                    format!("journal 目录创建失败：{error}"),
                )
            })?;
        }
        fs.append(relative, &bytes).map_err(|error| {
            GenerationFailure::WriteConflict
                .error("GenerationJournal", format!("journal 追加失败：{error}"))
        })?;
        let written = self.entries.len() - self.flushed;
        self.flushed = self.entries.len();
        Ok(written)
    }

    /// 是否全部条目已落盘。
    pub fn all_flushed(&self) -> bool {
        self.flushed >= self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn detect_path_collisions() {
        let paths = vec!["a.rs".into(), "b.rs".into(), "a.rs".into()];
        let conflicts = ConflictDetector::detect_path_collisions(&paths);
        assert_eq!(conflicts.len(), 1);
        assert!(matches!(&conflicts[0], ConflictType::PathCollision(p) if p == "a.rs"));
    }

    #[test]
    fn no_path_collisions() {
        let paths = vec!["a.rs".into(), "b.rs".into()];
        let conflicts = ConflictDetector::detect_path_collisions(&paths);
        assert!(conflicts.is_empty());
    }

    #[test]
    fn detect_ownership_violations() {
        let targets = vec!["src/main.rs".into(), "config/user.toml".into()];
        let mut user_owned = HashSet::new();
        user_owned.insert("config/user.toml".to_string());
        let violations = ConflictDetector::detect_ownership_violations(&targets, &user_owned);
        assert_eq!(violations.len(), 1);
    }

    #[test]
    fn journal_record_and_query() {
        let mut journal = GenerationJournal::new();
        assert!(journal.is_empty());

        journal.record(JournalEntry {
            operation_id: "op-1".into(),
            path: "src/main.rs".into(),
            content_hash: "abc123".into(),
            result: JournalResult::Created,
        });
        assert_eq!(journal.len(), 1);
        assert_eq!(journal.entries()[0].result, JournalResult::Created);
    }

    #[test]
    fn journal_flushes_persistent_jsonl_and_is_append_only() {
        // B06 第 10 条：journal 必须落到持久化 JSONL，不能只在内存 Vec。
        let dir = tempfile::tempdir().unwrap();
        let fs = RootedFs::open(dir.path()).unwrap();
        let rel = Path::new(".modlattice/generation.jsonl");

        let mut journal = GenerationJournal::new();
        journal.record(JournalEntry {
            operation_id: "op-1".into(),
            path: "src/main.rs".into(),
            content_hash: "aaa".into(),
            result: JournalResult::Created,
        });
        assert_eq!(journal.flush_to(&fs, rel).unwrap(), 1);
        assert!(journal.all_flushed());

        // 追加第二批：只写新行，旧行不重复。
        journal.record(JournalEntry {
            operation_id: "op-1".into(),
            path: "src/lib.rs".into(),
            content_hash: "bbb".into(),
            result: JournalResult::Updated,
        });
        assert_eq!(journal.flush_to(&fs, rel).unwrap(), 1);
        // 无新条目再 flush：零写入。
        assert_eq!(journal.flush_to(&fs, rel).unwrap(), 0);

        let raw = std::fs::read(dir.path().join(rel)).unwrap();
        let text = String::from_utf8(raw).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
        assert_eq!(lines.len(), 2, "追加式 journal 必须有两行事实");
        let back: JournalEntry = serde_json::from_str(lines[1]).unwrap();
        assert_eq!(back.path, "src/lib.rs");
        assert_eq!(back.result, JournalResult::Updated);
    }

    #[test]
    fn conflict_report_aggregation() {
        let targets = vec!["a.rs".into(), "a.rs".into()];
        let user_owned = HashSet::new();
        let report = ConflictDetector::detect(&targets, &user_owned, &[]);
        assert!(report.has_conflicts);
        assert_eq!(report.conflicts.len(), 1);
    }
}
