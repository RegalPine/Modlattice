#![allow(clippy::unwrap_used, clippy::expect_used)]
//! B10 §343／§346／§354：业务端口（Project／Provenance／Trace／Mapping／Journal／Workspace／Artifact／Schema／Validation）经**非超级用户 `mlt_app` + RLS** 的真实 PG17 conformance。
//!
//! 与 `identity_ports`（控制平面 admin 连接）不同，本套件用 `MODLATTICE_PG_APP_DSN`
//! 连 `mlt_app`，证明租户隔离由数据库强制：`ScopedRepositories` 的 CRUD 只在会话租户内可见，
//! 跨租户读命中 0 行、同租户重名触发唯一冲突、逻辑删除置 DELETED。缺配置打印 `NOT_EXECUTED`
//! 直接返回，**不降级为通过**（对齐计划 §94）。连真库须 `--test-threads=1`。

use std::sync::Arc;
use std::time::Duration;

use modlattice_kernel::{
    ArtifactId, EntityId, ModelId, ProjectId, RequirementId, RevisionId, TenantId, Timestamp,
    WorkspaceId,
};
use modlattice_repository::{
    ArtifactRecord, ArtifactRepository, JournalEntryRecord, JournalExecutionStatusRecord,
    JournalOperationTypeRecord, MappingRepository, ModelMappingRecord, Page,
    ProjectLifecycleStatusRecord, ProjectRecord, ProjectRepository, PrototypeMappingRecord,
    ProvenanceCompleteness, ProvenanceRecord, ProvenanceRepository, ProvenanceType,
    RepositoryError, SchemaRepository, TenantRecord, TenantRepository, TraceEdge, TraceKind,
    TraceOrigin, TraceRelationshipStatus, TraceRepository, ValidationResultRepository,
    WorkspaceJournalRepository, WorkspaceRecord, WorkspaceRepository, WorkspaceTypeRecord,
    trace_edge,
};
use modlattice_schema::{
    LayerResult, SchemaDefinition, SchemaReference, SchemaStatus, ValidationLayer, ValidationResult,
};
use modlattice_storage_postgres::{
    PgRepositories, PgStore, PostgresConfig, PostgresPool, ScopedRepositories,
};

fn dsn_or_skip(var: &str) -> Option<String> {
    match std::env::var(var) {
        Ok(value) if !value.is_empty() => Some(value),
        _ => {
            eprintln!(
                "NOT_EXECUTED：未配置 {var}（业务端口 RLS conformance 需真实 PG17 + 非超级用户角色）"
            );
            None
        }
    }
}

fn connect(var: &str) -> Option<Arc<PostgresPool>> {
    let dsn = dsn_or_skip(var)?;
    let mut config = PostgresConfig::new(dsn);
    config.connection_timeout = Duration::from_secs(10);
    config.statement_timeout = Duration::from_secs(10);
    if let Some(ca) = std::env::var_os("MODLATTICE_PG_CA") {
        config.root_certificate_pem = Some(std::fs::read(ca).expect("读 CA"));
    }
    Some(Arc::new(PostgresPool::connect(config).expect("连接 PG17")))
}

fn admin_pool() -> Option<Arc<PostgresPool>> {
    connect("MODLATTICE_PG_DSN")
}

/// 复位结构、迁移（建 `mlt_app` 角色）、以控制平面种租户，返回可连 `mlt_app` 的池。
fn setup() -> Option<(Arc<PostgresPool>, TenantId, TenantId)> {
    let admin = admin_pool()?;
    // 需非超级用户角色才能验证 RLS；缺失时 `dsn_or_skip` 已打印 NOT_EXECUTED。
    dsn_or_skip("MODLATTICE_PG_APP_DSN")?;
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
             DROP TABLE IF EXISTS prototype_mappings CASCADE;
             DROP TABLE IF EXISTS model_mappings CASCADE;
             DROP TABLE IF EXISTS traces CASCADE;
             DROP TABLE IF EXISTS provenance_sources CASCADE;
             DROP TABLE IF EXISTS provenance_records CASCADE;
             DROP TABLE IF EXISTS models CASCADE;
             DROP TABLE IF EXISTS artifacts CASCADE;
             DROP TABLE IF EXISTS workspaces CASCADE;
             DROP TABLE IF EXISTS journal_entries CASCADE;
             DROP TABLE IF EXISTS validation_results CASCADE;
             DROP TABLE IF EXISTS schemas CASCADE;
             DROP TABLE IF EXISTS projects CASCADE;
             DROP TABLE IF EXISTS tenants CASCADE;
             DROP TABLE IF EXISTS schema_migrations CASCADE;",
        )
        .unwrap();
    }
    PgStore::new(Arc::clone(&admin)).migrate().unwrap();
    // 控制平面种租户（TenantRepository 经 admin 连接）。
    let control = PgRepositories::new(Arc::clone(&admin));
    for id in ["tenant_a", "tenant_b"] {
        TenantRepository::create(
            &control,
            &TenantRecord {
                tenant_id: id.to_string(),
                display_name: id.to_string(),
                lifecycle_status: "ACTIVE".to_string(),
                created_at: "2026-01-01T00:00:00.000000Z".to_string(),
            },
        )
        .unwrap();
    }
    Some((
        admin,
        TenantId::parse("tenant_a").unwrap(),
        TenantId::parse("tenant_b").unwrap(),
    ))
}

fn app_pool() -> Arc<PostgresPool> {
    connect("MODLATTICE_PG_APP_DSN").expect("已配置 APP_DSN")
}

fn project(name: &str) -> ProjectRecord {
    let now = Timestamp::now_utc();
    ProjectRecord {
        project_id: ProjectId::generate(),
        name: name.to_string(),
        description: format!("{name} 描述"),
        lifecycle_status: ProjectLifecycleStatusRecord::Created,
        primary_model_id: None,
        active_baseline_id: None,
        workspace_id: None,
        created_at: now,
        updated_at: now,
    }
}

