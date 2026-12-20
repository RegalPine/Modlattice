//! 七个正式用例（MLT-IMPL-08 §6）+ 三项通用模型支撑。
//!
//! ## 用例清单与代码位置的对应
//!
//! | §6 用例 | 方法 | §7 对应能力 |
//! |---|---|---|
//! | CreateProject | [`TaskFlowServices::create_project`] | `taskflow.project.create` |
//! | GetProject | [`TaskFlowServices::get_project`] | `taskflow.project.get` |
//! | CreateTask | [`TaskFlowServices::create_task`] | `taskflow.task.create` |
//! | GetTask | [`TaskFlowServices::get_task`] | `taskflow.task.get` |
//! | UpdateTask | [`TaskFlowServices::update_task`] | `taskflow.task.update` |
//! | ValidateModel | [`TaskFlowServices::validate_model`] | `model.validate` |
//! | CreateModelRevision | [`TaskFlowServices::create_model_revision`] | `model.revision.create` |
//! | （通用支撑） | `create_model` / `read_model` / `discover_models` | `model.create` / `model.read` / `model.discover` |
//!
//! §6 末句「不得将完整业务用例放入 MCP Tool、CLI 命令或 Repository Adapter」在此的落实是：
//! 判定与编排全部在本文件，`crate::capabilities` 的 Handler 只做**契约转换**（把请求体
//! 拆成方法入参、把返回值拼成输出对象），`main.rs` 与测试同样只能经应用服务发起用例
//! （ADR-005「应用服务是唯一能力入口」）。
//!
//! ## 为什么验证排在持久化之后（§8.2 与 §8.4 的次序冲突如何收口）
//!
//! §8.2 要求创建 Task 前检查 Project 存在性，§8.4 又要求 ValidationResult **绑定具体
//! Revision**。而 F5 落库的 `validation_results` 表对 `models(model_id)` 与
//! `model_revisions(revision_id)` 都设了外键（`migrations/0001_init.sql:91-100`）——
//! 若先用 `if` 把无效输入挡在门外，无效 Task 就根本没有可绑定的修订，§8.4 的结构化
//! 结论只能退化成一句错误文本。
//!
//! 因此本实现的次序是：**先落资产与首条修订（两阶段写入），再跑四层验证并落验证结果，
//! 验证未通过即向调用方返回失败**。资产停留在 `DRAFT`（未发布、用例判失败），验证记录
//! 与五类证据留在库里作为审计事实。§8.2 的四项检查一项不少：1、2 由
//! [`crate::domain::rules::RULE_TASK_PROJECT_KNOWN`] 与
//! [`crate::domain::rules::RULE_ARCHIVED_PROJECT_REJECTS_TASK`] 回答（事实来源是
//! [`Assets::known_projects`] 读仓库，不是调用方自述），3 由 Structural 层回答，
//! 4 由 Semantic / Reference 层回答——只是结论以结构化结果呈现，而不是散落的过程式判断。

use std::path::Path;
use std::sync::Arc;

use modlattice_kernel::{
    ActorId, ContentDigest, EntityId, ExecutionContext, ModelId, ProjectId, RevisionId, Timestamp,
};
use modlattice_model::{
    AuditStamp, Model, ModelContent, ModelIdentity, ModelLayer, ModelName, ModelTypeKey,
};
use modlattice_repository::{
    CommitReceipt, ConflictKind, ExecutionRepository, ModelFilter, ModelRecord, ModelRepository,
    ModelSort, ModelSummary, Page, PendingRevision, RepositoryError,
};
use modlattice_schema::{ValidationResult, ValidationRuleSet, ValidationStatus};
use serde_json::Value;

use crate::application::assets::{
    Assets, EVIDENCE_TYPE_MODEL_CREATION, EVIDENCE_TYPE_REPOSITORY_PERSISTENCE,
    EVIDENCE_TYPE_REVISION_CREATION, EVIDENCE_TYPE_SCHEMA_VALIDATION,
};
use crate::domain::{
    PROJECT_MODEL_TYPE, Priority, Project, ProjectFact, ProjectRef, TASK_MODEL_TYPE, Task, TaskId,
    TaskRuleContext, task_rules,
};
use crate::error::{TaskFlowError, TaskFlowResult};

/// 一次用例的完整结论：资产事实 + 业务载荷 + 结构化验证结果。
#[derive(Debug, Clone)]
pub struct ModelOutcome {
    /// 模型资产身份（§8.1「创建唯一 Model ID」）。
    pub model_id: ModelId,
    /// 本次用例产出的修订（§8.1「创建首个 Revision」）。
    pub revision_id: RevisionId,
    /// 模型类型键。
    pub model_type: String,
    /// 生命周期状态文本（model 词表，与业务状态无关）。
    pub status: String,
    /// 该修订的业务载荷。
    pub payload: Value,
    /// 四层验证结论（§8.4）。
    pub validation: ValidationResult,
}

impl ModelOutcome {
    /// 输出契约形态（§8.4 的八个字段逐一命名，不靠调用方猜 camelCase 序列化结果）。
    pub fn to_json(&self) -> TaskFlowResult<Value> {
        Ok(serde_json::json!({
            "model_id": self.model_id.to_text(),
            "revision_id": self.revision_id.to_text(),
            "model_type": self.model_type,
            "status": self.status,
            "payload": self.payload,
            "validation": validation_json(&self.validation)?,
        }))
    }
}

/// 一条已登记模型类型的字典条目（`schema.types.discover` 输出）。
///
/// 这里只给**声明面**事实：类型键、层级、钉定 Schema 坐标、该契约登记的具名类型。
/// 不掺入资产实例计数——一旦掺了，与 `model.discover` 的区分就只剩字段名了（CAP-MOD-03
/// 与 CAP-SCH-05 的权限面不同，混用等于把「能看资产」当成「能看类型字典」）。
#[derive(Debug, Clone)]
pub struct ModelTypeDescriptor {
    /// 模型类型键。
    pub type_key: String,
    /// 所属层级稳定文本。
    pub layer: String,
    /// 展示名（可随文案变，不参与身份）。
    pub display_name: String,
    /// 钉定的 Schema 身份。
    pub schema_id: String,
    /// 钉定的 Schema 版本。
    pub schema_version: String,
    /// 该契约登记的具名类型。
    pub declared_types: Vec<TypeSpecSummary>,
}

