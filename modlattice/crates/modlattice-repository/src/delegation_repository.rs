//! 委托端口（MLT-ARCH-012 §7）。

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 委托记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DelegationRecord {
    /// 委托身份。
    pub delegation_id: String,
    /// 主体身份。
    pub principal_id: String,
    /// Agent 身份。
    pub agent_id: String,
    /// 项目范围。
    pub project_scope: Option<String>,
    /// 能力范围（JSON）。
    pub capability_scope: String,
    /// 资源范围（JSON）。
    pub resource_scope: String,
    /// 风险上限。
    pub risk_limit: String,
    /// 过期时间。
    pub expires_at: String,
    /// 撤销状态。
    pub revocation_status: String,
    /// 创建时间。
    pub created_at: String,
}

/// 委托端口（ARCH-012 §7 `delegations` 表）。
pub trait DelegationRepository: Send + Sync {
    /// 创建委托。
    fn create(&self, record: &DelegationRecord) -> RepositoryResult<()>;
    /// 按身份读取。
    fn get(&self, delegation_id: &str) -> RepositoryResult<Option<DelegationRecord>>;
    /// 列出某 Agent 的委托。
    fn list_for_agent(
        &self,
        agent_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<DelegationRecord>>;
    /// 撤销委托。
    fn revoke(&self, delegation_id: &str) -> RepositoryResult<usize>;
}
