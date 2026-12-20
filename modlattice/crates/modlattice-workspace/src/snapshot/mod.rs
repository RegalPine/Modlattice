//! Workspace 快照与差异分析（MLT-ARCH-010 §7）。

pub mod diff;
pub mod manager;

pub use diff::{ChangeType, DiffAnalyzer, DiffEntry, DiffResult};
pub use manager::{SnapshotFile, SnapshotManager, SnapshotType, WorkspaceSnapshot};
