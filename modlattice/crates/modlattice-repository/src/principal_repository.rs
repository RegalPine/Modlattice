//! 主体端口（MLT-ARCH-012 §4）。

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 主体记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrincipalRecord {
    /// 主体身份。
    pub principal_id: String,
    /// 主体类型。
    pub principal_type: String,
    /// 显示名称。
    pub display_name: String,
    /// 生命周期状态。
    pub lifecycle_status: String,
    /// 认证方式。
    pub authentication_method: Option<String>,
    /// 创建时间。
    pub created_at: String,
}

/// 主体端口（ARCH-012 §4 `principals` 表）。
pub trait PrincipalRepository: Send + Sync {
    /// 创建主体。
    fn create(&self, record: &PrincipalRecord) -> RepositoryResult<()>;
    /// 按身份读取。
    fn get(&self, principal_id: &str) -> RepositoryResult<Option<PrincipalRecord>>;
    /// 按类型查找。
    fn find_by_type(
        &self,
        principal_type: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<PrincipalRecord>>;
    /// 更新状态。
    fn update_status(&self, principal_id: &str, status: &str) -> RepositoryResult<usize>;
    /// 列表。
    fn list(&self, page: Page) -> RepositoryResult<PageOf<PrincipalRecord>>;
}