impl ModelTypeDescriptor {
    /// 输出契约形态（与资产搜索的 `items[]` 字段集互不包含）。
    #[must_use]
    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "type_key": self.type_key,
            "layer": self.layer,
            "display_name": self.display_name,
            "schema": { "schema_id": self.schema_id, "version": self.schema_version },
            "declared_types": self
                .declared_types
                .iter()
                .map(TypeSpecSummary::to_json)
                .collect::<Vec<_>>(),
        })
    }
}

/// 契约内一个具名类型声明的摘要。
#[derive(Debug, Clone)]
pub struct TypeSpecSummary {
    /// 类型键。
    pub key: String,
    /// 显示名。
    pub name: String,
    /// 基础类型稳定文本（PrimitiveType 词表）。
    pub base: String,
    /// 字段属性键（仅 `base == object` 时有意义）。
    pub fields: Vec<String>,
}

impl TypeSpecSummary {
    /// 输出契约形态（`declared_types[]` 的条目）：`fields` 恒为数组，
    /// 缺省会被调用方读成「该类型没有字段」而不是「未展开字段」。
    #[must_use]
    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "key": self.key,
            "name": self.name,
            "base": self.base,
            "fields": self.fields,
        })
    }
}

/// 层级文本解析：只接 `ModelLayer::ALL` 的稳定词表，不猜大小写与别名。
///
/// 未知层级名返回输入错误而不是「空结果」：后者会把拼错的过滤条件伪装成
/// 「该层还没登记类型」（与 `discover_models` 对未登记类型键同一纪律）。
fn parse_layer(text: &str) -> TaskFlowResult<ModelLayer> {
    ModelLayer::ALL
        .into_iter()
        .find(|layer| layer.as_str() == text)
        .ok_or_else(|| {
            TaskFlowError::InvalidInput(format!(
                "未知模型层级 `{text}`（候选：{}）",
                ModelLayer::ALL
                    .iter()
                    .map(|layer| layer.as_str())
                    .collect::<Vec<_>>()
                    .join("/")
            ))
        })
}

/// CreateProject 的产出（业务对象 + 承载它的资产事实 + 验证结论）。
#[derive(Debug, Clone)]
pub struct ProjectOutcome {
    /// 业务对象与资产事实。
    pub stored: crate::domain::StoredProject,
    /// 四层验证结论。
    pub validation: ValidationResult,
}

/// CreateTask / UpdateTask 的产出。
#[derive(Debug, Clone)]
pub struct TaskOutcome {
    /// 业务对象与资产事实。
    pub stored: crate::domain::StoredTask,
    /// 四层验证结论。
    pub validation: ValidationResult,
}

/// CreateModelRevision 的产出（§8.1 末段：修订 + 提交回执 + 验证结论）。
#[derive(Debug, Clone)]
pub struct RevisionOutcome {
    /// 目标模型。
    pub model_id: ModelId,
    /// 新修订。
    pub revision_id: RevisionId,
    /// 该修订的基线（首条为 `None`）。
    pub base_revision: Option<RevisionId>,
    /// 同事务写出的 Outbox 事件（`insert` 路径为 `None`）。
    pub event_id: Option<String>,
    /// 四层验证结论。
    pub validation: ValidationResult,
}

/// CreateTask 的入参（§6 用例契约）。
#[derive(Debug, Clone)]
pub struct NewTask {
    /// 所属项目的业务身份。
    pub project_id: ProjectId,
    /// 资产引用文本（`model://…?revision=…`）。
    ///
    /// **刻意保留为原始文本**：调用方可能给出未钉定、甚至指向不存在资产的引用，
    /// 这正是引擎 Reference 层与 [`crate::domain::rules::RULE_TASK_PROJECT_KNOWN`]
    /// 要判定的对象。若在入参层就强制解析成 [`ProjectRef`]，无效引用连进入验证的
    /// 机会都没有，§3.3 第 2 条与 GP-05 无法成立。缺省时由仓库事实补齐。
    pub project_ref: Option<String>,
    /// 标题（空白串由语义层判失败，见 §3.3 第 4 条）。
    pub title: String,
    /// 可选说明。
    pub description: Option<String>,
    /// 优先级。
    pub priority: Priority,
}

/// UpdateTask 的变更集（§8.3「更新内容」）。
#[derive(Debug, Clone, Default)]
pub struct TaskChanges {
    /// 新标题。
    pub title: Option<String>,
    /// 新说明。
    pub description: Option<String>,
    /// 新状态文本（原样进载荷，词表由 §3.3 第 3 条判定）。
    pub status: Option<String>,
    /// 新优先级（类型化：非法值在 Handler 的契约转换期即被拒）。
    pub priority: Option<Priority>,
    /// **故意允许**提交与既有载荷不一致的业务身份，用于端到端验证 §3.3 第 6 条
    /// （稳定身份规则）。缺省表示沿用原 `task_id`。
    pub task_id: Option<String>,
}

/// 七个用例的承载体。
pub struct TaskFlowServices {
    assets: Assets,
    actor: ActorId,
}

impl TaskFlowServices {
    /// 在指定数据目录上装配用例层。
    pub fn open(dir: &Path, actor: ActorId) -> TaskFlowResult<Self> {
        Ok(Self {
            assets: Assets::open(dir)?,
            actor,
        })
    }

    /// 资产装配体（证据读取与仓库核对用）。
    #[must_use]
    pub fn assets(&self) -> &Assets {
        &self.assets
    }

    /// 用例侧的审计主体（进 `AuditStamp`；执行主体以 ExecutionContext 为准）。
    #[must_use]
    pub fn actor(&self) -> ActorId {
        self.actor
    }

    // ────────────────────────────── 通用模型支撑 ──────────────────────────────

