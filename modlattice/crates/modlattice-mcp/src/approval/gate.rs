//! 审批门控 trait 与数据模型（ARCH-007 §5.3）。

use std::fmt;

/// 审批门控：工作流中人工确认节点的接口。
///
/// 外部 Agent 通过 MCP 查询待审批项并提交决策。实现者须保证：
///
/// - 审批请求一旦创建，不得静默消失（审计完整性）；
/// - 决策一旦记录，不得修改或撤回；
/// - 线程安全（`Send + Sync`），因为 MCP Gateway 在阻塞线程池中调用。
pub trait ApprovalGate: Send + Sync {
    /// 创建一项审批请求（工作流遇到需人工确认的节点时调用）。
    fn request_approval(&self, request: ApprovalRequest) -> ApprovalItem;

    /// 查询当前待审批项列表。
    fn pending_approvals(&self) -> Vec<ApprovalItem>;

    /// 按 ID 查询审批项状态。
    fn get_approval(&self, approval_id: &str) -> Option<ApprovalItem>;

    /// 记录审批决策。
    ///
    /// # Errors
    ///
    /// 审批项不存在或已决策时返回错误。
    fn record_decision(
        &self,
        approval_id: &str,
        decision: ApprovalDecision,
    ) -> Result<ApprovalItem, ApprovalError>;
}

/// 审批请求：工作流向审批门控发起的输入。
#[derive(Debug, Clone)]
pub struct ApprovalRequest {
    /// 关联的工作流实例 ID。
    pub workflow_instance_id: String,
    /// 触发审批的步骤标识。
    pub step_id: String,
    /// 审批原因说明。
    pub reason: String,
    /// 风险等级提示（供审批人参考）。
    pub risk_hint: String,
}

/// 审批项：一项待审批或已审批的记录。
#[derive(Debug, Clone)]
pub struct ApprovalItem {
    /// 审批项唯一标识。
    pub id: String,
    /// 关联的工作流实例 ID。
    pub workflow_instance_id: String,
    /// 触发审批的步骤标识。
    pub step_id: String,
    /// 审批原因。
    pub reason: String,
    /// 当前状态。
    pub status: ApprovalStatus,
}

/// 审批状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalStatus {
    /// 等待审批。
    Pending,
    /// 已批准。
    Approved,
    /// 已拒绝。
    Rejected,
}

impl ApprovalStatus {
    /// 是否已终结（批准或拒绝）。
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Approved | Self::Rejected)
    }

    /// 稳定文本标识。
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Approved => "APPROVED",
            Self::Rejected => "REJECTED",
        }
    }
}

impl fmt::Display for ApprovalStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 审批决策。
#[derive(Debug, Clone)]
pub struct ApprovalDecision {
    /// 批准或拒绝。
    pub approved: bool,
    /// 决策理由（审计记录）。
    pub reason: String,
    /// 决策者标识。
    pub decision_maker: String,
}

/// 审批操作错误。
#[derive(Debug, Clone)]
pub enum ApprovalError {
    /// 审批项不存在。
    NotFound(String),
    /// 审批项已决策，不得重复。
    AlreadyDecided(String),
}

impl fmt::Display for ApprovalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "审批项不存在: {id}"),
            Self::AlreadyDecided(id) => write!(f, "审批项已决策，不可重复: {id}"),
        }
    }
}

