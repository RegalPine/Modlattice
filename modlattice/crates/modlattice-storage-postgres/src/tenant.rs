//! 租户数据隔离（ARCH-013 §5）。
//!
//! P0 采用行级隔离：所有领域表包含 `tenant_id` 列，
//! 查询层强制注入租户过滤条件，确保跨租户访问被拒绝。
//! `TenantId` 由内核定义（B03），本模块再导出以保持旧路径兼容。

/// 租户标识：内核定义，此处再导出（完整 P0 收口 B03）。
pub use modlattice_kernel::TenantId;

/// 租户隔离上下文。
///
/// 每次数据库操作必须携带此上下文，确保查询被限制在正确的租户范围内。
#[derive(Debug, Clone)]
pub struct TenantIsolationContext {
    /// 当前租户。
    tenant_id: TenantId,
}

impl TenantIsolationContext {
    /// 创建租户隔离上下文。
    #[must_use]
    pub fn new(tenant_id: TenantId) -> Self {
        Self { tenant_id }
    }

    /// 获取当前租户 ID。
    #[must_use]
    pub fn tenant_id(&self) -> &TenantId {
        &self.tenant_id
    }

    /// 生成 SQL WHERE 子句片段（租户过滤）。
    /// `TenantId` 已通过字符集校验，不需要转义；此处保留单引号包裹以兼容参数化外的调用点。
    #[must_use]
    pub fn where_clause(&self) -> String {
        format!("tenant_id = '{}'", self.tenant_id.as_str())
    }
}

/// 跨租户访问拒绝错误。
#[derive(Debug)]
pub struct CrossTenantAccess {
    /// 尝试访问的租户。
    pub attempted_tenant: TenantId,
    /// 当前上下文的租户。
    pub context_tenant: TenantId,
}

impl std::fmt::Display for CrossTenantAccess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Cross-tenant access denied: attempted '{}' but context is '{}'",
            self.attempted_tenant, self.context_tenant
        )
    }
}

impl std::error::Error for CrossTenantAccess {}

/// 验证资源访问是否在租户隔离范围内。
///
/// # Errors
///
/// 如果资源的租户 ID 与当前上下文不匹配，返回 `CrossTenantAccess`。
pub fn verify_tenant_access(
    context: &TenantIsolationContext,
    resource_tenant: &TenantId,
) -> Result<(), CrossTenantAccess> {
    if context.tenant_id() == resource_tenant {
        Ok(())
    } else {
        Err(CrossTenantAccess {
            attempted_tenant: resource_tenant.clone(),
            context_tenant: context.tenant_id().clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn tenant_id_display() {
        let id = TenantId::parse("tenant-001").unwrap();
        assert_eq!(id.to_string(), "tenant-001");
    }

    #[test]
    fn where_clause_uses_safe_id() {
        let ctx = TenantIsolationContext::new(TenantId::parse("acme_corp").unwrap());
        assert_eq!(ctx.where_clause(), "tenant_id = 'acme_corp'");
    }

    #[test]
    fn verify_access_same_tenant() {
        let ctx = TenantIsolationContext::new(TenantId::parse("t1").unwrap());
        let result = verify_tenant_access(&ctx, &TenantId::parse("t1").unwrap());
        assert!(result.is_ok());
    }

    #[test]
    fn verify_access_different_tenant_rejected() {
        let ctx = TenantIsolationContext::new(TenantId::parse("t1").unwrap());
        let result = verify_tenant_access(&ctx, &TenantId::parse("t2").unwrap());
        assert!(result.is_err());
    }
}
