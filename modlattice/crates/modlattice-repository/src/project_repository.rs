//! Project 持久化端口（MLT-ARCH-010 §4）。
//!
//! ## 端口形状纪律
//!
//! 与 [`crate::ModelRepository`] 一致：所有方法取 `&self`，不暴露 SQL / Connection /
//! 自增主键（MLT-IMPL-06 §3.3 + ADR-004）。原子性由单方法承诺。
//!
//! ## 词表隔离
//!
//! `ProjectLifecycleStatusRecord` 五态是 Workspace 层对 ARCH-010 §4.1 的投影，
//! 与 Execution 十一态（ARCH-014 §8.1）和 Prototype 六态（ARCH-008 §6.3）无关。

use modlattice_kernel::{BaselineId, ModelId, ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

use crate::error::RepositoryResult;

/// Project 生命周期状态投影（Port 层记录，避免 repository 依赖 workspace crate）。
///
/// 五态对齐 ARCH-010 §4.1。与 `modlattice-workspace` 的
/// `ProjectLifecycleStatus` 一一对应，序列化格式相同。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProjectLifecycleStatusRecord {
    /// 已创建。
    Created,
    /// 正在初始化。
    Initializing,
    /// 可正常使用。
    Active,
    /// 已归档。
    Archived,
    /// 已删除。
    Deleted,
}

impl ProjectLifecycleStatusRecord {
    /// 全部状态值（词表枚举供架构测试断言）。
    pub const ALL: [Self; 5] = [
        Self::Created,
        Self::Initializing,
        Self::Active,
        Self::Archived,
        Self::Deleted,
    ];

    /// 人类可读名。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "CREATED",
            Self::Initializing => "INITIALIZING",
            Self::Active => "ACTIVE",
            Self::Archived => "ARCHIVED",
            Self::Deleted => "DELETED",
        }
    }
}

/// Project 持久化记录（ARCH-010 §4.2 投影）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRecord {
    /// 工程项目身份。
    pub project_id: ProjectId,
    /// 工程名称。
    pub name: String,
    /// 工程描述。
    pub description: String,
    /// 生命周期状态。
    pub lifecycle_status: ProjectLifecycleStatusRecord,
    /// 主模型身份。
    pub primary_model_id: Option<ModelId>,
    /// 当前活跃基线。
    pub active_baseline_id: Option<BaselineId>,
    /// 关联 Workspace。
    pub workspace_id: Option<WorkspaceId>,
    /// 创建时间。
    pub created_at: Timestamp,
    /// 最后更新时间。
    pub updated_at: Timestamp,
}

/// Project 仓库端口（MLT-ARCH-010 §4 持久化）。
///
/// 上层（`ProjectService`）持有 `Arc<dyn ProjectRepository>` 即可并发调用。
pub trait ProjectRepository: Send + Sync {
    /// 创建 Project 记录。
    fn insert(&self, record: &ProjectRecord) -> RepositoryResult<ProjectRecord>;

    /// 按 ProjectId 读取。
    fn get(&self, project_id: ProjectId) -> RepositoryResult<Option<ProjectRecord>>;

    /// 更新生命周期状态（原子操作）。
    fn update_lifecycle_status(
        &self,
        project_id: ProjectId,
        status: ProjectLifecycleStatusRecord,
    ) -> RepositoryResult<ProjectRecord>;

    /// 关联 Workspace。
    fn update_workspace(
        &self,
        project_id: ProjectId,
        workspace_id: WorkspaceId,
    ) -> RepositoryResult<ProjectRecord>;

    /// 关联主模型与基线。
    fn update_model_binding(
        &self,
        project_id: ProjectId,
        model_id: Option<ModelId>,
        baseline_id: Option<BaselineId>,
    ) -> RepositoryResult<ProjectRecord>;

    /// 列出所有 Project。
    fn list_all(&self) -> RepositoryResult<Vec<ProjectRecord>>;

    /// 按状态过滤。
    fn list_by_status(
        &self,
        status: ProjectLifecycleStatusRecord,
    ) -> RepositoryResult<Vec<ProjectRecord>>;

    /// 逻辑删除（标记 DELETED 状态）。
    fn delete(&self, project_id: ProjectId) -> RepositoryResult<()>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn lifecycle_record_vocabulary_has_five_states() {
        assert_eq!(ProjectLifecycleStatusRecord::ALL.len(), 5);
    }

    #[test]
    fn lifecycle_record_serde_roundtrip() {
        let status = ProjectLifecycleStatusRecord::Active;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"ACTIVE\"");
        let back: ProjectLifecycleStatusRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(back, status);
    }

    #[test]
    fn port_is_object_safe() {
        // 证明 trait 可以作为 dyn trait object 使用（装配层需要 Arc<dyn ProjectRepository>）。
        struct Probe;
        impl ProjectRepository for Probe {
            fn insert(&self, _r: &ProjectRecord) -> RepositoryResult<ProjectRecord> {
                unimplemented!()
            }
            fn get(&self, _id: ProjectId) -> RepositoryResult<Option<ProjectRecord>> {
                unimplemented!()
            }
            fn update_lifecycle_status(
                &self,
                _id: ProjectId,
                _s: ProjectLifecycleStatusRecord,
            ) -> RepositoryResult<ProjectRecord> {
                unimplemented!()
            }
            fn update_workspace(
                &self,
                _id: ProjectId,
                _wid: WorkspaceId,
            ) -> RepositoryResult<ProjectRecord> {
                unimplemented!()
            }
            fn update_model_binding(
                &self,
                _id: ProjectId,
                _m: Option<ModelId>,
                _b: Option<BaselineId>,
            ) -> RepositoryResult<ProjectRecord> {
                unimplemented!()
            }
            fn list_all(&self) -> RepositoryResult<Vec<ProjectRecord>> {
                unimplemented!()
            }
            fn list_by_status(
                &self,
                _s: ProjectLifecycleStatusRecord,
            ) -> RepositoryResult<Vec<ProjectRecord>> {
                unimplemented!()
            }
            fn delete(&self, _id: ProjectId) -> RepositoryResult<()> {
                unimplemented!()
            }
        }
        let _repo: &dyn ProjectRepository = &Probe;
    }
}
