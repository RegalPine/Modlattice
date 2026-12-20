//! Workspace 层错误模型（MLT-ARCH-010 / MLT-09 系列）。
//!
//! 复用 kernel 词表（`DomainErrorClass`），附加 Workspace 特有上下文。

use modlattice_kernel::{DomainError, ErrorCategory};
use thiserror::Error;

use crate::project::lifecycle::ProjectLifecycleStatus;

/// Workspace 层错误。
#[derive(Debug, Error)]
pub enum WorkspaceFailure {
    /// Project 生命周期转换非法。
    #[error("invalid lifecycle transition from {from:?} to {to:?}")]
    InvalidLifecycleTransition {
        /// 当前状态。
        from: ProjectLifecycleStatus,
        /// 目标状态。
        to: ProjectLifecycleStatus,
    },

    /// Workspace 路径安全违规（穿越/符号链接逃逸等）。
    #[error("workspace path security violation: {reason}")]
    PathSecurityViolation {
        /// 违规原因。
        reason: String,
    },

    /// 文件操作失败。
    #[error("file operation failed: {operation} on {path}: {source}")]
    FileOperation {
        /// 操作名。
        operation: &'static str,
        /// 目标路径。
        path: String,
        /// 底层错误。
        source: std::io::Error,
    },

    /// Artifact 未找到。
    #[error("artifact not found: {artifact_id}")]
    ArtifactNotFound {
        /// Artifact 身份。
        artifact_id: String,
    },

    /// 快照未找到。
    #[error("snapshot not found: {snapshot_id}")]
    SnapshotNotFound {
        /// Snapshot 身份。
        snapshot_id: String,
    },

    /// 同步冲突。
    #[error("synchronization conflict: {conflict_type} on {path}")]
    SyncConflict {
        /// 冲突类型。
        conflict_type: String,
        /// 目标路径。
        path: String,
    },

    /// Workspace 处于 NEEDS_RECOVERY 状态，破坏性操作被阻断。
    #[error("workspace needs recovery, destructive operation blocked")]
    NeedsRecovery,

    /// Journal 错误。
    #[error("journal error: {reason}")]
    JournalError {
        /// 错误原因。
        reason: String,
    },

    /// 底层领域错误。
    #[error(transparent)]
    Domain(#[from] DomainError),
}

impl WorkspaceFailure {
    /// 映射到 kernel 错误分类。
    pub fn to_error_category(&self) -> ErrorCategory {
        match self {
            Self::InvalidLifecycleTransition { .. } => ErrorCategory::Validation,
            Self::PathSecurityViolation { .. } => ErrorCategory::Authorization,
            Self::FileOperation { .. } => ErrorCategory::Internal,
            Self::ArtifactNotFound { .. } => ErrorCategory::NotFound,
            Self::SnapshotNotFound { .. } => ErrorCategory::NotFound,
            Self::SyncConflict { .. } => ErrorCategory::Conflict,
            Self::NeedsRecovery => ErrorCategory::Conflict,
            Self::JournalError { .. } => ErrorCategory::Internal,
            Self::Domain(e) => e.category,
        }
    }
}

impl From<WorkspaceFailure> for DomainError {
    fn from(failure: WorkspaceFailure) -> Self {
        let category = failure.to_error_category();
        DomainError::new(category, "WORKSPACE_ERROR", failure.to_string())
    }
}
