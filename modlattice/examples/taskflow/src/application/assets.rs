//! 资产装配（MLT-IMPL-08 §8 主链的承载体）。
//!
//! ## 这里集中了什么
//!
//! 一次 Golden Project 运行需要的全部基础设施事实：真实 SQLite 仓库、两份 Schema 契约、
//! 模型类型注册表、引用解析器与验证引擎工厂。用例方法（[`super::services::TaskFlowServices`]）
//! 只从这里取能力，不各自 `open` 一套连接——否则「同一份数据」这件事就不成立了，
//! GP-06/GP-07 的 Revision 前后关系也无从谈起。
//!
//! ## 为什么模型类型要走注册表
//!
//! IMPL-04 §6 要求「新增模型类型不改核心运行时」。示例侧的证据是：`taskflow.project` /
//! `taskflow.task` 都是**运行时登记**进 [`modlattice_model::ModelTypeRegistry`] 的，
//! 核心 crate 里没有任何 `match "taskflow.*"`。登记动作在此发生一次，用例只查表。
//!
//! ## 主链六段的落点
//!
//! | 主链段 | 代码位置 |
//! |---|---|
//! | Model Definition | `domain::{project,task}` + `Model::establish` |
//! | Schema Resolution | [`Assets::resolve_schema`]（读 `schemas` 表，不取内存副本） |
//! | Model Validation | [`Assets::validate`]（四层引擎 + 七条规则 + 仓库引用解析） |
//! | Repository Persistence | `ModelRepository` / `SchemaRepository` 端口方法 |
//! | Capability Execution | `capabilities` + `modlattice_runtime::ExecutionCoordinator` |
//! | Evidence Recording | [`Assets::record_evidence`]（§10 五类） |

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use modlattice_kernel::{
    ContentDigest, DomainError, EntityId, ExecutionContext, ModelId, ProjectId, RevisionId,
    Timestamp, WorkspaceId, canonical,
};
use modlattice_model::{
    ModelLayer, ModelTypeDefinition, ModelTypeKey, ModelTypeRegistry, SchemaReference,
};
use modlattice_repository::{
    EvidenceRecord, EvidenceRepository, ModelFilter, ModelRepository, ModelSort, Page,
    SchemaRepository, ValidationResultRepository,
};
use modlattice_schema::{
    JsonSchemaValidator, LoadedSchema, ReferenceResolver, SchemaDefinition, SchemaResolver,
    ValidationEngine, ValidationRequest, ValidationResult, ValidationRuleSet,
};
use modlattice_storage_sqlite::SqliteStore;

use crate::application::resolution::{ModelCatalogReferenceResolver, RepositorySchemaResolver};
use crate::domain::project::PROJECT_MODEL_TYPE;
use crate::domain::rules::ProjectFact;
use crate::domain::task::TASK_MODEL_TYPE;
use crate::domain::{Project, ProjectStatus};
use crate::error::{TaskFlowError, TaskFlowResult};
use crate::schemas::{REQUIREMENT_MODEL_TYPE, TaskFlowSchemas, load as load_schemas};

/// §10 第 1 类证据：模型资产被创建。
pub const EVIDENCE_TYPE_MODEL_CREATION: &str = "MODEL_CREATION";
/// §10 第 2 类证据：Schema 验证执行过。
pub const EVIDENCE_TYPE_SCHEMA_VALIDATION: &str = "SCHEMA_VALIDATION";
/// §10 第 3 类证据：新修订产生。
pub const EVIDENCE_TYPE_REVISION_CREATION: &str = "REVISION_CREATION";
/// §10 第 4 类证据：能力执行（由执行器侧的 Evidence Ledger 写入，常量在此并列以示同一词表）。
pub const EVIDENCE_TYPE_CAPABILITY_EXECUTION: &str = "CAPABILITY_EXECUTION";
/// §10 第 5 类证据：仓库持久化事实（提交回执 + Outbox 事件）。
pub const EVIDENCE_TYPE_REPOSITORY_PERSISTENCE: &str = "REPOSITORY_PERSISTENCE";

