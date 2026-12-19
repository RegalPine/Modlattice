//! 工作流适配器（ARCH-007 §5.1~§5.2）。
//!
//! [`WorkflowAdapter`] 定义外部 Agent 通过 MCP 与 Modlattice 工作流交互的接口。
//!
//! ## 设计原则
//!
//! 1. **同步接口**：遵循 ADR-016 全同步执行模型，`Send + Sync` 约束确保可跨线程使用；
//! 2. **不替代领域逻辑**：本 trait 只是适配面，工作流的实际执行由领域侧承载；
//! 3. **工作流 ≠ 能力执行**：能力执行是单步操作（由 `CapabilityExecutionService` 承载），
//!    工作流是多步编排——本 trait 提供发现与状态查询，编排逻辑由领域侧实现。
//!
//! ## 阶段 3 状态
//!
//! M5 定义 trait 骨架与数据模型。具体的工作流编排（如 TaskFlow 多步链路）
//! 由领域侧实现本 trait，MCP 层只做适配与转发。
//!
//! ## 与 AgentAdapter 的关系
//!
//! ARCH-007 §3.2 预留的 `AgentAdapter` 是更广义的外部 Agent 接入面（会话管理、
//! 多轮对话等），本 trait 聚焦工作流维度。两者正交，未来可组合。

/// 工作流适配器：外部 Agent 发现和操作工作流的接口。
///
/// 实现者须提供线程安全的实现（`Send + Sync`），因为 MCP Gateway 可能在
/// tokio 阻塞线程池中调用这些方法（ADR-016）。
pub trait WorkflowAdapter: Send + Sync {
    /// 列出当前可用的工作流定义。
    fn list_workflows(&self) -> Vec<WorkflowDefinition>;

    /// 按 ID 获取特定工作流定义。
    fn get_workflow(&self, workflow_id: &str) -> Option<WorkflowDefinition>;

    /// 查询工作流实例的当前状态。
    fn get_workflow_status(&self, instance_id: &str) -> Option<WorkflowStatus>;
}

/// 工作流定义：描述一种可实例化的工作流类型。
#[derive(Debug, Clone)]
pub struct WorkflowDefinition {
    /// 工作流类型标识（如 `taskflow.golden`）。
    pub id: String,
    /// 人类可读名称。
    pub name: String,
    /// 用途描述。
    pub description: String,
    /// 工作流包含的步骤数。
    pub step_count: usize,
}

/// 工作流实例的运行时状态。
#[derive(Debug, Clone)]
pub struct WorkflowStatus {
    /// 实例标识。
    pub instance_id: String,
    /// 所属工作流定义 ID。
    pub workflow_id: String,
    /// 当前执行进度。
    pub progress: WorkflowProgress,
}

/// 工作流执行进度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkflowProgress {
    /// 尚未开始。
    NotStarted,
    /// 正在执行第 N 步（0-indexed）。
    InProgress {
        /// 当前步骤索引。
        current_step: usize,
        /// 总步骤数。
        total_steps: usize,
    },
    /// 已完成全部步骤。
    Completed,
    /// 执行失败。
    Failed,
}

impl WorkflowProgress {
    /// 完成百分比（0.0 ~ 100.0）。
    #[must_use]
    pub fn percentage(&self) -> f64 {
        match self {
            Self::NotStarted => 0.0,
            Self::InProgress {
                current_step,
                total_steps,
            } => {
                if *total_steps == 0 {
                    0.0
                } else {
                    (*current_step as f64 / *total_steps as f64) * 100.0
                }
            }
            Self::Completed => 100.0,
            Self::Failed => 0.0,
        }
    }

    /// 是否已终止（完成或失败）。
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Completed | Self::Failed)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn workflow_progress_percentage_not_started() {
        assert_eq!(WorkflowProgress::NotStarted.percentage(), 0.0);
        assert!(!WorkflowProgress::NotStarted.is_terminal());
    }

    #[test]
    fn workflow_progress_percentage_in_progress() {
        let progress = WorkflowProgress::InProgress {
            current_step: 2,
            total_steps: 7,
        };
        let pct = progress.percentage();
        assert!(pct > 28.0 && pct < 29.0, "2/7 ≈ 28.57%, got {pct}");
        assert!(!progress.is_terminal());
    }

    #[test]
    fn workflow_progress_percentage_completed() {
        assert_eq!(WorkflowProgress::Completed.percentage(), 100.0);
        assert!(WorkflowProgress::Completed.is_terminal());
    }

    #[test]
    fn workflow_progress_percentage_failed() {
        assert_eq!(WorkflowProgress::Failed.percentage(), 0.0);
        assert!(WorkflowProgress::Failed.is_terminal());
    }

    #[test]
    fn workflow_progress_zero_steps_does_not_panic() {
        let progress = WorkflowProgress::InProgress {
            current_step: 0,
            total_steps: 0,
        };
        assert_eq!(progress.percentage(), 0.0);
    }

    #[test]
    fn workflow_definition_is_clone_and_debug() {
        let def = WorkflowDefinition {
            id: "test.workflow".to_string(),
            name: "测试工作流".to_string(),
            description: "用于单元测试".to_string(),
            step_count: 3,
        };
        let cloned = def.clone();
        assert_eq!(cloned.id, def.id);
        assert_eq!(cloned.step_count, 3);
        // Debug 可实现
        let debug_str = format!("{def:?}");
        assert!(debug_str.contains("test.workflow"));
    }

    #[test]
    fn workflow_status_is_clone_and_debug() {
        let status = WorkflowStatus {
            instance_id: "inst-1".to_string(),
            workflow_id: "wf-1".to_string(),
            progress: WorkflowProgress::NotStarted,
        };
        let cloned = status.clone();
        assert_eq!(cloned.instance_id, "inst-1");
        assert_eq!(cloned.progress, WorkflowProgress::NotStarted);
    }

    /// WorkflowAdapter 是对象安全的（可 dyn dispatch）。
    #[test]
    fn workflow_adapter_is_object_safe() {
        struct NoopAdapter;
        impl WorkflowAdapter for NoopAdapter {
            fn list_workflows(&self) -> Vec<WorkflowDefinition> {
                Vec::new()
            }
            fn get_workflow(&self, _workflow_id: &str) -> Option<WorkflowDefinition> {
                None
            }
            fn get_workflow_status(&self, _instance_id: &str) -> Option<WorkflowStatus> {
                None
            }
        }

        let adapter: &dyn WorkflowAdapter = &NoopAdapter;
        assert!(adapter.list_workflows().is_empty());
        assert!(adapter.get_workflow("any").is_none());
        assert!(adapter.get_workflow_status("any").is_none());
    }
}