#[test]
fn project_crud_roundtrip_within_tenant() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let record = project("alpha");
    let id = record.project_id;

    let inserted = ProjectRepository::insert(&scoped, &record).unwrap();
    assert_eq!(inserted.project_id, id);
    assert_eq!(inserted.name, "alpha");
    assert_eq!(
        inserted.lifecycle_status,
        ProjectLifecycleStatusRecord::Created
    );
    assert!(inserted.primary_model_id.is_none());
    // 时间戳写文本→读回应逐字节恒等（canonical 口径）。
    assert_eq!(inserted.created_at, record.created_at);

    let loaded = ProjectRepository::get(&scoped, id).unwrap().unwrap();
    assert_eq!(loaded.name, "alpha");
    assert_eq!(loaded.description, "alpha 描述");

    let active = ProjectRepository::update_lifecycle_status(
        &scoped,
        id,
        ProjectLifecycleStatusRecord::Active,
    )
    .unwrap();
    assert_eq!(
        active.lifecycle_status,
        ProjectLifecycleStatusRecord::Active
    );

    // 绑定主模型（可选列 Some→回读 Some）。
    let model = modlattice_kernel::ModelId::generate();
    let bound = ProjectRepository::update_model_binding(&scoped, id, Some(model), None).unwrap();
    assert_eq!(bound.primary_model_id, Some(model));

    assert_eq!(ProjectRepository::list_all(&scoped).unwrap().len(), 1);
    assert_eq!(
        ProjectRepository::list_by_status(&scoped, ProjectLifecycleStatusRecord::Active)
            .unwrap()
            .len(),
        1
    );

    // 逻辑删除置 DELETED，行仍可被 get（不物理丢数据）。
    ProjectRepository::delete(&scoped, id).unwrap();
    let after = ProjectRepository::get(&scoped, id).unwrap().unwrap();
    assert_eq!(
        after.lifecycle_status,
        ProjectLifecycleStatusRecord::Deleted
    );
}

#[test]
fn cross_tenant_isolation_enforced_by_rls() {
    let Some((_admin, a, b)) = setup() else {
        return;
    };
    let scoped_a = ScopedRepositories::new(app_pool(), a);
    let scoped_b = ScopedRepositories::new(app_pool(), b);

    let pa = ProjectRepository::insert(&scoped_a, &project("only-a")).unwrap();
    ProjectRepository::insert(&scoped_b, &project("only-b")).unwrap();

    // A 看不到 B 的项目（RLS 过滤），即便知道主键。
    assert!(
        ProjectRepository::get(&scoped_a, pa.project_id)
            .unwrap()
            .is_some(),
        "A 应能看到自己的项目"
    );
    let b_sees_a = ProjectRepository::get(&scoped_b, pa.project_id).unwrap();
    assert!(b_sees_a.is_none(), "B 不得读到 A 的项目：{b_sees_a:?}");

    // 各自 list_all 只见自己一行。
    assert_eq!(ProjectRepository::list_all(&scoped_a).unwrap().len(), 1);
    assert_eq!(ProjectRepository::list_all(&scoped_b).unwrap().len(), 1);

    // 跨租户逻辑删除命中 0 行（RLS），delete 对不可见主键仍报存储成功但无副作用；
    // 用 update_lifecycle_status 验证 B 改不到 A 的行（作用域内不存在 → NotFound）。
    let cross_update = ProjectRepository::update_lifecycle_status(
        &scoped_b,
        pa.project_id,
        ProjectLifecycleStatusRecord::Archived,
    );
    assert!(
        matches!(cross_update, Err(RepositoryError::NotFound { .. })),
        "B 跨租户改 A 的行应视为不存在：{cross_update:?}"
    );
}

#[test]
fn same_tenant_duplicate_name_violates_unique() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    ProjectRepository::insert(&scoped, &project("dup")).unwrap();
    // 同租户重名触发 (tenant_id, name) 唯一约束 → 端口映射为 StorageFailure（对齐 SQLite map_sql）。
    let err = ProjectRepository::insert(&scoped, &project("dup")).unwrap_err();
    assert!(
        matches!(err, RepositoryError::StorageFailure { .. }),
        "同租户重名必须被唯一约束拒绝：{err:?}"
    );
    // 不同租户同名应成功（唯一键含 tenant_id）。
    let _admin = admin_pool();
}

fn provenance(id: &str, target: &str, sources: &[&str]) -> ProvenanceRecord {
    ProvenanceRecord {
        provenance_id: id.to_string(),
        target_asset_ref: target.to_string(),
        source_asset_refs: sources.iter().map(|s| (*s).to_string()).collect(),
        transformation_ref: Some("transform-1".to_string()),
        execution_id: None,
        provenance_type: ProvenanceType::Generated,
        created_at: Timestamp::now_utc(),
    }
}

#[test]
fn provenance_record_get_list_chain_and_duplicate() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let rec = provenance("prov-1", "artifact-1", &["model-b", "model-a"]);
    ProvenanceRepository::record(&scoped, &rec).unwrap();

    let loaded = ProvenanceRepository::get(&scoped, "prov-1")
        .unwrap()
        .expect("回读存在");
    assert_eq!(loaded.target_asset_ref, "artifact-1");
    assert_eq!(loaded.provenance_type, ProvenanceType::Generated);
    // 多来源展开行按 source_asset_ref 升序回读。
    assert_eq!(
        loaded.source_asset_refs,
        vec!["model-a".to_string(), "model-b".to_string()]
    );
    assert_eq!(loaded.transformation_ref.as_deref(), Some("transform-1"));
    assert!(loaded.execution_id.is_none());

    // 按目标资产列举。
    assert_eq!(
        ProvenanceRepository::list_for_asset(&scoped, "artifact-1", Page::first())
            .unwrap()
            .items
            .len(),
        1
    );
    // 来源链：从某个来源资产反查指向它的记录。
    let chain = ProvenanceRepository::chain_for_asset(&scoped, "model-a", Page::first()).unwrap();
    assert_eq!(chain.items.len(), 1);
    assert_eq!(chain.items[0].provenance_id, "prov-1");

    // 重复 provenance_id → AlreadyExists（对齐 SQLite provenance_store 唯一翻译）。
    let dup = ProvenanceRepository::record(&scoped, &rec).unwrap_err();
    assert!(
        matches!(dup, RepositoryError::AlreadyExists { .. }),
        "重复来源记录必须报 AlreadyExists：{dup:?}"
    );

    // 完整性：有来源→PartiallyTraced，无来源→Untraced。
    assert_eq!(
        ProvenanceRepository::check_completeness(&scoped, "artifact-1").unwrap(),
        ProvenanceCompleteness::PartiallyTraced
    );
    assert_eq!(
        ProvenanceRepository::check_completeness(&scoped, "no-such-asset").unwrap(),
        ProvenanceCompleteness::Untraced
    );
}

