#![allow(clippy::unwrap_used, clippy::expect_used)]
//! B10 §343／§354：身份与安全端口的真实 PostgreSQL 17 conformance（DSN 门控）。
//!
//! 逐一验证 `PgRepositories` 的 Tenant／Credential／Principal／RoleAssignment 四端口
//! 在真库上的往返、唯一冲突、外键、分页与生命周期语义，对齐 SQLite 权威同名测试。
//!
//! 仅需 `MODLATTICE_PG_DSN`（控制平面身份端口经 admin 连接）；缺配置打印 `NOT_EXECUTED`
//! 直接返回，**不降级为通过**（对齐计划 §94）。连真库须 `--test-threads=1`。

use std::sync::Arc;
use std::time::Duration;

use modlattice_repository::{
    CredentialRecord, CredentialRepository, Page, PrincipalRecord, PrincipalRepository,
    RepositoryError, RoleAssignmentRecord, RoleAssignmentRepository, TenantRecord,
    TenantRepository,
};
use modlattice_storage_postgres::{PgRepositories, PgStore, PostgresConfig, PostgresPool};

fn admin_pool() -> Option<Arc<PostgresPool>> {
    let dsn = match std::env::var("MODLATTICE_PG_DSN") {
        Ok(value) if !value.is_empty() => value,
        _ => {
            eprintln!("NOT_EXECUTED：未配置 MODLATTICE_PG_DSN（身份端口 conformance 需真实 PG17）");
            return None;
        }
    };
    let mut config = PostgresConfig::new(dsn);
    config.connection_timeout = Duration::from_secs(10);
    config.statement_timeout = Duration::from_secs(10);
    if let Some(ca) = std::env::var_os("MODLATTICE_PG_CA") {
        config.root_certificate_pem = Some(std::fs::read(ca).expect("读 CA"));
    }
    Some(Arc::new(
        PostgresPool::connect(config).expect("连接 PG17 管理端"),
    ))
}

/// 复位全部结构表后重放迁移，断言服务端确为 PG 17，返回可直接用的身份端口。
fn reset_and_migrate(admin: &Arc<PostgresPool>) -> PgRepositories {
    {
        let mut c = admin.get_control().unwrap();
        let version: i32 = c
            .query_one("SELECT current_setting('server_version_num')::integer", &[])
            .unwrap()
            .get(0);
        assert_eq!(
            version / 10000,
            17,
            "验收基线必须为 PostgreSQL 17，实际 {version}"
        );
        c.batch_execute(
            "DROP TABLE IF EXISTS credentials CASCADE;
             DROP TABLE IF EXISTS role_assignments CASCADE;
             DROP TABLE IF EXISTS principals CASCADE;
             DROP TABLE IF EXISTS models CASCADE;
             DROP TABLE IF EXISTS projects CASCADE;
             DROP TABLE IF EXISTS tenants CASCADE;
             DROP TABLE IF EXISTS schema_migrations CASCADE;",
        )
        .unwrap();
    }
    PgStore::new(Arc::clone(admin)).migrate().unwrap();
    PgRepositories::new(Arc::clone(admin))
}

fn tenant(id: &str, name: &str) -> TenantRecord {
    TenantRecord {
        tenant_id: id.to_string(),
        display_name: name.to_string(),
        lifecycle_status: "ACTIVE".to_string(),
        created_at: "2026-01-01T00:00:00Z".to_string(),
    }
}

fn principal(id: &str) -> PrincipalRecord {
    PrincipalRecord {
        principal_id: id.to_string(),
        principal_type: "USER".to_string(),
        display_name: "测试主体".to_string(),
        lifecycle_status: "ACTIVE".to_string(),
        authentication_method: Some("PASSWORD".to_string()),
        created_at: "2026-01-01T00:00:00Z".to_string(),
    }
}

