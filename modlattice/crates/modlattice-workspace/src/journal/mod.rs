//! Workspace Journal 与恢复（MLT-ARCH-010 §12）。
//!
//! Journal 采用追加式 JSONL，支撑中断恢复。
//! NEEDS_RECOVERY 是 Workspace 状态，不是 Execution 状态。

pub mod recovery;
pub mod writer;

pub use recovery::{RecoveryAssessment, RecoveryManager, RestoreSafety, WorkspaceRecoveryStatus};
pub use writer::{
    JournalEntry, JournalExecutionStatus, JournalOperationType, JournalReadReport, WorkspaceJournal,
};
