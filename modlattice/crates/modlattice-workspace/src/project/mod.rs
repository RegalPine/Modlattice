//! Project 生命周期管理（MLT-ARCH-010 §4、MLT-09-01/02）。
//!
//! `ProjectService` 提供 Project 创建、初始化、激活、归档、删除五个用例。
//! 初始化失败时 Project 不标记为 ACTIVE（ARCH-010 §5.4 硬约束）。

pub mod baseline;
pub mod lifecycle;
pub mod metadata;

pub use baseline::{BaselineFreezeFailure, FreezeRequest, FrozenArtifact, ProjectBaseline};
pub use lifecycle::{ProjectLifecycleStatus, TransitionError};
pub use metadata::ProjectMetadata;

use modlattice_kernel::ProjectId;

/// Project 领域服务。
///
/// 管理 Project 生命周期转换，确保每次转换合法且可追踪。
pub struct ProjectService {
    /// 内存中的 Project 存储（P0 阶段，后续迁移到 Repository Port）。
    projects: std::collections::HashMap<ProjectId, ProjectMetadata>,
}

impl ProjectService {
    /// 创建新服务实例。
    pub fn new() -> Self {
        Self {
            projects: std::collections::HashMap::new(),
        }
    }

    /// 创建 Project（P5-1.3 用例 1）。
    ///
    /// 返回创建的 Project 元数据，状态为 CREATED。
    pub fn create_project(
        &mut self,
        name: String,
        description: String,
    ) -> Result<ProjectMetadata, crate::error::WorkspaceFailure> {
        let project_id = ProjectId::generate();
        let metadata = ProjectMetadata::new(project_id, name, description);
        self.projects.insert(project_id, metadata.clone());
        Ok(metadata)
    }

    /// 启动初始化（P5-1.3 用例 2）。
    ///
    /// 状态转换：CREATED → INITIALIZING。
    pub fn begin_initialization(
        &mut self,
        project_id: ProjectId,
    ) -> Result<ProjectMetadata, crate::error::WorkspaceFailure> {
        self.transition_project(project_id, ProjectLifecycleStatus::Initializing)
    }

    /// 激活 Project（P5-1.3 用例 3）。
    ///
    /// 状态转换：INITIALIZING → ACTIVE。
    /// 初始化失败时不得调用此方法（ARCH-010 §5.4）。
    pub fn activate_project(
        &mut self,
        project_id: ProjectId,
    ) -> Result<ProjectMetadata, crate::error::WorkspaceFailure> {
        self.transition_project(project_id, ProjectLifecycleStatus::Active)
    }

    /// 初始化失败时标记为 DELETED（P5-1.3 用例 2 失败路径）。
    pub fn fail_initialization(
        &mut self,
        project_id: ProjectId,
    ) -> Result<ProjectMetadata, crate::error::WorkspaceFailure> {
        self.transition_project(project_id, ProjectLifecycleStatus::Deleted)
    }

    /// 归档 Project（P5-1.3 用例 4）。
    pub fn archive_project(
        &mut self,
        project_id: ProjectId,
    ) -> Result<ProjectMetadata, crate::error::WorkspaceFailure> {
        self.transition_project(project_id, ProjectLifecycleStatus::Archived)
    }

    /// 删除 Project（P5-1.3 用例 5）。
    pub fn delete_project(
        &mut self,
        project_id: ProjectId,
    ) -> Result<ProjectMetadata, crate::error::WorkspaceFailure> {
        let current = self.get_project(project_id)?;
        let new_status = current
            .lifecycle_status
            .transition_to(ProjectLifecycleStatus::Deleted)
            .map_err(
                |e| crate::error::WorkspaceFailure::InvalidLifecycleTransition {
                    from: e.from,
                    to: e.to,
                },
            )?;
        let updated = current.with_status(new_status);
        self.projects.insert(project_id, updated.clone());
        Ok(updated)
    }

    /// 查询 Project。
    pub fn get_project(
        &self,
        project_id: ProjectId,
    ) -> Result<ProjectMetadata, crate::error::WorkspaceFailure> {
        self.projects.get(&project_id).cloned().ok_or(
            crate::error::WorkspaceFailure::ArtifactNotFound {
                artifact_id: project_id.to_text(),
            },
        )
    }

    /// 列出所有 Project。
    pub fn list_projects(&self) -> Vec<ProjectMetadata> {
        self.projects.values().cloned().collect()
    }

    /// 内部状态转换辅助。
    fn transition_project(
        &mut self,
        project_id: ProjectId,
        target: ProjectLifecycleStatus,
    ) -> Result<ProjectMetadata, crate::error::WorkspaceFailure> {
        let current = self.get_project(project_id)?;
        let new_status = current
            .lifecycle_status
            .transition_to(target)
            .map_err(
                |e| crate::error::WorkspaceFailure::InvalidLifecycleTransition {
                    from: e.from,
                    to: e.to,
                },
            )?;
        let updated = current.with_status(new_status);
        self.projects.insert(project_id, updated.clone());
        Ok(updated)
    }
}

impl Default for ProjectService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn create_project_returns_created_status() {
        let mut svc = ProjectService::new();
        let meta = svc.create_project("test".into(), "desc".into()).unwrap();
        assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Created);
    }

    #[test]
    fn full_lifecycle_happy_path() {
        let mut svc = ProjectService::new();
        let meta = svc.create_project("test".into(), "desc".into()).unwrap();
        let id = meta.project_id;

        let meta = svc.begin_initialization(id).unwrap();
        assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Initializing);

        let meta = svc.activate_project(id).unwrap();
        assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Active);

        let meta = svc.archive_project(id).unwrap();
        assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Archived);

        let meta = svc.delete_project(id).unwrap();
        assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Deleted);
    }

    #[test]
    fn initialization_failure_marks_deleted() {
        let mut svc = ProjectService::new();
        let meta = svc.create_project("test".into(), "desc".into()).unwrap();
        let id = meta.project_id;

        svc.begin_initialization(id).unwrap();
        let meta = svc.fail_initialization(id).unwrap();
        assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Deleted);
    }

    #[test]
    fn cannot_skip_initialization() {
        let mut svc = ProjectService::new();
        let meta = svc.create_project("test".into(), "desc".into()).unwrap();
        let id = meta.project_id;

        let err = svc.activate_project(id).unwrap_err();
        assert!(matches!(
            err,
            crate::error::WorkspaceFailure::InvalidLifecycleTransition { .. }
        ));
    }

    #[test]
    fn cannot_operate_on_deleted_project() {
        let mut svc = ProjectService::new();
        let meta = svc.create_project("test".into(), "desc".into()).unwrap();
        let id = meta.project_id;

        svc.begin_initialization(id).unwrap();
        svc.fail_initialization(id).unwrap();

        let err = svc.activate_project(id).unwrap_err();
        assert!(matches!(
            err,
            crate::error::WorkspaceFailure::InvalidLifecycleTransition { .. }
        ));
    }

    #[test]
    fn list_projects_returns_all() {
        let mut svc = ProjectService::new();
        svc.create_project("a".into(), "".into()).unwrap();
        svc.create_project("b".into(), "".into()).unwrap();
        assert_eq!(svc.list_projects().len(), 2);
    }
}
