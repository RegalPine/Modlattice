//! 冲突检测器（MLT-08-04 §12、ARCH-009 §8.5）。
//!
//! 检测路径冲突、内容冲突和所有权冲突。

use std::collections::{HashMap, HashSet};
use std::path::Path;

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
#[derive(Debug, Clone)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Generation Journal。
#[derive(Debug, Default)]
pub struct GenerationJournal {
    entries: Vec<JournalEntry>,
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
    fn conflict_report_aggregation() {
        let targets = vec!["a.rs".into(), "a.rs".into()];
        let user_owned = HashSet::new();
        let report = ConflictDetector::detect(&targets, &user_owned, &[]);
        assert!(report.has_conflicts);
        assert_eq!(report.conflicts.len(), 1);
    }
}
