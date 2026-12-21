//! 审批端口（MLT-ARCH-012 §9）。

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 审批记录。
///
/// 完整 P0 收口 B03 第 4 项：高风险批准必须绑定主体/操作/目标资源/输入摘要/有效期，
/// 跨输入或跨操作复用无效。绑定列均为可空——旧未绑定记录仍可持久化，但
/// `is_bound()` 为假时安全层不得将其当作有效高风险批准（与
/// `modlattice-capability::ApprovalRecord::is_legacy_unbound` 同口径）。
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
    /// 实际作出决定的主体（B11 剩余 §1：审批页要能回答「谁批准的」）。
    ///
    /// 与 `approver_id`（**指定**审批人）不同：只有真正调过 `decide` 的主体才写入。
    /// 0014 迁移前的历史行为 `None`，读作「决定主体未留痕」，不得拿 `approver_id` 回填。
    pub decided_by: Option<String>,
    /// 被批准主体（actor 文本形态）；未绑定为空。
    pub subject: Option<String>,
    /// 被批准操作（能力权限名）；未绑定为空。
    pub operation: Option<String>,
    /// 目标工作区；未绑定为空。
    pub workspace_id: Option<String>,
    /// 目标项目；未绑定为空。
    pub project_id: Option<String>,
    /// 被批准输入摘要（十六进制）；未绑定为空。
    pub input_digest: Option<String>,
    /// 批准有效截止（RFC3339 文本）；未绑定为空。
    pub expires_at: Option<String>,
}

impl ApprovalRecord {
    /// 是否为完整绑定的批准（六要素齐全且已批准）；否则视为旧未绑定记录。
    #[must_use]
    pub fn is_bound(&self) -> bool {
        self.decision.eq_ignore_ascii_case("APPROVED")
            && self.subject.is_some()
            && self.operation.is_some()
            && self.input_digest.is_some()
            && self.expires_at.is_some()
    }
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
    /// 更新决策，并在同一条语句内留下决定主体。
    ///
    /// 返回受影响行数：`0` 表示该记录已不再是待决态（决定不可重改）或不存在，
    /// 调用方据此判定是否真正生效，不得把 `0` 当成功。
    fn decide(
        &self,
        approval_id: &str,
        decision: &str,
        decided_at: &str,
        decided_by: &str,
    ) -> RepositoryResult<usize>;
}