/// 一次运行持有的全部资产与端口。
pub struct Assets {
    /// 真实 SQLite 仓库（同时是九个端口的实现）。
    pub store: Arc<SqliteStore>,
    /// 已加载的两份 Schema 契约（内存副本，用于构造引擎）。
    pub schemas: TaskFlowSchemas,
    /// 运行时登记的模型类型。
    pub types: ModelTypeRegistry,
    /// 引用解析器（每次解析都回查仓库）。
    references: Arc<ModelCatalogReferenceResolver>,
}

impl Assets {
    /// 在指定数据目录上打开仓库并装载契约。
    ///
    /// 三份 Schema 会写进 `schemas` 表（§9 表清单里的 `schemas`）——这样后续的
    /// Schema 解析走的是仓库而不是内存变量，主链第四段才有东西可查。
    ///
    /// 层级划分（P2-5）：`taskflow.project` / `taskflow.task` 属 Domain 层（阶段 1
    /// 既定），`taskflow.requirement` 属 Requirement 层（阶段 2 P2-8 场景扩展）。
    pub fn open(dir: &Path) -> TaskFlowResult<Self> {
        let store = Arc::new(SqliteStore::open(dir)?);
        let schemas = load_schemas()?;
        let mut types = ModelTypeRegistry::new();
        for (key, layer, display) in [
            (PROJECT_MODEL_TYPE, ModelLayer::Domain, "TaskFlow 项目"),
            (TASK_MODEL_TYPE, ModelLayer::Domain, "TaskFlow 任务"),
            (
                REQUIREMENT_MODEL_TYPE,
                ModelLayer::Requirement,
                "TaskFlow 需求（场景扩展）",
            ),
        ] {
            types.register(ModelTypeDefinition::new(
                ModelTypeKey::new(key).map_err(TaskFlowError::Domain)?,
                layer,
                display,
            ))?;
        }
        for loaded in [&schemas.project, &schemas.task, &schemas.requirement] {
            SchemaRepository::save(&*store, &loaded.definition)?;
        }
        let references = Arc::new(ModelCatalogReferenceResolver::new(Arc::clone(&store)));
        Ok(Self {
            store,
            schemas,
            types,
            references,
        })
    }

    /// 某模型类型对应的已加载契约。
    pub fn loaded(&self, model_type: &str) -> TaskFlowResult<&LoadedSchema> {
        let loaded = match model_type {
            PROJECT_MODEL_TYPE => &self.schemas.project,
            TASK_MODEL_TYPE => &self.schemas.task,
            REQUIREMENT_MODEL_TYPE => &self.schemas.requirement,
            other => {
                return Err(TaskFlowError::NotFound {
                    what: "Schema",
                    identity: other.to_string(),
                });
            }
        };
        Ok(loaded)
    }

    /// 模型类型所属层次（§4.1：两者均属 Domain Model）。
    pub fn layer_of(&self, model_type: &str) -> TaskFlowResult<ModelLayer> {
        let key = ModelTypeKey::new(model_type)?;
        Ok(self.types.resolve(&key)?.layer)
    }

    /// 钉定引用（进模型内容与 Evidence）。
    pub fn reference_of(&self, model_type: &str) -> TaskFlowResult<SchemaReference> {
        Ok(self.loaded(model_type)?.definition.reference())
    }

    /// 从 `schemas` 表按钉定引用解析定义（主链第二段）。
    pub fn resolve_schema(
        &self,
        reference: &SchemaReference,
    ) -> Result<SchemaDefinition, DomainError> {
        RepositorySchemaResolver::new(Arc::clone(&self.store)).resolve(reference)
    }

    /// 引用解析端口（装配给验证引擎）。
    pub fn reference_resolver(&self) -> Arc<dyn ReferenceResolver> {
        Arc::clone(&self.references) as Arc<dyn ReferenceResolver>
    }

    /// 取回并清空解析器留存的依赖失败文本（区分「不存在」与「查不动」）。
    pub fn take_dependency_error(&self) -> Option<String> {
        self.references.take_dependency_error()
    }

    /// 组装四层验证引擎。
    ///
    /// 每次调用新建：规则集依赖场景事实（已知项目、前一分修订），不是无状态单例。
    pub fn engine(&self, rules: ValidationRuleSet, workspace: WorkspaceId) -> ValidationEngine {
        ValidationEngine::new(Arc::new(JsonSchemaValidator::new()))
            .with_rules(rules)
            .with_reference_resolver(self.reference_resolver())
            .with_actor_workspace(workspace)
    }

