//! # POC-06 预研 spike：Workspace & Execution（ARCH-015 §12 / §5.5）
//!
//! 范围纪律（计划 §C3）：只验证「安全操作真实工程目录 + 可恢复的执行控制」这两类机制在
//! Rust 侧是否可用，并**强制覆盖负面场景**（§5.5：路径逃逸、资源耗尽、任务中断、恶意输入）。
//! **不实现同步治理、多租户隔离、服务端 Worker**（阶段 5/6/7）。
//!
//! 复用而非自造：执行状态一律使用 [`poc03_repo_port::ExecutionStatus`]（转录 MLT-ARCH-014 §8.1
//! 十一态），内容摘要复用 `poc03_repo_port::sha256_hex`，所有权枚举沿用 POC-04 的最小集合。
//! 文件所有权/归属的多套并行口径（计划 §14 R-4）在本组**只登记不裁决**。

pub mod exec;
pub mod journal;
pub mod ownership;
pub mod pathguard;

pub use exec::{ExecOutcome, ExecRequest, OUTPUT_CAP_BYTES, classify, run, run_with_cancel};
pub use journal::{
    Journal, JournalEntry, JournalRead, RecoveryDecision, RecoveryStatus, classify_recovery,
    record_recovery,
};
pub use ownership::{Ownership, WriteAction, WritePlan, guard_external_edit, plan_write};
pub use pathguard::{SafePath, WorkspaceRoot};
