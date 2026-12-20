//! Agent 协作界面骨架（MLT-10-04）。
//!
//! Agent Panel：对话界面 + 消息渲染。
//! 任务规划展示 + 执行进度 + 人工审批交互 + 执行监控（11 态）。

use serde::{Deserialize, Serialize};

/// Agent 消息类型（10 种，MLT-10-04 §4）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    /// 用户输入。
    UserInput,
    /// Agent 回复。
    AgentReply,
    /// 任务规划。
    TaskPlan,
    /// 执行进度更新。
    ExecutionProgress,
    /// 审批请求。
    ApprovalRequest,
    /// 审批结果。
    ApprovalResult,
    /// 错误通知。
    ErrorNotification,
    /// 系统通知。
    SystemNotification,
    /// 工具调用结果。
    ToolResult,
    /// 上下文信息。
    ContextInfo,
}

/// Agent 消息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMessage {
    /// 消息 ID。
    pub id: String,
    /// 消息类型。
    pub kind: MessageKind,
    /// 发送者（user/agent/system）。
    pub sender: String,
    /// 文本内容。
    pub content: String,
    /// 时间戳（ISO 8601）。
    pub timestamp: String,
    /// 关联执行 ID（如有）。
    pub execution_id: Option<String>,
    /// 元数据。
    pub metadata: serde_json::Value,
}

/// 任务计划步骤。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStep {
    /// 步骤 ID。
    pub id: String,
    /// 步骤描述。
    pub description: String,
    /// 步骤状态。
    pub status: TaskStepStatus,
    /// 进度百分比（0-100）。
    pub progress: u8,
}

/// 任务步骤状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStepStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Skipped,
}

/// 审批请求。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRequest {
    /// 请求 ID。
    pub id: String,
    /// 请求描述。
    pub description: String,
    /// 风险级别。
    pub risk_level: RiskLevel,
    /// 需要审批的操作。
    pub action: String,
    /// 是否已响应。
    pub responded: bool,
    /// 审批决策（如有）。
    pub decision: Option<ApprovalDecision>,
}

/// 风险级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// 审批决策。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ApprovalDecision {
    Approved,
    Rejected,
}

/// 执行状态（11 态，ARCH-014 §8.1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExecutionState {
    Accepted,
    Pending,
    Authorized,
    Running,
    AwaitingApproval,
    Paused,
    Succeeded,
    Failed,
    Cancelled,
    TimedOut,
    TerminalLocked,
}

/// 执行监控条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionMonitorEntry {
    /// 执行 ID。
    pub execution_id: String,
    /// 能力 ID。
    pub capability_id: String,
    /// 当前状态。
    pub state: ExecutionState,
    /// 开始时间。
    pub started_at: String,
    /// 进度描述。
    pub progress_description: Option<String>,
}

/// Agent Panel 状态。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPanelState {
    /// 对话消息列表。
    pub messages: Vec<AgentMessage>,
    /// 当前任务计划（如有）。
    pub current_plan: Option<Vec<TaskStep>>,
    /// 待处理的审批请求。
    pub pending_approvals: Vec<ApprovalRequest>,
    /// 活跃执行监控。
    pub active_executions: Vec<ExecutionMonitorEntry>,
    /// 是否正在输入。
    pub is_agent_typing: bool,
}

impl AgentPanelState {
    /// 创建空面板状态。
    #[must_use]
    pub fn empty() -> Self {
        Self {
            messages: vec![],
            current_plan: None,
            pending_approvals: vec![],
            active_executions: vec![],
            is_agent_typing: false,
        }
    }

    /// 待处理审批数量。
    #[must_use]
    pub fn pending_approval_count(&self) -> usize {
        self.pending_approvals
            .iter()
            .filter(|a| !a.responded)
            .count()
    }

    /// 活跃执行数量。
    #[must_use]
    pub fn active_execution_count(&self) -> usize {
        self.active_executions.len()
    }
}

/// 所有执行状态值（用于前端状态机可视化）。
#[must_use]
pub fn all_execution_states() -> Vec<ExecutionState> {
    vec![
        ExecutionState::Accepted,
        ExecutionState::Pending,
        ExecutionState::Authorized,
        ExecutionState::Running,
        ExecutionState::AwaitingApproval,
        ExecutionState::Paused,
        ExecutionState::Succeeded,
        ExecutionState::Failed,
        ExecutionState::Cancelled,
        ExecutionState::TimedOut,
        ExecutionState::TerminalLocked,
    ]
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn ten_message_kinds() {
        let kinds = vec![
            MessageKind::UserInput,
            MessageKind::AgentReply,
            MessageKind::TaskPlan,
            MessageKind::ExecutionProgress,
            MessageKind::ApprovalRequest,
            MessageKind::ApprovalResult,
            MessageKind::ErrorNotification,
            MessageKind::SystemNotification,
            MessageKind::ToolResult,
            MessageKind::ContextInfo,
        ];
        assert_eq!(kinds.len(), 10);
    }

    #[test]
    fn eleven_execution_states() {
        let states = all_execution_states();
        assert_eq!(states.len(), 11);
    }

    #[test]
    fn empty_panel_has_no_pending() {
        let panel = AgentPanelState::empty();
        assert_eq!(panel.pending_approval_count(), 0);
        assert_eq!(panel.active_execution_count(), 0);
        assert!(!panel.is_agent_typing);
    }

    #[test]
    fn panel_counts_pending_approvals() {
        let mut panel = AgentPanelState::empty();
        panel.pending_approvals.push(ApprovalRequest {
            id: "a1".to_string(),
            description: "Approve generation".to_string(),
            risk_level: RiskLevel::High,
            action: "generate_project".to_string(),
            responded: false,
            decision: None,
        });
        panel.pending_approvals.push(ApprovalRequest {
            id: "a2".to_string(),
            description: "Already approved".to_string(),
            risk_level: RiskLevel::Low,
            action: "validate_model".to_string(),
            responded: true,
            decision: Some(ApprovalDecision::Approved),
        });
        assert_eq!(panel.pending_approval_count(), 1);
    }

    #[test]
    fn execution_state_serializes() {
        let state = ExecutionState::AwaitingApproval;
        let json = serde_json::to_string(&state).unwrap();
        assert_eq!(json, "\"AWAITING_APPROVAL\"");
    }

    #[test]
    fn risk_levels() {
        let levels = [
            RiskLevel::Low,
            RiskLevel::Medium,
            RiskLevel::High,
            RiskLevel::Critical,
        ];
        assert_eq!(levels.len(), 4);
    }
}
