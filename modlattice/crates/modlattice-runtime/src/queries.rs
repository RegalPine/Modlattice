//! 读侧端口的 runtime 实现（完整 P0 收口 B11 剩余 §1）。
//!
//! ## 为什么落在 runtime 而不是宿主
//!
//! [`ExecutionQueryPort`]／[`AssetQueryPort`]／[`ApprovalPort`] 的实现只是把中立查询
//! 转调 `*Repository` 端口，不含任何部署形态相关的决策。此前 `RuntimeTracePort`／
//! `AuthPort` 放在 `modlattice-local` 是因为它们要持有 `Authenticator` 这类**宿主
//! 生命周期内创建**的对象；而这里的实现只依赖 [`CoreRuntime`] 已经装配好的仓储集合，
//! 放在 runtime 才能让 Local 与 Server 共用同一份查询语义（计划 §三「宿主只装配和
//! 桥接」／§四 B03「不复制业务规则」）。
//!
//! ## 三条硬纪律
//!
//! 1. **过滤下推**：executions／models／schemas 的列表走各自仓储的条件查询端口，
//!    不取全量再内存筛（单库已无 RLS 兜底，B10 作废后这是唯一防线，见 §十一 A3）。
//!    `ProjectRepository`／`GenerationRepository` 本身不提供分页形状，故那几处
//!    只做「先取全量、总数即真实长度」的切片——绝不返回推算出来的总数。
//! 2. **总数诚实**：仓储给了 `COUNT(*)` 就用 [`PageEnvelope::with_total`]，
//!    没给就用 [`PageEnvelope::unknown_total`]，绝不用 `offset + items.len()` 冒充。
//! 3. **日志只投影事实**：`GET /executions/{id}/logs` 的内容全部来自
//!    `ExecutionRecord` 列与已登记 [`EvidenceRecord`]。Worker 侧按 B08 §2 只落
//!    有界输出摘要，原始 stdout/stderr 未持久化；ContentStore 里的任务输入正文
//!    同样**不得**倒进日志端点。缺真实来源时返回的条目就是少，不补齐。

use std::sync::Arc;

use modlattice_adapter_common::ports::{ApprovalDecisionKind, ApprovalPort, ApprovalView};
use modlattice_adapter_common::query_ports::{
    AssetQueryPort, ExecutionListQuery, ExecutionLogView, ExecutionQueryPort, ExecutionSummaryView,
    GenerationDetailView, GenerationDiffView, GenerationFileEntry, GenerationSummaryView,
    ModelDetailView, ModelSummaryView, PageEnvelope, PageQuery, ProjectDetailView,
    ProjectSummaryView, PrototypeDetailView, PrototypePackageView, PrototypeSummaryView,
    PrototypeVersionView, ReadScope, SchemaDetailView, SchemaSummaryView,
};
use modlattice_capability::{CapabilityError, CapabilityErrorKind, ExecutionStatus};
use modlattice_kernel::{ExecutionId, ModelId, ProjectId, SchemaId, Timestamp};
use modlattice_repository::{
    ApprovalRecord, ApprovalRepository, EvidenceRecord, EvidenceRepository, ExecutionFilter,
    ExecutionRecord, ExecutionRepository, GenerationRecord, GenerationRepository, HistorySort,
    ModelFilter, ModelRepository, ModelSort, Page, ProjectRecord, ProjectRepository,
    PrototypeRegistryRepository, RepositoryError, SchemaRepository, ValidationResultRepository,
    WorkspaceRepository,
};

use crate::assembly::CoreRuntime;

/// 参数不合法（分页越界、词表外状态、身份格式错）。
fn invalid(path: &str, reason: impl Into<String>) -> CapabilityError {
    CapabilityError::invalid_field(path, reason)
}

/// 仓储错误上浮：保留稳定码，分类由 capability 的保守映射决定。
fn storage(err: RepositoryError) -> CapabilityError {
    CapabilityError::from_domain_error(&err.to_domain_error())
}

