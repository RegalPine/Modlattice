//! 文件级差异分析（MLT-ARCH-010 §7.3、§8）。
//!
//! 基于内容哈希比较，mtime 仅作辅助信息。

use serde::{Deserialize, Serialize};

use super::manager::{SnapshotFile, WorkspaceSnapshot};

/// 变化类型（ARCH-010 §7.3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChangeType {
    /// 新增文件。
    Added,
    /// 修改文件。
    Modified,
    /// 删除文件。
    Deleted,
    /// 重命名候选。
    RenameCandidate,
    /// 类型变化。
    TypeChanged,
}

/// 文件差异条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffEntry {
    /// 相对路径。
    pub relative_path: String,
    /// 变化类型。
    pub change_type: ChangeType,
    /// 旧哈希（如有）。
    pub previous_hash: Option<String>,
    /// 新哈希（如有）。
    pub current_hash: Option<String>,
}

/// 差异分析结果。
#[derive(Debug, Clone, Default)]
pub struct DiffResult {
    /// 差异条目列表。
    pub entries: Vec<DiffEntry>,
    /// 新增数量。
    pub added_count: usize,
    /// 修改数量。
    pub modified_count: usize,
    /// 删除数量。
    pub deleted_count: usize,
}

impl DiffResult {
    /// 是否有差异。
    pub fn has_changes(&self) -> bool {
        !self.entries.is_empty()
    }

    /// 总变化数。
    pub fn total_changes(&self) -> usize {
        self.added_count + self.modified_count + self.deleted_count
    }
}

/// 差异分析器。
pub struct DiffAnalyzer;

impl DiffAnalyzer {
    /// 比较两个快照，产出差异列表。
    ///
    /// `old` 为较早快照，`current` 为当前状态。
    pub fn diff(old: &WorkspaceSnapshot, current: &WorkspaceSnapshot) -> DiffResult {
        let mut result = DiffResult::default();

        // 构建旧快照的路径索引。
        let old_map: std::collections::HashMap<&str, &SnapshotFile> = old
            .file_manifest
            .iter()
            .map(|f| (f.relative_path.as_str(), f))
            .collect();

        // 构建当前快照的路径索引。
        let current_map: std::collections::HashMap<&str, &SnapshotFile> = current
            .file_manifest
            .iter()
            .map(|f| (f.relative_path.as_str(), f))
            .collect();

        // 检查当前快照中的文件。
        for (path, current_file) in &current_map {
            if let Some(old_file) = old_map.get(path) {
                // 文件存在于两侧：检查是否修改。
                if old_file.content_hash != current_file.content_hash {
                    result.entries.push(DiffEntry {
                        relative_path: path.to_string(),
                        change_type: ChangeType::Modified,
                        previous_hash: Some(old_file.content_hash.clone()),
                        current_hash: Some(current_file.content_hash.clone()),
                    });
                    result.modified_count += 1;
                }
            } else {
                // 文件只存在于当前：新增。
                result.entries.push(DiffEntry {
                    relative_path: path.to_string(),
                    change_type: ChangeType::Added,
                    previous_hash: None,
                    current_hash: Some(current_file.content_hash.clone()),
                });
                result.added_count += 1;
            }
        }

        // 检查旧快照中被删除的文件。
        for (path, old_file) in &old_map {
            if !current_map.contains_key(path) {
                result.entries.push(DiffEntry {
                    relative_path: path.to_string(),
                    change_type: ChangeType::Deleted,
                    previous_hash: Some(old_file.content_hash.clone()),
                    current_hash: None,
                });
                result.deleted_count += 1;
            }
        }

        // 按路径排序确保确定性。
        result
            .entries
            .sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

        result
    }

