//! 租户作用域业务端口的 PostgreSQL 实现（B10 §343／§346）。
//!
//! 与身份/安全端口（[`crate::store::PgRepositories`]，走控制平面 admin 连接）不同，
//! 业务端口必须经**非超级用户 `mlt_app` 连接**运行，让 RLS 策略真正生效：
//!
//! 1. 每个操作都在事务内先 `set_config('app.tenant_id', $1, true)` 注入租户上下文
//!    （等价 `SET LOCAL`，提交/回滚即复位，杜绝连接池租户泄漏）；
//! 2. 因此写入的 `tenant_id` 恒等于会话租户，`WITH CHECK` 自然通过；跨租户读/改/删
//!    被 RLS 直接屏蔽为「命中 0 行」，而非返回他人数据——租户隔离由数据库强制，
//!    不依赖应用层 WHERE 忘记拼；
//! 3. 冲突与其余 SQL 故障统一落 [`RepositoryError::storage`]，语义对齐 SQLite 权威
//!    `project_store`（其 `insert` 亦用通用 `map_sql`，不把唯一冲突特判成 `AlreadyExists`）。
//!
//! 本类型即计划 §346「每个用户请求先构造 Scoped RepositorySet」的最小落地：一个
//! [`ScopedRepositories`] 绑定一个租户，实现该租户可访问的业务 Port
//! （当前：`ProjectRepository`／`ProvenanceRepository`／`TraceRepository`／`MappingRepository`／`WorkspaceJournalRepository`／`WorkspaceRepository`／`ArtifactRepository`／`SchemaRepository`／`ValidationResultRepository`）。

use std::sync::Arc;

use postgres::{Row, Transaction, error::SqlState};

use modlattice_kernel::{
    ArtifactId, BaselineId, ContentDigest, ModelId, ProjectId, RequirementId, RevisionId, SchemaId,
    TenantId, Timestamp, ValidationId, WorkspaceId,
};
use modlattice_repository::{
    ArtifactRecord, ArtifactRepository, AssetKind, ConflictKind, JournalEntryRecord,
    JournalExecutionStatusRecord, JournalOperationTypeRecord, MappingRepository,
    ModelMappingRecord, Page, PageOf, ProjectLifecycleStatusRecord, ProjectRecord,
    ProjectRepository, PrototypeMappingRecord, ProvenanceCompleteness, ProvenanceRecord,
    ProvenanceRepository, ProvenanceType, RepositoryError, RepositoryResult, SchemaRepository,
    SchemaSummary, TraceChain, TraceEdge, TraceKind, TraceOrigin, TraceRelationshipStatus,
    TraceRepository, ValidationResultRepository, ValidationSummary, WorkspaceJournalRepository,
    WorkspaceRecord, WorkspaceRepository, WorkspaceTypeRecord, validate_identity_text,
};
use modlattice_schema::{SchemaDefinition, SchemaStatus, ValidationResult};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::pool::PostgresPool;

/// 绑定单一租户的业务端口集合；持 `mlt_app` 应用池以启用 RLS。
pub struct ScopedRepositories {
    app: Arc<PostgresPool>,
    tenant: TenantId,
}

impl ScopedRepositories {
    /// 以应用（非超级用户）连接池与目标租户装配。
    #[must_use]
    pub fn new(app: Arc<PostgresPool>, tenant: TenantId) -> Self {
        Self { app, tenant }
    }

    /// 当前作用域租户。
    #[must_use]
    pub fn tenant(&self) -> &TenantId {
        &self.tenant
    }

    /// 在租户作用域的事务内运行一段业务逻辑：`SET LOCAL` 注入租户 → 执行 → 提交。
    ///
    /// `body` 返回 `Err` 时事务自动回滚（`Transaction` Drop），半写入不落库。
    fn tx<R, F>(&self, body: F) -> RepositoryResult<R>
    where
        F: FnOnce(&mut Transaction<'_>) -> RepositoryResult<R>,
    {
        let mut client = self
            .app
            .get_business()
            .map_err(|error| RepositoryError::storage(error.to_string()))?;
        let mut tx = client
            .transaction()
            .map_err(|error| RepositoryError::storage(error.to_string()))?;
        tx.execute(
            "SELECT set_config('app.tenant_id', $1, true)",
            &[&self.tenant.as_str()],
        )
        .map_err(|error| RepositoryError::storage(error.to_string()))?;
        let out = body(&mut tx)?;
        tx.commit()
            .map_err(|error| RepositoryError::storage(error.to_string()))?;
        Ok(out)
    }
}

/// 项目读取列序（与 `map_project` 严格对应，镜像 SQLite `SELECT_COLUMNS`）。
const PROJECT_COLUMNS: &str = "project_id, name, description, lifecycle_status, primary_model_id, \
     active_baseline_id, workspace_id, created_at, updated_at";

impl ProjectRepository for ScopedRepositories {
    fn insert(&self, record: &ProjectRecord) -> RepositoryResult<ProjectRecord> {
        let tenant = self.tenant.as_str().to_string();
        let project_id = record.project_id.to_string();
        let name = record.name.clone();
        let description = record.description.clone();
        let status = record.lifecycle_status.as_str();
        let model = record.primary_model_id.map(|id| id.to_string());
        let baseline = record.active_baseline_id.map(|id| id.to_string());
        let workspace = record.workspace_id.map(|id| id.to_string());
        let created = record.created_at.to_canonical_text();
        let updated = record.updated_at.to_canonical_text();
        self.tx(|tx| {
            let row = tx
                .query_one(
                    &format!(
                        "INSERT INTO projects(\
                            project_id, tenant_id, name, description, lifecycle_status, \
                            primary_model_id, active_baseline_id, workspace_id, created_at, updated_at) \
                         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
                         RETURNING {PROJECT_COLUMNS}"
                    ),
                    &[
                        &project_id,
                        &tenant,
                        &name,
                        &description,
                        &status,
                        &model,
                        &baseline,
                        &workspace,
                        &created,
                        &updated,
                    ],
                )
                .map_err(map_sql)?;
            map_project(&row)
        })
    }

    fn get(&self, project_id: ProjectId) -> RepositoryResult<Option<ProjectRecord>> {
        let id = project_id.to_string();
        self.tx(|tx| {
            let row = tx
                .query_opt(
                    &format!("SELECT {PROJECT_COLUMNS} FROM projects WHERE project_id = $1"),
                    &[&id],
                )
                .map_err(map_sql)?;
            row.as_ref().map(map_project).transpose()
        })
    }

    fn update_lifecycle_status(
        &self,
        project_id: ProjectId,
        status: ProjectLifecycleStatusRecord,
    ) -> RepositoryResult<ProjectRecord> {
        let id = project_id.to_string();
        let status = status.as_str();
        let now = Timestamp::now_utc().to_canonical_text();
        self.tx(|tx| touch(tx, "lifecycle_status = $1", &id, status, &now))
    }

    fn update_workspace(
        &self,
        project_id: ProjectId,
        workspace_id: WorkspaceId,
    ) -> RepositoryResult<ProjectRecord> {
        let id = project_id.to_string();
        let workspace = workspace_id.to_string();
        let now = Timestamp::now_utc().to_canonical_text();
        self.tx(|tx| touch(tx, "workspace_id = $1", &id, &workspace, &now))
    }

    fn update_model_binding(
        &self,
        project_id: ProjectId,
        model_id: Option<ModelId>,
        baseline_id: Option<BaselineId>,
    ) -> RepositoryResult<ProjectRecord> {
        let id = project_id.to_string();
        let model = model_id.map(|value| value.to_string());
        let baseline = baseline_id.map(|value| value.to_string());
        let now = Timestamp::now_utc().to_canonical_text();
        self.tx(|tx| {
            let updated = tx
                .execute(
                    "UPDATE projects SET primary_model_id = $1, active_baseline_id = $2, \
                     updated_at = $3 WHERE project_id = $4",
                    &[&model, &baseline, &now, &id],
                )
                .map_err(map_sql)?;
            if updated == 0 {
                return Err(not_found(AssetKind::Project, &id, "作用域内项目记录不存在"));
            }
            fetch(tx, &id)
        })
    }

    fn list_all(&self) -> RepositoryResult<Vec<ProjectRecord>> {
        self.tx(|tx| {
            let rows = tx
                .query(
                    &format!(
                        "SELECT {PROJECT_COLUMNS} FROM projects ORDER BY created_at, project_id"
                    ),
                    &[],
                )
                .map_err(map_sql)?;
            rows.iter().map(map_project).collect()
        })
    }

    fn list_by_status(
        &self,
        status: ProjectLifecycleStatusRecord,
    ) -> RepositoryResult<Vec<ProjectRecord>> {
        let status = status.as_str();
        self.tx(|tx| {
            let rows = tx
                .query(
                    &format!(
                        "SELECT {PROJECT_COLUMNS} FROM projects WHERE lifecycle_status = $1 \
                         ORDER BY created_at, project_id"
                    ),
                    &[&status],
                )
                .map_err(map_sql)?;
            rows.iter().map(map_project).collect()
        })
    }