/// 把中立分页参数换算为仓储 [`Page`]。
///
/// 越界一律拒绝而非夹取：静默把 `page_size=100000` 缩到 500 会让调用方以为自己
/// 拿到了完整数据，比直接报错更难诊断。
fn to_window(page: PageQuery) -> Result<Page, CapabilityError> {
    if page.page == 0 {
        return Err(invalid("page", "页码从 1 起算，0 不是合法页码"));
    }
    if page.page_size == 0 || page.page_size > Page::MAX_LIMIT {
        return Err(invalid(
            "page_size",
            format!("每页条数允许 1..={}，越界不被静默夹取", Page::MAX_LIMIT),
        ));
    }
    let offset = u64::from(page.page - 1) * u64::from(page.page_size);
    Page::new(offset, page.page_size).map_err(storage)
}

/// 对**仓储未提供分页形状**的读侧做切片（`page` 必须已经过 [`to_window`] 校验）。
///
/// 总数取切片前的真实长度，因此 `total_count` 不是推算值；但整表进内存的代价
/// 已在此注明，待 `ProjectRepository`/`GenerationRepository` 补分页端口后替换。
fn slice_all<T: Clone>(all: &[T], page: PageQuery, window: &Page) -> PageEnvelope<T> {
    let total = all.len() as u64;
    let start = usize::try_from(window.offset)
        .unwrap_or(all.len())
        .min(all.len());
    let limit = usize::try_from(window.limit).unwrap_or(usize::MAX);
    let end = start.saturating_add(limit).min(all.len());
    let items = all[start..end].to_vec();
    PageEnvelope::with_total(items, page, total, end < all.len())
}

/// 由仓储分页结果构造中立结果（总数缺失时如实报「未知」）。
fn envelope<T>(
    items: Vec<T>,
    page: PageQuery,
    total: Option<u64>,
    has_more: bool,
) -> PageEnvelope<T> {
    match total {
        Some(count) => PageEnvelope::with_total(items, page, count, has_more),
        None => PageEnvelope::unknown_total(items, page, has_more),
    }
}

/// 空描述读作 `None`（仓储列允许空串，工作台把它显示为「未填写」而不是空字符串）。
fn blank_to_none(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

// ── 执行读侧 ────────────────────────────────────────────────────────────────

/// 状态到日志级别的映射：终态失败类为 ERROR，需要人工介入的为 WARN，其余 INFO。
fn level_of(status: ExecutionStatus) -> &'static str {
    match status {
        ExecutionStatus::Failed | ExecutionStatus::Rejected | ExecutionStatus::TimedOut => "ERROR",
        ExecutionStatus::Cancelled | ExecutionStatus::NeedsRecovery => "WARN",
        ExecutionStatus::Accepted
        | ExecutionStatus::Pending
        | ExecutionStatus::Authorized
        | ExecutionStatus::Running
        | ExecutionStatus::CancelRequested
        | ExecutionStatus::Succeeded => "INFO",
    }
}

/// 执行摘要投影（逐列取自 [`ExecutionRecord`]，无派生字段）。
fn execution_summary(record: &ExecutionRecord) -> ExecutionSummaryView {
    ExecutionSummaryView {
        id: record.execution_id.to_text(),
        capability_id: record.capability_id.clone(),
        capability_version: record.capability_version.clone(),
        status: record.status.as_str().to_string(),
    }
}

