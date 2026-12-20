//! 凭据端口（MLT-ARCH-011 §5、ARCH-012 §4/§5；完整 P0 收口 B03 第 2 项）。
//!
//! 本端口只承载**可公开存储的凭据元数据**：验证子串摘要、签发/轮换时间、撤销状态。
//! 明文口令、API Token、OIDC 断言等原始秘密**绝不进入本层**——认证子系统在校验成功后
//! 只把 [`CredentialRecord::secret_digest`]（摘要十六进制）落库，验证时以摘要比对，
//! 不回读明文（`modlattice-security::authentication` 的 `BearerToken::digest` 同口径）。

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 凭据记录：`secret_digest` 是唯一可落库的秘密派生物，其余为生命周期元数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialRecord {
    /// 凭据身份。
    pub credential_id: String,
    /// 归属主体。
    pub principal_id: String,
    /// 凭据类型（`PASSWORD` / `API_TOKEN` / `OIDC` 等，词表由安全层持有）。
    pub method: String,
    /// 验证子串的摘要十六进制——绝不存原始秘密。
    pub secret_digest: String,
    /// 生命周期状态（`ACTIVE` / `REVOKED`）。
    pub lifecycle_status: String,
    /// 创建时间。
    pub created_at: String,
    /// 轮换时间（未轮换为空）。
    pub rotated_at: Option<String>,
}

/// 凭据端口（ARCH-011 §5，本地/服务端共用；服务端由 B10 迁移到 PG）。
pub trait CredentialRepository: Send + Sync {
    /// 登记凭据（摘要冲突应返回 `AlreadyExists`）。
    fn create(&self, record: &CredentialRecord) -> RepositoryResult<()>;
    /// 按凭据身份读取。
    fn get(&self, credential_id: &str) -> RepositoryResult<Option<CredentialRecord>>;
    /// 按验证子串摘要定位活动凭据——认证路径的核心查询，命中即可确认身份，不返回明文。
    fn find_active_by_digest(
        &self,
        secret_digest: &str,
    ) -> RepositoryResult<Option<CredentialRecord>>;
    /// 列出某主体的凭据（不含明文）。
    fn list_for_principal(
        &self,
        principal_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<CredentialRecord>>;
    /// 轮换验证子串摘要并记录时间；返回受影响行数。
    fn rotate_digest(
        &self,
        credential_id: &str,
        new_digest: &str,
        rotated_at: &str,
    ) -> RepositoryResult<usize>;
    /// 撤销凭据（置 `REVOKED`）；返回受影响行数。
    fn revoke(&self, credential_id: &str) -> RepositoryResult<usize>;
}