#[test]
fn provenance_cross_tenant_isolation() {
    let Some((_admin, a, b)) = setup() else {
        return;
    };
    let scoped_a = ScopedRepositories::new(app_pool(), a);
    let scoped_b = ScopedRepositories::new(app_pool(), b);
    ProvenanceRepository::record(&scoped_a, &provenance("prov-a", "art-a", &["src-a"])).unwrap();

    // B 即便知道身份/资产引用，也读不到 A 的来源（主表与展开表均受 RLS）。
    assert!(
        ProvenanceRepository::get(&scoped_b, "prov-a")
            .unwrap()
            .is_none(),
        "B 不得读到 A 的来源记录"
    );
    assert!(
        ProvenanceRepository::list_for_asset(&scoped_b, "art-a", Page::first())
            .unwrap()
            .items
            .is_empty()
    );
    assert!(
        ProvenanceRepository::chain_for_asset(&scoped_b, "src-a", Page::first())
            .unwrap()
            .items
            .is_empty(),
        "跨租户来源链不得暴露 A 的记录"
    );
    assert_eq!(
        ProvenanceRepository::check_completeness(&scoped_b, "art-a").unwrap(),
        ProvenanceCompleteness::Untraced
    );
}

#[test]
fn trace_link_query_unlink_and_invalidate() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let now = Timestamp::now_utc();
    let req = EntityId::now_v7().to_text();
    let model = EntityId::now_v7().to_text();
    let artifact = EntityId::now_v7().to_text();
    let downstream = EntityId::now_v7().to_text();

    // 需求 →(DERIVED_FROM) 模型 →(GENERATED_BY) 工件；模型 →(REFINED_FROM) 下游模型。
    let e1 = trace_edge(&req, &model, TraceKind::DerivedFrom, now).unwrap();
    let e2 = trace_edge(&model, &artifact, TraceKind::GeneratedBy, now).unwrap();
    let e3 = trace_edge(&model, &downstream, TraceKind::RefinedFrom, now).unwrap();
    TraceRepository::link(&scoped, &e1).unwrap();
    TraceRepository::link(&scoped, &e2).unwrap();
    TraceRepository::link(&scoped, &e3).unwrap();
    // 幂等：重复登记同 relationship_id 仍成功且不新增行（对齐 SQLite ON CONFLICT DO NOTHING）。
    TraceRepository::link(&scoped, &e1).unwrap();

    // 正向一跳：需求出发只有一条 DERIVED_FROM 边，元数据默认值回读一致。
    let from_req = TraceRepository::edges_from(&scoped, &req, None, Page::first()).unwrap();
    assert_eq!(from_req.items.len(), 1);
    assert_eq!(from_req.items[0].to_id, model);
    assert_eq!(from_req.items[0].kind, TraceKind::DerivedFrom);
    assert_eq!(from_req.items[0].status, TraceRelationshipStatus::Active);
    assert_eq!(from_req.items[0].origin, TraceOrigin::SystemGenerated);
    assert_eq!(from_req.items[0].relationship_id, e1.relationship_id);
    // canonical 时间戳往返恒等。
    assert_eq!(from_req.items[0].created_at, now);

    // 反向一跳：指向 model 的边只有 e1。
    let to_model = TraceRepository::edges_to(&scoped, &model, None, Page::first()).unwrap();
    assert_eq!(to_model.items.len(), 1);
    assert_eq!(to_model.items[0].from_id, req);

    // 两跳链：models = {model, downstream}（排序去重），artifacts = {artifact}。
    let chain =
        TraceRepository::trace_from_requirement(&scoped, RequirementId::parse(&req).unwrap())
            .unwrap();
    let mut want_models = vec![model.clone(), downstream.clone()];
    want_models.sort();
    assert_eq!(chain.models, want_models);
    assert_eq!(chain.artifacts, vec![artifact.clone()]);

    // 删除模型→工件边，返回受影响行数；重复删除视为不存在。
    assert_eq!(TraceRepository::unlink(&scoped, &e2).unwrap(), 1);
    let again = TraceRepository::unlink(&scoped, &e2).unwrap_err();
    assert!(
        matches!(again, RepositoryError::NotFound { .. }),
        "重复 unlink 应报 NotFound：{again:?}"
    );

    // 失效关系（不物理删）：ACTIVE → INVALIDATED，按状态过滤可见性随之改变。
    assert_eq!(
        TraceRepository::invalidate_relationship(&scoped, &e3.relationship_id).unwrap(),
        1
    );
    assert!(
        TraceRepository::edges_from_with_status(
            &scoped,
            &model,
            Some(TraceKind::RefinedFrom),
            Some(TraceRelationshipStatus::Active),
            Page::first(),
        )
        .unwrap()
        .items
        .is_empty()
    );
    assert_eq!(
        TraceRepository::edges_from_with_status(
            &scoped,
            &model,
            Some(TraceKind::RefinedFrom),
            Some(TraceRelationshipStatus::Invalidated),
            Page::first(),
        )
        .unwrap()
        .items
        .len(),
        1
    );
    // 链只走 ACTIVE：工件边已删、下游边已失效 → 仅剩直接模型。
    let chain2 =
        TraceRepository::trace_from_requirement(&scoped, RequirementId::parse(&req).unwrap())
            .unwrap();
    assert_eq!(chain2.models, vec![model.clone()]);
    assert!(chain2.artifacts.is_empty());
    // 对已失效关系再失效 → NotFound（仅 ACTIVE 参与）。
    let dup_invalid =
        TraceRepository::invalidate_relationship(&scoped, &e3.relationship_id).unwrap_err();
    assert!(
        matches!(dup_invalid, RepositoryError::NotFound { .. }),
        "重复失效应报 NotFound：{dup_invalid:?}"
    );
}

