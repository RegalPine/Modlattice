//! Project 元数据结构（MLT-ARCH-010 §4.2）。

use modlattice_kernel::{BaselineId, ModelId, ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

use super::lifecycle::ProjectLifecycleStatus;

/// Project 元数据（ARCH-010 §4.2，11 字段）。
///
/// Project 具有独立身份，不依赖工程目录路径。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    /// 工程项目身份（全局唯一，稳定）。
    pub project_id: ProjectId,
    /// 工程名称。
    pub name: String,
    /// 工程描述。
    pub description: String,
    /// 生命周期状态。
    pub lifecycle_status: ProjectLifecycleStatus,
    /// 主模型身份（构成工程生成的正式输入）。
    pub primary_model_id: Option<ModelId>,
    /// 当前活跃基线。
    pub active_baseline_id: Option<BaselineId>,
    /// Prototype 引用。
    pub prototype_ref: Option<String>,
    /// Mapping 引用。
    pub mapping_ref: Option<String>,
    /// 关联 Workspace。
    pub workspace_id: Option<WorkspaceId>,
    /// 创建时间。
    pub created_at: Timestamp,
    /// 最后更新时间。
    pub updated_at: Timestamp,
}

impl ProjectMetadata {
    /// 创建新 Project（状态为 CREATED）。
    pub fn new(project_id: ProjectId, name: String, description: String) -> Self {
        let now = Timestamp::now_utc();
        Self {
            project_id,
            name,
            description,
            lifecycle_status: ProjectLifecycleStatus::Created,
            primary_model_id: None,
            active_baseline_id: None,
            prototype_ref: None,
            mapping_ref: None,
            workspace_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// 更新状态并刷新 `updated_at`。
    pub fn with_status(mut self, status: ProjectLifecycleStatus) -> Self {
        self.lifecycle_status = status;
        self.updated_at = Timestamp::now_utc();
        self
    }

    /// 关联 Workspace。
    pub fn with_workspace(mut self, workspace_id: WorkspaceId) -> Self {
        self.workspace_id = Some(workspace_id);
        self.updated_at = Timestamp::now_utc();
        self
    }

    /// 关联主模型。
    pub fn with_primary_model(mut self, model_id: ModelId) -> Self {
        self.primary_model_id = Some(model_id);
        self.updated_at = Timestamp::now_utc();
        self
    }

    /// 关联基线。
    pub fn with_baseline(mut self, baseline_id: BaselineId) -> Self {
        self.active_baseline_id = Some(baseline_id);
        self.updated_at = Timestamp::now_utc();
        self
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn new_project_has_created_status() {
        let id = ProjectId::generate();
        let meta = ProjectMetadata::new(id, "test".into(), "desc".into());
        assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Created);
        assert!(meta.workspace_id.is_none());
        assert!(meta.primary_model_id.is_none());
    }

    #[test]
    fn with_status_updates_lifecycle() {
        let id = ProjectId::generate();
        let meta = ProjectMetadata::new(id, "test".into(), "desc".into())
            .with_status(ProjectLifecycleStatus::Initializing);
        assert_eq!(meta.lifecycle_status, ProjectLifecycleStatus::Initializing);
    }

    #[test]
    fn serde_roundtrip() {
        let id = ProjectId::generate();
        let meta = ProjectMetadata::new(id, "test".into(), "desc".into());
        let json = serde_json::to_string(&meta).unwrap();
        let back: ProjectMetadata = serde_json::from_str(&json).unwrap();
        assert_eq!(back.project_id, meta.project_id);
        assert_eq!(back.name, meta.name);
    }
}