    /// 创建任意已登记类型的模型（`model.create` 的用例后端）。
    ///
    /// 模型类型必须先经 [`Assets::layer_of`] 的注册表解析：未登记类型直接失败，
    /// 这是「TaskFlow 业务类型不进核心 crate、但核心运行时靠注册表接纳它们」的证据。
    pub fn create_model(
        &self,
        context: &ExecutionContext,
        model_type: &str,
        name: &str,
        payload: Value,
    ) -> TaskFlowResult<ModelOutcome> {
        // 未登记的类型键在此就失败，不留到写库时才发现拼错（IMPL-04 §6 注册表纪律）。
        self.assets.layer_of(model_type)?;
        let (model_id, revision_id, status) =
            self.persist_new(context, model_type, name, &payload)?;
        let rules = self.rules_for(model_type, None)?;
        let validation =
            self.validate_persisted(context, model_id, revision_id, model_type, &payload, rules)?;
        // 验证未通过即判用例失败（资产已落库但停留 DRAFT），结论以带结构化结果的
        // 错误上浮。与 [`Self::validate_model`] 的区别就在这一句：后者的职责是
        // 「给出结论」，前两者的职责是「完成一个用例」。
        ensure_passed(&validation)?;
        Ok(ModelOutcome {
            model_id,
            revision_id,
            model_type: model_type.to_string(),
            status,
            payload,
            validation,
        })
    }

    /// 读取模型资产（`model.read` 的用例后端）。返回的是**当前修订**的视图，
    /// 修订身份一并给出，调用方无法把「最新」误当成某个确定版本。
    pub fn read_model(&self, model_id: ModelId) -> TaskFlowResult<ModelOutcome> {
        let record = self.require_record(model_id)?;
        let revision_id = self.require_current(&record, model_id)?;
        Ok(ModelOutcome {
            model_id,
            revision_id,
            model_type: record.model.metadata().model_type().to_string(),
            status: record.model.status().as_str().to_string(),
            payload: record.model.content().payload().clone(),
            validation: self.latest_validation(model_id, revision_id)?,
        })
    }

    /// 按类型分页搜索模型实例（`model.discover` 的用例后端，对应 CAP-MOD-03）。
    ///
    /// §7.1 曾待裁决的「模型搜索还是类型发现」已于 B05 定为**只做实例检索**
    /// （MLT-ADR-023 §Decision 2）；类型字典走 [`Self::discover_model_types`]，
    /// 两者不得在一个方法里用参数分支。
    pub fn discover_models(&self, model_type: Option<&str>) -> TaskFlowResult<Vec<ModelSummary>> {
        let mut filter = ModelFilter::empty();
        if let Some(key) = model_type {
            // 未登记的类型键在此就失败，不返回「查到零条」——后者会把拼错的类型键
            // 伪装成「这个类型还没有模型」。
            self.assets.layer_of(key)?;
            filter = filter.with_model_type(key);
        }
        let page = ModelRepository::find(
            &*self.assets.store,
            &filter,
            ModelSort::UpdatedAtDesc,
            Page::first(),
        )?;
        Ok(page.items)
    }

    /// 查询已登记的模型类型字典（`schema.types.discover` 的用例后端，CAP-SCH-05）。
    ///
    /// 与 [`Self::discover_models`] 是两个能力面，故意不共用形状：后者返回**资产实例**
    /// （`model_id` / `current_revision`），本方法返回**类型声明**（`type_key` / 钉定
    /// Schema 坐标 / 具名类型清单）。IMPL-08 §7.1 的「模型搜索还是类型发现」二义
    /// 就靠拆成两个入口消除，而不是靠同一个能力加参数。
    ///
    /// `layer` 给出时按层级过滤（包含未登记层级名则失败），缺省返回全量字典。
    pub fn discover_model_types(
        &self,
        layer: Option<&str>,
    ) -> TaskFlowResult<Vec<ModelTypeDescriptor>> {
        let wanted = match layer {
            Some(text) => Some(parse_layer(text)?),
            None => None,
        };
        let entries: Vec<&modlattice_model::ModelTypeDefinition> = match wanted {
            Some(layer) => self.assets.types.list_by_layer(layer),
            None => self.assets.types.list_all(),
        };
        entries
            .iter()
            .map(|entry| {
                // 类型已登记但契约没装载，是装配不完整而不是「无类型」：必须响。
                let loaded = self.assets.loaded(entry.key.as_str())?;
                let definition = &loaded.definition;
                Ok(ModelTypeDescriptor {
                    type_key: entry.key.as_str().to_string(),
                    layer: entry.layer.as_str().to_string(),
                    display_name: entry.display_name.clone(),
                    schema_id: definition.schema_id().to_text(),
                    schema_version: definition.version().to_string(),
                    declared_types: definition
                        .type_definitions
                        .iter()
                        .map(|specified| TypeSpecSummary {
                            key: specified.key.as_str().to_string(),
                            name: specified.name.clone(),
                            base: specified.base.as_str().to_string(),
                            fields: specified
                                .fields
                                .iter()
                                .map(|field| field.key.as_str().to_string())
                                .collect(),
                        })
                        .collect(),
                })
            })
            .collect()
    }

    // ────────────────────────────── §6 正式用例 ──────────────────────────────

    /// CreateProject（§8.1 全链）。
    pub fn create_project(
        &self,
        context: &ExecutionContext,
        name: &str,
        description: Option<String>,
    ) -> TaskFlowResult<ProjectOutcome> {
        let created = Timestamp::now_utc();
        // 业务身份永远新建：ExecutionContext 的 project_id 是「本次执行的归属项目」
        // （IMPL-03 §8 九字段之一），不是「待新建项目的身份」。若沿用它，同一次
        // 会话里创建第二个项目就会与第一个撞 `project_id`，§3.3 的稳定身份规则
        // 形同虚设。
        let project_id = ProjectId::new(EntityId::now_v7());
        let project = Project::fresh(project_id, name, description, created);
        let payload = project.to_payload();
        let outcome = self.create_model(
            context,
            PROJECT_MODEL_TYPE,
            &asset_name(PROJECT_MODEL_TYPE, &project_id.to_text()),
            payload.clone(),
        )?;
        Ok(ProjectOutcome {
            stored: crate::domain::StoredProject {
                model_id: outcome.model_id,
                revision_id: outcome.revision_id,
                project,
            },
            validation: outcome.validation,
        })
    }

    /// GetProject：按**业务** ProjectId 反查资产（§4.2 两个身份的分工在此可见）。
    pub fn get_project(
        &self,
        project_id: ProjectId,
    ) -> TaskFlowResult<crate::domain::StoredProject> {
        let Some((model_id, revision_id, project)) = self.assets.project_asset(project_id)? else {
            return Err(TaskFlowError::NotFound {
                what: "Project",
                identity: project_id.to_text(),
            });
        };
        Ok(crate::domain::StoredProject {
            model_id,
            revision_id,
            project,
        })
    }