    fn delete(&self, project_id: ProjectId) -> RepositoryResult<()> {
        let id = project_id.to_string();
        let now = Timestamp::now_utc().to_canonical_text();
        self.tx(|tx| {
            // 逻辑删除：置 DELETED 而非物理删行（对齐 SQLite，保留可追溯）。
            tx.execute(
                "UPDATE projects SET lifecycle_status = 'DELETED', updated_at = $1 \
                 WHERE project_id = $2",
                &[&now, &id],
            )
            .map_err(map_sql)?;
            Ok(())
        })
    }
}

/// 来源记录主表列序（镜像 SQLite `PROVENANCE_COLUMNS`，来源展开行另查）。
const PROVENANCE_COLUMNS: &str = "provenance_id, target_asset_ref, transformation_ref, execution_id, provenance_type, created_at";

/// 与展开表 JOIN 时的限定列序（避免 `provenance_id` 在两表间歧义）。
const PR_JOINED_COLUMNS: &str = "pr.provenance_id, pr.target_asset_ref, pr.transformation_ref, \
    pr.execution_id, pr.provenance_type, pr.created_at";

impl ProvenanceRepository for ScopedRepositories {
    fn record(&self, provenance: &ProvenanceRecord) -> RepositoryResult<()> {
        let provenance_id = provenance.provenance_id.clone();
        let target = provenance.target_asset_ref.clone();
        let transformation = provenance.transformation_ref.clone();
        let execution = provenance.execution_id.clone();
        let ptype = provenance.provenance_type.as_str();
        let created = provenance.created_at.to_canonical_text();
        let tenant = self.tenant.as_str().to_string();
        let sources: Vec<String> = provenance.source_asset_refs.clone();
        self.tx(|tx| {
            // 主记录：provenance_id 重复 → AlreadyExists（对齐 SQLite provenance_store）。
            tx.execute(
                "INSERT INTO provenance_records(\
                    provenance_id, tenant_id, target_asset_ref, transformation_ref, \
                    execution_id, provenance_type, created_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
                &[
                    &provenance_id,
                    &tenant,
                    &target,
                    &transformation,
                    &execution,
                    &ptype,
                    &created,
                ],
            )
            .map_err(|error| record_conflict(error, &provenance_id))?;
            // 多来源展开行：复合主键去重（对齐 SQLite INSERT OR IGNORE）。
            for source_ref in &sources {
                tx.execute(
                    "INSERT INTO provenance_sources(provenance_id, source_asset_ref, tenant_id) \
                     VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
                    &[&provenance_id, source_ref, &tenant],
                )
                .map_err(map_sql)?;
            }
            Ok(())
        })
    }

    fn get(&self, provenance_id: &str) -> RepositoryResult<Option<ProvenanceRecord>> {
        let id = provenance_id.to_string();
        self.tx(|tx| {
            let row = tx
                .query_opt(
                    &format!("SELECT {PROVENANCE_COLUMNS} FROM provenance_records WHERE provenance_id = $1"),
                    &[&id],
                )
                .map_err(map_sql)?;
            row.as_ref()
                .map(|row| map_provenance(tx, row))
                .transpose()
        })
    }

