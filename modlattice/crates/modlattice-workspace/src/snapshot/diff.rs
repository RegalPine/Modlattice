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
///
/// `relative_path` 是**明确路径字段**：调用方不得再从 `change_id` 一类的字符串后缀反推
/// 路径（B07 §1）。重命名场景额外携带 `renamed_from` 记录来源路径。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffEntry {
    /// 相对路径（重命名时为**新**路径）。
    pub relative_path: String,
    /// 变化类型。
    pub change_type: ChangeType,
    /// 旧哈希（如有）。
    pub previous_hash: Option<String>,
    /// 新哈希（如有）。
    pub current_hash: Option<String>,
    /// 重命名来源路径：仅当 `change_type == RenameCandidate` 时为 `Some`（B07 §1）。
    pub renamed_from: Option<String>,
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
    /// 重命名候选数量（B07 §1）。
    pub renamed_count: usize,
}

impl DiffResult {
    /// 是否有差异。
    pub fn has_changes(&self) -> bool {
        !self.entries.is_empty()
    }

    /// 总变化数（重命名单独计数，不计入增/删/改）。
    pub fn total_changes(&self) -> usize {
        self.added_count + self.modified_count + self.deleted_count + self.renamed_count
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
                        renamed_from: None,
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
                    renamed_from: None,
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
                    renamed_from: None,
                });
                result.deleted_count += 1;
            }
        }

        // 重命名检测：将内容相同的一对删除+新增折叠为重命名候选（B07 §1）。
        Self::fold_renames(&mut result);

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
                        renamed_from: None,
                    });
                    result.modified_count += 1;
                }
            } else {
                result.entries.push(DiffEntry {
                    relative_path: path.to_string(),
                    change_type: ChangeType::Added,
                    previous_hash: None,
                    current_hash: Some(scan_file.content_hash.clone()),
                    renamed_from: None,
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
                    renamed_from: None,
                });
                result.deleted_count += 1;
            }
        }

        // 重命名检测（与 diff 口径一致）。
        Self::fold_renames(&mut result);

        result
            .entries
            .sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        result
    }

    /// 将内容哈希相同且能唯一配对的一对“删除 + 新增”折叠为重命名候选（B07 §1）。
    ///
    /// 只在可靠识别时报告重命名：同一内容哈希的删除来路必须只有一个（否则歧义）。
    /// 无法唯一匹配时保留为删除＋新增，不猜测用户意图。
    fn fold_renames(result: &mut DiffResult) {
        // 收集删除来路按 hash 分组。
        let mut deleted_by_hash: std::collections::HashMap<&str, Vec<usize>> =
            std::collections::HashMap::new();
        for (idx, entry) in result.entries.iter().enumerate() {
            if entry.change_type == ChangeType::Deleted
                && let Some(hash) = &entry.previous_hash
            {
                deleted_by_hash.entry(hash.as_str()).or_default().push(idx);
            }
        }

        // 逐个新增尝试匹配唯一同哈希的删除。
        let added_indices: Vec<usize> = result
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.change_type == ChangeType::Added)
            .map(|(i, _)| i)
            .collect();

        let mut consumed_deleted: std::collections::HashSet<usize> =
            std::collections::HashSet::new();
        let mut consumed_added: std::collections::HashSet<usize> = std::collections::HashSet::new();
        let mut renamed: Vec<DiffEntry> = Vec::new();

        for &add_idx in &added_indices {
            let new_hash = result.entries[add_idx]
                .current_hash
                .clone()
                .unwrap_or_default();
            let Some(matches) = deleted_by_hash.get(new_hash.as_str()) else {
                continue;
            };
            // 仅当该哈希只有一个未被消费的删除来路时才认定重命名（否则歧义）。
            let free: Vec<usize> = matches
                .iter()
                .copied()
                .filter(|i| !consumed_deleted.contains(i))
                .collect();
            if free.len() != 1 {
                continue;
            }
            let del_idx = free[0];
            let old_path = result.entries[del_idx].relative_path.clone();
            let new_path = result.entries[add_idx].relative_path.clone();
            consumed_deleted.insert(del_idx);
            consumed_added.insert(add_idx);
            renamed.push(DiffEntry {
                relative_path: new_path,
                change_type: ChangeType::RenameCandidate,
                previous_hash: Some(new_hash.clone()),
                current_hash: Some(new_hash),
                renamed_from: Some(old_path),
            });
        }

        if renamed.is_empty() {
            return;
        }

        // 按索引重建：剔除已折叠的 Added / Deleted，追加 RenameCandidate。
        let mut rebuilt: Vec<DiffEntry> = Vec::with_capacity(result.entries.len());
        for (idx, entry) in result.entries.drain(..).enumerate() {
            let drop = match entry.change_type {
                ChangeType::Added => consumed_added.contains(&idx),
                ChangeType::Deleted => consumed_deleted.contains(&idx),
                _ => false,
            };
            if !drop {
                rebuilt.push(entry);
            }
        }
        rebuilt.extend(renamed.clone());
        result.entries = rebuilt;
        result.renamed_count = renamed.len();
        result.added_count = result.added_count.saturating_sub(renamed.len());
        result.deleted_count = result.deleted_count.saturating_sub(renamed.len());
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