fn credential(principal: &str, digest: &str) -> CredentialRecord {
    CredentialRecord {
        credential_id: format!("cred-{digest}"),
        principal_id: principal.to_string(),
        method: "API_TOKEN".to_string(),
        secret_digest: digest.to_string(),
        lifecycle_status: "ACTIVE".to_string(),
        created_at: "2026-01-01T00:00:00Z".to_string(),
        rotated_at: None,
    }
}

fn role(id: &str, principal: &str, scope: &str) -> RoleAssignmentRecord {
    RoleAssignmentRecord {
        assignment_id: id.to_string(),
        principal_id: principal.to_string(),
        role: "ADMIN".to_string(),
        scope: scope.to_string(),
        granted_at: "2026-01-01T00:00:00Z".to_string(),
        expires_at: None,
    }
}

#[test]
fn tenant_lifecycle_roundtrip() {
    let Some(admin) = admin_pool() else { return };
    let store = reset_and_migrate(&admin);
    let page = Page::new(0, 10).unwrap();
    assert!(
        TenantRepository::list(&store, page)
            .unwrap()
            .items
            .is_empty()
    );

    TenantRepository::create(&store, &tenant("acme", "Acme")).unwrap();
    let dup = TenantRepository::create(&store, &tenant("acme", "Dup")).unwrap_err();
    assert!(
        matches!(dup, RepositoryError::AlreadyExists { .. }),
        "重复租户身份必须冲突：{dup:?}"
    );

    assert_eq!(
        TenantRepository::update_status(&store, "acme", "SUSPENDED").unwrap(),
        1
    );
    let loaded = TenantRepository::get(&store, "acme").unwrap().unwrap();
    assert_eq!(loaded.lifecycle_status, "SUSPENDED");
    assert_eq!(loaded.display_name, "Acme");
    assert_eq!(TenantRepository::list(&store, page).unwrap().items.len(), 1);
    // 不存在的租户读取返回 None，不误报为已存在。
    assert!(TenantRepository::get(&store, "ghost").unwrap().is_none());
}

#[test]
fn credential_roundtrip_and_locate_by_digest() {
    let Some(admin) = admin_pool() else { return };
    let store = reset_and_migrate(&admin);
    PrincipalRepository::create(&store, &principal("p-1")).unwrap();
    CredentialRepository::create(&store, &credential("p-1", "aaa")).unwrap();

    let loaded = CredentialRepository::get(&store, "cred-aaa")
        .unwrap()
        .unwrap();
    assert_eq!(loaded.secret_digest, "aaa");
    assert_eq!(loaded.rotated_at, None);

    let hit = CredentialRepository::find_active_by_digest(&store, "aaa")
        .unwrap()
        .expect("活动摘要可命中");
    assert_eq!(hit.principal_id, "p-1");
}

#[test]
fn revoked_credential_is_not_located_by_digest() {
    let Some(admin) = admin_pool() else { return };
    let store = reset_and_migrate(&admin);
    PrincipalRepository::create(&store, &principal("p-2")).unwrap();
    CredentialRepository::create(&store, &credential("p-2", "bbb")).unwrap();
    assert_eq!(CredentialRepository::revoke(&store, "cred-bbb").unwrap(), 1);
    assert!(
        CredentialRepository::find_active_by_digest(&store, "bbb")
            .unwrap()
            .is_none()
    );
    // 二次撤销不命中活动行。
    assert_eq!(CredentialRepository::revoke(&store, "cred-bbb").unwrap(), 0);
}

#[test]
fn duplicate_active_digest_is_rejected() {
    let Some(admin) = admin_pool() else { return };
    let store = reset_and_migrate(&admin);
    PrincipalRepository::create(&store, &principal("p-3")).unwrap();
    CredentialRepository::create(&store, &credential("p-3", "ccc")).unwrap();
    let other = CredentialRecord {
        credential_id: "cred-other".to_string(),
        ..credential("p-3", "ccc")
    };
    let err = CredentialRepository::create(&store, &other).unwrap_err();
    assert!(
        matches!(err, RepositoryError::AlreadyExists { .. }),
        "同一活动摘要必须冲突：{err:?}"
    );
}

