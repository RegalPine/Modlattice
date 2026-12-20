//! 审批记录（MLT-ARCH-012 §9）。
//!
//! 高风险操作（R3）需要显式审批。Agent 不得自行生成批准记录。

use modlattice_kernel::{PrincipalId, Timestamp};
use serde::{Deserialize, Serialize};

/// 审批记录（ARCH-012 §9.3）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalRecord {
    /// 审批单身份。
    pub approval_id: String,
    /// 审批人主体。
    pub approver_id: PrincipalId,
    /// 被审批的操作。
    pub target_operation: String,
    /// 审批结论。
    pub decision: ApprovalDecision,
    /// 审批时间。
    pub decided_at: Timestamp,
    /// 过期时间（审批结论有效期）。
    pub expires_at: Option<Timestamp>,
    /// 关联的委托身份（可空）。
    pub delegation_id: Option<String>,
    /// 审批原因。
    pub reason: String,
}

/// 审批结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ApprovalDecision {
    /// 批准。
    Approved,
    /// 拒绝。
    Rejected,
    /// 待定。
    Pending,
}

impl ApprovalDecision {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ApprovalDecision::Approved => "APPROVED",
            ApprovalDecision::Rejected => "REJECTED",
            ApprovalDecision::Pending => "PENDING",
        }
    }
}

/// 审批策略（ARCH-012 §9.1 风险等级对应策略）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalPolicy {
    /// R0：正常授权，无需审批。
    NormalAuthorization,
    /// R1：授权并记录。
    AuthorizeAndRecord,
    /// R2：明确授权范围。
    ExplicitScope,
    /// R3：强制审批。
    MandatoryApproval,
}

impl ApprovalPolicy {
    /// 是否需要审批。
    pub fn requires_approval(self) -> bool {
        self == ApprovalPolicy::MandatoryApproval
    }
}

impl ApprovalRecord {
    /// 是否在给定时刻有效。
    pub fn is_valid_at(&self, now: Timestamp) -> bool {
        self.decision == ApprovalDecision::Approved && self.expires_at.is_none_or(|exp| exp > now)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn approval_policy_requires_approval() {
        assert!(!ApprovalPolicy::NormalAuthorization.requires_approval());
        assert!(!ApprovalPolicy::AuthorizeAndRecord.requires_approval());
        assert!(!ApprovalPolicy::ExplicitScope.requires_approval());
        assert!(ApprovalPolicy::MandatoryApproval.requires_approval());
    }

    #[test]
    fn approval_record_validity() {
        let now = Timestamp::now_utc();
        let record = ApprovalRecord {
            approval_id: "apr-1".to_string(),
            approver_id: PrincipalId::generate(),
            target_operation: "model:publish".to_string(),
            decision: ApprovalDecision::Approved,
            decided_at: now,
            expires_at: None,
            delegation_id: None,
            reason: "approved by admin".to_string(),
        };
        assert!(record.is_valid_at(now));

        let rejected = ApprovalRecord {
            decision: ApprovalDecision::Rejected,
            ..record.clone()
        };
        assert!(!rejected.is_valid_at(now));
    }
}