/// 把一次执行的**已落库事实**投影为日志条目。
///
/// 每条都注明自己来自哪个列／哪条证据，因此「日志少」等价于「事实少」，
/// 不存在把空白填成话术的空间。
fn project_facts(record: &ExecutionRecord, evidences: &[EvidenceRecord]) -> Vec<ExecutionLogView> {
    let id = record.execution_id.to_text();
    let mut facts = vec![ExecutionLogView {
        timestamp: record.started_at.to_canonical_text(),
        level: "INFO".to_string(),
        message: format!(
            "execution {id} accepted: capability={}@{} actor={} actor_type={} type={}",
            record.capability_id,
            record.capability_version,
            record.actor_id,
            record.actor_type.as_str(),
            record.execution_type.as_str(),
        ),
    }];
    if let Some(handler) = &record.handler_id {
        facts.push(ExecutionLogView {
            timestamp: record.started_at.to_canonical_text(),
            level: "INFO".to_string(),
            message: format!("execution {id} dispatched to handler={handler}"),
        });
    }
    if let Some(digest) = &record.input_digest {
        facts.push(ExecutionLogView {
            timestamp: record.started_at.to_canonical_text(),
            level: "INFO".to_string(),
            // 只报摘要，不报正文：B08 §2 明文禁止把任务输入写进执行日志。
            message: format!("execution {id} input digest={digest}"),
        });
    }
    for evidence in evidences {
        facts.push(ExecutionLogView {
            timestamp: evidence.created_at.to_canonical_text(),
            level: "INFO".to_string(),
            message: format!(
                "evidence {} type={} subject={} artifact={} digest={}",
                evidence.evidence_id,
                evidence.evidence_type,
                evidence.subject_id,
                evidence.artifact_reference,
                evidence.content_digest,
            ),
        });
    }
    if let Some(output_digest) = &record.output_digest {
        facts.push(ExecutionLogView {
            timestamp: record
                .completed_at
                .unwrap_or(record.started_at)
                .to_canonical_text(),
            level: "INFO".to_string(),
            message: format!("execution {id} output digest={output_digest}"),
        });
    }
    if let Some(completed_at) = record.completed_at {
        // error_code 在终态且非成功时必然有值（ExecutionRecord 列注释）；缺失就照实缺。
        let mut message = format!("execution {id} final status={}", record.status.as_str());
        if let Some(code) = &record.error_code {
            message.push_str(&format!(", error_code={code}"));
        }
        facts.push(ExecutionLogView {
            timestamp: completed_at.to_canonical_text(),
            level: level_of(record.status).to_string(),
            message,
        });
    } else {
        facts.push(ExecutionLogView {
            timestamp: record.started_at.to_canonical_text(),
            level: level_of(record.status).to_string(),
            message: format!("execution {id} current status={}", record.status.as_str()),
        });
    }
    facts
}

/// [`ExecutionQueryPort`] 的 SQLite 实现：转调 `ExecutionRepository`／`EvidenceRepository`。
pub struct RuntimeExecutionQueryPort {
    executions: Arc<dyn ExecutionRepository>,
    evidences: Arc<dyn EvidenceRepository>,
}

impl RuntimeExecutionQueryPort {
    /// 从共享装配取仓储端口（不另开数据库连接）。
    #[must_use]
    pub fn new(runtime: &CoreRuntime) -> Self {
        Self {
            executions: runtime.executions(),
            evidences: runtime.evidences(),
        }
    }
}

impl ExecutionQueryPort for RuntimeExecutionQueryPort {
    fn list(
        &self,
        scope: &ReadScope,
        query: &ExecutionListQuery,
        page: PageQuery,
    ) -> Result<PageEnvelope<ExecutionSummaryView>, CapabilityError> {
        let window = to_window(page)?;
        // 词表外的状态串必须报错：当成「无过滤」会让拼错的状态返回全量记录。
        let status = match query.status.as_deref() {
            Some(text) => Some(ExecutionStatus::parse(text).ok_or_else(|| {
                invalid("status", format!("\"{text}\" 不在执行状态十一态词表内"))
            })?),
            None => None,
        };
        let filter = ExecutionFilter {
            capability_id: query.capability_id.clone(),
            status,
            workspace_id: None,
            project_id: None,
            unfinished_only: false,
        };
        // 租户作用域下推到 SQL：单库无 RLS 兜底，这里不筛就没人筛（§十一 A3）。
        // 0015 之前落库（tenant_id IS NULL）的无主遗留行对任何租户都不可见。
        let result = self
            .executions
            .list_scoped(&scope.tenant, &filter, window)
            .map_err(storage)?;
        let items = result.items.iter().map(execution_summary).collect();
        Ok(envelope(items, page, result.total, result.has_more))
    }