    /// 执行一次验证并把结果落 `validation_results` 表（§8.4 + §9）。
    ///
    /// 八个入参都是验证结论的必要坐标：规则集（谁判）、工作空间（隔离边界）、
    /// 定义（按哪份 Schema）、模型与修订（结论锁在哪一条上，§8.4 要求不得只挂模型）、
    /// 实例、类型键（选哪个根类型）。合并它们会让「结论没锁到修订」这类缺陷回到隐式。
    #[allow(clippy::too_many_arguments)]
    pub fn validate(
        &self,
        rules: ValidationRuleSet,
        workspace: WorkspaceId,
        definition: &SchemaDefinition,
        model_id: ModelId,
        revision_id: RevisionId,
        instance: &serde_json::Value,
        root_type: &str,
    ) -> TaskFlowResult<ValidationResult> {
        let engine = self.engine(rules, workspace);
        let key = modlattice_schema::TypeKey::new(root_type)?;
        let request = ValidationRequest::new(
            model_id,
            revision_id,
            definition,
            instance,
            Timestamp::now_utc(),
        )
        .with_root_type(key);
        let result = engine.validate(&request)?;
        ValidationResultRepository::record(&*self.store, &result)?;
        Ok(result)
    }

    /// 已知项目事实表（§8.2「执行前必须检查 Project 是否存在 / 是否 ACTIVE」）。
    ///
    /// 事实来源是**仓库**而不是调用方入参：按 `taskflow.project` 类型分页取出模型，
    /// 读各自当前修订的 payload 还原业务状态。
    pub fn known_projects(&self) -> TaskFlowResult<BTreeMap<String, ProjectFact>> {
        let page = ModelRepository::find(
            &*self.store,
            &ModelFilter::empty().with_model_type(PROJECT_MODEL_TYPE),
            ModelSort::UpdatedAtDesc,
            Page::first(),
        )?;
        let mut facts = BTreeMap::new();
        for summary in &page.items {
            let Some(record) = ModelRepository::get(&*self.store, summary.model_id)? else {
                continue;
            };
            let Some(revision_id) = record.current_revision else {
                continue;
            };
            let Ok(project) = Project::from_payload(record.model.content().payload()) else {
                continue;
            };
            facts.insert(
                project.project_id.to_text(),
                ProjectFact {
                    model_id: summary.model_id,
                    revision_id,
                    archived: project.status == ProjectStatus::Archived,
                },
            );
        }
        Ok(facts)
    }

    /// 按业务 `ProjectId` 反查承载它的模型资产。
    pub fn project_asset(
        &self,
        project_id: ProjectId,
    ) -> TaskFlowResult<Option<(ModelId, RevisionId, Project)>> {
        for (key, fact) in self.known_projects()? {
            if key != project_id.to_text() {
                continue;
            }
            let record = ModelRepository::get(&*self.store, fact.model_id)?;
            let Some(record) = record else { continue };
            let Some(revision_id) = record.current_revision else {
                continue;
            };
            let project = Project::from_payload(record.model.content().payload())?;
            return Ok(Some((fact.model_id, revision_id, project)));
        }
        Ok(None)
    }

    /// 登记一条 §10 证据（第 4 类由执行器侧写入，此处覆盖其余四类）。
    pub fn record_evidence(
        &self,
        context: &ExecutionContext,
        evidence_type: &str,
        subject_id: &str,
        subject_revision_id: Option<RevisionId>,
        artifact_reference: &str,
        content_digest: ContentDigest,
    ) -> TaskFlowResult<()> {
        let record = EvidenceRecord {
            evidence_id: format!("{evidence_type}-{}", EntityId::now_v7().to_text()),
            evidence_type: evidence_type.to_string(),
            execution_id: context.execution_id(),
            subject_id: subject_id.to_string(),
            subject_revision_id,
            artifact_reference: artifact_reference.to_string(),
            content_digest,
            created_at: Timestamp::now_utc(),
            created_by: context.actor_id(),
        };
        EvidenceRepository::register(&*self.store, &record)?;
        Ok(())
    }

    /// 规范化摘要（Evidence 的 `content_digest` 口径与 ADR-017 保持一致）。
    pub fn digest(value: &serde_json::Value) -> TaskFlowResult<ContentDigest> {
        Ok(canonical::digest(value)?)
    }
}
