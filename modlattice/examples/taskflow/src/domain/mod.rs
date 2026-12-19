//! TaskFlow 领域层（MLT-IMPL-08 §3 + §4）。
//!
//! 只放业务事实与领域规则：不 import repository / storage-sqlite / capability，
//! 因此这一层可以独立于任何基础设施被单测（§11.1「Domain Rules」）。持久化与执行编排
//! 在 `crate::application`，能力契约与 Handler 在 `crate::capabilities`。

pub mod identity;
pub mod project;
pub mod rules;
pub mod task;

pub use identity::TaskId;
pub use project::{PROJECT_MODEL_TYPE, Project, ProjectStatus, StoredProject};
pub use rules::{
    ProjectFact, RULE_ARCHIVED_PROJECT_REJECTS_TASK, RULE_TASK_HAS_PROJECT,
    RULE_TASK_IDENTITY_STABLE, RULE_TASK_PROJECT_BINDING_CONSISTENT, RULE_TASK_PROJECT_KNOWN,
    RULE_TASK_STATUS_ENUM, RULE_TASK_TITLE_NON_EMPTY, RULE_VERSION, TaskRuleContext,
    rule_inventory, task_rules,
};
pub use task::{Priority, ProjectRef, StoredTask, TASK_MODEL_TYPE, Task, TaskStatus};