    fn logs(
        &self,
        scope: &ReadScope,
        execution_id: &str,
        page: PageQuery,
    ) -> Result<PageEnvelope<ExecutionLogView>, CapabilityError> {
        let window = to_window(page)?;
        let id = ExecutionId::parse(execution_id).map_err(|err| invalid("id", err.to_string()))?;
        // §十一 A3：授权不再只是「调用侧负责」的口头约定——作用域读取在本实现里下推到
        // SQL，归属不符与不存在给同一个 `NotFound`，不泄露“这条执行是否存在于别人名下”。
        let record = self
            .executions
            .get_scoped(&scope.tenant, id)
            .map_err(storage)?
            .ok_or_else(|| {
                CapabilityError::new(
                    CapabilityErrorKind::CapabilityNotFound,
                    format!("执行 {execution_id} 不存在"),
                )
            })?;
        let evidences = self.evidences.list_for_execution(id).map_err(storage)?;
        let facts = project_facts(&record, &evidences);
        Ok(slice_all(&facts, page, &window))
    }
}

// ── 资产读侧 ────────────────────────────────────────────────────────────────

/// 项目摘要投影。
fn project_summary(record: &ProjectRecord) -> ProjectSummaryView {
    ProjectSummaryView {
        id: record.project_id.to_text(),
        name: record.name.clone(),
        description: blank_to_none(record.description.clone()),
        created_at: record.created_at.to_canonical_text(),
        updated_at: record.updated_at.to_canonical_text(),
    }
}

/// [`AssetQueryPort`] 的 SQLite 实现：转调六个真实仓储端口。
pub struct RuntimeAssetQueryPort {
    projects: Arc<dyn ProjectRepository>,
    workspaces: Arc<dyn WorkspaceRepository>,
    models: Arc<dyn ModelRepository>,
    schemas: Arc<dyn SchemaRepository>,
    prototypes: Arc<dyn PrototypeRegistryRepository>,
    generations: Arc<dyn GenerationRepository>,
    validations: Arc<dyn ValidationResultRepository>,
}

impl RuntimeAssetQueryPort {
    /// 从共享装配取仓储端口。
    #[must_use]
    pub fn new(runtime: &CoreRuntime) -> Self {
        Self {
            projects: runtime.projects(),
            workspaces: runtime.workspaces(),
            models: runtime.models(),
            schemas: runtime.schemas(),
            prototypes: runtime.prototypes(),
            generations: runtime.generations(),
            validations: runtime.validations(),
        }
    }
}

impl AssetQueryPort for RuntimeAssetQueryPort {
    fn list_projects(
        &self,
        page: PageQuery,
    ) -> Result<PageEnvelope<ProjectSummaryView>, CapabilityError> {
        let window = to_window(page)?;
        let records = self.projects.list_all().map_err(storage)?;
        let items: Vec<ProjectSummaryView> = records.iter().map(project_summary).collect();
        Ok(slice_all(&items, page, &window))
    }

    fn project(&self, project_id: &str) -> Result<Option<ProjectDetailView>, CapabilityError> {
        let id = ProjectId::parse(project_id).map_err(|err| invalid("id", err.to_string()))?;
        let Some(record) = self.projects.get(id).map_err(storage)? else {
            return Ok(None);
        };
        // 根目录只从真实 workspaces 行取；未绑定工作区时报 None，不填占位路径。
        let root_path = match record.workspace_id {
            Some(workspace_id) => self
                .workspaces
                .get(workspace_id)
                .map_err(storage)?
                .map(|workspace| workspace.root_path),
            None => None,
        };
        Ok(Some(ProjectDetailView {
            summary: project_summary(&record),
            lifecycle_status: record.lifecycle_status.as_str().to_string(),
            primary_model_id: record.primary_model_id.map(|model| model.to_text()),
            active_baseline_id: record.active_baseline_id.map(|baseline| baseline.to_text()),
            root_path,
        }))
    }

    fn list_models(
        &self,
        model_type: Option<&str>,
        page: PageQuery,
    ) -> Result<PageEnvelope<ModelSummaryView>, CapabilityError> {
        let window = to_window(page)?;
        let filter = match model_type {
            Some(key) => ModelFilter::empty().with_model_type(key),
            None => ModelFilter::empty(),
        };
        let result = self
            .models
            .find(&filter, ModelSort::UpdatedAtDesc, window)
            .map_err(storage)?;
        let items = result
            .items
            .iter()
            .map(|summary| ModelSummaryView {
                id: summary.model_id.to_text(),
                name: summary.name.clone(),
                model_type: summary.model_type.clone(),
                schema_id: summary.schema_id.clone(),
                status: summary.status.clone(),
                current_revision_id: summary.current_revision.map(|revision| revision.to_text()),
                revision_count: summary.revision_count,
                created_at: summary.created_at.to_canonical_text(),
                updated_at: summary.updated_at.to_canonical_text(),
            })
            .collect();
        Ok(envelope(items, page, result.total, result.has_more))
    }

