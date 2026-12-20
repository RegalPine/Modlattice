//! 角色分配端口（MLT-ARCH-012 §6）。

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 角色分配记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleAssignmentRecord {
    /// 分配身份。
    pub assignment_id: String,
    /// 主体身份。
    pub principal_id: String,
    /// 角色。
    pub role: String,
    /// 范围。
    pub scope: String,
    /// 授予时间。
    pub granted_at: String,
    /// 过期时间。
    pub expires_at: Option<String>,
}

/// 角色分配端口（ARCH-012 §6 `role_assignments` 表）。
pub trait RoleAssignmentRepository: Send + Sync {
    /// 分配角色。
    fn assign(&self, record: &RoleAssignmentRecord) -> RepositoryResult<()>;
    /// 撤销角色。
    fn revoke(&self, assignment_id: &str) -> RepositoryResult<usize>;
    /// 列出某主体的角色。
    fn list_for_principal(
        &self,
        principal_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<RoleAssignmentRecord>>;
    /// 列出某范围的分配。
    fn list_for_resource(
        &self,
        scope: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<RoleAssignmentRecord>>;
}
