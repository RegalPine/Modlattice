//! 审批端口（MLT-ARCH-012 §9）。

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 审批记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRecord {
    /// 审批身份。
    pub approval_id: String,
    /// 请求主体。
    pub requester_id: String,
    /// 审批人。
    pub approver_id: String,
    /// 审批决策。
    pub decision: String,
    /// 关联执行。
    pub execution_id: Option<String>,
    /// 关联委托。
    pub delegation_id: Option<String>,
    /// 创建时间。
    pub created_at: String,
    /// 决策时间。
    pub decided_at: Option<String>,
}

/// 审批端口（ARCH-012 §9 `approvals` 表）。
pub trait ApprovalRepository: Send + Sync {
    /// 创建审批请求。
    fn create(&self, record: &ApprovalRecord) -> RepositoryResult<()>;
    /// 按身份读取。
    fn get(&self, approval_id: &str) -> RepositoryResult<Option<ApprovalRecord>>;
    /// 列出某审批人的审批。
    fn list_for_approver(
        &self,
        approver_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ApprovalRecord>>;
    /// 更新决策。
    fn decide(
        &self,
        approval_id: &str,
        decision: &str,
        decided_at: &str,
    ) -> RepositoryResult<usize>;
}