    fn model(&self, model_id: &str) -> Result<Option<ModelDetailView>, CapabilityError> {
        let id = ModelId::parse(model_id).map_err(|err| invalid("id", err.to_string()))?;
        let Some(record) = self.models.get(id).map_err(storage)? else {
            return Ok(None);
        };
        let metadata = record.model.metadata();
        let current = record.current_revision;
        // `load_revision` 回读不到已登记的修订指针 = 索引与主记录不符，
        // 必须报完整性错误，不能当成「没有修订」而给出空内容详情。
        let revision = match current {
            Some(revision_id) => Some(
                self.models
                    .load_revision(revision_id)
                    .map_err(storage)?
                    .ok_or_else(|| {
                        CapabilityError::new(
                            CapabilityErrorKind::InternalError,
                            format!("模型 {model_id} 的当前修订 {revision_id} 回读不到修订记录"),
                        )
                    })?,
            ),
            None => None,
        };
        // 验证状态只有两个真实来源：有修订→查最新验证结果；无修订→NOT_EXECUTED（没跑过）。
        let validation = match (current, revision.as_ref()) {
            (Some(revision_id), Some(revision)) => self
                .validations
                .latest_for_revision(revision.model_id(), revision_id)
                .map_err(storage)?,
            _ => None,
        };
        let validation_status = validation
            .as_ref()
            .map(|result| result.status.as_str().to_string())
            .unwrap_or_else(|| "NOT_EXECUTED".to_string());
        let validation_result = validation
            .as_ref()
            .map(|result| {
                serde_json::to_value(result).map_err(|err| {
                    CapabilityError::new(
                        CapabilityErrorKind::InternalError,
                        format!("验证结果无法序列化为本体：{err}"),
                    )
                })
            })
            .transpose()?;
        // 修订总数走 `history` 的真实 COUNT(*)，不拿 0 或本页行数冒充（B11 剩余 §1）。
        let history = self
            .models
            .history(
                id,
                HistorySort::NumberDesc,
                Page::new(0, 1).map_err(storage)?,
            )
            .map_err(storage)?;
        let revision_count = history.total.ok_or_else(|| {
            CapabilityError::new(
                CapabilityErrorKind::InternalError,
                format!("模型 {model_id} 的修订计数端口未返回总数，拒绝推算"),
            )
        })?;
        let content = revision
            .as_ref()
            .map(|rev| rev.content().to_value())
            .unwrap_or_else(|| record.model.content().to_value());
        Ok(Some(ModelDetailView {
            summary: ModelSummaryView {
                id: metadata.id().to_text(),
                name: metadata.name().as_str().to_string(),
                model_type: metadata.model_type().as_str().to_string(),
                schema_id: metadata.schema_id().to_text(),
                status: metadata.status().as_str().to_string(),
                current_revision_id: current.map(|r| r.to_text()),
                revision_count,
                created_at: metadata.created_at().to_canonical_text(),
                updated_at: metadata.updated_at().to_canonical_text(),
            },
            content,
            validation_status,
            validation_result,
        }))
    }

    fn list_schemas(
        &self,
        model_type: Option<&str>,
        page: PageQuery,
    ) -> Result<PageEnvelope<SchemaSummaryView>, CapabilityError> {
        let window = to_window(page)?;
        // `find_by_model_type` 是唯一分页形状：无 model_type 时无法条件化，
        // 报「缺参数」而不是遍历全表再筛（单库无 RLS 兜底）。
        let key = model_type.ok_or_else(|| {
            invalid(
                "model_type",
                "Schema 目录必须按模型类型检索：注册表无其它分页查询形状，不给条件即等价于全表扫",
            )
        })?;
        let result = self
            .schemas
            .find_by_model_type(key, window)
            .map_err(storage)?;
        let items = result
            .items
            .iter()
            .map(|summary| SchemaSummaryView {
                id: summary.schema_id.to_text(),
                version: summary.version.clone(),
                category: summary.model_type.clone(),
                status: summary.status.as_str().to_string(),
                content_digest: summary.content_digest.clone(),
                created_at: summary.registered_at.to_canonical_text(),
            })
            .collect();
        Ok(envelope(items, page, result.total, result.has_more))
    }

