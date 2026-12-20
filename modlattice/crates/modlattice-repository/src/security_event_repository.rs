//! 安全事件端口（MLT-ARCH-012 §13.4）。

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 安全事件记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityEventRecord {
    /// 事件身份。
    pub event_id: String,
    /// 事件类型。
    pub event_type: String,
    /// 严重度。
    pub severity: String,
    /// 时间戳。
    pub timestamp: String,
    /// 主体身份。
    pub principal_id: Option<String>,
    /// 描述。
    pub description: String,
    /// 来源 IP。
    pub source_ip: Option<String>,
    /// 关联审计事件。
    pub audit_event_id: Option<String>,
    /// 响应动作。
    pub response_action: Option<String>,
}

/// 安全事件端口（ARCH-012 §13.4 `security_events` 表）。
pub trait SecurityEventRepository: Send + Sync {
    /// 记录安全事件。
    fn record(&self, event: &SecurityEventRecord) -> RepositoryResult<()>;
    /// 按身份读取。
    fn get(&self, event_id: &str) -> RepositoryResult<Option<SecurityEventRecord>>;
    /// 按严重度查询。
    fn query_by_severity(
        &self,
        severity: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<SecurityEventRecord>>;
}
