//! Workspace 管理（MLT-ARCH-010 §5）。
//!
//! `WorkspaceManager` 负责 Workspace 的注册、解析和初始化。
//! `WorkspaceRuntime` 是所有文件操作的统一入口。

pub mod identity;
pub mod root;
pub mod runtime;

pub use identity::{AccessPolicy, WorkspaceDescriptor, WorkspaceType};
pub use root::{SymlinkStatus, WorkspaceRoot};
pub use runtime::{FileOperationResult, WorkspaceRuntime};

use std::collections::HashMap;

use modlattice_kernel::{ProjectId, WorkspaceId};

/// Workspace 管理服务。
///
/// P0 阶段使用内存存储，后续迁移到 Repository Port。
pub struct WorkspaceManager {
    /// 已注册的 Workspace。
    workspaces: HashMap<WorkspaceId, WorkspaceDescriptor>,
}

impl WorkspaceManager {
    /// 创建新管理服务。
    pub fn new() -> Self {
        Self {
            workspaces: HashMap::new(),
        }
    }

    /// 注册 Workspace。
    pub fn register_workspace(
        &mut self,
        descriptor: WorkspaceDescriptor,
    ) -> Result<WorkspaceDescriptor, crate::error::WorkspaceFailure> {
        let id = descriptor.workspace_id;
        self.workspaces.insert(id, descriptor.clone());
        Ok(descriptor)
    }

    /// 解析 Workspace。
    pub fn resolve_workspace(
        &self,
        workspace_id: WorkspaceId,
    ) -> Result<WorkspaceDescriptor, crate::error::WorkspaceFailure> {
        self.workspaces.get(&workspace_id).cloned().ok_or(
            crate::error::WorkspaceFailure::ArtifactNotFound {
                artifact_id: workspace_id.to_text(),
            },
        )
    }

    /// 按 Project 查找主 Workspace。
    pub fn find_by_project(&self, project_id: ProjectId) -> Option<WorkspaceDescriptor> {
        self.workspaces
            .values()
            .find(|ws| ws.project_id == project_id)
            .cloned()
    }

    /// 列出所有 Workspace。
    pub fn list_workspaces(&self) -> Vec<WorkspaceDescriptor> {
        self.workspaces.values().cloned().collect()
    }

    /// 初始化 Workspace 目录结构。
    ///
    /// 创建标准子目录并返回 Runtime。
    pub fn initialize_workspace(
        &self,
        workspace_id: WorkspaceId,
    ) -> Result<WorkspaceRuntime, crate::error::WorkspaceFailure> {
        let ws = self.resolve_workspace(workspace_id)?;
        let root_path = std::path::Path::new(&ws.root_reference);

        // 创建根目录（如不存在）。
        if !root_path.exists() {
            std::fs::create_dir_all(root_path).map_err(|e| {
                crate::error::WorkspaceFailure::FileOperation {
                    operation: "create_workspace_root",
                    path: root_path.display().to_string(),
                    source: e,
                }
            })?;
        }

        WorkspaceRuntime::new(root_path)
    }
}

impl Default for WorkspaceManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn register_and_resolve_workspace() {
        let mut mgr = WorkspaceManager::new();
        let project_id = ProjectId::generate();
        let ws = WorkspaceDescriptor::new_local(project_id, "/tmp/test-ws".into());
        let id = ws.workspace_id;

        mgr.register_workspace(ws).unwrap();
        let resolved = mgr.resolve_workspace(id).unwrap();
        assert_eq!(resolved.workspace_id, id);
        assert_eq!(resolved.project_id, project_id);
    }

    #[test]
    fn find_by_project_returns_matching_workspace() {
        let mut mgr = WorkspaceManager::new();
        let project_id = ProjectId::generate();
        let ws = WorkspaceDescriptor::new_local(project_id, "/tmp/test-ws".into());
        mgr.register_workspace(ws).unwrap();

        let found = mgr.find_by_project(project_id);
        assert!(found.is_some());
        assert_eq!(found.unwrap().project_id, project_id);

        let other = ProjectId::generate();
        assert!(mgr.find_by_project(other).is_none());
    }

    #[test]
    fn resolve_nonexistent_returns_error() {
        let mgr = WorkspaceManager::new();
        let id = WorkspaceId::generate();
        let err = mgr.resolve_workspace(id).unwrap_err();
        assert!(matches!(
            err,
            crate::error::WorkspaceFailure::ArtifactNotFound { .. }
        ));
    }
}