    fn schema(&self, schema_id: &str) -> Result<Option<SchemaDetailView>, CapabilityError> {
        let id = SchemaId::parse(schema_id).map_err(|err| invalid("id", err.to_string()))?;
        // 端点只给 id，而注册表按 `(id, version)` 存储：取已登记的最新版本回读，
        // 并在视图里把具体版本号带出去，不「默认取 1.0.0」。
        let versions = self.schemas.versions(id).map_err(storage)?;
        let Some(version) = versions.last().cloned() else {
            return Ok(None);
        };
        let Some(definition) = self.schemas.get(id, &version).map_err(storage)? else {
            return Ok(None);
        };
        Ok(Some(SchemaDetailView {
            id: definition.identity.schema_id().to_text(),
            name: definition.metadata.name.as_str().to_string(),
            version: definition.metadata.version.as_str().to_string(),
            category: definition.model_type.as_str().to_string(),
            status: definition.metadata.status.as_str().to_string(),
            description: blank_to_none(definition.metadata.description.clone()),
            definition: definition.json_schema.clone(),
        }))
    }

    fn list_prototypes(
        &self,
        page: PageQuery,
    ) -> Result<PageEnvelope<PrototypeSummaryView>, CapabilityError> {
        let window = to_window(page)?;
        let result = self.prototypes.list_definitions(window).map_err(storage)?;
        let items = result
            .items
            .iter()
            .map(|definition| PrototypeSummaryView {
                id: definition.prototype_id().to_text(),
                name: definition.name().as_str().to_string(),
                category: definition.category().as_str().to_string(),
                version: definition
                    .latest_version()
                    .map(|version| version.as_str())
                    .unwrap_or_default(),
                status: definition.status().as_str().to_string(),
                created_at: definition.created_at().to_canonical_text(),
            })
            .collect();
        Ok(envelope(items, page, result.total, result.has_more))
    }

    fn prototype(
        &self,
        prototype_id: &str,
    ) -> Result<Option<PrototypeDetailView>, CapabilityError> {
        let Some(definition) = self
            .prototypes
            .find_definition(prototype_id)
            .map_err(storage)?
        else {
            return Ok(None);
        };
        let versions = self
            .prototypes
            .list_versions(prototype_id)
            .map_err(storage)?
            .iter()
            .map(|record| PrototypeVersionView {
                version: record.version.as_str(),
                manifest_ref: record.manifest_ref.clone(),
                package_hash: record.package_hash.clone(),
                release_status: record.release_status.as_str().to_string(),
                published_at: record.published_at.map(|at| at.to_canonical_text()),
            })
            .collect();
        Ok(Some(PrototypeDetailView {
            summary: PrototypeSummaryView {
                id: definition.prototype_id().to_text(),
                name: definition.name().as_str().to_string(),
                category: definition.category().as_str().to_string(),
                version: definition
                    .latest_version()
                    .map(|version| version.as_str())
                    .unwrap_or_default(),
                status: definition.status().as_str().to_string(),
                created_at: definition.created_at().to_canonical_text(),
            },
            description: definition.description().to_string(),
            updated_at: definition.updated_at().to_canonical_text(),
            tags: definition.tags().to_vec(),
            versions,
        }))
    }

    fn prototype_package(
        &self,
        prototype_id: &str,
        version: &str,
    ) -> Result<Option<PrototypePackageView>, CapabilityError> {
        // 只转调版本行：包摘要与发布状态都以 Registry 登记值为，不回 Manifest 取自述值。
        let record = self
            .prototypes
            .find_version(prototype_id, version)
            .map_err(storage)?;
        Ok(record.map(|record| {
            let usable_for_generation = record.is_published();
            PrototypePackageView {
                prototype_id: record.prototype_id,
                version: record.version.as_str().to_string(),
                manifest_ref: record.manifest_ref,
                package_ref: record.package_ref,
                package_hash: record.package_hash,
                release_status: record.release_status.as_str().to_string(),
                published_at: record.published_at.map(|at| at.to_canonical_text()),
                usable_for_generation,
            }
        }))
    }