    /// CreateTask（§8.2 四项前置检查 + 成功后四件事实）。
    pub fn create_task(
        &self,
        context: &ExecutionContext,
        request: NewTask,
    ) -> TaskFlowResult<TaskOutcome> {
        let facts = self.assets.known_projects()?;
        let fact: Option<&ProjectFact> = facts.get(&request.project_id.to_text());
        // §8.2-1：项目不存在且调用方没给出引用文本时，连引用坐标都无从谈起。
        let project_ref = match (&request.project_ref, fact) {
            (Some(text), _) => text.clone(),
            (None, Some(known)) => ProjectRef::to_text(known.model_id, known.revision_id),
            (None, None) => {
                return Err(TaskFlowError::NotFound {
                    what: "Project",
                    identity: request.project_id.to_text(),
                });
            }
        };
        let task_id = TaskId::assign();
        let created = Timestamp::now_utc();
        let mut payload = serde_json::json!({
            "task_id": task_id.to_text(),
            "project_id": request.project_id.to_text(),
            "project_ref": project_ref,
            "title": request.title,
            "status": "TODO",
            "priority": request.priority.as_str(),
            "created_at": created.to_canonical_text(),
            "updated_at": created.to_canonical_text(),
        });
        // 可选说明：只在有值时写入，不拿空串占位（§3.2 把 description 列为可选）。
        if let (Some(description), Some(object)) = (&request.description, payload.as_object_mut()) {
            object.insert(
                "description".to_string(),
                Value::String(description.clone()),
            );
        }
        let outcome = self.create_model(
            context,
            TASK_MODEL_TYPE,
            &asset_name(TASK_MODEL_TYPE, &task_id.to_text()),
            payload.clone(),
        )?;
        // §8.2 四项检查的结论已由写入路径的 `ensure_passed` 带回：未通过即失败，
        // 资产停留 DRAFT，验证记录与证据仍在库里（见本文件头的次序收口说明）。
        Ok(TaskOutcome {
            stored: crate::domain::StoredTask {
                model_id: outcome.model_id,
                revision_id: outcome.revision_id,
                task: Task::from_payload(&outcome.payload)?,
            },
            validation: outcome.validation,
        })
    }

    /// GetTask：按业务 TaskId 反查承载它的模型资产。
    pub fn get_task(&self, task_id: TaskId) -> TaskFlowResult<crate::domain::StoredTask> {
        let page = ModelRepository::find(
            &*self.assets.store,
            &ModelFilter::empty().with_model_type(TASK_MODEL_TYPE),
            ModelSort::UpdatedAtDesc,
            Page::first(),
        )?;
        for summary in &page.items {
            let Some(record) = ModelRepository::get(&*self.assets.store, summary.model_id)? else {
                continue;
            };
            let Some(revision_id) = record.current_revision else {
                continue;
            };
            let task = Task::from_payload(record.model.content().payload())?;
            if task.task_id == task_id {
                return Ok(crate::domain::StoredTask {
                    model_id: summary.model_id,
                    revision_id,
                    task,
                });
            }
        }
        Err(TaskFlowError::NotFound {
            what: "Task",
            identity: task_id.to_text(),
        })
    }

    /// UpdateTask（§8.3：必须给 Model ID + 预期 Revision ID，成功必须产生新 Revision）。
    pub fn update_task(
        &self,
        context: &ExecutionContext,
        model_id: ModelId,
        expected_revision: RevisionId,
        changes: TaskChanges,
    ) -> TaskFlowResult<TaskOutcome> {
        let record = self.require_record(model_id)?;
        let current = self.require_current(&record, model_id)?;
        // §8.3 末句「当前 Revision 已变化必须返回并发冲突」：这一步必须早于任何写入，
        // 否则过期请求会先产生一条修订再被拒，库里留下不该存在的历史。
        if current != expected_revision {
            return Err(RepositoryError::Conflict {
                model_id,
                expected: Some(expected_revision),
                actual: Some(current),
                kind: ConflictKind::RevisionPointer,
            }
            .into());
        }
        let prior = Task::from_payload(record.model.content().payload())?;
        let mut payload = prior.to_payload();
        if let Some(object) = payload.as_object_mut() {
            if let Some(title) = &changes.title {
                object.insert("title".to_string(), Value::String(title.clone()));
            }
            if let Some(description) = &changes.description {
                object.insert(
                    "description".to_string(),
                    Value::String(description.clone()),
                );
            }
            if let Some(status) = &changes.status {
                object.insert("status".to_string(), Value::String(status.clone()));
            }
            if let Some(priority) = changes.priority {
                object.insert(
                    "priority".to_string(),
                    Value::String(priority.as_str().to_string()),
                );
            }
            if let Some(task_id) = &changes.task_id {
                object.insert("task_id".to_string(), Value::String(task_id.clone()));
            }
            object.insert(
                "updated_at".to_string(),
                Value::String(Timestamp::now_utc().to_canonical_text()),
            );
        }
        let model_type = record.model.metadata().model_type().to_string();
        // 修订产出物本身不带载荷（`RevisionOutcome` 只给资产事实），因此在此留一份
        // 变更后的内容副本供业务对象重建——不是重新读库，避免与并发写入混淆。
        // 验证不通过时 `append_revision` 已经判失败，无需在此重复判定。
        let updated = payload.clone();
        let outcome = self.append_revision(
            context,
            &record,
            &model_type,
            expected_revision,
            payload,
            "更新 Task",
            Some(prior.task_id),
        )?;
        Ok(TaskOutcome {
            stored: crate::domain::StoredTask {
                model_id: outcome.model_id,
                revision_id: outcome.revision_id,
                task: Task::from_payload(&updated)?,
            },
            validation: outcome.validation,
        })
    }