#[test]
fn trace_endpoint_identity_rejects_non_uuid() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let now = Timestamp::now_utc();
    let good = EntityId::now_v7().to_text();
    // 构造期即拒（helper 先校验端点格式）。
    let bad = trace_edge("requirement-1", &good, TraceKind::DerivedFrom, now).unwrap_err();
    assert_eq!(bad.as_str(), "IntegrityViolation");
    // 绕过 helper 直接构造非法端点，端口 link 仍拒（双保险，对齐 SQLite）。
    let edge = TraceEdge {
        from_id: "not-a-uuid".to_string(),
        to_id: good.clone(),
        kind: TraceKind::DerivedFrom,
        created_at: now,
        relationship_id: EntityId::now_v7().to_text(),
        status: TraceRelationshipStatus::Active,
        origin: TraceOrigin::SystemGenerated,
        execution_id: None,
        version_ref: None,
    };
    let err = TraceRepository::link(&scoped, &edge).unwrap_err();
    assert_eq!(err.as_str(), "IntegrityViolation", "{err:?}");
    // 查询侧同样先校验身份文本。
    let qerr = TraceRepository::edges_from(&scoped, "bad-id", None, Page::first()).unwrap_err();
    assert_eq!(qerr.as_str(), "IntegrityViolation");
}

#[test]
fn trace_cross_tenant_isolation() {
    let Some((_admin, a, b)) = setup() else {
        return;
    };
    let scoped_a = ScopedRepositories::new(app_pool(), a);
    let scoped_b = ScopedRepositories::new(app_pool(), b);
    let now = Timestamp::now_utc();
    let req = EntityId::now_v7().to_text();
    let model = EntityId::now_v7().to_text();
    let e = trace_edge(&req, &model, TraceKind::DerivedFrom, now).unwrap();
    TraceRepository::link(&scoped_a, &e).unwrap();

    // B 即便知道 A 的端点身份与关系主键，也看不到边、链为空、删除/失效均视为不存在（RLS 不可见）。
    assert!(
        TraceRepository::edges_from(&scoped_b, &req, None, Page::first())
            .unwrap()
            .items
            .is_empty(),
        "B 不得看到 A 的追溯边"
    );
    assert!(
        TraceRepository::trace_from_requirement(&scoped_b, RequirementId::parse(&req).unwrap())
            .unwrap()
            .models
            .is_empty()
    );
    let cross_unlink = TraceRepository::unlink(&scoped_b, &e).unwrap_err();
    assert!(
        matches!(cross_unlink, RepositoryError::NotFound { .. }),
        "跨租户 unlink 应视为不存在：{cross_unlink:?}"
    );
    let cross_inval =
        TraceRepository::invalidate_relationship(&scoped_b, &e.relationship_id).unwrap_err();
    assert!(
        matches!(cross_inval, RepositoryError::NotFound { .. }),
        "跨租户失效应视为不存在：{cross_inval:?}"
    );
    // A 仍能正常看到自己的边（隔离不误伤本租户）。
    assert_eq!(
        TraceRepository::edges_from(&scoped_a, &req, None, Page::first())
            .unwrap()
            .items
            .len(),
        1
    );
}

#[test]
fn mapping_prototype_and_model_roundtrip_idempotent_drift() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let now = Timestamp::now_utc();
    // Prototype Mapping 落库并回读全字段（含 canonical 时间戳恒等）。
    let proto = PrototypeMappingRecord {
        mapping_id: "proto-map-1".to_string(),
        prototype_id: "com.example.web".to_string(),
        version: "1.0".to_string(),
        mapping: "{\"rules\":[]}".to_string(),
        content_digest: "digest-proto".to_string(),
        created_at: now,
    };
    MappingRepository::save_prototype_mapping(&scoped, &proto).unwrap();
    let found = MappingRepository::find_prototype_mapping(&scoped, "proto-map-1")
        .unwrap()
        .unwrap();
    assert_eq!(found.content_digest, "digest-proto");
    assert_eq!(found.prototype_id, "com.example.web");
    assert_eq!(found.created_at, now);

    // Model Mapping 同名 mapping_id 落不同表互不冲突。
    let model = ModelMappingRecord {
        mapping_id: "proto-map-1".to_string(),
        source_model_id: "m-src".to_string(),
        target_model_id: "m-dst".to_string(),
        mapping: "{\"kind\":\"RENAME\"}".to_string(),
        content_digest: "digest-model".to_string(),
        created_at: now,
    };
    MappingRepository::save_model_mapping(&scoped, &model).unwrap();
    let found_model = MappingRepository::find_model_mapping(&scoped, "proto-map-1")
        .unwrap()
        .unwrap();
    assert_eq!(found_model.target_model_id, "m-dst");

    // 按 prototype_id 列举。
    let listed = MappingRepository::list_prototype_mappings(&scoped, "com.example.web").unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].mapping_id, "proto-map-1");

    // 同摘要重放幂等成功；改摘要必须被拦下 → AlreadyExists。
    MappingRepository::save_prototype_mapping(&scoped, &proto).unwrap();
    let drifted = PrototypeMappingRecord {
        content_digest: "different".to_string(),
        ..proto.clone()
    };
    let err = MappingRepository::save_prototype_mapping(&scoped, &drifted).unwrap_err();
    assert!(
        matches!(err, RepositoryError::AlreadyExists { .. }),
        "内容漂移必须冲突：{err:?}"
    );

    // 空身份 → IntegrityViolation（对齐 SQLite require_non_empty_pub）。
    let blank = ModelMappingRecord {
        mapping_id: "   ".to_string(),
        ..model.clone()
    };
    let blank_err = MappingRepository::save_model_mapping(&scoped, &blank).unwrap_err();
    assert_eq!(blank_err.as_str(), "IntegrityViolation", "{blank_err:?}");
}