    fn list_generations(
        &self,
        project: Option<&str>,
        page: PageQuery,
    ) -> Result<PageEnvelope<GenerationSummaryView>, CapabilityError> {
        let window = to_window(page)?;
        // 无项目作用域直接拒绝：GenerationRepository 没有跨项目分页形状，
        // 放宽就等于全表扫（B11 剩余 §1「不得以 mock 页面充数」的另一面是不得偷扫）。
        let project_id =
            ProjectId::parse(project.ok_or_else(|| {
                invalid("project", "生成记录必须按项目检索：注册表不提供跨项目列表")
            })?)
            .map_err(|err| invalid("project", err.to_string()))?;
        let records = self
            .generations
            .list_records_for_project(project_id)
            .map_err(storage)?;
        let items: Vec<GenerationSummaryView> = records
            .iter()
            .map(generation_summary)
            .rev() // 记录按 recorded_at 升序返回，列表页要最近优先。
            .collect();
        Ok(slice_all(&items, page, &window))
    }

    fn generation(
        &self,
        generation_id: &str,
    ) -> Result<Option<GenerationDetailView>, CapabilityError> {
        let Some(record) = self
            .generations
            .latest_record_for_request(generation_id)
            .map_err(storage)?
        else {
            return Ok(None);
        };
        Ok(Some(GenerationDetailView {
            summary: generation_summary(&record),
            plan_hash: record.plan_hash.clone(),
            written_paths: record.written_paths.clone(),
            skipped_paths: record.skipped_paths.clone(),
            errors: record.errors.clone(),
            journal_ref: record.journal_ref.clone(),
        }))
    }

    fn generation_diff(
        &self,
        generation_id: &str,
    ) -> Result<Option<GenerationDiffView>, CapabilityError> {
        let Some(record) = self
            .generations
            .latest_record_for_request(generation_id)
            .map_err(storage)?
        else {
            return Ok(None);
        };
        // 差异条目只由真实写入／跳过路径登记构成：written＝updated，
        // skipped＝unchanged。渲染阶段被跳过的字节未变，报 unchanged 是事实。
        let mut files: Vec<GenerationFileEntry> = record
            .written_paths
            .iter()
            .map(|path| GenerationFileEntry {
                path: path.clone(),
                action: "UPDATED".to_string(),
            })
            .collect();
        files.extend(record.skipped_paths.iter().map(|path| GenerationFileEntry {
            path: path.clone(),
            action: "UNCHANGED".to_string(),
        }));
        Ok(Some(GenerationDiffView {
            generation_id: record.request_id.clone(),
            plan_hash: record.plan_hash.clone(),
            files,
            errors: record.errors.clone(),
        }))
    }
}

/// 生成记录摘要投影。`success` 位是唯一状态来源，不引入第四套状态词表。
fn generation_summary(record: &GenerationRecord) -> GenerationSummaryView {
    GenerationSummaryView {
        id: record.request_id.clone(),
        project_id: record.project_id.to_text(),
        status: if record.success {
            "SUCCEEDED"
        } else {
            "FAILED"
        }
        .to_string(),
        created_at: record.recorded_at.to_canonical_text(),
    }
}

// ── 审批端口 ────────────────────────────────────────────────────────────────

/// 审批视图投影。`target_resource` 取项目，无项目时退回工作区——两者都是真实列。
fn approval_view(record: &ApprovalRecord) -> ApprovalView {
    ApprovalView {
        approval_id: record.approval_id.clone(),
        operation: record.operation.clone().unwrap_or_default(),
        target_resource: record
            .project_id
            .clone()
            .or_else(|| record.workspace_id.clone())
            .unwrap_or_default(),
        input_digest: record.input_digest.clone().unwrap_or_default(),
        status: record.decision.clone(),
        decided_by: record.decided_by.clone(),
    }
}