#[test]
fn rotate_updates_digest_and_blocks_stale_lookup() {
    let Some(admin) = admin_pool() else { return };
    let store = reset_and_migrate(&admin);
    PrincipalRepository::create(&store, &principal("p-4")).unwrap();
    CredentialRepository::create(&store, &credential("p-4", "old")).unwrap();
    let n = CredentialRepository::rotate_digest(&store, "cred-old", "new", "2026-02-01T00:00:00Z")
        .unwrap();
    assert_eq!(n, 1);
    assert!(
        CredentialRepository::find_active_by_digest(&store, "old")
            .unwrap()
            .is_none()
    );
    let after = CredentialRepository::find_active_by_digest(&store, "new")
        .unwrap()
        .unwrap();
    assert_eq!(after.rotated_at.as_deref(), Some("2026-02-01T00:00:00Z"));
}

#[test]
fn credential_requires_existing_principal() {
    let Some(admin) = admin_pool() else { return };
    let store = reset_and_migrate(&admin);
    // 无主体的凭据必须被外键拒绝——不静默写入孤儿身份；不得误判为 AlreadyExists。
    let err = CredentialRepository::create(&store, &credential("ghost", "ddd")).unwrap_err();
    assert!(
        matches!(err, RepositoryError::StorageFailure { .. }),
        "缺主体应触发外键约束而非唯一冲突：{err:?}"
    );
}

#[test]
fn principal_crud_and_find_by_type() {
    let Some(admin) = admin_pool() else { return };
    let store = reset_and_migrate(&admin);
    let page = Page::new(0, 10).unwrap();
    PrincipalRepository::create(&store, &principal("u-1")).unwrap();
    let mut svc = principal("s-1");
    svc.principal_type = "SERVICE".to_string();
    PrincipalRepository::create(&store, &svc).unwrap();

    let loaded = PrincipalRepository::get(&store, "u-1").unwrap().unwrap();
    assert_eq!(loaded.principal_type, "USER");
    assert_eq!(loaded.authentication_method.as_deref(), Some("PASSWORD"));

    let users = PrincipalRepository::find_by_type(&store, "USER", page).unwrap();
    assert_eq!(users.items.len(), 1);
    assert_eq!(users.items[0].principal_id, "u-1");

    assert_eq!(
        PrincipalRepository::update_status(&store, "s-1", "DISABLED").unwrap(),
        1
    );
    assert_eq!(
        PrincipalRepository::list(&store, page).unwrap().items.len(),
        2
    );
}

#[test]
fn role_assignment_lifecycle() {
    let Some(admin) = admin_pool() else { return };
    let store = reset_and_migrate(&admin);
    let page = Page::new(0, 10).unwrap();
    PrincipalRepository::create(&store, &principal("p-role")).unwrap();
    RoleAssignmentRepository::assign(&store, &role("ra-1", "p-role", "project:x")).unwrap();
    // 同 assignment_id 重复分配 → 唯一冲突。
    let dup =
        RoleAssignmentRepository::assign(&store, &role("ra-1", "p-role", "project:y")).unwrap_err();
    assert!(
        matches!(dup, RepositoryError::AlreadyExists { .. }),
        "{dup:?}"
    );

    let for_principal =
        RoleAssignmentRepository::list_for_principal(&store, "p-role", page).unwrap();
    assert_eq!(for_principal.items.len(), 1);
    let for_scope = RoleAssignmentRepository::list_for_resource(&store, "project:x", page).unwrap();
    assert_eq!(for_scope.items.len(), 1);
    assert_eq!(for_scope.items[0].role, "ADMIN");

    assert_eq!(RoleAssignmentRepository::revoke(&store, "ra-1").unwrap(), 1);
    assert!(
        RoleAssignmentRepository::list_for_principal(&store, "p-role", page)
            .unwrap()
            .items
            .is_empty()
    );
    // 二次撤销不命中。
    assert_eq!(RoleAssignmentRepository::revoke(&store, "ra-1").unwrap(), 0);
}
