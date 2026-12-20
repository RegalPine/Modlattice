//! Workspace 身份与类型（MLT-ARCH-010 §5.1~§5.2）。
//!
//! P0 支持 LOCAL 和 TEMPORARY 两种 Workspace 类型。

use modlattice_kernel::{ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

/// Workspace 类型（ARCH-010 §5.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkspaceType {
    /// 本地文件系统。
    Local,
    /// 临时生成工作区。
    Temporary,
}

/// Workspace 访问策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccessPolicy {
    /// 完全读写。
    ReadWrite,
    /// 只读。
    ReadOnly,
    /// 无访问权限。
    Denied,
}

/// Workspace 描述符（ARCH-010 §5.1，9 字段）。
///
/// Workspace 具有稳定身份，不依赖本地目录路径。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceDescriptor {
    /// Workspace 身份。
    pub workspace_id: WorkspaceId,
    /// 所属 Project。
    pub project_id: ProjectId,
    /// Workspace 类型。
    pub workspace_type: WorkspaceType,
    /// 存储提供者标识。
    pub storage_provider: String,
    /// 存储位置（本地路径或远程 URL）。
    pub storage_location: String,
    /// 根引用（规范化后的根路径）。
    pub root_reference: String,
    /// 访问策略。
    pub access_policy: AccessPolicy,
    /// 创建时间。
    pub created_at: Timestamp,
    /// 最后更新时间。
    pub updated_at: Timestamp,
}

impl WorkspaceDescriptor {
    /// 创建本地 Workspace 描述符。
    pub fn new_local(project_id: ProjectId, storage_location: String) -> Self {
        let workspace_id = WorkspaceId::generate();
        let now = Timestamp::now_utc();
        Self {
            workspace_id,
            project_id,
            workspace_type: WorkspaceType::Local,
            storage_provider: "local-fs".into(),
            storage_location: storage_location.clone(),
            root_reference: storage_location,
            access_policy: AccessPolicy::ReadWrite,
            created_at: now,
            updated_at: now,
        }
    }

    /// 创建临时 Workspace 描述符。
    pub fn new_temporary(project_id: ProjectId, temp_dir: String) -> Self {
        let workspace_id = WorkspaceId::generate();
        let now = Timestamp::now_utc();
        Self {
            workspace_id,
            project_id,
            workspace_type: WorkspaceType::Temporary,
            storage_provider: "temp-fs".into(),
            storage_location: temp_dir.clone(),
            root_reference: temp_dir,
            access_policy: AccessPolicy::ReadWrite,
            created_at: now,
            updated_at: now,
        }
    }

    /// 是否为本地 Workspace。
    pub fn is_local(&self) -> bool {
        self.workspace_type == WorkspaceType::Local
    }

    /// 是否为临时 Workspace。
    pub fn is_temporary(&self) -> bool {
        self.workspace_type == WorkspaceType::Temporary
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn new_local_workspace_has_correct_type() {
        let project_id = ProjectId::generate();
        let ws = WorkspaceDescriptor::new_local(project_id, "/tmp/test".into());
        assert!(ws.is_local());
        assert!(!ws.is_temporary());
        assert_eq!(ws.workspace_type, WorkspaceType::Local);
        assert_eq!(ws.access_policy, AccessPolicy::ReadWrite);
    }

    #[test]
    fn new_temporary_workspace_has_correct_type() {
        let project_id = ProjectId::generate();
        let ws = WorkspaceDescriptor::new_temporary(project_id, "/tmp/temp".into());
        assert!(ws.is_temporary());
        assert!(!ws.is_local());
        assert_eq!(ws.workspace_type, WorkspaceType::Temporary);
    }

    #[test]
    fn workspace_id_is_stable() {
        let project_id = ProjectId::generate();
        let ws = WorkspaceDescriptor::new_local(project_id, "/tmp/test".into());
        let id1 = ws.workspace_id;
        let id2 = ws.workspace_id;
        assert_eq!(id1, id2);
    }

    #[test]
    fn serde_roundtrip() {
        let project_id = ProjectId::generate();
        let ws = WorkspaceDescriptor::new_local(project_id, "/tmp/test".into());
        let json = serde_json::to_string(&ws).unwrap();
        let back: WorkspaceDescriptor = serde_json::from_str(&json).unwrap();
        assert_eq!(back.workspace_id, ws.workspace_id);
        assert_eq!(back.workspace_type, ws.workspace_type);
    }
}