    fn list_for_asset(
        &self,
        asset_ref: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ProvenanceRecord>> {
        let asset = asset_ref.to_string();
        self.tx(|tx| {
            let rows = fetch_window_tx(
                tx,
                &format!(
                    "SELECT {PROVENANCE_COLUMNS} FROM provenance_records WHERE target_asset_ref = $1 \
                     ORDER BY created_at DESC, provenance_id ASC"
                ),
                &[&asset],
                page,
            )?;
            let items = rows
                .iter()
                .map(|row| map_provenance(tx, row))
                .collect::<RepositoryResult<Vec<_>>>()?;
            Ok(PageOf::from_window(items, page))
        })
    }

    fn chain_for_asset(
        &self,
        asset_ref: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ProvenanceRecord>> {
        let asset = asset_ref.to_string();
        self.tx(|tx| {
            // 来源链：所有 source_asset_refs 含该资产的记录（经展开表 JOIN），created_at 升序。
            let rows = fetch_window_tx(
                tx,
                &format!(
                    "SELECT {PR_JOINED_COLUMNS} FROM provenance_records pr \
                     JOIN provenance_sources ps ON pr.provenance_id = ps.provenance_id \
                     WHERE ps.source_asset_ref = $1 \
                     ORDER BY pr.created_at ASC, pr.provenance_id ASC"
                ),
                &[&asset],
                page,
            )?;
            let items = rows
                .iter()
                .map(|row| map_provenance(tx, row))
                .collect::<RepositoryResult<Vec<_>>>()?;
            Ok(PageOf::from_window(items, page))
        })
    }

    fn check_completeness(&self, asset_ref: &str) -> RepositoryResult<ProvenanceCompleteness> {
        let asset = asset_ref.to_string();
        self.tx(|tx| {
            let count: i64 = tx
                .query_one(
                    "SELECT count(*) FROM provenance_records WHERE target_asset_ref = $1",
                    &[&asset],
                )
                .map_err(map_sql)?
                .get(0);
            // 有来源记录即视为部分追踪（对齐 SQLite 简化判定；完整追踪由上层预期集合比对）。
            Ok(if count == 0 {
                ProvenanceCompleteness::Untraced
            } else {
                ProvenanceCompleteness::PartiallyTraced
            })
        })
    }
}

/// 带前置绑定参数的 tx 窗口分页：末尾追加 `LIMIT/OFFSET`，多取一行交 `from_window` 判 `has_more`。
fn fetch_window_tx(
    tx: &mut Transaction<'_>,
    sql: &str,
    params: &[&(dyn postgres::types::ToSql + Sync)],
    page: Page,
) -> RepositoryResult<Vec<Row>> {
    let limit = i64::from(page.limit) + 1;
    let offset = i64::try_from(page.offset).unwrap_or(i64::MAX);
    let placeholder_start = params.len() + 1;
    let sql = format!(
        "{sql} LIMIT ${} OFFSET ${}",
        placeholder_start,
        placeholder_start + 1
    );
    let mut owned: Vec<&(dyn postgres::types::ToSql + Sync)> = params.to_vec();
    owned.push(&limit);
    owned.push(&offset);
    tx.query(&sql, &owned).map_err(map_sql)
}

/// 从主记录行 + 展开表合成 `ProvenanceRecord`。
fn map_provenance(tx: &mut Transaction<'_>, row: &Row) -> RepositoryResult<ProvenanceRecord> {
    let provenance_id = read_identity(
        AssetKind::Provenance,
        "provenance_id",
        &row.get::<_, String>(0),
    )?;
    let sources = tx
        .query(
            "SELECT source_asset_ref FROM provenance_sources WHERE provenance_id = $1 \
             ORDER BY source_asset_ref ASC",
            &[&provenance_id],
        )
        .map_err(map_sql)?
        .into_iter()
        .map(|r| r.get::<_, String>(0))
        .collect();
    Ok(ProvenanceRecord {
        provenance_id,
        target_asset_ref: row.get(1),
        source_asset_refs: sources,
        transformation_ref: read_optional_identity(&row.get::<_, Option<String>>(2))?,
        execution_id: read_optional_identity(&row.get::<_, Option<String>>(3))?,
        provenance_type: ProvenanceType::from_storage(&row.get::<_, String>(4)).map_err(
            |error| {
                RepositoryError::integrity(
                    AssetKind::Provenance,
                    "provenance_type",
                    error.to_string(),
                )
            },
        )?,
        created_at: read_timestamp(
            AssetKind::Provenance,
            "created_at",
            &row.get::<_, String>(5),
        )?,
    })
}

/// 主记录写入冲突翻译：唯一/主键冲突 → `AlreadyExists`，其余 → `StorageFailure`。
fn record_conflict(error: postgres::Error, id: &str) -> RepositoryError {
    if error.code() == Some(&SqlState::UNIQUE_VIOLATION) {
        return RepositoryError::already_exists(
            AssetKind::Provenance,
            id.to_string(),
            "来源记录身份唯一约束被触发",
        );
    }
    RepositoryError::storage(format!("PostgreSQL 执行失败：{error}"))
}

/// 追溯边列序（镜像 SQLite `TRACE_COLUMNS`，索引对齐 [`map_edge`]）。
const TRACE_COLUMNS: &str =
    "from_id, to_id, kind, created_at, relationship_id, status, origin, execution_id, version_ref";

impl ScopedRepositories {
    /// 一跳查询（方向列 + 可选类型 + 可选状态 + 分页）；只拼接已知枚举占位，无注入面。
    fn edges_filtered(
        &self,
        column: &str,
        identity: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        let order = if column == "from_id" {
            "kind ASC, to_id ASC"
        } else {
            "kind ASC, from_id ASC"
        };
        let ident = identity.to_string();
        let kind_text = kind.map(|value| value.as_str().to_string());
        let status_text = status.map(|value| value.as_str().to_string());
        self.tx(|tx| {
            let mut sql = format!("SELECT {TRACE_COLUMNS} FROM traces WHERE {column} = $1");
            let mut params: Vec<&(dyn postgres::types::ToSql + Sync)> = vec![&ident];
            let mut next = 2usize;
            if let Some(ref k) = kind_text {
                sql.push_str(&format!(" AND kind = ${next}"));
                params.push(k);
                next += 1;
            }
            if let Some(ref s) = status_text {
                sql.push_str(&format!(" AND status = ${next}"));
                params.push(s);
                next += 1;
            }
            sql.push_str(&format!(
                " ORDER BY {order} LIMIT ${next} OFFSET ${}",
                next + 1
            ));
            let limit = i64::from(page.limit) + 1;
            let offset = i64::try_from(page.offset).unwrap_or(i64::MAX);
            params.push(&limit);
            params.push(&offset);
            let rows = tx.query(&sql, &params).map_err(map_sql)?;
            let items = rows
                .iter()
                .map(map_edge)
                .collect::<RepositoryResult<Vec<TraceEdge>>>()?;
            Ok(PageOf::from_window(items, page))
        })
    }
}

impl TraceRepository for ScopedRepositories {
    fn link(&self, edge: &TraceEdge) -> RepositoryResult<()> {
        validate_identity_text(&edge.from_id)?;
        validate_identity_text(&edge.to_id)?;
        let tenant = self.tenant.as_str().to_string();
        let from = edge.from_id.clone();
        let to = edge.to_id.clone();
        let kind = edge.kind.as_str();
        let created = edge.created_at.to_canonical_text();
        let rel = edge.relationship_id.clone();
        let status = edge.status.as_str();
        let origin = edge.origin.as_str();
        let execution = edge.execution_id.clone();
        let version = edge.version_ref.clone();
        self.tx(|tx| {
            // 幂等登记：relationship_id 重复时 `DO NOTHING`（对齐 SQLite ON CONFLICT）。
            tx.execute(
                "INSERT INTO traces(relationship_id, tenant_id, from_id, to_id, kind, status, \
                    origin, execution_id, version_ref, created_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
                 ON CONFLICT(relationship_id) DO NOTHING",
                &[
                    &rel, &tenant, &from, &to, &kind, &status, &origin, &execution, &version,
                    &created,
                ],
            )
            .map_err(map_sql)?;
            Ok(())
        })
    }

    fn trace_from_requirement(&self, requirement: RequirementId) -> RepositoryResult<TraceChain> {
        let origin = requirement.to_text();
        let derived = TraceKind::DerivedFrom.as_str().to_string();
        let generated = TraceKind::GeneratedBy.as_str().to_string();
        let refined = TraceKind::RefinedFrom.as_str().to_string();
        self.tx(|tx| {
            // 第一跳：需求 → 模型（仅 status='ACTIVE'）。
            let mut models: Vec<String> = tx
                .query(
                    "SELECT to_id FROM traces WHERE from_id = $1 AND kind = $2 AND status = 'ACTIVE'",
                    &[&origin, &derived],
                )
                .map_err(map_sql)?
                .into_iter()
                .map(|r| r.get::<_, String>(0))
                .collect();
            // 第二跳：这些模型 → 工件（GENERATED_BY）与下游模型（REFINED_FROM）。
            let mut artifacts = Vec::new();
            let mut downstream = Vec::new();
            for model in models.clone() {
                for kind in [&generated, &refined] {
                    let rows = tx
                        .query(
                            "SELECT to_id FROM traces WHERE from_id = $1 AND kind = $2 AND status = 'ACTIVE'",
                            &[&model, kind],
                        )
                        .map_err(map_sql)?;
                    for row in rows {
                        let target = row.get::<_, String>(0);
                        if kind == &generated {
                            artifacts.push(target);
                        } else {
                            downstream.push(target);
                        }
                    }
                }
            }
            models.extend(downstream);
            models.sort();
            models.dedup();
            artifacts.sort();
            artifacts.dedup();
            Ok(TraceChain { models, artifacts })
        })
    }

    fn edges_from(
        &self,
        from_id: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        validate_identity_text(from_id)?;
        self.edges_filtered("from_id", from_id, kind, None, page)
    }

    fn edges_to(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        validate_identity_text(to_id)?;
        self.edges_filtered("to_id", to_id, kind, None, page)
    }

    fn unlink(&self, edge: &TraceEdge) -> RepositoryResult<usize> {
        validate_identity_text(&edge.from_id)?;
        validate_identity_text(&edge.to_id)?;
        let from = edge.from_id.clone();
        let to = edge.to_id.clone();
        let kind = edge.kind.as_str().to_string();
        self.tx(|tx| {
            let present = tx
                .query_opt(
                    "SELECT relationship_id FROM traces WHERE from_id = $1 AND kind = $2 AND to_id = $3",
                    &[&from, &kind, &to],
                )
                .map_err(map_sql)?;
            if present.is_none() {
                return Err(not_found(
                    AssetKind::Trace,
                    &format!("{from}-{kind}->{to}"),
                    "被删除的追溯边不存在",
                ));
            }
            let affected = tx
                .execute(
                    "DELETE FROM traces WHERE from_id = $1 AND kind = $2 AND to_id = $3",
                    &[&from, &kind, &to],
                )
                .map_err(map_sql)?;
            Ok(usize::try_from(affected).unwrap_or(usize::MAX))
        })
    }

    fn edges_from_with_status(
        &self,
        from_id: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        validate_identity_text(from_id)?;
        self.edges_filtered("from_id", from_id, kind, status, page)
    }

    fn edges_to_with_status(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        validate_identity_text(to_id)?;
        self.edges_filtered("to_id", to_id, kind, status, page)
    }

    fn invalidate_relationship(&self, relationship_id: &str) -> RepositoryResult<usize> {
        validate_identity_text(relationship_id)?;
        let rel = relationship_id.to_string();
        self.tx(|tx| {
            // 失效不物理删除（保留历史）：仅 ACTIVE → INVALIDATED；命中 0 行视为不存在/已非活跃。
            let affected = tx
                .execute(
                    "UPDATE traces SET status = 'INVALIDATED' WHERE relationship_id = $1 AND status = 'ACTIVE'",
                    &[&rel],
                )
                .map_err(map_sql)?;
            if affected == 0 {
                return Err(not_found(
                    AssetKind::Trace,
                    &rel,
                    "指定的追溯关系不存在或已非活跃状态",
                ));
            }
            Ok(usize::try_from(affected).unwrap_or(usize::MAX))
        })
    }
}

/// 追溯边行 → 领域边（`kind` 旧存储值经 `normalized()` 归一到 ARCH-011 类型）。
fn map_edge(row: &Row) -> RepositoryResult<TraceEdge> {
    let kind = TraceKind::from_storage(&row.get::<_, String>(2))?.normalized();
    let status_text = row.get::<_, String>(5);
    let origin_text = row.get::<_, String>(6);
    Ok(TraceEdge {
        from_id: row.get(0),
        to_id: row.get(1),
        kind,
        created_at: read_timestamp(AssetKind::Trace, "created_at", &row.get::<_, String>(3))?,
        relationship_id: row.get(4),
        status: if status_text.is_empty() {
            TraceRelationshipStatus::Active
        } else {
            TraceRelationshipStatus::from_storage(&status_text)?
        },
        origin: if origin_text.is_empty() {
            TraceOrigin::SystemGenerated
        } else {
            TraceOrigin::from_storage(&origin_text)?
        },
        execution_id: read_optional_identity(&row.get::<_, Option<String>>(7))?,
        version_ref: read_optional_identity(&row.get::<_, Option<String>>(8))?,
    })
}

/// 单字段更新 + `updated_at`，随后回读整行；RLS 下命中 0 行视为不存在。
fn touch(
    tx: &mut Transaction<'_>,
    assignment: &str,
    id: &str,
    value: &str,
    now: &str,
) -> RepositoryResult<ProjectRecord> {
    let updated = tx
        .execute(
            &format!("UPDATE projects SET {assignment}, updated_at = $2 WHERE project_id = $3"),
            &[&value, &now, &id],
        )
        .map_err(map_sql)?;
    if updated == 0 {
        return Err(not_found(AssetKind::Project, id, "作用域内项目记录不存在"));
    }
    fetch(tx, id)
}

/// 按主键回读一行（作用域内）。
fn fetch(tx: &mut Transaction<'_>, id: &str) -> RepositoryResult<ProjectRecord> {
    tx.query_opt(
        &format!("SELECT {PROJECT_COLUMNS} FROM projects WHERE project_id = $1"),
        &[&id],
    )
    .map_err(map_sql)?
    .as_ref()
    .map(map_project)
    .transpose()?
    .ok_or_else(|| not_found(AssetKind::Project, id, "作用域内项目记录不存在"))
}

/// 从一行重建 `ProjectRecord`；身份/时间列以文本入、严格解析回领域类型。
fn map_project(row: &Row) -> RepositoryResult<ProjectRecord> {
    Ok(ProjectRecord {
        project_id: read_identity(AssetKind::Project, "project_id", &row.get::<_, String>(0))
            .and_then(|text| {
                ProjectId::parse(&text).map_err(|error| {
                    RepositoryError::integrity(AssetKind::Project, "project_id", error.to_string())
                })
            })?,
        name: row.get(1),
        description: row.get(2),
        lifecycle_status: parse_lifecycle(&row.get::<_, String>(3))?,
        primary_model_id: read_optional_identity(&row.get::<_, Option<String>>(4))?
            .map(|text| {
                ModelId::parse(&text).map_err(|error| {
                    RepositoryError::integrity(
                        AssetKind::Project,
                        "primary_model_id",
                        error.to_string(),
                    )
                })
            })
            .transpose()?,
        active_baseline_id: read_optional_identity(&row.get::<_, Option<String>>(5))?
            .map(|text| {
                BaselineId::parse(&text).map_err(|error| {
                    RepositoryError::integrity(
                        AssetKind::Project,
                        "active_baseline_id",
                        error.to_string(),
                    )
                })
            })
            .transpose()?,
        workspace_id: read_optional_identity(&row.get::<_, Option<String>>(6))?
            .map(|text| {
                WorkspaceId::parse(&text).map_err(|error| {
                    RepositoryError::integrity(
                        AssetKind::Project,
                        "workspace_id",
                        error.to_string(),
                    )
                })
            })
            .transpose()?,
        created_at: read_timestamp(AssetKind::Project, "created_at", &row.get::<_, String>(7))?,
        updated_at: read_timestamp(AssetKind::Project, "updated_at", &row.get::<_, String>(8))?,
    })
}

fn read_identity(asset: AssetKind, column: &str, text: &str) -> RepositoryResult<String> {
    if text.is_empty() {
        return Err(RepositoryError::integrity(asset, column, "身份列不得为空"));
    }
    Ok(text.to_string())
}

fn read_optional_identity(text: &Option<String>) -> RepositoryResult<Option<String>> {
    match text.as_deref() {
        None => Ok(None),
        Some("") => Ok(None),
        Some(value) => Ok(Some(value.to_string())),
    }
}

fn read_timestamp(asset: AssetKind, column: &str, text: &str) -> RepositoryResult<Timestamp> {
    Timestamp::parse_canonical(text).map_err(|error| {
        RepositoryError::integrity(
            asset,
            column,
            format!("时间列不可解析（{column}=\"{text}\"）：{error}"),
        )
    })
}

fn parse_lifecycle(text: &str) -> RepositoryResult<ProjectLifecycleStatusRecord> {
    ProjectLifecycleStatusRecord::ALL
        .into_iter()
        .find(|status| status.as_str() == text)
        .ok_or_else(|| {
            RepositoryError::integrity(
                AssetKind::Project,
                "lifecycle_status",
                format!("未知生命周期状态：{text}"),
            )
        })
}

fn not_found(asset: AssetKind, id: &str, detail: &str) -> RepositoryError {
    RepositoryError::not_found(asset, id.to_string(), detail.to_string())
}

fn map_sql(error: postgres::Error) -> RepositoryError {
    RepositoryError::storage(format!("PostgreSQL 执行失败：{error}"))
}

/// Prototype Mapping 读取列序（镜像 SQLite `PROTO_MAPPING_COLUMNS`）。
const PROTO_MAPPING_COLUMNS: &str =
    "mapping_id, prototype_id, version, mapping, content_digest, created_at";
/// Model Mapping 读取列序（镜像 SQLite `MODEL_MAPPING_COLUMNS`）。
const MODEL_MAPPING_COLUMNS: &str =
    "mapping_id, source_model_id, target_model_id, mapping, content_digest, created_at";

/// 身份/摘要非空校验：空值即拒落库（对齐 SQLite `require_non_empty_pub`，`AssetKind::Schema`）。
fn require_non_empty(field: &str, value: &str) -> RepositoryResult<()> {
    if value.trim().is_empty() {
        return Err(RepositoryError::integrity(
            AssetKind::Schema,
            field.to_string(),
            format!("{field} 不得为空"),
        ));
    }
    Ok(())
}

impl MappingRepository for ScopedRepositories {
    fn save_prototype_mapping(&self, record: &PrototypeMappingRecord) -> RepositoryResult<()> {
        require_non_empty("mapping_id", &record.mapping_id)?;
        require_non_empty("content_digest", &record.content_digest)?;
        let tenant = self.tenant.as_str().to_string();
        let mapping_id = record.mapping_id.clone();
        let prototype_id = record.prototype_id.clone();
        let version = record.version.clone();
        let mapping = record.mapping.clone();
        let digest = record.content_digest.clone();
        let created = record.created_at.to_canonical_text();
        self.tx(|tx| {
            // 同 mapping_id 幂等/漂移判定：先读既有摘要（RLS 限本租户），再决定跳过/冲突/插入。
            let existing = tx
                .query_opt(
                    "SELECT content_digest FROM prototype_mappings WHERE mapping_id = $1",
                    &[&mapping_id],
                )
                .map_err(map_sql)?;
            if let Some(row) = existing {
                let stored: String = row.get(0);
                if stored == digest {
                    return Ok(());
                }
                return Err(RepositoryError::already_exists(
                    AssetKind::Schema,
                    mapping_id,
                    format!("同一 mapping_id 已存不同内容摘要（{stored}≠{digest}）：确定输入指纹不得漂移"),
                ));
            }
            tx.execute(
                "INSERT INTO prototype_mappings(mapping_id, tenant_id, prototype_id, version, \
                    mapping, content_digest, created_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
                &[
                    &mapping_id, &tenant, &prototype_id, &version, &mapping, &digest, &created,
                ],
            )
            .map_err(map_sql)?;
            Ok(())
        })
    }

    fn find_prototype_mapping(
        &self,
        mapping_id: &str,
    ) -> RepositoryResult<Option<PrototypeMappingRecord>> {
        let id = mapping_id.to_string();
        self.tx(|tx| {
            let row = tx
                .query_opt(
                    &format!(
                        "SELECT {PROTO_MAPPING_COLUMNS} FROM prototype_mappings WHERE mapping_id = $1"
                    ),
                    &[&id],
                )
                .map_err(map_sql)?;
            row.as_ref().map(map_prototype_row).transpose()
        })
    }

    fn list_prototype_mappings(
        &self,
        prototype_id: &str,
    ) -> RepositoryResult<Vec<PrototypeMappingRecord>> {
        let pid = prototype_id.to_string();
        self.tx(|tx| {
            let rows = tx
                .query(
                    &format!(
                        "SELECT {PROTO_MAPPING_COLUMNS} FROM prototype_mappings \
                         WHERE prototype_id = $1 ORDER BY mapping_id ASC"
                    ),
                    &[&pid],
                )
                .map_err(map_sql)?;
            rows.iter().map(map_prototype_row).collect()
        })
    }

    fn save_model_mapping(&self, record: &ModelMappingRecord) -> RepositoryResult<()> {
        require_non_empty("mapping_id", &record.mapping_id)?;
        require_non_empty("content_digest", &record.content_digest)?;
        let tenant = self.tenant.as_str().to_string();
        let mapping_id = record.mapping_id.clone();
        let source = record.source_model_id.clone();
        let target = record.target_model_id.clone();
        let mapping = record.mapping.clone();
        let digest = record.content_digest.clone();
        let created = record.created_at.to_canonical_text();
        self.tx(|tx| {
            let existing = tx
                .query_opt(
                    "SELECT content_digest FROM model_mappings WHERE mapping_id = $1",
                    &[&mapping_id],
                )
                .map_err(map_sql)?;
            if let Some(row) = existing {
                let stored: String = row.get(0);
                if stored == digest {
                    return Ok(());
                }
                return Err(RepositoryError::already_exists(
                    AssetKind::Schema,
                    mapping_id,
                    format!("同一 model mapping_id 已存不同内容摘要（{stored}≠{digest}）"),
                ));
            }
            tx.execute(
                "INSERT INTO model_mappings(mapping_id, tenant_id, source_model_id, target_model_id, \
                    mapping, content_digest, created_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
                &[
                    &mapping_id, &tenant, &source, &target, &mapping, &digest, &created,
                ],
            )
            .map_err(map_sql)?;
            Ok(())
        })
    }

    fn find_model_mapping(&self, mapping_id: &str) -> RepositoryResult<Option<ModelMappingRecord>> {
        let id = mapping_id.to_string();
        self.tx(|tx| {
            let row = tx
                .query_opt(
                    &format!(
                        "SELECT {MODEL_MAPPING_COLUMNS} FROM model_mappings WHERE mapping_id = $1"
                    ),
                    &[&id],
                )
                .map_err(map_sql)?;
            row.as_ref().map(map_model_row).transpose()
        })
    }
}

fn map_prototype_row(row: &Row) -> RepositoryResult<PrototypeMappingRecord> {
    Ok(PrototypeMappingRecord {
        mapping_id: row.get(0),
        prototype_id: row.get(1),
        version: row.get(2),
        mapping: row.get(3),
        content_digest: row.get(4),
        created_at: read_timestamp(AssetKind::Schema, "created_at", &row.get::<_, String>(5))?,
    })
}

fn map_model_row(row: &Row) -> RepositoryResult<ModelMappingRecord> {
    Ok(ModelMappingRecord {
        mapping_id: row.get(0),
        source_model_id: row.get(1),
        target_model_id: row.get(2),
        mapping: row.get(3),
        content_digest: row.get(4),
        created_at: read_timestamp(AssetKind::Schema, "created_at", &row.get::<_, String>(5))?,
    })
}

/// Journal 条目列序（镜像 SQLite `JE_COLUMNS`，索引对齐 [`map_journal_entry`]）。
const JE_COLUMNS: &str = "operation_id, project_id, workspace_id, operation_type, target_paths, \
     execution_status, recorded_at";

/// 操作类型 → 存储文本（词表与端口 `SCREAMING_SNAKE_CASE` 一致）。
fn operation_type_text(op: JournalOperationTypeRecord) -> &'static str {
    match op {
        JournalOperationTypeRecord::FileWrite => "FILE_WRITE",
        JournalOperationTypeRecord::FileDelete => "FILE_DELETE",
        JournalOperationTypeRecord::FileMove => "FILE_MOVE",
        JournalOperationTypeRecord::DirectoryCreate => "DIRECTORY_CREATE",
        JournalOperationTypeRecord::SyncOperation => "SYNC_OPERATION",
        JournalOperationTypeRecord::SnapshotOperation => "SNAPSHOT_OPERATION",
    }
}

/// 存储文本 → 操作类型；未知值判完整性错误（对齐 SQLite `parse_operation_type`）。
fn parse_operation_type(text: &str) -> RepositoryResult<JournalOperationTypeRecord> {
    Ok(match text {
        "FILE_WRITE" => JournalOperationTypeRecord::FileWrite,
        "FILE_DELETE" => JournalOperationTypeRecord::FileDelete,
        "FILE_MOVE" => JournalOperationTypeRecord::FileMove,
        "DIRECTORY_CREATE" => JournalOperationTypeRecord::DirectoryCreate,
        "SYNC_OPERATION" => JournalOperationTypeRecord::SyncOperation,
        "SNAPSHOT_OPERATION" => JournalOperationTypeRecord::SnapshotOperation,
        other => {
            return Err(RepositoryError::integrity(
                AssetKind::Journal,
                "operation_type",
                format!("未知 Journal 操作类型：{other}"),
            ));
        }
    })
}

/// 执行状态 → 存储文本。
fn execution_status_text(s: JournalExecutionStatusRecord) -> &'static str {
    match s {
        JournalExecutionStatusRecord::Started => "STARTED",
        JournalExecutionStatusRecord::Completed => "COMPLETED",
        JournalExecutionStatusRecord::Failed => "FAILED",
    }
}

/// 存储文本 → 执行状态；未知值判完整性错误（对齐 SQLite `parse_execution_status`）。
fn parse_execution_status(text: &str) -> RepositoryResult<JournalExecutionStatusRecord> {
    Ok(match text {
        "STARTED" => JournalExecutionStatusRecord::Started,
        "COMPLETED" => JournalExecutionStatusRecord::Completed,
        "FAILED" => JournalExecutionStatusRecord::Failed,
        other => {
            return Err(RepositoryError::integrity(
                AssetKind::Journal,
                "execution_status",
                format!("未知执行状态：{other}"),
            ));
        }
    })
}

/// 一行 → `JournalEntryRecord`；`target_paths` 存 JSON 数组文本（反序列化失败退空表，对齐 SQLite）。
fn map_journal_entry(row: &Row) -> RepositoryResult<JournalEntryRecord> {
    let target_paths: Vec<String> =
        serde_json::from_str(&row.get::<_, String>(4)).unwrap_or_default();
    Ok(JournalEntryRecord {
        operation_id: row.get(0),
        project_id: ProjectId::parse(&row.get::<_, String>(1)).map_err(|error| {
            RepositoryError::integrity(AssetKind::Journal, "project_id", error.to_string())
        })?,
        workspace_id: WorkspaceId::parse(&row.get::<_, String>(2)).map_err(|error| {
            RepositoryError::integrity(AssetKind::Journal, "workspace_id", error.to_string())
        })?,
        operation_type: parse_operation_type(&row.get::<_, String>(3))?,
        target_paths,
        execution_status: parse_execution_status(&row.get::<_, String>(5))?,
        recorded_at: read_timestamp(AssetKind::Journal, "recorded_at", &row.get::<_, String>(6))?,
    })
}

impl WorkspaceJournalRepository for ScopedRepositories {
    fn append(&self, record: &JournalEntryRecord) -> RepositoryResult<()> {
        let tenant = self.tenant.as_str().to_string();
        let operation_id = record.operation_id.clone();
        let project_id = record.project_id.to_string();
        let workspace_id = record.workspace_id.to_string();
        let op_type = operation_type_text(record.operation_type);
        let paths_json = serde_json::to_string(&record.target_paths)
            .map_err(|e| RepositoryError::serialization(format!("target_paths 序列化失败：{e}")))?;
        let status = execution_status_text(record.execution_status);
        let recorded = record.recorded_at.to_canonical_text();
        self.tx(|tx| {
            // 追加式：operation_id 主键冲突经通用 map_sql 落 StorageFailure（对齐 SQLite append）。
            tx.execute(
                "INSERT INTO journal_entries(operation_id, tenant_id, project_id, workspace_id, \
                    operation_type, target_paths, execution_status, recorded_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                &[
                    &operation_id,
                    &tenant,
                    &project_id,
                    &workspace_id,
                    &op_type,
                    &paths_json,
                    &status,
                    &recorded,
                ],
            )
            .map_err(map_sql)?;
            Ok(())
        })
    }

