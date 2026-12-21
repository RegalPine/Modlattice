#![allow(clippy::unwrap_used, clippy::expect_used)]
//! B10 §352／§354：真实 PostgreSQL 17 conformance（DSN 门控）。
//!
//! 需要环境：
//! - `MODLATTICE_PG_DSN`：超级用户管理连接（跑迁移、种租户）。
//! - `MODLATTICE_PG_APP_DSN`：非超级用户 `mlt_app` 连接（验证 RLS 生效）。
//! - `MODLATTICE_PG_CA`：服务端证书 PEM（TLS 校验用）。
//!
//! 缺任一配置时打印 `NOT_EXECUTED` 并直接返回，**不降级为通过**（对齐计划 §94）。

use std::sync::Arc;
use std::time::Duration;

use modlattice_kernel::TenantId;
use modlattice_repository::RepositoryError;
use modlattice_storage_postgres::{
    LedgerRow, MIGRATIONS, PgStore, PostgresConfig, PostgresPool, checksum, current_version,
    ledger, with_tenant,
};

fn dsn_or_skip(var: &str) -> Option<String> {
    match std::env::var(var) {
        Ok(value) if !value.is_empty() => Some(value),
        _ => {
            eprintln!("NOT_EXECUTED：未配置 {var}（B10 PG17 conformance 需要真实实例）");
            None
        }
    }
}