impl std::error::Error for ApprovalError {}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    #[test]
    fn approval_status_terminal_states() {
        assert!(!ApprovalStatus::Pending.is_terminal());
        assert!(ApprovalStatus::Approved.is_terminal());
        assert!(ApprovalStatus::Rejected.is_terminal());
    }

    #[test]
    fn approval_status_as_str_is_stable() {
        assert_eq!(ApprovalStatus::Pending.as_str(), "PENDING");
        assert_eq!(ApprovalStatus::Approved.as_str(), "APPROVED");
        assert_eq!(ApprovalStatus::Rejected.as_str(), "REJECTED");
    }

    #[test]
    fn approval_status_display_matches_as_str() {
        for status in [
            ApprovalStatus::Pending,
            ApprovalStatus::Approved,
            ApprovalStatus::Rejected,
        ] {
            assert_eq!(format!("{status}"), status.as_str());
        }
    }

    #[test]
    fn approval_error_display_is_informative() {
        let not_found = ApprovalError::NotFound("abc".to_string());
        assert!(format!("{not_found}").contains("abc"));

        let already = ApprovalError::AlreadyDecided("xyz".to_string());
        assert!(format!("{already}").contains("xyz"));
    }

    /// 内存实现用于测试：验证 trait 可实现且语义正确。
    struct InMemoryApprovalGate {
        items: Mutex<BTreeMap<String, ApprovalItem>>,
        counter: Mutex<u64>,
    }

    impl InMemoryApprovalGate {
        fn new() -> Self {
            Self {
                items: Mutex::new(BTreeMap::new()),
                counter: Mutex::new(0),
            }
        }

        fn next_id(&self) -> String {
            let mut counter = self.counter.lock().unwrap();
            *counter += 1;
            format!("approval-{counter}")
        }
    }

    impl ApprovalGate for InMemoryApprovalGate {
        fn request_approval(&self, request: ApprovalRequest) -> ApprovalItem {
            let id = self.next_id();
            let item = ApprovalItem {
                id: id.clone(),
                workflow_instance_id: request.workflow_instance_id,
                step_id: request.step_id,
                reason: request.reason,
                status: ApprovalStatus::Pending,
            };
            self.items.lock().unwrap().insert(id.clone(), item.clone());
            item
        }

        fn pending_approvals(&self) -> Vec<ApprovalItem> {
            self.items
                .lock()
                .unwrap()
                .values()
                .filter(|item| item.status == ApprovalStatus::Pending)
                .cloned()
                .collect()
        }

        fn get_approval(&self, approval_id: &str) -> Option<ApprovalItem> {
            self.items.lock().unwrap().get(approval_id).cloned()
        }

        fn record_decision(
            &self,
            approval_id: &str,
            decision: ApprovalDecision,
        ) -> Result<ApprovalItem, ApprovalError> {
            let mut items = self.items.lock().unwrap();
            let item = items
                .get(approval_id)
                .ok_or_else(|| ApprovalError::NotFound(approval_id.to_string()))?;
            if item.status.is_terminal() {
                return Err(ApprovalError::AlreadyDecided(approval_id.to_string()));
            }
            let new_status = if decision.approved {
                ApprovalStatus::Approved
            } else {
                ApprovalStatus::Rejected
            };
            let updated = ApprovalItem {
                status: new_status,
                ..item.clone()
            };
            items.insert(approval_id.to_string(), updated.clone());
            Ok(updated)
        }
    }

    #[test]
    fn approval_gate_full_lifecycle() {
        let gate = InMemoryApprovalGate::new();

        // 1. 请求审批
        let item = gate.request_approval(ApprovalRequest {
            workflow_instance_id: "wf-1".to_string(),
            step_id: "step-3".to_string(),
            reason: "工程生成需人工确认".to_string(),
            risk_hint: "R2".to_string(),
        });
        assert_eq!(item.status, ApprovalStatus::Pending);
        let id = item.id.clone();

        // 2. 查询待审批
        let pending = gate.pending_approvals();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, id);

        // 3. 批准
        let decision = ApprovalDecision {
            approved: true,
            reason: "已验证 Baseline".to_string(),
            decision_maker: "reviewer-1".to_string(),
        };
        let result = gate.record_decision(&id, decision).unwrap();
        assert_eq!(result.status, ApprovalStatus::Approved);

        // 4. 不得重复决策
        let double = gate.record_decision(
            &id,
            ApprovalDecision {
                approved: false,
                reason: "反悔".to_string(),
                decision_maker: "reviewer-1".to_string(),
            },
        );
        assert!(double.is_err());

        // 5. 待审批列表清空
        assert!(gate.pending_approvals().is_empty());
    }

    #[test]
    fn approval_gate_rejection() {
        let gate = InMemoryApprovalGate::new();
        let item = gate.request_approval(ApprovalRequest {
            workflow_instance_id: "wf-2".to_string(),
            step_id: "step-1".to_string(),
            reason: "测试拒绝".to_string(),
            risk_hint: "R1".to_string(),
        });
        let result = gate
            .record_decision(
                &item.id,
                ApprovalDecision {
                    approved: false,
                    reason: "不符合要求".to_string(),
                    decision_maker: "reviewer-2".to_string(),
                },
            )
            .unwrap();
        assert_eq!(result.status, ApprovalStatus::Rejected);
    }

    #[test]
    fn approval_gate_not_found() {
        let gate = InMemoryApprovalGate::new();
        let result = gate.record_decision(
            "nonexistent",
            ApprovalDecision {
                approved: true,
                reason: "test".to_string(),
                decision_maker: "test".to_string(),
            },
        );
        assert!(matches!(result, Err(ApprovalError::NotFound(_))));
    }

    /// ApprovalGate 是对象安全的。
    #[test]
    fn approval_gate_is_object_safe() {
        let gate: &dyn ApprovalGate = &InMemoryApprovalGate::new();
        assert!(gate.pending_approvals().is_empty());
        assert!(gate.get_approval("any").is_none());
    }
}
