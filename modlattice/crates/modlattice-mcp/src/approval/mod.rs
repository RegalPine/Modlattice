//! 人工确认节点（ARCH-007 §5.3）。
//!
//! [`ApprovalGate`] 定义工作流中人工审批的接口。外部 Agent 通过 MCP 可查询待审批项
//! 并提交审批决策，但**不得绕过审批直接推进工作流**（ARCH-007 §5.3 约束）。
//!
//! ## 设计原则
//!
//! 1. **审批是领域侧职责**：本 trait 只提供查询与决策接口，审批规则由领域定义；
//! 2. **决策不可撤回**：一旦记录 `Approved` 或 `Rejected`，不得修改（审计完整性）；
//! 3. **同步接口**：遵循 ADR-016，`Send + Sync` 约束。
//!
//! ## 阶段 3 状态
//!
//! M5 定义 trait 骨架与数据模型。M4 的 [`crate::authorization::RiskBasedAuthorizationPolicy`] 已实现
//! 风险分级授权（ARCH-007 §10.3），本 trait 是其在工作流维度的补充。

mod gate;

pub use gate::{ApprovalDecision, ApprovalGate, ApprovalItem, ApprovalRequest, ApprovalStatus};