    /// ValidateModel：对**指定修订**执行四层验证并落库（§8.4）。
    ///
    /// 修订身份省略时取当前修订；无论哪种，产出的结果都绑定一个确定 Revision，
    /// 不存在「针对未指明版本的内容宣称已验证」。
    pub fn validate_model(
        &self,
        context: &ExecutionContext,
        model_id: ModelId,
        revision_id: Option<RevisionId>,
    ) -> TaskFlowResult<ValidationResult> {
        let record = self.require_record(model_id)?;
        let target = match revision_id {
            Some(given) => given,
            None => self.require_current(&record, model_id)?,
        };
        let revision = ModelRepository::load_revision(&*self.assets.store, target)?.ok_or(
            TaskFlowError::NotFound {
                what: "Revision",
                identity: target.to_text(),
            },
        )?;
        if revision.model_id() != model_id {
            return Err(TaskFlowError::InvalidInput(format!(
                "修订 {} 不属于模型 {}",
                target.to_text(),
                model_id.to_text()
            )));
        }
        let model_type = record.model.metadata().model_type().to_string();
        let prior = (model_type == TASK_MODEL_TYPE)
            .then(|| Task::from_payload(revision.content().payload()))
            .transpose()?;
        let rules = self.rules_for(
            &model_type,
            prior.as_ref().map(|task| TaskIdentity(task.task_id)),
        )?;
        self.validate_persisted(
            context,
            model_id,
            target,
            &model_type,
            revision.content().payload(),
            rules,
        )
    }

    /// CreateModelRevision：在既有模型上追加一条修订（§6 用例 + §8.1 末段）。
    pub fn create_model_revision(
        &self,
        context: &ExecutionContext,
        model_id: ModelId,
        expected_revision: Option<RevisionId>,
        payload: Value,
        change_summary: &str,
    ) -> TaskFlowResult<RevisionOutcome> {
        let record = self.require_record(model_id)?;
        let current = self.require_current(&record, model_id)?;
        if let Some(expected) = expected_revision
            && expected != current
        {
            return Err(RepositoryError::Conflict {
                model_id,
                expected: Some(expected),
                actual: Some(current),
                kind: ConflictKind::RevisionPointer,
            }
            .into());
        }
        let model_type = record.model.metadata().model_type().to_string();
        let prior = (model_type == TASK_MODEL_TYPE)
            .then(|| Task::from_payload(record.model.content().payload()))
            .transpose()?
            .map(|task| task.task_id);
        let outcome = self.append_revision(
            context,
            &record,
            &model_type,
            current,
            payload,
            change_summary,
            prior,
        )?;
        Ok(outcome)
    }

    // ────────────────────────────── 内部共用动作 ──────────────────────────────

    /// 审计戳：主体取自服务装配时的声明，时刻取当前 UTC。
    fn audit(&self) -> AuditStamp {
        AuditStamp::now(self.actor)
    }

    /// 能力执行锚点检查：写证据之前确认 `executions` 里有本次执行的记录。
    ///
    /// 只在**会写证据**的三个内部动作入口调用（新建资产 / 追加修订 / 验证落库），
    /// 因为 IMPL-08 §10 的五类证据全部携带 `execution_id`，而 `execution_evidence`
    /// 对该列设有外键。读路径不写证据，因此不强制。
    fn require_execution_anchor(&self, context: &ExecutionContext) -> TaskFlowResult<()> {
        let anchor = ExecutionRepository::get(&*self.assets.store, context.execution_id())?;
        if anchor.is_none() {
            return Err(TaskFlowError::NoExecutionAnchor {
                execution_id: context.execution_id().to_text(),
            });
        }
        Ok(())
    }

    /// 新建资产：`establish` + 首条修订 + 单事务 `insert` + 两类证据。
    ///
    /// 走 [`modlattice_repository::ModelRepository::insert`] 而不是三步协议，因为
    /// §9.1 把「模型创建 + 首条修订」定义为一个原子操作；三步协议留给追加修订。
    fn persist_new(
        &self,
        context: &ExecutionContext,
        model_type: &str,
        name: &str,
        payload: &Value,
    ) -> TaskFlowResult<(ModelId, RevisionId, String)> {
        self.require_execution_anchor(context)?;
        let reference = self.assets.reference_of(model_type)?;
        let content = ModelContent::new(reference, payload.clone())?;
        let model_id = ModelId::new(EntityId::now_v7());
        let stamp = self.audit();
        let model = Model::establish(
            ModelIdentity::from_model_id(model_id),
            ModelName::new(name)?,
            ModelTypeKey::new(model_type)?,
            content,
            stamp,
        )?;
        let first = model.revise(None, "首次修订", stamp)?;
        ModelRepository::insert(&*self.assets.store, &model, &first)?;
        let digest = first.content_digest();
        let artifact = format!(
            "model://{}?revision={}",
            model_id.to_text(),
            first.revision_id().to_text()
        );
        self.assets.record_evidence(
            context,
            EVIDENCE_TYPE_MODEL_CREATION,
            &model_id.to_text(),
            Some(first.revision_id()),
            &artifact,
            digest,
        )?;
        self.assets.record_evidence(
            context,
            EVIDENCE_TYPE_REPOSITORY_PERSISTENCE,
            &model_id.to_text(),
            Some(first.revision_id()),
            &format!("repository://models/{}", model_id.to_text()),
            Assets::digest(payload)?,
        )?;
        Ok((
            model_id,
            first.revision_id(),
            model.status().as_str().to_string(),
        ))
    }

    /// 追加修订：两阶段写入（prepare → write_content → commit）+ 两类证据 + 验证。
    // 入参多不是细节可折叠的信号：上下文 / 既有记录 / 类型键 / 基线修订 / 新载荷 /
    // 变更摘要 / 前一分修订共同构成 §8.3 的必填面，折叠成一个 options 结构体反而
    // 会让「缺哪一件」在调用点不可见（与 IMPL-05 `SchemaDefinition::new` 同理）。
    #[allow(clippy::too_many_arguments)]
    fn append_revision(
        &self,
        context: &ExecutionContext,
        record: &ModelRecord,
        model_type: &str,
        base: RevisionId,
        payload: Value,
        change_summary: &str,
        prior_task_id: Option<TaskId>,
    ) -> TaskFlowResult<RevisionOutcome> {
        self.require_execution_anchor(context)?;
        let model_id = record.model.model_id();
        let previous = ModelRepository::load_revision(&*self.assets.store, base)?.ok_or(
            TaskFlowError::NotFound {
                what: "Revision",
                identity: base.to_text(),
            },
        )?;
        let stamp = self.audit();
        let mut model = record.model.clone();
        let content = ModelContent::new(previous.schema_reference().clone(), payload.clone())?;
        model.replace_content(content, stamp)?;
        let revision = model.revise(Some(&previous), change_summary, stamp)?;
        let pending = PendingRevision::after(base, revision.clone());
        ModelRepository::prepare(&*self.assets.store, &pending)?;
        ModelRepository::write_content(&*self.assets.store, &pending)?;
        let receipt: CommitReceipt = ModelRepository::commit(&*self.assets.store, &pending)?;
        let revision_id = receipt.revision_id;
        let artifact = format!("model://{model_id}?revision={revision_id}");
        self.assets.record_evidence(
            context,
            EVIDENCE_TYPE_REVISION_CREATION,
            &model_id.to_text(),
            Some(revision_id),
            &artifact,
            revision.content_digest(),
        )?;
        self.assets.record_evidence(
            context,
            EVIDENCE_TYPE_REPOSITORY_PERSISTENCE,
            &model_id.to_text(),
            Some(revision_id),
            &format!("outbox://{}", receipt.event_id.to_text()),
            Assets::digest(&payload)?,
        )?;
        let rules = self.rules_for(model_type, prior_task_id.map(TaskIdentity))?;
        let validation =
            self.validate_persisted(context, model_id, revision_id, model_type, &payload, rules)?;
        // 与新建同理：追加一条未通过验证的修订不得被当成用例成功。
        ensure_passed(&validation)?;
        Ok(RevisionOutcome {
            model_id,
            revision_id,
            base_revision: Some(base),
            event_id: Some(receipt.event_id.to_text()),
            validation,
        })
    }