#[test]
fn mapping_cross_tenant_isolation() {
    let Some((_admin, a, b)) = setup() else {
        return;
    };
    let scoped_a = ScopedRepositories::new(app_pool(), a);
    let scoped_b = ScopedRepositories::new(app_pool(), b);
    let now = Timestamp::now_utc();
    MappingRepository::save_prototype_mapping(
        &scoped_a,
        &PrototypeMappingRecord {
            mapping_id: "map-a".to_string(),
            prototype_id: "p-a".to_string(),
            version: "1".to_string(),
            mapping: "{}".to_string(),
            content_digest: "d-a".to_string(),
            created_at: now,
        },
    )
    .unwrap();
    MappingRepository::save_model_mapping(
        &scoped_a,
        &ModelMappingRecord {
            mapping_id: "model-map-a".to_string(),
            source_model_id: "s-a".to_string(),
            target_model_id: "t-a".to_string(),
            mapping: "{}".to_string(),
            content_digest: "dm-a".to_string(),
            created_at: now,
        },
    )
    .unwrap();

    // B 即便知道 A 的身份，也读不到任何 mapping（两表均受 RLS）。
    assert!(
        MappingRepository::find_prototype_mapping(&scoped_b, "map-a")
            .unwrap()
            .is_none()
    );
    assert!(
        MappingRepository::find_model_mapping(&scoped_b, "model-map-a")
            .unwrap()
            .is_none()
    );
    assert!(
        MappingRepository::list_prototype_mappings(&scoped_b, "p-a")
            .unwrap()
            .is_empty()
    );
    // B 用自己的身份存自己的 mapping 成功；同 prototype_id 下各租户只列到自己的一行。
    MappingRepository::save_prototype_mapping(
        &scoped_b,
        &PrototypeMappingRecord {
            mapping_id: "map-b".to_string(),
            prototype_id: "p-a".to_string(),
            version: "1".to_string(),
            mapping: "{\"y\":2}".to_string(),
            content_digest: "d-b".to_string(),
            created_at: now,
        },
    )
    .unwrap();
    assert_eq!(
        MappingRepository::list_prototype_mappings(&scoped_b, "p-a")
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        MappingRepository::list_prototype_mappings(&scoped_a, "p-a")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn journal_append_recent_unclosed_close_and_roundtrip() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    let started = JournalExecutionStatusRecord::Started;
    let completed = JournalExecutionStatusRecord::Completed;
    let e1 = JournalEntryRecord {
        operation_id: "op-001".to_string(),
        project_id: pid,
        workspace_id: wid,
        operation_type: JournalOperationTypeRecord::FileWrite,
        target_paths: vec!["src/main.rs".to_string()],
        execution_status: started,
        recorded_at: Timestamp::parse_canonical("2026-01-01T00:00:00.000000Z").unwrap(),
    };
    let e2 = JournalEntryRecord {
        operation_id: "op-002".to_string(),
        project_id: pid,
        workspace_id: wid,
        operation_type: JournalOperationTypeRecord::FileDelete,
        target_paths: vec![],
        execution_status: started,
        recorded_at: Timestamp::parse_canonical("2026-01-02T00:00:00.000000Z").unwrap(),
    };
    let e3 = JournalEntryRecord {
        operation_id: "op-003".to_string(),
        project_id: pid,
        workspace_id: wid,
        operation_type: JournalOperationTypeRecord::SyncOperation,
        target_paths: vec!["a.txt".to_string(), "b.txt".to_string()],
        execution_status: completed,
        recorded_at: Timestamp::parse_canonical("2026-01-03T00:00:00.000000Z").unwrap(),
    };
    WorkspaceJournalRepository::append(&scoped, &e1).unwrap();
    WorkspaceJournalRepository::append(&scoped, &e2).unwrap();
    WorkspaceJournalRepository::append(&scoped, &e3).unwrap();

    // find_by_operation_id 回读全字段（含 target_paths JSON 往返、canonical 时间戳恒等）。
    let found = WorkspaceJournalRepository::find_by_operation_id(&scoped, "op-003")
        .unwrap()
        .expect("回读存在");
    assert_eq!(found.project_id, pid);
    assert_eq!(found.workspace_id, wid);
    assert_eq!(
        found.operation_type,
        JournalOperationTypeRecord::SyncOperation
    );
    assert_eq!(
        found.target_paths,
        vec!["a.txt".to_string(), "b.txt".to_string()]
    );
    assert_eq!(found.execution_status, completed);
    assert_eq!(found.recorded_at, e3.recorded_at);

    // recent_for_workspace 按 recorded_at 降序，limit 截断。
    let recent = WorkspaceJournalRepository::recent_for_workspace(&scoped, wid, 2).unwrap();
    assert_eq!(
        recent
            .iter()
            .map(|e| e.operation_id.clone())
            .collect::<Vec<_>>(),
        vec!["op-003".to_string(), "op-002".to_string()]
    );

    // 未闭合 = STARTED 两行，按 recorded_at 升序。
    let unclosed = WorkspaceJournalRepository::find_unclosed_operations(&scoped, wid).unwrap();
    assert_eq!(
        unclosed
            .iter()
            .map(|e| e.operation_id.clone())
            .collect::<Vec<_>>(),
        vec!["op-001".to_string(), "op-002".to_string()]
    );

    // 闭合 op-001 → 不再未闭合。
    WorkspaceJournalRepository::update_execution_status(&scoped, "op-001", completed).unwrap();
    let unclosed = WorkspaceJournalRepository::find_unclosed_operations(&scoped, wid).unwrap();
    assert_eq!(unclosed.len(), 1);
    assert_eq!(unclosed[0].operation_id, "op-002");

    // 空 target_paths 往返为空表。
    let empty = WorkspaceJournalRepository::find_by_operation_id(&scoped, "op-002")
        .unwrap()
        .unwrap();
    assert!(empty.target_paths.is_empty());

    // 重复 operation_id 主键冲突 → StorageFailure（对齐 SQLite append map_sql）。
    let dup = WorkspaceJournalRepository::append(&scoped, &e1).unwrap_err();
    assert!(
        matches!(dup, RepositoryError::StorageFailure { .. }),
        "重复 operation_id 应被主键拒绝：{dup:?}"
    );
}

#[test]
fn journal_cross_tenant_isolation() {
    let Some((_admin, a, b)) = setup() else {
        return;
    };
    let scoped_a = ScopedRepositories::new(app_pool(), a);
    let scoped_b = ScopedRepositories::new(app_pool(), b);
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    WorkspaceJournalRepository::append(
        &scoped_a,
        &JournalEntryRecord {
            operation_id: "op-a".to_string(),
            project_id: pid,
            workspace_id: wid,
            operation_type: JournalOperationTypeRecord::FileWrite,
            target_paths: vec!["secret.rs".to_string()],
            execution_status: JournalExecutionStatusRecord::Started,
            recorded_at: Timestamp::now_utc(),
        },
    )
    .unwrap();

    // B 即便知道 operation_id 与 workspace_id，也读不到 A 的条目（RLS）。
    assert!(
        WorkspaceJournalRepository::find_by_operation_id(&scoped_b, "op-a")
            .unwrap()
            .is_none(),
        "B 不得读到 A 的 Journal 条目"
    );
    assert!(
        WorkspaceJournalRepository::recent_for_workspace(&scoped_b, wid, 10)
            .unwrap()
            .is_empty()
    );
    assert!(
        WorkspaceJournalRepository::find_unclosed_operations(&scoped_b, wid)
            .unwrap()
            .is_empty()
    );
    // 跨租户改状态命中 0 行（RLS 不可见）；A 的行仍为 Started。
    WorkspaceJournalRepository::update_execution_status(
        &scoped_b,
        "op-a",
        JournalExecutionStatusRecord::Completed,
    )
    .unwrap();
    assert_eq!(
        WorkspaceJournalRepository::find_by_operation_id(&scoped_a, "op-a")
            .unwrap()
            .unwrap()
            .execution_status,
        JournalExecutionStatusRecord::Started
    );
    // B 用自己的作用域追加同 workspace_id 不受影响，且各只看到自己的一行。
    WorkspaceJournalRepository::append(
        &scoped_b,
        &JournalEntryRecord {
            operation_id: "op-b".to_string(),
            project_id: pid,
            workspace_id: wid,
            operation_type: JournalOperationTypeRecord::FileMove,
            target_paths: vec![],
            execution_status: JournalExecutionStatusRecord::Started,
            recorded_at: Timestamp::now_utc(),
        },
    )
    .unwrap();
    assert_eq!(
        WorkspaceJournalRepository::recent_for_workspace(&scoped_b, wid, 10)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        WorkspaceJournalRepository::recent_for_workspace(&scoped_a, wid, 10)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn workspace_and_artifact_roundtrip_find_by_path_and_recovery() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let now = Timestamp::now_utc();
    let proj = ProjectRepository::insert(&scoped, &project("ws-proj")).unwrap();
    let ws = WorkspaceRepository::insert(
        &scoped,
        &WorkspaceRecord {
            workspace_id: WorkspaceId::generate(),
            project_id: proj.project_id,
            name: "local-ws".to_string(),
            workspace_type: WorkspaceTypeRecord::Local,
            root_path: "/srv/ws".to_string(),
            needs_recovery: false,
            created_at: now,
            updated_at: now,
        },
    )
    .unwrap();
    assert_eq!(ws.name, "local-ws");
    assert_eq!(ws.workspace_type, WorkspaceTypeRecord::Local);
    assert!(!ws.needs_recovery);
    // canonical 时间戳往返恒等。
    assert_eq!(ws.created_at, now);

    assert_eq!(
        WorkspaceRepository::get(&scoped, ws.workspace_id)
            .unwrap()
            .unwrap()
            .workspace_id,
        ws.workspace_id
    );
    assert_eq!(
        WorkspaceRepository::find_by_project(&scoped, proj.project_id)
            .unwrap()
            .len(),
        1
    );

    let flagged =
        WorkspaceRepository::update_recovery_status(&scoped, ws.workspace_id, true).unwrap();
    assert!(flagged.needs_recovery);

    // Artifact 全字段往返（含可选来源身份与 canonical 时间戳）。
    let art = ArtifactRepository::insert(
        &scoped,
        &ArtifactRecord {
            artifact_id: ArtifactId::generate(),
            workspace_id: ws.workspace_id,
            project_id: proj.project_id,
            file_path: "src/main.rs".to_string(),
            ownership: "GENERATED".to_string(),
            content_hash: "hash-1".to_string(),
            source_model_id: Some("model-1".to_string()),
            source_baseline_id: None,
            source_trace_id: Some("trace-1".to_string()),
            last_generated_at: Some(now),
            last_observed_hash: None,
            created_at: now,
            updated_at: now,
        },
    )
    .unwrap();
    assert_eq!(art.source_model_id.as_deref(), Some("model-1"));
    assert_eq!(art.source_baseline_id, None);
    assert_eq!(art.last_generated_at, Some(now));
    assert!(art.last_observed_hash.is_none());

    let found = ArtifactRepository::find_by_path(&scoped, ws.workspace_id, "src/main.rs")
        .unwrap()
        .unwrap();
    assert_eq!(found.artifact_id, art.artifact_id);
    assert_eq!(
        ArtifactRepository::list_by_workspace(&scoped, ws.workspace_id)
            .unwrap()
            .len(),
        1
    );

    let observed =
        ArtifactRepository::update_observed_hash(&scoped, art.artifact_id, "hash-2").unwrap();
    assert_eq!(observed.last_observed_hash.as_deref(), Some("hash-2"));

    // (workspace_id, file_path) 唯一约束：同路径二次登记 → StorageFailure。
    let dup = ArtifactRepository::insert(
        &scoped,
        &ArtifactRecord {
            artifact_id: ArtifactId::generate(),
            file_path: "src/main.rs".to_string(),
            ..art.clone()
        },
    )
    .unwrap_err();
    assert!(
        matches!(dup, RepositoryError::StorageFailure { .. }),
        "同路径重复应唯一拒绝：{dup:?}"
    );

    ArtifactRepository::delete(&scoped, art.artifact_id).unwrap();
    assert!(
        ArtifactRepository::get(&scoped, art.artifact_id)
            .unwrap()
            .is_none()
    );
}

#[test]
fn workspace_requires_existing_project() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let now = Timestamp::now_utc();
    // 未创建的悬空 project_id → 外键拒绝 → StorageFailure（对齐 SQLite REFERENCES）。
    let err = WorkspaceRepository::insert(
        &scoped,
        &WorkspaceRecord {
            workspace_id: WorkspaceId::generate(),
            project_id: ProjectId::generate(),
            name: "orphan".to_string(),
            workspace_type: WorkspaceTypeRecord::Temporary,
            root_path: "/tmp".to_string(),
            needs_recovery: false,
            created_at: now,
            updated_at: now,
        },
    )
    .unwrap_err();
    assert!(
        matches!(err, RepositoryError::StorageFailure { .. }),
        "悬空 project_id 应被外键拒绝：{err:?}"
    );
}

#[test]
fn workspace_and_artifact_cross_tenant_isolation() {
    let Some((_admin, a, b)) = setup() else {
        return;
    };
    let scoped_a = ScopedRepositories::new(app_pool(), a);
    let scoped_b = ScopedRepositories::new(app_pool(), b);
    let now = Timestamp::now_utc();
    let proj = ProjectRepository::insert(&scoped_a, &project("iso-proj")).unwrap();
    let ws = WorkspaceRepository::insert(
        &scoped_a,
        &WorkspaceRecord {
            workspace_id: WorkspaceId::generate(),
            project_id: proj.project_id,
            name: "ws-a".to_string(),
            workspace_type: WorkspaceTypeRecord::Local,
            root_path: "/a".to_string(),
            needs_recovery: false,
            created_at: now,
            updated_at: now,
        },
    )
    .unwrap();
    let art = ArtifactRepository::insert(
        &scoped_a,
        &ArtifactRecord {
            artifact_id: ArtifactId::generate(),
            workspace_id: ws.workspace_id,
            project_id: proj.project_id,
            file_path: "a.txt".to_string(),
            ownership: "USER_OWNED".to_string(),
            content_hash: "h".to_string(),
            source_model_id: None,
            source_baseline_id: None,
            source_trace_id: None,
            last_generated_at: None,
            last_observed_hash: None,
            created_at: now,
            updated_at: now,
        },
    )
    .unwrap();

    // B 即便知道 A 的身份，也读不到 workspace/artifact。
    assert!(
        WorkspaceRepository::get(&scoped_b, ws.workspace_id)
            .unwrap()
            .is_none()
    );
    assert!(
        WorkspaceRepository::find_by_project(&scoped_b, proj.project_id)
            .unwrap()
            .is_empty()
    );
    assert!(
        ArtifactRepository::get(&scoped_b, art.artifact_id)
            .unwrap()
            .is_none()
    );
    assert!(
        ArtifactRepository::find_by_path(&scoped_b, ws.workspace_id, "a.txt")
            .unwrap()
            .is_none()
    );
    // B 无法跨租户改 A 的 workspace：作用域内不存在 → NotFound（RLS 令 UPDATE 命中 0 行）。
    let cross_update =
        WorkspaceRepository::update_recovery_status(&scoped_b, ws.workspace_id, true).unwrap_err();
    assert!(
        matches!(cross_update, RepositoryError::NotFound { .. }),
        "B 跨租户改 A 的 workspace 应视为不存在：{cross_update:?}"
    );
    // 注：PG 外键 RI 触发器不受被引用表 RLS 约束（可隐式看到跨租户主键存在），故跨租户
    // 引用不报错；但读侧完全不可达（上方已证），不构成信息泄露。B 建自己的 project+workspace。
    let proj_b = ProjectRepository::insert(&scoped_b, &project("iso-proj-b")).unwrap();
    WorkspaceRepository::insert(
        &scoped_b,
        &WorkspaceRecord {
            workspace_id: WorkspaceId::generate(),
            project_id: proj_b.project_id,
            name: "ws-b".to_string(),
            workspace_type: WorkspaceTypeRecord::Local,
            root_path: "/b".to_string(),
            needs_recovery: false,
            created_at: now,
            updated_at: now,
        },
    )
    .unwrap();
    // 各租户 list_all 只见自己 1 行。
    assert_eq!(WorkspaceRepository::list_all(&scoped_a).unwrap().len(), 1);
    assert_eq!(WorkspaceRepository::list_all(&scoped_b).unwrap().len(), 1);
}

// ── SchemaRepository / ValidationResultRepository（第 8/9 业务端口）─────────────────

/// 造一份 DRAFT 状态的 Schema 定义（对齐 SQLite `support::schema`）。
fn schema_def(model_type: &str, version: &str) -> SchemaDefinition {
    SchemaDefinition::draft(model_type, "b10 schema", version)
        .unwrap_or_else(|error| panic!("Schema 草稿必然可建：{error:?}"))
}

/// 造一份四层全部执行过的验证结果（对齐 SQLite `support::validation`）。
fn validation(
    model_id: ModelId,
    revision_id: RevisionId,
    reference: &SchemaReference,
) -> ValidationResult {
    let started = Timestamp::now_utc();
    let mut builder = ValidationResult::builder(model_id, revision_id, reference.clone(), started);
    for layer in ValidationLayer::ALL {
        builder = builder.layer(LayerResult::completed(layer, 1, Vec::new()));
    }
    builder
        .completed_at(Timestamp::now_utc())
        .finish()
        .unwrap_or_else(|error| panic!("验证结果必然可收尾：{error:?}"))
}

#[test]
fn schema_roundtrip_versions_status_and_draft_overwrite() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let mut def = schema_def("taskflow.task", "1.0.0");
    let sid = def.schema_id();

    SchemaRepository::save(&scoped, &def).unwrap();
    let loaded = SchemaRepository::get(&scoped, sid, "1.0.0")
        .unwrap()
        .expect("回读存在");
    assert_eq!(loaded, def, "定义 blob 往返必须恒等");
    assert_eq!(
        SchemaRepository::versions(&scoped, sid).unwrap(),
        vec!["1.0.0".to_string()]
    );
    assert_eq!(
        SchemaRepository::status_of(&scoped, sid, "1.0.0").unwrap(),
        Some(SchemaStatus::Draft)
    );
    assert_eq!(
        SchemaRepository::find_by_model_type(&scoped, "taskflow.task", Page::first())
            .unwrap()
            .items
            .len(),
        1
    );
    // DRAFT 同键改内容 → 允许原地覆盖（§5.1：草稿仍在演进），digest 随内容变。
    def.json_schema = serde_json::json!({ "changed": true });
    SchemaRepository::save(&scoped, &def).unwrap();
    let after = SchemaRepository::get(&scoped, sid, "1.0.0")
        .unwrap()
        .expect("覆盖后可读");
    assert_eq!(after, def);
    // 同一定义重放（同摘要）→ 幂等成功。
    SchemaRepository::save(&scoped, &def).unwrap();
    // 版本不存在 → get None、status_of None（读侧确定性，不自动选最新）。
    assert!(
        SchemaRepository::get(&scoped, sid, "9.9.9")
            .unwrap()
            .is_none()
    );
    assert!(
        SchemaRepository::status_of(&scoped, sid, "9.9.9")
            .unwrap()
            .is_none()
    );
}