    fn recent_for_workspace(
        &self,
        workspace_id: WorkspaceId,
        limit: usize,
    ) -> RepositoryResult<Vec<JournalEntryRecord>> {
        let workspace = workspace_id.to_string();
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        self.tx(|tx| {
            let rows = tx
                .query(
                    &format!(
                        "SELECT {JE_COLUMNS} FROM journal_entries WHERE workspace_id = $1 \
                         ORDER BY recorded_at DESC LIMIT $2"
                    ),
                    &[&workspace, &limit],
                )
                .map_err(map_sql)?;
            rows.iter().map(map_journal_entry).collect()
        })
    }

    fn find_by_operation_id(
        &self,
        operation_id: &str,
    ) -> RepositoryResult<Option<JournalEntryRecord>> {
        let id = operation_id.to_string();
        self.tx(|tx| {
            let row = tx
                .query_opt(
                    &format!("SELECT {JE_COLUMNS} FROM journal_entries WHERE operation_id = $1"),
                    &[&id],
                )
                .map_err(map_sql)?;
            row.as_ref().map(map_journal_entry).transpose()
        })
    }

    fn find_unclosed_operations(
        &self,
        workspace_id: WorkspaceId,
    ) -> RepositoryResult<Vec<JournalEntryRecord>> {
        let workspace = workspace_id.to_string();
        self.tx(|tx| {
            let rows = tx
                .query(
                    &format!(
                        "SELECT {JE_COLUMNS} FROM journal_entries \
                         WHERE workspace_id = $1 AND execution_status = 'STARTED' \
                         ORDER BY recorded_at"
                    ),
                    &[&workspace],
                )
                .map_err(map_sql)?;
            rows.iter().map(map_journal_entry).collect()
        })
    }

