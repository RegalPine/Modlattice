//! Workspace 快照管理（MLT-ARCH-010 §7.1~§7.2）。

use std::collections::HashMap;

use modlattice_kernel::{ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

use crate::artifact::WorkspaceFileOwnership;
use crate::scanner::ScannedFile;

/// 快照类型（ARCH-010 §7.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SnapshotType {
    /// 初始工作区快照。
    Initial,
    /// 生成前快照。
    PreGeneration,
    /// 生成后快照。
    PostGeneration,
    /// 同步前快照。
    PreSync,
    /// 人工创建快照。
    Manual,
    /// 工程验证输入快照。
    Verification,
}

/// Workspace 快照（ARCH-010 §7.1）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceSnapshot {
    /// 快照身份。
    pub snapshot_id: String,
    /// 所属 Project。
    pub project_id: ProjectId,
    /// 所属 Workspace。
    pub workspace_id: WorkspaceId,
    /// 快照类型。
    pub snapshot_type: SnapshotType,
    /// 文件清单。
    pub file_manifest: Vec<SnapshotFile>,
    /// Workspace 整体哈希（所有文件哈希的排序拼接再哈希）。
    pub workspace_hash: String,
    /// 关联的生成 ID。
    pub generation_id: Option<String>,
    /// 创建时间。
    pub created_at: Timestamp,
}

/// 快照中的文件条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotFile {
    /// 相对路径。
    pub relative_path: String,
    /// 文件大小。
    pub size: u64,
    /// 内容哈希。
    pub content_hash: String,
    /// 归属类型。
    pub ownership: WorkspaceFileOwnership,
    /// 最后修改时间（辅助信息）。
    pub modified_at: Option<i64>,
}

impl WorkspaceSnapshot {
    /// 从扫描结果创建快照。
    pub fn from_scan(
        project_id: ProjectId,
        workspace_id: WorkspaceId,
        snapshot_type: SnapshotType,
        files: &[ScannedFile],
    ) -> Self {
        let snapshot_id = format!("snap-{}", modlattice_kernel::EntityId::now_v7());

        let mut snapshot_files: Vec<SnapshotFile> = files
            .iter()
            .map(|f| SnapshotFile {
                relative_path: f.relative_path.display().to_string(),
                size: f.size,
                content_hash: f.content_hash.clone(),
                ownership: WorkspaceFileOwnership::External, // 扫描时未知，后续由 Registry 补充
                modified_at: f.modified_at,
            })
            .collect();

        // 按路径排序确保确定性。
        snapshot_files.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

        // 计算 workspace 整体哈希。
        let combined: String = snapshot_files
            .iter()
            .map(|f| format!("{}:{}", f.relative_path, f.content_hash))
            .collect::<Vec<_>>()
            .join("\n");
        let workspace_hash = crate::scanner::ContentHasher::hash_bytes(combined.as_bytes());

        Self {
            snapshot_id,
            project_id,
            workspace_id,
            snapshot_type,
            file_manifest: snapshot_files,
            workspace_hash,
            generation_id: None,
            created_at: Timestamp::now_utc(),
        }
    }

    /// 按路径查找文件。
    pub fn find_file(&self, relative_path: &str) -> Option<&SnapshotFile> {
        self.file_manifest
            .iter()
            .find(|f| f.relative_path == relative_path)
    }

    /// 文件数量。
    pub fn file_count(&self) -> usize {
        self.file_manifest.len()
    }
}

/// 快照管理器。
pub struct SnapshotManager {
    /// 按 snapshot_id 索引。
    snapshots: HashMap<String, WorkspaceSnapshot>,
}

impl SnapshotManager {
    /// 创建空管理器。
    pub fn new() -> Self {
        Self {
            snapshots: HashMap::new(),
        }
    }

    /// 保存快照。
    pub fn save(&mut self, snapshot: WorkspaceSnapshot) -> String {
        let id = snapshot.snapshot_id.clone();
        self.snapshots.insert(id.clone(), snapshot);
        id
    }

    /// 获取快照。
    pub fn get(&self, snapshot_id: &str) -> Option<&WorkspaceSnapshot> {
        self.snapshots.get(snapshot_id)
    }

    /// 列出某 Workspace 的所有快照。
    pub fn list_by_workspace(&self, workspace_id: &WorkspaceId) -> Vec<&WorkspaceSnapshot> {
        self.snapshots
            .values()
            .filter(|s| s.workspace_id == *workspace_id)
            .collect()
    }

    /// 获取最新快照。
    pub fn latest_for_workspace(&self, workspace_id: &WorkspaceId) -> Option<&WorkspaceSnapshot> {
        self.list_by_workspace(workspace_id)
            .into_iter()
            .max_by_key(|s| s.created_at)
    }

    /// 快照数量。
    pub fn len(&self) -> usize {
        self.snapshots.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.snapshots.is_empty()
    }
}

impl Default for SnapshotManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::path::PathBuf;

    #[test]
    fn create_snapshot_from_scan() {
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();
        let files = vec![
            ScannedFile {
                relative_path: PathBuf::from("src/main.rs"),
                size: 100,
                content_hash: "abc123".into(),
                is_binary: false,
                modified_at: None,
            },
            ScannedFile {
                relative_path: PathBuf::from("README.md"),
                size: 50,
                content_hash: "def456".into(),
                is_binary: false,
                modified_at: None,
            },
        ];

        let snapshot = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::Initial, &files);
        assert_eq!(snapshot.file_count(), 2);
        assert!(snapshot.find_file("src/main.rs").is_some());
        assert!(!snapshot.workspace_hash.is_empty());
    }

    #[test]
    fn snapshot_manager_save_and_get() {
        let mut mgr = SnapshotManager::new();
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();
        let snapshot = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::PostGeneration, &[]);
        let id = mgr.save(snapshot);

        assert!(mgr.get(&id).is_some());
        assert_eq!(mgr.len(), 1);
    }

    #[test]
    fn workspace_hash_is_deterministic() {
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();
        let files = vec![ScannedFile {
            relative_path: PathBuf::from("a.txt"),
            size: 10,
            content_hash: "hash1".into(),
            is_binary: false,
            modified_at: None,
        }];

        // 两次相同输入应产生相同 workspace_hash。
        let s1 = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::Manual, &files);
        let s2 = WorkspaceSnapshot::from_scan(pid, wid, SnapshotType::Manual, &files);
        assert_eq!(s1.workspace_hash, s2.workspace_hash);
    }
}