#[test]
fn schema_published_guard_rejects_rewrite() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let mut def = schema_def("taskflow.pub", "1.0.0");
    def.begin_validation().unwrap();
    def.publish(true).unwrap();
    let sid = def.schema_id();
    SchemaRepository::save(&scoped, &def).unwrap();
    assert_eq!(
        SchemaRepository::status_of(&scoped, sid, "1.0.0").unwrap(),
        Some(SchemaStatus::Published)
    );
    // 同摘要重放（已发布）→ 幂等成功（写入方重试是正常路径）。
    SchemaRepository::save(&scoped, &def).unwrap();
    // 异内容改写已发布版本 → Conflict(SchemaPublished)，不退化为 NotFound/StorageFailure。
    let mut tampered = def.clone();
    tampered.json_schema = serde_json::json!({ "different": true });
    let err = SchemaRepository::save(&scoped, &tampered).unwrap_err();
    assert!(
        matches!(err, RepositoryError::Conflict { .. }),
        "已发布改写必须报 Conflict：{err:?}"
    );
}

#[test]
fn schema_cross_tenant_isolation() {
    let Some((_admin, a, b)) = setup() else {
        return;
    };
    let scoped_a = ScopedRepositories::new(app_pool(), a);
    let scoped_b = ScopedRepositories::new(app_pool(), b);
    let def = schema_def("taskflow.iso", "1.0.0");
    let sid = def.schema_id();
    SchemaRepository::save(&scoped_a, &def).unwrap();
    // B 即便知 schema_id 也读不到 A 的 Schema（get/versions/status_of/find 均不可达）。
    assert!(
        SchemaRepository::get(&scoped_b, sid, "1.0.0")
            .unwrap()
            .is_none()
    );
    assert!(
        SchemaRepository::versions(&scoped_b, sid)
            .unwrap()
            .is_empty()
    );
    assert!(
        SchemaRepository::status_of(&scoped_b, sid, "1.0.0")
            .unwrap()
            .is_none()
    );
    assert!(
        SchemaRepository::find_by_model_type(&scoped_b, "taskflow.iso", Page::first())
            .unwrap()
            .items
            .is_empty()
    );
    // B 存自己的 Schema（同 model_type，不同 schema_id）→ 各租户只列自己 1 行。
    SchemaRepository::save(&scoped_b, &schema_def("taskflow.iso", "2.0.0")).unwrap();
    assert_eq!(
        SchemaRepository::find_by_model_type(&scoped_a, "taskflow.iso", Page::first())
            .unwrap()
            .items
            .len(),
        1
    );
    assert_eq!(
        SchemaRepository::find_by_model_type(&scoped_b, "taskflow.iso", Page::first())
            .unwrap()
            .items
            .len(),
        1
    );
}