    fn update_execution_status(
        &self,
        operation_id: &str,
        status: JournalExecutionStatusRecord,
    ) -> RepositoryResult<()> {
        let id = operation_id.to_string();
        let status = execution_status_text(status);
        self.tx(|tx| {
            tx.execute(
                "UPDATE journal_entries SET execution_status = $1 WHERE operation_id = $2",
                &[&status, &id],
            )
            .map_err(map_sql)?;
            Ok(())
        })
    }
}

/// Workspace 描述符列序（镜像 SQLite `WS_COLUMNS`，索引对齐 [`map_workspace`]）。
const WS_COLUMNS: &str = "workspace_id, project_id, name, workspace_type, root_path, \
     needs_recovery, created_at, updated_at";

/// Artifact 登记列序（镜像 SQLite `ART_COLUMNS`，索引对齐 [`map_artifact`]）。
const ART_COLUMNS: &str = "artifact_id, workspace_id, project_id, file_path, ownership, content_hash, \
     source_model_id, source_baseline_id, source_trace_id, last_generated_at, \
     last_observed_hash, created_at, updated_at";

/// Workspace 类型 → 存储文本（词表与 SQLite CHECK 一致）。
fn workspace_type_text(t: WorkspaceTypeRecord) -> &'static str {
    match t {
        WorkspaceTypeRecord::Local => "LOCAL",
        WorkspaceTypeRecord::Temporary => "TEMPORARY",
    }
}