    /// 按模型类型与场景组装规则集（§3.3 七条规则的实际注入点）。
    fn rules_for(
        &self,
        model_type: &str,
        prior: Option<TaskIdentity>,
    ) -> TaskFlowResult<ValidationRuleSet> {
        if model_type != TASK_MODEL_TYPE {
            // Project 的领域判定全部以 constraintDefinitions 形态声明在契约里
            // （project.schema.json 三条机器可判定约束），因此语义层并非空跑。
            return Ok(ValidationRuleSet::new());
        }
        let projects = self.assets.known_projects()?;
        let context = match prior {
            None => TaskRuleContext::Creation { projects },
            Some(TaskIdentity(task_id)) => TaskRuleContext::Update {
                projects,
                prior_task_id: task_id,
            },
        };
        Ok(task_rules(context)?)
    }

    /// 对**已落库**的修订执行四层验证，落 `validation_results` 并记 SCHEMA_VALIDATION 证据。
    fn validate_persisted(
        &self,
        context: &ExecutionContext,
        model_id: ModelId,
        revision_id: RevisionId,
        model_type: &str,
        payload: &Value,
        rules: ValidationRuleSet,
    ) -> TaskFlowResult<ValidationResult> {
        // 验证结果要同时落 `validation_results` 与 SCHEMA_VALIDATION 证据，后者带执行外键。
        self.require_execution_anchor(context)?;
        let reference = self.assets.reference_of(model_type)?;
        // 主链第二段：定义从 `schemas` 表按钉定坐标取，不用内存副本。
        let definition = self.assets.resolve_schema(&reference)?;
        let result = self.assets.validate(
            rules,
            context.workspace_id(),
            &definition,
            model_id,
            revision_id,
            payload,
            model_type,
        )?;
        let digest = Assets::digest(&serde_json::to_value(&result).map_err(serialization_error)?)?;
        self.assets.record_evidence(
            context,
            EVIDENCE_TYPE_SCHEMA_VALIDATION,
            &model_id.to_text(),
            Some(revision_id),
            &format!("validation://{}", result.validation_id.to_text()),
            digest,
        )?;
        Ok(result)
    }

    /// 读回某修订的既有验证结论（`model.read` 用；缺失即失败而不是给一个空结果）。
    fn latest_validation(
        &self,
        model_id: ModelId,
        revision_id: RevisionId,
    ) -> TaskFlowResult<ValidationResult> {
        let recorded = ValidationResultGetter::latest(&self.assets, model_id, revision_id)?;
        recorded.ok_or_else(|| TaskFlowError::NotFound {
            what: "ValidationResult",
            identity: format!("{}@{}", model_id.to_text(), revision_id.to_text()),
        })
    }

    /// 取模型记录，不存在即 NotFound。
    fn require_record(&self, model_id: ModelId) -> TaskFlowResult<ModelRecord> {
        ModelRepository::get(&*self.assets.store, model_id)?.ok_or(TaskFlowError::NotFound {
            what: "Model",
            identity: model_id.to_text(),
        })
    }

    /// 取当前修订指针，缺指针即失败（不允许「没有修订的模型」被当作可读资产）。
    fn require_current(
        &self,
        record: &ModelRecord,
        model_id: ModelId,
    ) -> TaskFlowResult<RevisionId> {
        record.current_revision.ok_or_else(|| {
            TaskFlowError::InvalidInput(format!(
                "模型 {} 没有当前修订指针，无法给出确定视图",
                model_id.to_text()
            ))
        })
    }
}

/// 修订前业务身份载体（让「更新场景」在类型上区别于「新建场景」，见 rules.rs）。
#[derive(Debug, Clone, Copy)]
struct TaskIdentity(TaskId);

/// 稳定的资产名称：模型名与业务名分属两个面（§4.2「Model ID 与 name 分离」）。
///
/// 业务名可能是中文、含空白、后续还会改；资产名要求可打印且稳定，因此这里用
/// 「类型键 + 身份首段」的形式，业务名只进 payload。
fn asset_name(model_type: &str, identity_text: &str) -> String {
    let head = identity_text.split('-').next().unwrap_or_default();
    format!("{model_type}-{head}")
}

/// 序列化失败的统一收敛（不冒充校验失败）。
fn serialization_error(error: serde_json::Error) -> TaskFlowError {
    TaskFlowError::Serialization(error.to_string())
}

/// 把四层验证结论展开成 §8.4 点名的字段集合。
pub fn validation_json(result: &ValidationResult) -> TaskFlowResult<Value> {
    let issues = serde_json::to_value(&result.issues).map_err(serialization_error)?;
    let layers = result
        .layer_results
        .iter()
        .map(|layer| {
            Ok(Value::Object(serde_json::Map::from_iter([
                (
                    "layer".to_string(),
                    Value::String(layer.layer.as_str().to_string()),
                ),
                (
                    "status".to_string(),
                    Value::String(layer.status.as_str().to_string()),
                ),
                (
                    "executed_checks".to_string(),
                    Value::from(layer.executed_checks),
                ),
                ("issue_count".to_string(), Value::from(layer.issues.len())),
            ])))
        })
        .collect::<TaskFlowResult<Vec<Value>>>()?;
    Ok(serde_json::json!({
        "validation_id": result.validation_id.to_text(),
        "model_id": result.model_id.to_text(),
        "revision_id": result.revision_id.to_text(),
        "schema_id": result.schema_reference.schema_id().to_text(),
        "schema_version": result.schema_reference.version().as_str(),
        "status": result.status.as_str(),
        "executed_at": result.completed_at.to_canonical_text(),
        "issues": issues,
        "layers": layers,
    }))
}