    /// 比较快照与扫描结果。
    pub fn diff_with_scan(
        old: &WorkspaceSnapshot,
        scanned: &[crate::scanner::ScannedFile],
    ) -> DiffResult {
        let mut result = DiffResult::default();

        let old_map: std::collections::HashMap<&str, &SnapshotFile> = old
            .file_manifest
            .iter()
            .map(|f| (f.relative_path.as_str(), f))
            .collect();

        let scan_map: std::collections::HashMap<&str, &crate::scanner::ScannedFile> = scanned
            .iter()
            .map(|f| (f.relative_path.to_str().unwrap_or(""), f))
            .collect();

        for (path, scan_file) in &scan_map {
            if let Some(old_file) = old_map.get(path) {
                if old_file.content_hash != scan_file.content_hash {
                    result.entries.push(DiffEntry {
                        relative_path: path.to_string(),
                        change_type: ChangeType::Modified,
                        previous_hash: Some(old_file.content_hash.clone()),
                        current_hash: Some(scan_file.content_hash.clone()),
                    });
                    result.modified_count += 1;
                }
            } else {
                result.entries.push(DiffEntry {
                    relative_path: path.to_string(),
                    change_type: ChangeType::Added,
                    previous_hash: None,
                    current_hash: Some(scan_file.content_hash.clone()),
                });
                result.added_count += 1;
            }
        }

        for (path, old_file) in &old_map {
            if !scan_map.contains_key(path) {
                result.entries.push(DiffEntry {
                    relative_path: path.to_string(),
                    change_type: ChangeType::Deleted,
                    previous_hash: Some(old_file.content_hash.clone()),
                    current_hash: None,
                });
                result.deleted_count += 1;
            }
        }

        result
            .entries
            .sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        result
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::snapshot::manager::SnapshotType;
    use modlattice_kernel::{ProjectId, WorkspaceId};
    use std::path::PathBuf;

    fn make_snapshot(files: Vec<(&str, &str)>) -> WorkspaceSnapshot {
        let scanned = files
            .into_iter()
            .map(|(path, hash)| crate::scanner::ScannedFile {
                relative_path: PathBuf::from(path),
                size: 10,
                content_hash: hash.into(),
                is_binary: false,
                modified_at: None,
            })
            .collect::<Vec<_>>();
        WorkspaceSnapshot::from_scan(
            ProjectId::generate(),
            WorkspaceId::generate(),
            SnapshotType::Manual,
            &scanned,
        )
    }

    #[test]
    fn detect_added_files() {
        let old = make_snapshot(vec![("a.txt", "hash_a")]);
        let current = make_snapshot(vec![("a.txt", "hash_a"), ("b.txt", "hash_b")]);

        let diff = DiffAnalyzer::diff(&old, &current);
        assert_eq!(diff.added_count, 1);
        assert_eq!(diff.entries[0].change_type, ChangeType::Added);
        assert_eq!(diff.entries[0].relative_path, "b.txt");
    }

    #[test]
    fn detect_modified_files() {
        let old = make_snapshot(vec![("a.txt", "hash_old")]);
        let current = make_snapshot(vec![("a.txt", "hash_new")]);

        let diff = DiffAnalyzer::diff(&old, &current);
        assert_eq!(diff.modified_count, 1);
        assert_eq!(diff.entries[0].change_type, ChangeType::Modified);
    }

    #[test]
    fn detect_deleted_files() {
        let old = make_snapshot(vec![("a.txt", "hash_a"), ("b.txt", "hash_b")]);
        let current = make_snapshot(vec![("a.txt", "hash_a")]);

        let diff = DiffAnalyzer::diff(&old, &current);
        assert_eq!(diff.deleted_count, 1);
        assert_eq!(diff.entries[0].change_type, ChangeType::Deleted);
    }

    #[test]
    fn no_changes_when_identical() {
        let old = make_snapshot(vec![("a.txt", "hash_a")]);
        let current = make_snapshot(vec![("a.txt", "hash_a")]);

        let diff = DiffAnalyzer::diff(&old, &current);
        assert!(!diff.has_changes());
    }
}