/// [`ApprovalPort`] 的 SQLite 实现（B10 作废后由单库 `approvals` 表承接）。
///
/// 此前 Local 宿主不注入审批端口、REST 端点回 503；B11 剩余 §1 要求真实接线，
/// 因此这里补上，并把「谁能决定」的判定收回记录本身：只有 `approver_id`
/// 指定的主体可以裁决，且已决记录不可改写。
pub struct RuntimeApprovalPort {
    approvals: Arc<dyn ApprovalRepository>,
}

impl RuntimeApprovalPort {
    /// 从共享装配取审批仓储端口。
    #[must_use]
    pub fn new(runtime: &CoreRuntime) -> Self {
        Self {
            approvals: runtime.approvals(),
        }
    }
}

impl ApprovalPort for RuntimeApprovalPort {
    fn list(&self, principal: &str) -> Result<Vec<ApprovalView>, CapabilityError> {
        let page = to_window(PageQuery {
            page: 1,
            page_size: Page::DEFAULT_LIMIT,
        })?;
        let result = self
            .approvals
            .list_for_approver(principal, page)
            .map_err(storage)?;
        if result.has_more {
            // 超出一页说明待办积压，静默截断会让人以为审批已经处理完。
            return Err(CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                format!(
                    "主体 {principal} 的审批记录超过单页上限 {}，请改用分页入口读取",
                    Page::DEFAULT_LIMIT
                ),
            ));
        }
        Ok(result.items.iter().map(approval_view).collect())
    }

    fn decide(
        &self,
        approval_id: &str,
        decision: ApprovalDecisionKind,
        principal: &str,
    ) -> Result<ApprovalView, CapabilityError> {
        let record = self
            .approvals
            .get(approval_id)
            .map_err(storage)?
            .ok_or_else(|| {
                CapabilityError::new(
                    CapabilityErrorKind::CapabilityNotFound,
                    format!("审批 {approval_id} 不存在"),
                )
            })?;
        // 决定权属于记录里指定的审批人，不属于自报身份的调用方（B03 §3／§4）。
        if record.approver_id != principal {
            return Err(CapabilityError::new(
                CapabilityErrorKind::AuthorizationDenied,
                format!("审批 {approval_id} 指定的审批人不是 {principal}"),
            ));
        }
        let text = match decision {
            ApprovalDecisionKind::Approved => "APPROVED",
            ApprovalDecisionKind::Rejected => "REJECTED",
        };
        let now = Timestamp::now_utc().to_canonical_text();
        let affected = self
            .approvals
            .decide(approval_id, text, &now, principal)
            .map_err(storage)?;
        if affected == 0 {
            // CAS 未命中：已决记录不得被改写（历史批准是审计事实）。
            return Err(CapabilityError::new(
                CapabilityErrorKind::RevisionConflict,
                format!("审批 {approval_id} 已经作出决定，不可重复裁决"),
            ));
        }
        let updated = self
            .approvals
            .get(approval_id)
            .map_err(storage)?
            .ok_or_else(|| {
                CapabilityError::new(
                    CapabilityErrorKind::InternalError,
                    format!("审批 {approval_id} 写入后回读失败"),
                )
            })?;
        Ok(approval_view(&updated))
    }
}

/// 宿主装配用的三个端口集合（一次构造，注入 REST 的 `AppState`）。
pub struct ReadModelPorts {
    /// 执行读侧端口。
    pub executions: Arc<dyn ExecutionQueryPort>,
    /// 资产读侧端口。
    pub assets: Arc<dyn AssetQueryPort>,
    /// 审批端口。
    pub approvals: Arc<dyn ApprovalPort>,
}

impl ReadModelPorts {
    /// 由共享装配构造全部读侧端口。
    #[must_use]
    pub fn new(runtime: &CoreRuntime) -> Self {
        Self {
            executions: Arc::new(RuntimeExecutionQueryPort::new(runtime)),
            assets: Arc::new(RuntimeAssetQueryPort::new(runtime)),
            approvals: Arc::new(RuntimeApprovalPort::new(runtime)),
        }
    }
}