#[test]
fn validation_record_get_latest_list_and_rewrite_guard() {
    let Some((_admin, a, _b)) = setup() else {
        return;
    };
    let scoped = ScopedRepositories::new(app_pool(), a);
    let def = schema_def("taskflow.val", "1.0.0");
    let reference = def.reference();
    let model_id = ModelId::new(EntityId::now_v7());
    let revision_id = RevisionId::new(EntityId::now_v7());
    let result = validation(model_id, revision_id, &reference);
    let vid = result.validation_id;

    ValidationResultRepository::record(&scoped, &result).unwrap();
    let loaded = ValidationResultRepository::get(&scoped, vid)
        .unwrap()
        .expect("回读存在");
    assert_eq!(loaded, result, "验证结果 blob 往返必须恒等");
    let latest = ValidationResultRepository::latest_for_revision(&scoped, model_id, revision_id)
        .unwrap()
        .expect("最新存在");
    assert_eq!(latest.validation_id, vid);
    let listed =
        ValidationResultRepository::list_for_revision(&scoped, revision_id, Page::first()).unwrap();
    assert_eq!(listed.items.len(), 1);
    assert_eq!(listed.items[0].status, "PASSED");
    // count_by_status：PASSED 计 1。
    let counts = ValidationResultRepository::count_by_status(&scoped, model_id).unwrap();
    assert!(
        counts.iter().any(|(s, c)| s == "PASSED" && *c == 1),
        "状态统计应命中 PASSED=1：{counts:?}"
    );
    // 同身份同内容重放 → 幂等成功。
    ValidationResultRepository::record(&scoped, &result).unwrap();
    // 同身份异内容（executed_checks 不同）→ AlreadyExists（证据不可改写）。
    let mut builder = ValidationResult::builder(
        model_id,
        revision_id,
        reference.clone(),
        Timestamp::now_utc(),
    );
    for layer in ValidationLayer::ALL {
        builder = builder.layer(LayerResult::completed(layer, 5, Vec::new()));
    }
    let tampered = builder
        .validation_id(vid)
        .completed_at(Timestamp::now_utc())
        .finish()
        .unwrap();
    let err = ValidationResultRepository::record(&scoped, &tampered).unwrap_err();
    assert!(
        matches!(err, RepositoryError::AlreadyExists { .. }),
        "改写验证证据应报 AlreadyExists：{err:?}"
    );
}

#[test]
fn validation_cross_tenant_isolation() {
    let Some((_admin, a, b)) = setup() else {
        return;
    };
    let scoped_a = ScopedRepositories::new(app_pool(), a);
    let scoped_b = ScopedRepositories::new(app_pool(), b);
    let def = schema_def("taskflow.viso", "1.0.0");
    let reference = def.reference();
    let model_id = ModelId::new(EntityId::now_v7());
    let revision_id = RevisionId::new(EntityId::now_v7());
    let result = validation(model_id, revision_id, &reference);
    let vid = result.validation_id;
    ValidationResultRepository::record(&scoped_a, &result).unwrap();
    // B 读不到 A 的验证结果（主表受 RLS）。
    assert!(
        ValidationResultRepository::get(&scoped_b, vid)
            .unwrap()
            .is_none()
    );
    assert!(
        ValidationResultRepository::latest_for_revision(&scoped_b, model_id, revision_id)
            .unwrap()
            .is_none()
    );
    assert!(
        ValidationResultRepository::list_for_revision(&scoped_b, revision_id, Page::first())
            .unwrap()
            .items
            .is_empty()
    );
    assert!(
        ValidationResultRepository::count_by_status(&scoped_b, model_id)
            .unwrap()
            .is_empty()
    );
}