fn admin_pool() -> Option<Arc<PostgresPool>> {
    let dsn = dsn_or_skip("MODLATTICE_PG_DSN")?;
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

fn app_pool() -> Option<Arc<PostgresPool>> {
    let dsn = dsn_or_skip("MODLATTICE_PG_APP_DSN")?;
    let mut config = PostgresConfig::new(dsn);
    config.connection_timeout = Duration::from_secs(10);
    if let Some(ca) = std::env::var_os("MODLATTICE_PG_CA") {
        config.root_certificate_pem = Some(std::fs::read(ca).expect("读 CA"));
    }
    Some(Arc::new(
        PostgresPool::connect(config).expect("连接 PG17 应用端"),
    ))
}

/// 以超级用户重建核心表，返回一个可复位的干净起点。
fn reset_schema(admin: &PostgresPool) {
    let mut c = admin.get_control().unwrap();
    c.batch_execute(
        "DROP TABLE IF EXISTS models CASCADE;
         DROP TABLE IF EXISTS artifacts CASCADE;
         DROP TABLE IF EXISTS workspaces CASCADE;
         DROP TABLE IF EXISTS journal_entries CASCADE;
         DROP TABLE IF EXISTS validation_results CASCADE;
         DROP TABLE IF EXISTS schemas CASCADE;
         DROP TABLE IF EXISTS prototype_mappings CASCADE;
         DROP TABLE IF EXISTS model_mappings CASCADE;
         DROP TABLE IF EXISTS traces CASCADE;
         DROP TABLE IF EXISTS provenance_sources CASCADE;
         DROP TABLE IF EXISTS provenance_records CASCADE;
         DROP TABLE IF EXISTS projects CASCADE;
         DROP TABLE IF EXISTS tenants CASCADE;
         DROP TABLE IF EXISTS schema_migrations CASCADE;",
    )
    .unwrap();
}

fn version_is_17(admin: &PostgresPool) {
    let mut c = admin.get_control().unwrap();
    let v: i32 = c
        .query_one("SELECT current_setting('server_version_num')::integer", &[])
        .unwrap()
        .get(0);
    assert_eq!(v / 10000, 17, "验收基线必须为 PostgreSQL 17，实际 {v}");
}

#[test]
fn migration_applies_idempotent_and_detects_tamper() {
    let Some(admin) = admin_pool() else { return };
    version_is_17(&admin);
    reset_schema(&admin);
    let store = PgStore::new(Arc::clone(&admin));

    let first = store.migrate().unwrap();
    let all_versions: Vec<u32> = MIGRATIONS.iter().map(|m| m.version).collect();
    let highest = *all_versions.last().unwrap();
    assert_eq!(first.applied, all_versions, "空库必须按序应用全部迁移");
    assert!(first.skipped.is_empty());

    // 二次应用：全部跳过、无变更（幂等）。
    let again = store.migrate().unwrap();
    assert!(again.is_noop(), "重复应用必须 noop：{again:?}");
    assert_eq!(again.skipped, all_versions);
    assert_eq!(
        current_version(&mut admin.get_control().unwrap()).unwrap(),
        highest
    );

    let rows: Vec<LedgerRow> = ledger(&mut admin.get_control().unwrap()).unwrap();
    assert_eq!(rows.len(), MIGRATIONS.len());
    assert_eq!(rows[0].checksum, checksum(MIGRATIONS[0].sql));

    // 改写已发布脚本 → 账本摘要与当前摘要不符 → MigrationFailure。
    {
        let mut c = admin.get_control().unwrap();
        c.execute(
            "UPDATE schema_migrations SET checksum = $1 WHERE version = 1",
            &[&"0".repeat(64)],
        )
        .unwrap();
    }
    let err = store.migrate().expect_err("改写必须被拦下");
    assert!(
        matches!(err, RepositoryError::MigrationFailure { .. }),
        "{err:?}"
    );
    assert!(err.to_string().contains("被改写"), "{err}");

    // 复原以便后续用例。
    reset_schema(&admin);
}

#[test]
fn concurrent_migrations_are_serialized_by_advisory_lock() {
    let Some(admin) = admin_pool() else { return };
    reset_schema(&admin);
    let store = PgStore::new(Arc::clone(&admin));
    // 先落一次结构，令并发的第二次 migrate 走「已应用」路径以证明锁内校验一致。
    store.migrate().unwrap();

    let mut threads = Vec::new();
    for _ in 0..4 {
        let pool = PgStore::new(Arc::clone(&admin));
        threads.push(std::thread::spawn(move || pool.migrate()));
    }
    let mut applied_total = 0usize;
    for t in threads {
        let report = t.join().unwrap().expect("并发迁移不得因竞争失败");
        applied_total += report.applied.len();
    }
    // 全部并发都应判定「已应用」→ 无重复应用、无失败；账本仍只有 1 行。
    assert_eq!(applied_total, 0, "并发不得重复应用迁移");
    let rows = ledger(&mut admin.get_control().unwrap()).unwrap();
    assert_eq!(rows.iter().filter(|r| r.version == 1).count(), 1);
    reset_schema(&admin);
}

#[test]
fn tenant_isolation_rls_and_cas() {
    let Some(admin) = admin_pool() else { return };
    if std::env::var("MODLATTICE_PG_APP_DSN")
        .unwrap_or_default()
        .is_empty()
    {
        eprintln!("NOT_EXECUTED：未配置 MODLATTICE_PG_APP_DSN（RLS 需非超级用户角色）");
        return;
    }
    reset_schema(&admin);
    // 迁移创建 mlt_app 角色后才能以应用身份连接。
    PgStore::new(Arc::clone(&admin)).migrate().unwrap();
    let app = app_pool().expect("已配置 APP_DSN");

    let a = TenantId::parse("tenant_a").unwrap();
    let b = TenantId::parse("tenant_b").unwrap();

    // 控制平面种租户 + 各建一个项目（超级用户写，绕过 RLS 仅用于夹具）。
    {
        let mut c = admin.get_control().unwrap();
        c.execute(
            "INSERT INTO tenants(tenant_id) VALUES ($1),($2)",
            &[&a.as_str(), &b.as_str()],
        )
        .unwrap();
        c.execute(
            "INSERT INTO projects(project_id,tenant_id,name) VALUES ('pa',$1,'pA'),('pb',$2,'pB')",
            &[&a.as_str(), &b.as_str()],
        )
        .unwrap();
    }

    // 无租户上下文的会话：读不到任何业务行（fail-closed）。
    {
        let mut c = app.get_business().unwrap();
        let n: i64 = c
            .query_one("SELECT count(*) FROM projects", &[])
            .unwrap()
            .get(0);
        assert_eq!(n, 0, "未 SET app.tenant_id 的会话不得看到任何行");
    }

    // 租户 A 只能看到自己的项目。
    let a_visible: Vec<String> = {
        let mut c = app.get_business().unwrap();
        with_tenant(&mut c, &a, |tx, _| {
            let rows = tx
                .query("SELECT name FROM projects ORDER BY name", &[])
                .unwrap();
            Ok(rows.into_iter().map(|r| r.get(0)).collect::<Vec<String>>())
        })
        .unwrap()
    };
    assert_eq!(
        a_visible,
        vec!["pA".to_string()],
        "A 只应看到 pA：{a_visible:?}"
    );

    // 租户 B 只能看到自己的项目。
    let b_visible: Vec<String> = {
        let mut c = app.get_business().unwrap();
        with_tenant(&mut c, &b, |tx, _| {
            let rows = tx
                .query("SELECT name FROM projects ORDER BY name", &[])
                .unwrap();
            Ok(rows.into_iter().map(|r| r.get(0)).collect::<Vec<String>>())
        })
        .unwrap()
    };
    assert_eq!(
        b_visible,
        vec!["pB".to_string()],
        "B 只应看到 pB：{b_visible:?}"
    );

    // 跨租户读指定他租主键 → RLS 隐藏，命中 0 行。
    let cross: Option<String> = {
        let mut c = app.get_business().unwrap();
        with_tenant(&mut c, &a, |tx, _| {
            Ok(tx
                .query_opt("SELECT name FROM projects WHERE project_id = 'pb'", &[])
                .unwrap()
                .map(|r| r.get(0)))
        })
        .unwrap()
    };
    assert!(cross.is_none(), "A 不得读到 B 的 pb：{cross:?}");

    // 跨租户写（把项目改到别的租户）→ WITH CHECK 违反，事务失败。
    let bad_write = {
        let mut c = app.get_business().unwrap();
        with_tenant(&mut c, &a, |tx, _| {
            tx.execute(
                "UPDATE projects SET tenant_id = 'tenant_b' WHERE project_id = 'pa'",
                &[],
            )
            .map_err(|e| RepositoryError::storage(e.to_string()))?;
            Ok(())
        })
    };
    assert!(
        bad_write.is_err(),
        "把 A 的行改到 B 的租户必须被 RLS WITH CHECK 拒绝"
    );

    // 同租户唯一约束冲突（name 在租户内唯一）。
    let dup = {
        let mut c = app.get_business().unwrap();
        with_tenant(&mut c, &a, |tx, tenant| {
            tx.execute(
                "INSERT INTO projects(project_id,tenant_id,name) VALUES ('pa2',$1,'pA')",
                &[&tenant.as_str()],
            )
            .map_err(|e| RepositoryError::storage(e.to_string()))?;
            Ok(())
        })
    };
    assert!(dup.is_err(), "租户内重名必须触发唯一冲突");

    // CAS：模型状态以 expected 摘要守护，只有匹配的那次更新成功。
    {
        let mut c = app.get_business().unwrap();
        with_tenant(&mut c, &a, |tx, tenant| {
            tx.execute(
                "INSERT INTO models(model_id,tenant_id,layer,canonical_digest) VALUES ('m1',$1,'domain','d0')",
                &[&tenant.as_str()],
            )
            .unwrap();
            Ok(())
        })
        .unwrap();
    }
    let cas = {
        let mut c = app.get_business().unwrap();
        with_tenant(&mut c, &a, |tx, _| {
            let n = tx
                .execute(
                    "UPDATE models SET canonical_digest='d1' WHERE model_id='m1' AND canonical_digest='d0'",
                    &[],
                )
                .unwrap();
            Ok(n)
        })
        .unwrap()
    };
    assert_eq!(cas, 1, "CAS 首次匹配应更新 1 行");
    let cas_again = {
        let mut c = app.get_business().unwrap();
        with_tenant(&mut c, &a, |tx, _| {
            let n = tx
                .execute(
                    "UPDATE models SET canonical_digest='d2' WHERE model_id='m1' AND canonical_digest='d0'",
                    &[],
                )
                .unwrap();
            Ok(n)
        })
        .unwrap()
    };
    assert_eq!(cas_again, 0, "CAS 摘要过期应更新 0 行");

    reset_schema(&admin);
}
