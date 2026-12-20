//! Workspace Journal 持久化端口（MLT-ARCH-010 §12）。
//!
//! Journal 主体是追加式 JSONL 文件（ADR-009 已验证），本端口提供
//! 关系数据库侧的 Journal 元数据索引——用于快速查询操作历史、
//! 诊断恢复状态，而不必扫描 JSONL 文件。

use modlattice_kernel::{ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

use crate::error::RepositoryResult;

/// Journal 操作类型投影（Port 层记录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JournalOperationTypeRecord {
    /// 文件写入。
    FileWrite,
    /// 文件删除。
    FileDelete,
    /// 文件移动。
    FileMove,
    /// 目录创建。
    DirectoryCreate,
    /// 同步操作。
    SyncOperation,
    /// 快照操作。
    SnapshotOperation,
}

/// Journal 执行状态投影（Port 层记录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JournalExecutionStatusRecord {
    /// 操作已开始。
    Started,
    /// 操作已完成。
    Completed,
    /// 操作已失败。
    Failed,
}

/// Journal 条目记录（关系数据库侧索引，ARCH-010 §12.2 投影）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntryRecord {
    /// 操作 ID。
    pub operation_id: String,
    /// 所属 Project。
    pub project_id: ProjectId,
    /// 所属 Workspace。
    pub workspace_id: WorkspaceId,
    /// 操作类型。
    pub operation_type: JournalOperationTypeRecord,
    /// 目标路径列表（JSON 数组）。
    pub target_paths: Vec<String>,
    /// 执行状态。
    pub execution_status: JournalExecutionStatusRecord,
    /// 记录时间。
    pub recorded_at: Timestamp,
}

/// Workspace Journal 仓库端口（MLT-ARCH-010 §12 持久化）。
///
/// Journal 主体是文件（JSONL），本端口提供关系数据库侧的索引查询能力。
pub trait WorkspaceJournalRepository: Send + Sync {
    /// 追加 Journal 条目索引。
    fn append(&self, record: &JournalEntryRecord) -> RepositoryResult<()>;

    /// 按 Workspace 查询最近 N 条。
    fn recent_for_workspace(
        &self,
        workspace_id: WorkspaceId,
        limit: usize,
    ) -> RepositoryResult<Vec<JournalEntryRecord>>;

    /// 按操作 ID 查询。
    fn find_by_operation_id(
        &self,
        operation_id: &str,
    ) -> RepositoryResult<Option<JournalEntryRecord>>;

    /// 查找未闭合操作（Started 但无 Complete/Failed）。
    fn find_unclosed_operations(
        &self,
        workspace_id: WorkspaceId,
    ) -> RepositoryResult<Vec<JournalEntryRecord>>;

    /// 更新执行状态。
    fn update_execution_status(
        &self,
        operation_id: &str,
        status: JournalExecutionStatusRecord,
    ) -> RepositoryResult<()>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn journal_port_is_object_safe() {
        struct Probe;
        impl WorkspaceJournalRepository for Probe {
            fn append(&self, _r: &JournalEntryRecord) -> RepositoryResult<()> {
                unimplemented!()
            }
            fn recent_for_workspace(
                &self,
                _wid: WorkspaceId,
                _limit: usize,
            ) -> RepositoryResult<Vec<JournalEntryRecord>> {
                unimplemented!()
            }
            fn find_by_operation_id(
                &self,
                _op: &str,
            ) -> RepositoryResult<Option<JournalEntryRecord>> {
                unimplemented!()
            }
            fn find_unclosed_operations(
                &self,
                _wid: WorkspaceId,
            ) -> RepositoryResult<Vec<JournalEntryRecord>> {
                unimplemented!()
            }
            fn update_execution_status(
                &self,
                _op: &str,
                _s: JournalExecutionStatusRecord,
            ) -> RepositoryResult<()> {
                unimplemented!()
            }
        }
        let _repo: &dyn WorkspaceJournalRepository = &Probe;
    }

    #[test]
    fn journal_operation_type_serde_roundtrip() {
        let op = JournalOperationTypeRecord::FileWrite;
        let json = serde_json::to_string(&op).unwrap();
        assert_eq!(json, "\"FILE_WRITE\"");
        let back: JournalOperationTypeRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(back, op);
    }

    #[test]
    fn journal_execution_status_serde_roundtrip() {
        let s = JournalExecutionStatusRecord::Started;
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(json, "\"STARTED\"");
        let back: JournalExecutionStatusRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(back, s);
    }
}