/// 存储文本 → Workspace 类型；未知值判完整性错误（对齐 SQLite `parse_workspace_type`）。
fn parse_workspace_type(text: &str) -> RepositoryResult<WorkspaceTypeRecord> {
    Ok(match text {
        "LOCAL" => WorkspaceTypeRecord::Local,
        "TEMPORARY" => WorkspaceTypeRecord::Temporary,
        other => {
            return Err(RepositoryError::integrity(
                AssetKind::Workspace,
                "workspace_type",
                format!("未知 Workspace 类型：{other}"),
            ));
        }
    })
}

/// 可选 canonical 时间列：NULL/空 → `None`，否则严格回解。
fn read_optional_timestamp(
    asset: AssetKind,
    column: &str,
    text: &Option<String>,
) -> RepositoryResult<Option<Timestamp>> {
    match text.as_deref() {
        None | Some("") => Ok(None),
        Some(value) => read_timestamp(asset, column, value).map(Some),
    }
}

/// 一行 → `WorkspaceRecord`；`needs_recovery` 为 BOOLEAN。
fn map_workspace(row: &Row) -> RepositoryResult<WorkspaceRecord> {
    Ok(WorkspaceRecord {
        workspace_id: WorkspaceId::parse(&row.get::<_, String>(0)).map_err(|error| {
            RepositoryError::integrity(AssetKind::Workspace, "workspace_id", error.to_string())
        })?,
        project_id: ProjectId::parse(&row.get::<_, String>(1)).map_err(|error| {
            RepositoryError::integrity(AssetKind::Workspace, "project_id", error.to_string())
        })?,
        name: row.get(2),
        workspace_type: parse_workspace_type(&row.get::<_, String>(3))?,
        root_path: row.get(4),
        needs_recovery: row.get::<_, bool>(5),
        created_at: read_timestamp(AssetKind::Workspace, "created_at", &row.get::<_, String>(6))?,
        updated_at: read_timestamp(AssetKind::Workspace, "updated_at", &row.get::<_, String>(7))?,
    })
}

impl WorkspaceRepository for ScopedRepositories {
    fn insert(&self, record: &WorkspaceRecord) -> RepositoryResult<WorkspaceRecord> {
        let tenant = self.tenant.as_str().to_string();
        let workspace_id = record.workspace_id.to_string();
        let project_id = record.project_id.to_string();
        let name = record.name.clone();
        let wtype = workspace_type_text(record.workspace_type);
        let root_path = record.root_path.clone();
        let needs_recovery = record.needs_recovery;
        let created = record.created_at.to_canonical_text();
        let updated = record.updated_at.to_canonical_text();
        self.tx(|tx| {
            let row = tx
                .query_one(
                    &format!(
                        "INSERT INTO workspaces(workspace_id, tenant_id, project_id, name, \
                            workspace_type, root_path, needs_recovery, created_at, updated_at) \
                         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING {WS_COLUMNS}"
                    ),
                    &[
                        &workspace_id,
                        &tenant,
                        &project_id,
                        &name,
                        &wtype,
                        &root_path,
                        &needs_recovery,
                        &created,
                        &updated,
                    ],
                )
                .map_err(map_sql)?;
            map_workspace(&row)
        })
    }

    fn get(&self, workspace_id: WorkspaceId) -> RepositoryResult<Option<WorkspaceRecord>> {
        let id = workspace_id.to_string();
        self.tx(|tx| {
            let row = tx
                .query_opt(
                    &format!("SELECT {WS_COLUMNS} FROM workspaces WHERE workspace_id = $1"),
                    &[&id],
                )
                .map_err(map_sql)?;
            row.as_ref().map(map_workspace).transpose()
        })
    }

    fn find_by_project(&self, project_id: ProjectId) -> RepositoryResult<Vec<WorkspaceRecord>> {
        let pid = project_id.to_string();
        self.tx(|tx| {
            let rows = tx
                .query(
                    &format!(
                        "SELECT {WS_COLUMNS} FROM workspaces WHERE project_id = $1 ORDER BY created_at"
                    ),
                    &[&pid],
                )
                .map_err(map_sql)?;
            rows.iter().map(map_workspace).collect()
        })
    }

    fn update_recovery_status(
        &self,
        workspace_id: WorkspaceId,
        needs_recovery: bool,
    ) -> RepositoryResult<WorkspaceRecord> {
        let id = workspace_id.to_string();
        let now = Timestamp::now_utc().to_canonical_text();
        self.tx(|tx| {
            let updated = tx
                .execute(
                    "UPDATE workspaces SET needs_recovery = $1, updated_at = $2 WHERE workspace_id = $3",
                    &[&needs_recovery, &now, &id],
                )
                .map_err(map_sql)?;
            if updated == 0 {
                return Err(not_found(
                    AssetKind::Workspace,
                    &id,
                    "更新恢复状态时记录不存在",
                ));
            }
            tx.query_opt(
                &format!("SELECT {WS_COLUMNS} FROM workspaces WHERE workspace_id = $1"),
                &[&id],
            )
            .map_err(map_sql)?
            .as_ref()
            .map(map_workspace)
            .transpose()?
            .ok_or_else(|| not_found(AssetKind::Workspace, &id, "更新后回读丢失"))
        })
    }

    fn list_all(&self) -> RepositoryResult<Vec<WorkspaceRecord>> {
        self.tx(|tx| {
            let rows = tx
                .query(
                    &format!("SELECT {WS_COLUMNS} FROM workspaces ORDER BY created_at"),
                    &[],
                )
                .map_err(map_sql)?;
            rows.iter().map(map_workspace).collect()
        })
    }

    fn delete(&self, workspace_id: WorkspaceId) -> RepositoryResult<()> {
        let id = workspace_id.to_string();
        self.tx(|tx| {
            tx.execute("DELETE FROM workspaces WHERE workspace_id = $1", &[&id])
                .map_err(map_sql)?;
            Ok(())
        })
    }
}

/// 一行 → `ArtifactRecord`；可选身份/时间列 NULL 或空串均视为 `None`。
fn map_artifact(row: &Row) -> RepositoryResult<ArtifactRecord> {
    Ok(ArtifactRecord {
        artifact_id: ArtifactId::parse(&row.get::<_, String>(0)).map_err(|error| {
            RepositoryError::integrity(AssetKind::Artifact, "artifact_id", error.to_string())
        })?,
        workspace_id: WorkspaceId::parse(&row.get::<_, String>(1)).map_err(|error| {
            RepositoryError::integrity(AssetKind::Artifact, "workspace_id", error.to_string())
        })?,
        project_id: ProjectId::parse(&row.get::<_, String>(2)).map_err(|error| {
            RepositoryError::integrity(AssetKind::Artifact, "project_id", error.to_string())
        })?,
        file_path: row.get(3),
        ownership: row.get(4),
        content_hash: row.get(5),
        source_model_id: read_optional_identity(&row.get::<_, Option<String>>(6))?,
        source_baseline_id: read_optional_identity(&row.get::<_, Option<String>>(7))?,
        source_trace_id: read_optional_identity(&row.get::<_, Option<String>>(8))?,
        last_generated_at: read_optional_timestamp(
            AssetKind::Artifact,
            "last_generated_at",
            &row.get::<_, Option<String>>(9),
        )?,
        last_observed_hash: read_optional_identity(&row.get::<_, Option<String>>(10))?,
        created_at: read_timestamp(AssetKind::Artifact, "created_at", &row.get::<_, String>(11))?,
        updated_at: read_timestamp(AssetKind::Artifact, "updated_at", &row.get::<_, String>(12))?,
    })
}

impl ArtifactRepository for ScopedRepositories {
    fn insert(&self, record: &ArtifactRecord) -> RepositoryResult<ArtifactRecord> {
        let tenant = self.tenant.as_str().to_string();
        let artifact_id = record.artifact_id.to_string();
        let workspace_id = record.workspace_id.to_string();
        let project_id = record.project_id.to_string();
        let file_path = record.file_path.clone();
        let ownership = record.ownership.clone();
        let content_hash = record.content_hash.clone();
        let source_model = record.source_model_id.clone();
        let source_baseline = record.source_baseline_id.clone();
        let source_trace = record.source_trace_id.clone();
        let last_generated = record.last_generated_at.map(|t| t.to_canonical_text());
        let last_observed = record.last_observed_hash.clone();
        let created = record.created_at.to_canonical_text();
        let updated = record.updated_at.to_canonical_text();
        self.tx(|tx| {
            let row = tx
                .query_one(
                    &format!(
                        "INSERT INTO artifacts(artifact_id, tenant_id, workspace_id, project_id, \
                            file_path, ownership, content_hash, source_model_id, source_baseline_id, \
                            source_trace_id, last_generated_at, last_observed_hash, created_at, updated_at) \
                         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
                         RETURNING {ART_COLUMNS}"
                    ),
                    &[
                        &artifact_id,
                        &tenant,
                        &workspace_id,
                        &project_id,
                        &file_path,
                        &ownership,
                        &content_hash,
                        &source_model,
                        &source_baseline,
                        &source_trace,
                        &last_generated,
                        &last_observed,
                        &created,
                        &updated,
                    ],
                )
                .map_err(map_sql)?;
            map_artifact(&row)
        })
    }

