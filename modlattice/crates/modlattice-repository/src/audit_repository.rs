//! 审计端口（MLT-ARCH-012 §13）。

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 审计事件记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEventRecord {
    /// 事件身份。
    pub event_id: String,
    /// 事件类型。
    pub event_type: String,
    /// 时间戳。
    pub timestamp: String,
    /// 主体身份。
    pub principal_id: Option<String>,
    /// 执行身份。
    pub actor_id: Option<String>,
    /// 决策。
    pub decision: Option<String>,
    /// 资源。
    pub resource: Option<String>,
    /// 操作。
    pub action: Option<String>,
    /// 结果。
    pub result: Option<String>,
    /// 来源 IP。
    pub source_ip: Option<String>,
    /// User-Agent。
    pub user_agent: Option<String>,
    /// 会话身份。
    pub session_id: Option<String>,
    /// 执行身份。
    pub execution_id: Option<String>,
    /// 关联链。
    pub correlation_id: Option<String>,
    /// 数据分类。
    pub data_classification: Option<String>,
    /// 风险等级。
    pub risk_level: Option<String>,
    /// 上下文 JSON。
    pub context_json: Option<String>,
}

/// 审计端口（ARCH-012 §13 `audit_events` 表）。
///
/// 完整性保护：只支持 INSERT，不支持 UPDATE/DELETE。
pub trait AuditRepository: Send + Sync {
    /// 记录审计事件（不可修改/删除）。
    fn record(&self, event: &AuditEventRecord) -> RepositoryResult<()>;
    /// 按身份读取。
    fn get(&self, event_id: &str) -> RepositoryResult<Option<AuditEventRecord>>;
    /// 按类型查询。
    fn query_by_type(
        &self,
        event_type: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<AuditEventRecord>>;
    /// 按主体查询。
    fn query_by_principal(
        &self,
        principal_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<AuditEventRecord>>;
}