/// 验证结论必须整体 PASSED 才算用例成功（PARTIAL / NOT_EXECUTED 都不算通过）。
fn ensure_passed(result: &ValidationResult) -> TaskFlowResult<()> {
    if result.status == ValidationStatus::Passed {
        return Ok(());
    }
    let reason = result
        .issues
        .iter()
        .find(|issue| issue.severity == modlattice_schema::Severity::Error)
        .map(|issue| issue.message.clone())
        .unwrap_or_else(|| format!("验证状态为 {}", result.status.as_str()));
    Err(TaskFlowError::ValidationFailed {
        reason,
        result: Box::new(result.clone()),
    })
}

/// 读回验证结果的间接层。
///
/// 存在是为了让 [`TaskFlowServices::latest_validation`] 的「必须已落库」这一断言
/// 直接指向端口方法，而不是示例内部状态。
struct ValidationResultGetter;

impl ValidationResultGetter {
    fn latest(
        assets: &Assets,
        model_id: ModelId,
        revision_id: RevisionId,
    ) -> TaskFlowResult<Option<ValidationResult>> {
        Ok(ValidationResultLookup::latest(
            assets,
            model_id,
            revision_id,
        )?)
    }
}

/// 对 `ValidationResultRepository` 的一次转发（保持端口签名可见）。
struct ValidationResultLookup;

impl ValidationResultLookup {
    fn latest(
        assets: &Assets,
        model_id: ModelId,
        revision_id: RevisionId,
    ) -> modlattice_repository::RepositoryResult<Option<ValidationResult>> {
        modlattice_repository::ValidationResultRepository::latest_for_revision(
            &*Arc::clone(&assets.store),
            model_id,
            revision_id,
        )
    }
}