    fn get(&self, artifact_id: ArtifactId) -> RepositoryResult<Option<ArtifactRecord>> {
        let id = artifact_id.to_string();
        self.tx(|tx| {
            let row = tx
                .query_opt(
                    &format!("SELECT {ART_COLUMNS} FROM artifacts WHERE artifact_id = $1"),
                    &[&id],
                )
                .map_err(map_sql)?;
            row.as_ref().map(map_artifact).transpose()
        })
    }

    fn find_by_path(
        &self,
        workspace_id: WorkspaceId,
        file_path: &str,
    ) -> RepositoryResult<Option<ArtifactRecord>> {
        let ws = workspace_id.to_string();
        let path = file_path.to_string();
        self.tx(|tx| {
            let row = tx
                .query_opt(
                    &format!(
                        "SELECT {ART_COLUMNS} FROM artifacts WHERE workspace_id = $1 AND file_path = $2"
                    ),
                    &[&ws, &path],
                )
                .map_err(map_sql)?;
            row.as_ref().map(map_artifact).transpose()
        })
    }

    fn list_by_workspace(
        &self,
        workspace_id: WorkspaceId,
    ) -> RepositoryResult<Vec<ArtifactRecord>> {
        let ws = workspace_id.to_string();
        self.tx(|tx| {
            let rows = tx
                .query(
                    &format!(
                        "SELECT {ART_COLUMNS} FROM artifacts WHERE workspace_id = $1 ORDER BY created_at"
                    ),
                    &[&ws],
                )
                .map_err(map_sql)?;
            rows.iter().map(map_artifact).collect()
        })
    }

    fn update_observed_hash(
        &self,
        artifact_id: ArtifactId,
        observed_hash: &str,
    ) -> RepositoryResult<ArtifactRecord> {
        let id = artifact_id.to_string();
        let hash = observed_hash.to_string();
        let now = Timestamp::now_utc().to_canonical_text();
        self.tx(|tx| {
            let updated = tx
                .execute(
                    "UPDATE artifacts SET last_observed_hash = $1, updated_at = $2 WHERE artifact_id = $3",
                    &[&hash, &now, &id],
                )
                .map_err(map_sql)?;
            if updated == 0 {
                return Err(not_found(
                    AssetKind::Artifact,
                    &id,
                    "更新观测哈希时记录不存在",
                ));
            }
            tx.query_opt(
                &format!("SELECT {ART_COLUMNS} FROM artifacts WHERE artifact_id = $1"),
                &[&id],
            )
            .map_err(map_sql)?
            .as_ref()
            .map(map_artifact)
            .transpose()?
            .ok_or_else(|| not_found(AssetKind::Artifact, &id, "更新后回读丢失"))
        })
    }

    fn delete(&self, artifact_id: ArtifactId) -> RepositoryResult<()> {
        let id = artifact_id.to_string();
        self.tx(|tx| {
            tx.execute("DELETE FROM artifacts WHERE artifact_id = $1", &[&id])
                .map_err(map_sql)?;
            Ok(())
        })
    }
}

// ── SchemaRepository / ValidationResultRepository（B10 §343）─────────────────────
//
// `SchemaDefinition` 是八段结构树、`ValidationResult` 含四层逐层结果，逐列展开会把契约
// 细节固化进库结构（MLT-IMPL-06 §5 末段「实际表结构以 Repository 实现设计为准」）。故
// `definition`/`payload` 整体落 JSON 文本，另存 `content_digest` 作可寻址凭据；语义逐条对齐
// SQLite 权威 `schema_store`：`save` 按状态分档（草稿可改、已发布不可原地改写），`record`
// 同身份同内容幂等、异内容 `AlreadyExists`（证据不可改写）。

/// 领域对象 → JSON 列文本（对齐 SQLite `to_text`，序列化失败 → `serialization`）。
fn to_json_text<T: Serialize>(
    asset: AssetKind,
    identity: &str,
    value: &T,
) -> RepositoryResult<String> {
    serde_json::to_string(value).map_err(|error| {
        RepositoryError::serialization(format!("{} {identity} 序列化：{error}", asset.as_str()))
    })
}

/// JSON 列文本 → 领域对象；不可解析属完整性问题（对齐 SQLite `from_text`，§9.2）。
fn from_json_text<T: DeserializeOwned>(
    asset: AssetKind,
    identity: &str,
    text: &str,
) -> RepositoryResult<T> {
    serde_json::from_str(text).map_err(|error| {
        RepositoryError::integrity(
            asset,
            identity.to_string(),
            format!("定义/结果 blob 不可解析：{error}"),
        )
    })
}

/// 规范化摘要文本（键序无关，同一语义定义永远得到同一值；对齐 SQLite `canonical_digest`）。
fn canonical_digest<T: Serialize>(value: &T) -> RepositoryResult<String> {
    let json = serde_json::to_value(value)
        .map_err(|error| RepositoryError::serialization(format!("定义转 Value 失败：{error}")))?;
    let canonical = modlattice_kernel::canonical::serialize(&json).map_err(|error| {
        RepositoryError::serialization(format!("规范化序列化失败：{}", error.message))
    })?;
    Ok(ContentDigest::of_canonical(&canonical).to_hex())
}

/// Schema 状态列解析（未知取值不得静默归类；对齐 SQLite `parse_schema_status`）。
fn parse_schema_status(identity: &str, text: &str) -> RepositoryResult<SchemaStatus> {
    SchemaStatus::parse(text).ok_or_else(|| {
        RepositoryError::integrity(
            AssetKind::Schema,
            identity.to_string(),
            format!("status=\"{text}\" 不在 Schema 五态词表内"),
        )
    })
}

fn read_schema_id(text: &str) -> RepositoryResult<SchemaId> {
    SchemaId::parse(text).map_err(|error| {
        RepositoryError::integrity(AssetKind::Schema, "schema_id", error.to_string())
    })
}

fn read_validation_id(text: &str) -> RepositoryResult<ValidationId> {
    ValidationId::parse(text).map_err(|error| {
        RepositoryError::integrity(AssetKind::Validation, "validation_id", error.to_string())
    })
}

fn read_model_ref(text: &str) -> RepositoryResult<ModelId> {
    ModelId::parse(text).map_err(|error| {
        RepositoryError::integrity(AssetKind::Validation, "model_id", error.to_string())
    })
}

fn read_revision_ref(text: &str) -> RepositoryResult<RevisionId> {
    RevisionId::parse(text).map_err(|error| {
        RepositoryError::integrity(AssetKind::Validation, "revision_id", error.to_string())
    })
}

/// Schema 列表投影列序（对齐 SQLite `find_by_model_type`）。
const SCHEMA_SUMMARY_COLUMNS: &str =
    "schema_id, schema_version, model_type, status, content_digest, registered_at";
/// 验证结果轻量投影列序（对齐 SQLite `list_for_revision`）。
const VALIDATION_COLUMNS: &str =
    "validation_id, model_id, revision_id, status, error_count, started_at, completed_at";

