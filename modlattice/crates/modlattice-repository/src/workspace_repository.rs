//! Workspace 与 Artifact 持久化端口（MLT-ARCH-010 §5~§6）。
//!
//! ## 端口形状纪律
//!
//! 与 [`crate::ModelRepository`] 一致：所有方法取 `&self`，不暴露 SQL / Connection。
//!
//! ## 两个 Port trait 的分离
//!
//! `WorkspaceRepository` 管理 Workspace 描述符（注册、解析），
//! `ArtifactRepository` 管理文件级资产登记（12+ 字段）。二者独立变化：
//! Workspace 可存在而无 Artifact，Artifact 可跨 Workspace 迁移。

use modlattice_kernel::{ArtifactId, ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

use crate::error::RepositoryResult;

/// Workspace 类型投影（Port 层记录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkspaceTypeRecord {
    /// 本地持久化 Workspace。
    Local,
    /// 临时 Workspace。
    Temporary,
}

/// Workspace 持久化记录（ARCH-010 §5 描述符投影）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceRecord {
    /// Workspace 身份。
    pub workspace_id: WorkspaceId,
    /// 所属 Project。
    pub project_id: ProjectId,
    /// 名称。
    pub name: String,
    /// 类型。
    pub workspace_type: WorkspaceTypeRecord,
    /// 根目录路径。
    pub root_path: String,
    /// 是否需要恢复（Workspace 级别，非 Execution）。
    pub needs_recovery: bool,
    /// 创建时间。
    pub created_at: Timestamp,
    /// 最后更新时间。
    pub updated_at: Timestamp,
}

/// Workspace 仓库端口（MLT-ARCH-010 §5 持久化）。
pub trait WorkspaceRepository: Send + Sync {
    /// 创建 Workspace 记录。
    fn insert(&self, record: &WorkspaceRecord) -> RepositoryResult<WorkspaceRecord>;

    /// 按 WorkspaceId 读取。
    fn get(&self, workspace_id: WorkspaceId) -> RepositoryResult<Option<WorkspaceRecord>>;

    /// 按 ProjectId 查询关联 Workspace。
    fn find_by_project(&self, project_id: ProjectId) -> RepositoryResult<Vec<WorkspaceRecord>>;

    /// 更新 NEEDS_RECOVERY 标记。
    fn update_recovery_status(
        &self,
        workspace_id: WorkspaceId,
        needs_recovery: bool,
    ) -> RepositoryResult<WorkspaceRecord>;

    /// 列出所有 Workspace。
    fn list_all(&self) -> RepositoryResult<Vec<WorkspaceRecord>>;

    /// 删除 Workspace 记录。
    fn delete(&self, workspace_id: WorkspaceId) -> RepositoryResult<()>;
}

/// Artifact 持久化记录（ARCH-010 §6 投影，12+ 字段）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRecord {
    /// Artifact 身份（稳定，不依赖文件路径）。
    pub artifact_id: ArtifactId,
    /// 所属 Workspace。
    pub workspace_id: WorkspaceId,
    /// 所属 Project。
    pub project_id: ProjectId,
    /// 相对文件路径。
    pub file_path: String,
    /// 文件归属（5 类）。
    pub ownership: String,
    /// 内容哈希（最近一次生成）。
    pub content_hash: String,
    /// 来源模型身份。
    pub source_model_id: Option<String>,
    /// 来源基线。
    pub source_baseline_id: Option<String>,
    /// 来源 Generation Trace。
    pub source_trace_id: Option<String>,
    /// 最后生成时间。
    pub last_generated_at: Option<Timestamp>,
    /// 最后观测到的哈希（用于检测用户修改）。
    pub last_observed_hash: Option<String>,
    /// 创建时间。
    pub created_at: Timestamp,
    /// 最后更新时间。
    pub updated_at: Timestamp,
}

/// Artifact 仓库端口（MLT-ARCH-010 §6 持久化）。
pub trait ArtifactRepository: Send + Sync {
    /// 登记 Artifact。
    fn insert(&self, record: &ArtifactRecord) -> RepositoryResult<ArtifactRecord>;

    /// 按 ArtifactId 读取。
    fn get(&self, artifact_id: ArtifactId) -> RepositoryResult<Option<ArtifactRecord>>;

    /// 按文件路径查询。
    fn find_by_path(
        &self,
        workspace_id: WorkspaceId,
        file_path: &str,
    ) -> RepositoryResult<Option<ArtifactRecord>>;

    /// 列出 Workspace 下所有 Artifact。
    fn list_by_workspace(&self, workspace_id: WorkspaceId)
    -> RepositoryResult<Vec<ArtifactRecord>>;

    /// 更新最近观测哈希（用于用户修改检测）。
    fn update_observed_hash(
        &self,
        artifact_id: ArtifactId,
        observed_hash: &str,
    ) -> RepositoryResult<ArtifactRecord>;

    /// 删除 Artifact 记录。
    fn delete(&self, artifact_id: ArtifactId) -> RepositoryResult<()>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn workspace_port_is_object_safe() {
        struct Probe;
        impl WorkspaceRepository for Probe {
            fn insert(&self, _r: &WorkspaceRecord) -> RepositoryResult<WorkspaceRecord> {
                unimplemented!()
            }
            fn get(&self, _id: WorkspaceId) -> RepositoryResult<Option<WorkspaceRecord>> {
                unimplemented!()
            }
            fn find_by_project(&self, _id: ProjectId) -> RepositoryResult<Vec<WorkspaceRecord>> {
                unimplemented!()
            }
            fn update_recovery_status(
                &self,
                _id: WorkspaceId,
                _nr: bool,
            ) -> RepositoryResult<WorkspaceRecord> {
                unimplemented!()
            }
            fn list_all(&self) -> RepositoryResult<Vec<WorkspaceRecord>> {
                unimplemented!()
            }
            fn delete(&self, _id: WorkspaceId) -> RepositoryResult<()> {
                unimplemented!()
            }
        }
        let _repo: &dyn WorkspaceRepository = &Probe;
    }

    #[test]
    fn artifact_port_is_object_safe() {
        struct Probe;
        impl ArtifactRepository for Probe {
            fn insert(&self, _r: &ArtifactRecord) -> RepositoryResult<ArtifactRecord> {
                unimplemented!()
            }
            fn get(&self, _id: ArtifactId) -> RepositoryResult<Option<ArtifactRecord>> {
                unimplemented!()
            }
            fn find_by_path(
                &self,
                _wid: WorkspaceId,
                _p: &str,
            ) -> RepositoryResult<Option<ArtifactRecord>> {
                unimplemented!()
            }
            fn list_by_workspace(
                &self,
                _wid: WorkspaceId,
            ) -> RepositoryResult<Vec<ArtifactRecord>> {
                unimplemented!()
            }
            fn update_observed_hash(
                &self,
                _id: ArtifactId,
                _h: &str,
            ) -> RepositoryResult<ArtifactRecord> {
                unimplemented!()
            }
            fn delete(&self, _id: ArtifactId) -> RepositoryResult<()> {
                unimplemented!()
            }
        }
        let _repo: &dyn ArtifactRepository = &Probe;
    }

    #[test]
    fn workspace_type_record_serde_roundtrip() {
        let t = WorkspaceTypeRecord::Local;
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(json, "\"LOCAL\"");
        let back: WorkspaceTypeRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(back, t);
    }
}