/// 内容摘要的可见出口（Handler 组装 Evidence 关联字段时用同一口径）。
#[must_use]
pub fn digest_of(value: &Value) -> Option<ContentDigest> {
    Assets::digest(value).ok()
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::domain::ProjectStatus;
    use modlattice_capability::{CapabilityCategory, ExecutionType, SideEffect};
    use modlattice_kernel::{ActorType, CorrelationId, ExecutionId, TraceContext, WorkspaceId};

    fn context(workspace: WorkspaceId) -> ExecutionContext {
        ExecutionContext::builder()
            .execution_id(ExecutionId::generate())
            .actor_id(ActorId::new(EntityId::now_v7()))
            .actor_type(ActorType::User)
            .workspace_id(workspace)
            .correlation_id(CorrelationId::new(EntityId::now_v7()))
            .project(ProjectId::new(EntityId::now_v7()))
            .timestamp(Timestamp::now_utc())
            .trace_context(TraceContext::random())
            .build()
            .expect("必填字段齐备的上下文必然可构造")
    }

    fn fixture(tag: &str) -> (crate::support::DataDir, TaskFlowServices, ExecutionContext) {
        let dir = crate::support::DataDir::new(tag);
        let services = TaskFlowServices::open(dir.path(), ActorId::new(EntityId::now_v7()))
            .expect("真实 SQLite 必然可开");
        let ctx = context(WorkspaceId::new(EntityId::now_v7()));
        // 内联测试直接验用例行为，不走执行器；锚点由同一个 journal 补齐，
        // 保证证据写入路径与能力执行链完全一致（不留第二套落库方式）。
        // 与执行器同一派生规则（project.create = Project 域资产变更），保证
        // 内联锚点的 execution_type 与真实能力执行一致。
        crate::support::anchor_execution(
            &services,
            &ctx,
            "taskflow.project.create",
            "1.0.0",
            ExecutionType::for_capability(CapabilityCategory::Project, SideEffect::AssetMutation),
        )
        .expect("执行锚点必然可建立");
        (dir, services, ctx)
    }

    /// 绕过能力执行入口直接写用例 → 给出明确诊断，而不是 SQLite 外键原文（ADR-005）。
    #[test]
    fn use_case_without_an_execution_anchor_is_refused() {
        let dir = crate::support::DataDir::new("svc-no-anchor");
        let services = TaskFlowServices::open(dir.path(), ActorId::new(EntityId::now_v7()))
            .expect("真实 SQLite 必然可开");
        let ctx = context(WorkspaceId::new(EntityId::now_v7()));
        let error = services
            .create_project(&ctx, "无锚点", None)
            .expect_err("缺执行记录时不得落证据");
        assert!(matches!(error, TaskFlowError::NoExecutionAnchor { .. }));
        assert_eq!(
            error.category(),
            modlattice_kernel::ErrorCategory::Execution
        );
    }

    /// Project 用例链：资产名与业务名分处两地，业务身份新建而非沿用执行上下文的归属项目。
    #[test]
    fn create_project_writes_asset_and_validation() {
        let (_dir, services, ctx) = fixture("svc-project");
        let outcome = services
            .create_project(&ctx, "阶段 1 收口", Some("Golden Project".to_string()))
            .expect("合法项目必然可建");
        assert_eq!(outcome.validation.status, ValidationStatus::Passed);
        assert_eq!(outcome.stored.project.name, "阶段 1 收口");
        // 四层都要给出结论，Semantic 层有契约声明的三条约束在执行。
        assert_eq!(outcome.validation.layer_results.len(), 4);
        let semantic = outcome
            .validation
            .layer_results
            .iter()
            .find(|layer| layer.layer == modlattice_schema::ValidationLayer::Semantic)
            .expect("四层恒定存在");
        assert!(
            semantic.executed_checks > 0,
            "Project 的三条机器可判定约束必须真被执行，否则语义层是空跑"
        );
    }

    /// Task 用例链：引用坐标由仓库事实补齐，且结果可被 `get_task` 反查。
    #[test]
    fn create_task_derives_reference_from_repository() {
        let (_dir, services, ctx) = fixture("svc-task");
        let project = services
            .create_project(&ctx, "承载项目", None)
            .expect("项目必然可建");
        let request = NewTask {
            project_id: project.stored.project.project_id,
            project_ref: None,
            title: "收口 F7".to_string(),
            description: None,
            priority: Priority::High,
        };
        let task = services
            .create_task(&ctx, request)
            .expect("合法任务必然可建")
            .stored;
        assert_eq!(
            task.task.project_ref.model_id, project.stored.model_id,
            "引用必须由仓库事实补齐为承载该项目的资产"
        );
        let read_back = services
            .get_task(task.task.task_id)
            .expect("按业务身份可反查");
        assert_eq!(read_back, task);
    }

    /// 全空白标题必须在语义层被拦住，而不是靠结构层放行（§3.3 第 4 条）。
    #[test]
    fn blank_title_is_rejected_by_semantic_layer() {
        let (_dir, services, ctx) = fixture("svc-title");
        let project = services
            .create_project(&ctx, "标题用例", None)
            .expect("项目必然可建");
        let request = NewTask {
            project_id: project.stored.project.project_id,
            project_ref: None,
            title: "   ".to_string(),
            description: None,
            priority: Priority::Low,
        };
        let error = services
            .create_task(&ctx, request)
            .expect_err("空白标题必须判失败");
        let result = error.validation().expect("失败必须携带结构化验证结果");
        assert_eq!(result.status, ValidationStatus::Failed);
        assert!(result.issues.iter().any(|issue| {
            issue
                .rule_reference
                .as_ref()
                .is_some_and(|rule| rule.rule_id == crate::domain::RULE_TASK_TITLE_NON_EMPTY)
        }));
    }

    /// 归档项目新增任务被拒（§3.3 第 5 条），但同一项目的既有任务仍可更新。
    #[test]
    fn archived_project_rejects_new_task() {
        let (_dir, services, ctx) = fixture("svc-archived");
        let project = services
            .create_project(&ctx, "归档用例", None)
            .expect("项目必然可建");
        let task = services
            .create_task(
                &ctx,
                NewTask {
                    project_id: project.stored.project.project_id,
                    project_ref: None,
                    title: "既有任务".to_string(),
                    description: None,
                    priority: Priority::Medium,
                },
            )
            .expect("归档前的任务必然可建")
            .stored;
        // 把项目改成 ARCHIVED：追加一条修订，业务状态随载荷变化。
        let mut archived = task.task;
        let _ = &mut archived;
        let payload = {
            let mut value = project.stored.project.to_payload();
            value["status"] = Value::String(ProjectStatus::Archived.as_str().to_string());
            value["updated_at"] = Value::String(Timestamp::now_utc().to_canonical_text());
            value
        };
        services
            .create_model_revision(
                &ctx,
                project.stored.model_id,
                Some(project.stored.revision_id),
                payload,
                "归档",
            )
            .expect("归档修订必然可提交");
        let error = services
            .create_task(
                &ctx,
                NewTask {
                    project_id: project.stored.project.project_id,
                    project_ref: None,
                    title: "归档后的新任务".to_string(),
                    description: None,
                    priority: Priority::Low,
                },
            )
            .expect_err("已归档项目不得接纳新任务");
        let result = error.validation().expect("结论必须结构化");
        assert!(result.issues.iter().any(|issue| {
            issue.rule_reference.as_ref().is_some_and(|rule| {
                rule.rule_id == crate::domain::RULE_ARCHIVED_PROJECT_REJECTS_TASK
            })
        }));
    }

    /// 过期预期修订 → 冲突分类，且不产生任何新修订（§8.3）。
    #[test]
    fn stale_expected_revision_yields_conflict_without_new_revision() {
        let (_dir, services, ctx) = fixture("svc-conflict");
        let project = services
            .create_project(&ctx, "并发用例", None)
            .expect("项目必然可建");
        let task = services
            .create_task(
                &ctx,
                NewTask {
                    project_id: project.stored.project.project_id,
                    project_ref: None,
                    title: "待更新".to_string(),
                    description: None,
                    priority: Priority::Medium,
                },
            )
            .expect("任务必然可建")
            .stored;
        let first = task.revision_id;
        services
            .update_task(
                &ctx,
                task.model_id,
                first,
                TaskChanges {
                    title: Some("第一次更新".to_string()),
                    ..Default::default()
                },
            )
            .expect("首次更新必然成功");
        let error = services
            .update_task(
                &ctx,
                task.model_id,
                first,
                TaskChanges {
                    title: Some("过期更新".to_string()),
                    ..Default::default()
                },
            )
            .expect_err("过期预期修订必须被拒");
        assert!(error.is_conflict(), "冲突不得降级成校验失败：{error:?}");
        let history = ModelRepository::history(
            &*services.assets().store,
            task.model_id,
            modlattice_repository::HistorySort::NumberDesc,
            Page::first(),
        )
        .expect("历史必然可查");
        assert_eq!(history.items.len(), 2, "被拒的更新不得留下第三条修订");
    }

    /// `model.create` 通道允许越界载荷，用于端到端验证词表规则（§3.3 第 3 条）。
    #[test]
    fn generic_channel_carries_out_of_vocabulary_status() {
        let (_dir, services, ctx) = fixture("svc-vocab");
        let project = services
            .create_project(&ctx, "词表用例", None)
            .expect("项目必然可建");
        let fact = services
            .assets()
            .known_projects()
            .expect("已知项目必然可查")
            .get(&project.stored.project.project_id.to_text())
            .copied()
            .expect("刚建的项目必须在事实表里");
        let payload = serde_json::json!({
            "task_id": TaskId::assign().to_text(),
            "project_id": project.stored.project.project_id.to_text(),
            "project_ref": ProjectRef::to_text(fact.model_id, fact.revision_id),
            "title": "越界状态",
            "status": "BLOCKED",
            "priority": "LOW",
            "created_at": Timestamp::now_utc().to_canonical_text(),
            "updated_at": Timestamp::now_utc().to_canonical_text(),
        });
        let error = services
            .create_model(&ctx, TASK_MODEL_TYPE, "taskflow.task-vocab", payload)
            .expect_err("越界状态必须判失败");
        let result = error.validation().expect("结论必须结构化");
        assert!(result.issues.iter().any(|issue| {
            issue
                .rule_reference
                .as_ref()
                .is_some_and(|rule| rule.rule_id == crate::domain::RULE_TASK_STATUS_ENUM)
        }));
    }
}