impl SchemaRepository for ScopedRepositories {
    fn save(&self, definition: &SchemaDefinition) -> RepositoryResult<()> {
        let schema_id = definition.schema_id().to_text();
        let version = definition.version().to_string();
        let identity = format!("{schema_id}/{version}");
        let digest = canonical_digest(definition)?;
        let payload = to_json_text(AssetKind::Schema, &identity, definition)?;
        let model_type = definition.model_type().as_str().to_string();
        let status = definition.status().as_str().to_string();
        let tenant = self.tenant.as_str().to_string();
        let registered = Timestamp::now_utc().to_canonical_text();
        self.tx(|tx| {
            let existing: Option<(String, String)> = tx
                .query_opt(
                    "SELECT status, content_digest FROM schemas \
                     WHERE schema_id = $1 AND schema_version = $2",
                    &[&schema_id, &version],
                )
                .map_err(map_sql)?
                .map(|row| (row.get::<_, String>(0), row.get::<_, String>(1)));
            match existing {
                None => {
                    tx.execute(
                        "INSERT INTO schemas(schema_id, tenant_id, schema_version, model_type, \
                            status, content_digest, definition, registered_at) \
                         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                        &[
                            &schema_id,
                            &tenant,
                            &version,
                            &model_type,
                            &status,
                            &digest,
                            &payload,
                            &registered,
                        ],
                    )
                    .map_err(|error| {
                        // 并发首次登记：同键已存在属「重复资产」，不是存储故障。
                        if error.code() == Some(&SqlState::UNIQUE_VIOLATION) {
                            return RepositoryError::already_exists(
                                AssetKind::Schema,
                                identity.clone(),
                                "同 (schema_id, version) 已被并发登记".to_string(),
                            );
                        }
                        map_sql(error)
                    })?;
                }
                Some((stored_status, stored_digest)) => {
                    let current = parse_schema_status(&identity, &stored_status)?;
                    // §5.1 末条：PUBLISHED/DEPRECATED/ARCHIVED 一律不可原地改写，同摘要重放幂等。
                    if current.guards_mutation() {
                        if stored_digest == digest {
                            return Ok(());
                        }
                        return Err(RepositoryError::conflict(
                            ModelId::generate(),
                            None,
                            None,
                            ConflictKind::SchemaPublished,
                        ));
                    }
                    if stored_digest == digest {
                        return Ok(());
                    }
                    tx.execute(
                        "UPDATE schemas SET model_type = $3, status = $4, content_digest = $5, \
                            definition = $6 WHERE schema_id = $1 AND schema_version = $2",
                        &[
                            &schema_id,
                            &version,
                            &model_type,
                            &status,
                            &digest,
                            &payload,
                        ],
                    )
                    .map_err(map_sql)?;
                }
            }
            Ok(())
        })
    }

    fn get(
        &self,
        schema_id: SchemaId,
        version: &str,
    ) -> RepositoryResult<Option<SchemaDefinition>> {
        let id = schema_id.to_text();
        let ver = version.to_string();
        let identity = format!("{id}/{ver}");
        self.tx(|tx| {
            let payload: Option<String> = tx
                .query_opt(
                    "SELECT definition FROM schemas WHERE schema_id = $1 AND schema_version = $2",
                    &[&id, &ver],
                )
                .map_err(map_sql)?
                .map(|row| row.get(0));
            payload
                .as_deref()
                .map(|text| from_json_text::<SchemaDefinition>(AssetKind::Schema, &identity, text))
                .transpose()
        })
    }

    fn versions(&self, schema_id: SchemaId) -> RepositoryResult<Vec<String>> {
        let id = schema_id.to_text();
        self.tx(|tx| {
            let rows = tx
                .query(
                    "SELECT schema_version FROM schemas WHERE schema_id = $1 ORDER BY schema_version ASC",
                    &[&id],
                )
                .map_err(map_sql)?;
            Ok(rows.into_iter().map(|row| row.get::<_, String>(0)).collect())
        })
    }

    fn find_by_model_type(
        &self,
        model_type: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<SchemaSummary>> {
        let mt = model_type.to_string();
        self.tx(|tx| {
            let rows = fetch_window_tx(
                tx,
                &format!(
                    "SELECT {SCHEMA_SUMMARY_COLUMNS} FROM schemas WHERE model_type = $1 \
                     ORDER BY schema_id ASC, schema_version ASC"
                ),
                &[&mt],
                page,
            )?;
            let mut items = Vec::with_capacity(rows.len());
            for row in &rows {
                let sid = row.get::<_, String>(0);
                let ver = row.get::<_, String>(1);
                let identity = format!("{sid}@{ver}");
                items.push(SchemaSummary {
                    schema_id: read_schema_id(&sid)?,
                    version: ver,
                    model_type: row.get(2),
                    status: parse_schema_status(&identity, &row.get::<_, String>(3))?,
                    content_digest: row.get(4),
                    registered_at: read_timestamp(
                        AssetKind::Schema,
                        "registered_at",
                        &row.get::<_, String>(5),
                    )?,
                });
            }
            Ok(PageOf::from_window(items, page))
        })
    }

    fn status_of(
        &self,
        schema_id: SchemaId,
        version: &str,
    ) -> RepositoryResult<Option<SchemaStatus>> {
        let id = schema_id.to_text();
        let ver = version.to_string();
        let identity = format!("{id}/{ver}");
        self.tx(|tx| {
            let text: Option<String> = tx
                .query_opt(
                    "SELECT status FROM schemas WHERE schema_id = $1 AND schema_version = $2",
                    &[&id, &ver],
                )
                .map_err(map_sql)?
                .map(|row| row.get(0));
            text.as_deref()
                .map(|value| parse_schema_status(&identity, value))
                .transpose()
        })
    }
}

impl ValidationResultRepository for ScopedRepositories {
    fn record(&self, result: &ValidationResult) -> RepositoryResult<()> {
        let identity = result.validation_id.to_text();
        let payload = to_json_text(AssetKind::Validation, &identity, result)?;
        let status = result.status.as_str().to_string();
        let error_count = i64::try_from(result.error_count()).unwrap_or(i64::MAX);
        let model_id = result.model_id.to_text();
        let revision_id = result.revision_id.to_text();
        let started = result.started_at.to_canonical_text();
        let completed = result.completed_at.to_canonical_text();
        let tenant = self.tenant.as_str().to_string();
        self.tx(|tx| {
            let existing: Option<String> = tx
                .query_opt(
                    "SELECT payload FROM validation_results WHERE validation_id = $1",
                    &[&identity],
                )
                .map_err(map_sql)?
                .map(|row| row.get(0));
            match existing {
                None => {
                    tx.execute(
                        "INSERT INTO validation_results(validation_id, tenant_id, model_id, \
                            revision_id, status, error_count, started_at, completed_at, payload) \
                         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
                        &[
                            &identity,
                            &tenant,
                            &model_id,
                            &revision_id,
                            &status,
                            &error_count,
                            &started,
                            &completed,
                            &payload,
                        ],
                    )
                    .map_err(|error| {
                        if error.code() == Some(&SqlState::UNIQUE_VIOLATION) {
                            return RepositoryError::already_exists(
                                AssetKind::Validation,
                                identity.clone(),
                                "验证身份已被并发登记".to_string(),
                            );
                        }
                        map_sql(error)
                    })?;
                }
                // 语义比较而非文本比较：同一次验证的重试必须幂等，而证据本身不得被改写。
                Some(stored) => {
                    let previous = from_json_text::<ValidationResult>(
                        AssetKind::Validation,
                        &identity,
                        &stored,
                    )?;
                    if previous != *result {
                        return Err(RepositoryError::already_exists(
                            AssetKind::Validation,
                            identity.clone(),
                            "验证证据不可改写：同身份已存在不同内容的记录".to_string(),
                        ));
                    }
                }
            }
            Ok(())
        })
    }

    fn get(&self, validation_id: ValidationId) -> RepositoryResult<Option<ValidationResult>> {
        let id = validation_id.to_text();
        self.tx(|tx| {
            let payload: Option<String> = tx
                .query_opt(
                    "SELECT payload FROM validation_results WHERE validation_id = $1",
                    &[&id],
                )
                .map_err(map_sql)?
                .map(|row| row.get(0));
            payload
                .as_deref()
                .map(|text| from_json_text::<ValidationResult>(AssetKind::Validation, &id, text))
                .transpose()
        })
    }

    fn latest_for_revision(
        &self,
        model_id: ModelId,
        revision_id: RevisionId,
    ) -> RepositoryResult<Option<ValidationResult>> {
        let model = model_id.to_text();
        let revision = revision_id.to_text();
        self.tx(|tx| {
            let row = tx
                .query_opt(
                    "SELECT validation_id, payload FROM validation_results \
                     WHERE model_id = $1 AND revision_id = $2 \
                     ORDER BY completed_at DESC, validation_id ASC LIMIT 1",
                    &[&model, &revision],
                )
                .map_err(map_sql)?;
            row.as_ref()
                .map(|r| {
                    let identity = r.get::<_, String>(0);
                    let payload = r.get::<_, String>(1);
                    from_json_text::<ValidationResult>(AssetKind::Validation, &identity, &payload)
                })
                .transpose()
        })
    }

    fn list_for_revision(
        &self,
        revision_id: RevisionId,
        page: Page,
    ) -> RepositoryResult<PageOf<ValidationSummary>> {
        let revision = revision_id.to_text();
        self.tx(|tx| {
            let rows = fetch_window_tx(
                tx,
                &format!(
                    "SELECT {VALIDATION_COLUMNS} FROM validation_results WHERE revision_id = $1 \
                     ORDER BY completed_at DESC, validation_id ASC"
                ),
                &[&revision],
                page,
            )?;
            let mut items = Vec::with_capacity(rows.len());
            for row in &rows {
                items.push(ValidationSummary {
                    validation_id: read_validation_id(&row.get::<_, String>(0))?,
                    model_id: read_model_ref(&row.get::<_, String>(1))?,
                    revision_id: read_revision_ref(&row.get::<_, String>(2))?,
                    status: row.get(3),
                    error_count: row.get::<_, i64>(4).max(0) as u64,
                    started_at: read_timestamp(
                        AssetKind::Validation,
                        "started_at",
                        &row.get::<_, String>(5),
                    )?,
                    completed_at: read_timestamp(
                        AssetKind::Validation,
                        "completed_at",
                        &row.get::<_, String>(6),
                    )?,
                });
            }
            Ok(PageOf::from_window(items, page))
        })
    }

    fn count_by_status(&self, model_id: ModelId) -> RepositoryResult<Vec<(String, u64)>> {
        let model = model_id.to_text();
        self.tx(|tx| {
            let rows = tx
                .query(
                    "SELECT status, COUNT(*) FROM validation_results WHERE model_id = $1 \
                     GROUP BY status ORDER BY status ASC",
                    &[&model],
                )
                .map_err(map_sql)?;
            Ok(rows
                .into_iter()
                .map(|row| (row.get::<_, String>(0), row.get::<_, i64>(1).max(0) as u64))
                .collect())
        })
    }
}
