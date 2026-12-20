//! 租户端口（MLT-ARCH-011 §5、ARCH-013 §5；完整 P0 收口 B03 第 2 项）。
//!
//! 租户是**数据隔离边界**：`TenantId` 由内核定义（`modlattice-kernel::TenantId`），
//! 本端口只管理租户自身的生命周期与显示信息。跨租户隔离的执行/资产过滤在存储层
//! 以 `tenant_id` 列 + 行级过滤落实（本地 SQLite 单租户，服务端 PG/RLS 属 B10）。

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 租户记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantRecord {
    /// 租户身份（内核 `TenantId` 的文本形态，字符集已受限）。
    pub tenant_id: String,
    /// 显示名称。
    pub display_name: String,
    /// 生命周期状态（`ACTIVE` / `SUSPENDED`）。
    pub lifecycle_status: String,
    /// 创建时间。
    pub created_at: String,
}

/// 租户端口（ARCH-011 §5）。
pub trait TenantRepository: Send + Sync {
    /// 创建租户（身份重复应返回 `AlreadyExists`）。
    fn create(&self, record: &TenantRecord) -> RepositoryResult<()>;
    /// 按身份读取。
    fn get(&self, tenant_id: &str) -> RepositoryResult<Option<TenantRecord>>;
    /// 更新生命周期状态；返回受影响行数。
    fn update_status(&self, tenant_id: &str, status: &str) -> RepositoryResult<usize>;
    /// 列出全部租户（显式分页，禁无限制动态查询）。
    fn list(&self, page: Page) -> RepositoryResult<PageOf<TenantRecord>>;
}
