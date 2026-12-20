//! §7 十项能力 + B05 新增的 `schema.types.discover`（共十一项）的 Definition / 输入输出契约 /
//! Handler（MLT-IMPL-08 §7）。
//!
//! ## §7 能力清单与本文件的对应
//!
//! | 能力 | 风险 | Handler 转交给的用例 |
//! |---|---|---|
//! | `model.create` | R1 | [`TaskFlowServices::create_model`] |
//! | `model.read` | R0 | [`TaskFlowServices::read_model`] |
//! | `model.validate` | R0 | [`TaskFlowServices::validate_model`] |
//! | `model.revision.create` | R1 | [`TaskFlowServices::create_model_revision`] |
//! | `model.discover` | R0 | [`TaskFlowServices::discover_models`] |
//! | `schema.types.discover` | R0 | [`TaskFlowServices::discover_model_types`] |
//! | `taskflow.project.create` | R1 | [`TaskFlowServices::create_project`] |
//! | `taskflow.project.get` | R0 | [`TaskFlowServices::get_project`] |
//! | `taskflow.task.create` | R1 | [`TaskFlowServices::create_task`] |
//! | `taskflow.task.update` | R1 | [`TaskFlowServices::update_task`] |
//! | `taskflow.task.get` | R0 | [`TaskFlowServices::get_task`] |
//!
//! 风险等级逐项照 §7 表格取值，**没有一项被私自调高到 R2/R3**：阶段 1 的授权边界是
//! 「R0/R1 放行、R2/R3 需显式授权记录」（IMPL-07 §8），把 Golden Project 的能力挂在
//! R2 上就等于要求在阶段 1 造出真实审批链，那是 ARCH-012 的阶段 6 内容。
//!
//! ## Handler 只做契约转换（ADR-005）
//!
//! `SpecHandler::execute`（crate 内部类型）里允许出现的动作只有三类：从请求体取字段并做形态校验、
//! 调用应用服务、把返回值拼成输出对象。**任何** `if` 形式的业务判定都不在此——
//! 「标题能不能为空」由 `domain::rules` 与验证引擎回答，「这次更新是否过期」由
//! `application::services` 的 CAS 回答。理由很直接：判定一旦写进 Handler，它就只在
//! 这条能力路径上生效，`main.rs` 与另外九条能力各有一套纪律，§8.1 的主链也就无从核对。
//!
//! ## 契约校验走引擎
//!
//! 装配时注入 [`SchemaContractValidator`]（IMPL-01 §7.6 验收 2），因此下面每个
//! `input_schema` / `output_schema` 都是被真实 JSON Schema 引擎执行的结构约束，
//! 不是文档装饰。子集实现与引擎的差分证据在
//! `crates/modlattice-runtime/tests/contract_validation.rs`。
//!
//! ## 能力的矩阵来路与登记口径
//!
//! 阶段 1（F6）当时 `model.revision.create` 与 `model.discover` 不在 BASE-03 能力矩阵里，
//! 按 `docs/decisions/capability-mapping.md` §1 的处置以
//! [`CapabilityProvenance::ImplementationOnly`] 登记，不擅自映射或扩表（RISK-LEDGER R-3）。
//!
//! **B05 后的口径**（ADR-023）：R-3 的两项待裁决已给出结论——`model.discover` 就是
//! 资产侧的模型搜索（对应已有 CAP-MOD-03），类型发现拆为独立的
//! `schema.types.discover`（对应已有 CAP-SCH-05），`model.revision.create` 新增
//! CAP-MOD-13。已登记的 Definition **不原地改写**（来路仍为 `ImplementationOnly`），
//! 正式映射只进矩阵与本表；理由见 `capability-mapping.md` §6.2——对外可核对的是
//! 「矩阵编号 ↔ 运行时点分 ID ↔ 契约版本」那张表，不是定义体上的一个标签字段。
//!
//! 两个 discover 的权限面与返回形状严格分离（B05 验收原文）：
//!
//! | 能力 | 权限 | 返回顶层键 | 条目字段 |
//! |---|---|---|---|
//! | `model.discover` | `model:discover` | `items` / `total` | `model_id` / `current_revision` / … |
//! | `schema.types.discover` | `schema:types-discover` | `type_definitions` / `total` / `type_system` | `type_key` / `schema` / `declared_types` |

use std::path::Path;
use std::sync::{Arc, OnceLock};

use modlattice_application::{
    CapabilityDiscoveryService, CapabilityExecutionService, CapabilityRegistrationService,
};
use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityError, CapabilityErrorKind,
    CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput, CapabilityProvenance,
    CapabilityStatus, CapabilityVersion, ExecutionMode, IdempotencyPolicy, PermissionCheckPort,
    RiskLevel, SideEffect,
};
use modlattice_kernel::{ActorId, ExecutionContext, ModelId, ProjectId, RevisionId};
use modlattice_repository::{
    CapabilityRegistryRepository, EvidenceRepository, ExecutionRepository,
};
use modlattice_runtime::capability::{
    ExecutionCoordinator, SchemaContractValidator, SqliteEvidenceLedger, SqliteExecutionJournal,
    StaticHandlerResolver, persistent_registry,
};
use modlattice_schema::{EngineStamp, ExtendedType, PrimitiveType};
use serde_json::Value;

use crate::application::{
    NewTask, ProjectOutcome, RevisionOutcome, TaskChanges, TaskFlowServices, TaskOutcome,
};
use crate::domain::{Priority, ProjectRef, StoredProject, StoredTask, TaskId};
use crate::error::{TaskFlowError, TaskFlowResult};

/// 所有能力的契约版本（§7 未区分多版本共存，阶段 1 一律以 `1.0.0` 钉定）。
pub const CAPABILITY_VERSION: &str = "1.0.0";

/// 一项能力的静态规格。
///
/// 刻意做成纯数据：Definition 与 Handler 都由它派生，全部能力因此共享同一套
/// 装配代码——「漏了 input schema」「风险等级与文档不一致」这类问题只会出现在
/// 这张表里一处，而不是散落在十个构造调用中。
pub struct CapabilitySpec {
    /// 能力标识文本（点分小写）。
    pub id: &'static str,
    /// 一句话名称。
    pub title: &'static str,
    /// 用途说明（进 Definition 的 description）。
    pub purpose: &'static str,
    /// §7 表格的风险等级。
    pub risk: RiskLevel,
    /// 权限要求标识（阶段 1 只做声明，真实判定在阶段 6；此处不自造权限体系）。
    pub permission: &'static str,
    /// 副作用类别（只读与改模型资产分开，Executor 的审计维度据此归类）。
    pub side_effect: SideEffect,
    /// 幂等策略：写路径要求请求键（§9.1），读路径不保证幂等。
    pub idempotency: IdempotencyPolicy,
    /// 能力域分类。
    pub category: CapabilityCategory,
    /// 输入契约（JSON Schema 2020-12 形态）。
    pub input_schema: Value,
    /// 输出契约。
    pub output_schema: Value,
}

impl CapabilitySpec {
    /// 解析后的能力标识。
    pub fn capability_id(&self) -> Result<CapabilityId, CapabilityError> {
        CapabilityId::parse(self.id).map_err(|error| CapabilityError::from_domain_error(&error))
    }

    /// 解析后的契约版本。
    pub fn version(&self) -> Result<CapabilityVersion, CapabilityError> {
        CapabilityVersion::parse(CAPABILITY_VERSION)
            .map_err(|error| CapabilityError::from_domain_error(&error))
    }

    /// 派生正式 Definition（状态从 `Draft` 起，由 [`TaskFlowRuntime`] 推进到 `Active`）。
    pub fn definition(&self) -> TaskFlowResult<CapabilityDefinition> {
        Ok(CapabilityDefinition::builder(
            self.capability_id()?,
            self.title,
            self.purpose,
            self.category,
        )
        .version(self.version()?)
        .input_schema(self.input_schema.clone())
        .output_schema(self.output_schema.clone())
        .risk_level(self.risk)
        .permission_requirement(self.permission)
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(self.idempotency)
        .timeout_millis(5_000)
        .status(CapabilityStatus::Draft)
        .side_effect(self.side_effect)
        // §7.1：这十项都是实施专用能力，不冒充 BASE-03 已收录；B05 后的映射口径
        // （已进矩阵但不改本字段）见模块文档与 ADR-023 §Decision 5。
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build()?)
    }

    /// Handler 自报身份（点分小写，含版本便于多版本共存时区分）。
    pub fn handler_id(&self) -> String {
        format!("taskflow.handler.{}.v1", self.id.replace('.', "_"))
    }
}

/// 能力登记表（§7 十项 + B05 新增的 `schema.types.discover`）。
#[must_use]
pub fn catalogue() -> &'static [CapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<CapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        let read = |id, title, purpose, permission, category| CapabilitySpec {
            id,
            title,
            purpose,
            risk: RiskLevel::R0,
            permission,
            side_effect: SideEffect::ReadOnly,
            idempotency: IdempotencyPolicy::None,
            category,
            input_schema: serde_json::json!({}),
            output_schema: serde_json::json!({}),
        };
        let write = |id, title, purpose, permission, category, side_effect| CapabilitySpec {
            id,
            title,
            purpose,
            risk: RiskLevel::R1,
            permission,
            side_effect,
            idempotency: IdempotencyPolicy::RequestKey,
            category,
            input_schema: serde_json::json!({}),
            output_schema: serde_json::json!({}),
        };
        let mut items = vec![
            write(
                "model.create",
                "创建模型",
                "按已登记的模型类型创建模型资产并写入首个修订（§8.1 全链）。",
                "model:create",
                CapabilityCategory::Model,
                SideEffect::ModelMutation,
            ),
            read(
                "model.read",
                "读取模型",
                "按 ModelId 读取当前修订的模型视图，返回确定修订身份。",
                "model:read",
                CapabilityCategory::Model,
            ),
            read(
                "model.validate",
                "验证模型",
                "对指定修订执行四层验证并落结构化 ValidationResult（§8.4）。",
                "model:validate",
                CapabilityCategory::Model,
            ),
            write(
                "model.revision.create",
                "创建模型修订",
                "在既有模型上追加一条修订（CAP-MOD-13；与 CAP-MOD-10 版本发布不得互代，ADR-023 §Decision 1）。",
                "model:revision-create",
                CapabilityCategory::Model,
                SideEffect::ModelMutation,
            ),
            read(
                "model.discover",
                "发现模型",
                "按模型类型分页搜索模型资产（CAP-MOD-03；只做实例检索，类型字典走 schema.types.discover，ADR-023 §Decision 2）。",
                "model:discover",
                CapabilityCategory::Model,
            ),
            write(
                "taskflow.project.create",
                "创建 TaskFlow 项目",
                "创建 taskflow.project 模型并回填项目业务身份（§8.1）。",
                "taskflow:project-create",
                CapabilityCategory::Project,
                SideEffect::AssetMutation,
            ),
            read(
                "taskflow.project.get",
                "查询 TaskFlow 项目",
                "按业务 ProjectId 反查承载它的模型资产与业务事实。",
                "taskflow:project-read",
                CapabilityCategory::Project,
            ),
            write(
                "taskflow.task.create",
                "创建 TaskFlow 任务",
                "创建 taskflow.task 模型，§8.2 四项前置检查全部由验证引擎回答。",
                "taskflow:task-create",
                CapabilityCategory::Project,
                SideEffect::AssetMutation,
            ),
            write(
                "taskflow.task.update",
                "更新 TaskFlow 任务",
                "带 expected_revision 的更新，成功必须产生新 Revision（§8.3）。",
                "taskflow:task-update",
                CapabilityCategory::Project,
                SideEffect::AssetMutation,
            ),
            read(
                "taskflow.task.get",
                "查询 TaskFlow 任务",
                "按业务 TaskId 反查任务资产与业务事实。",
                "taskflow:task-read",
                CapabilityCategory::Project,
            ),
            // B05 第 1 条：类型发现不并入模型搜索，独立入口对应 CAP-SCH-05。
            read(
                "schema.types.discover",
                "查询模型类型",
                "列出已登记的模型类型字典及其钉定 Schema 与类型系统词表（CAP-SCH-05；不返回资产实例）。",
                "schema:types-discover",
                CapabilityCategory::Schema,
            ),
        ];
        // 契约逐张补齐：上面构造时留空对象只是为了避免一处二十段字面量。
        items[0].input_schema = serde_json::json!({
            "type": "object",
            "required": ["model_type", "name", "payload"],
            "properties": {
                "model_type": { "type": "string", "minLength": 1 },
                "name": { "type": "string", "minLength": 1, "maxLength": 200 },
                "payload": { "type": "object" }
            },
            "additionalProperties": false
        });
        items[0].output_schema = model_outcome_schema();
        items[1].input_schema = serde_json::json!({
            "type": "object",
            "required": ["model_id"],
            "properties": { "model_id": { "type": "string", "minLength": 36 } },
            "additionalProperties": false
        });
        items[1].output_schema = model_outcome_schema();
        items[2].input_schema = serde_json::json!({
            "type": "object",
            "required": ["model_id"],
            "properties": {
                "model_id": { "type": "string", "minLength": 36 },
                "revision_id": { "type": "string", "minLength": 36 }
            },
            "additionalProperties": false
        });
        items[2].output_schema = serde_json::json!({
            "type": "object",
            "required": ["validation_id", "model_id", "revision_id", "status", "issues"],
            "properties": { "status": { "type": "string" } }
        });
        items[3].input_schema = serde_json::json!({
            "type": "object",
            "required": ["model_id", "payload", "change_summary"],
            "properties": {
                "model_id": { "type": "string", "minLength": 36 },
                "expected_revision": { "type": "string", "minLength": 36 },
                "payload": { "type": "object" },
                "change_summary": { "type": "string", "minLength": 1, "maxLength": 500 }
            },
            "additionalProperties": false
        });
        items[3].output_schema = serde_json::json!({
            "type": "object",
            "required": ["model_id", "revision_id", "validation"],
            "properties": { "event_id": { "type": ["string", "null"] } }
        });
        items[4].input_schema = serde_json::json!({
            "type": "object",
            "properties": { "model_type": { "type": "string" } },
            "additionalProperties": false
        });
        items[4].output_schema = serde_json::json!({
            "type": "object",
            "required": ["items", "total"],
            "properties": { "items": { "type": "array" }, "total": { "type": "integer" } }
        });
        items[5].input_schema = serde_json::json!({
            "type": "object",
            "required": ["name"],
            "properties": {
                "name": { "type": "string", "minLength": 1, "maxLength": 200 },
                "description": { "type": "string", "maxLength": 2000 }
            },
            "additionalProperties": false
        });
        items[5].output_schema = serde_json::json!({
            "type": "object",
            "required": ["model_id", "revision_id", "project_id", "status", "validation"]
        });
        items[6].input_schema = serde_json::json!({
            "type": "object",
            "required": ["project_id"],
            "properties": { "project_id": { "type": "string", "minLength": 36 } },
            "additionalProperties": false
        });
        items[6].output_schema = serde_json::json!({
            "type": "object",
            "required": ["model_id", "revision_id", "project_id", "name", "status"]
        });
        items[7].input_schema = serde_json::json!({
            "type": "object",
            "required": ["project_id", "title", "priority"],
            "properties": {
                "project_id": { "type": "string", "minLength": 36 },
                "project_ref": { "type": "string" },
                "title": { "type": "string", "minLength": 1, "maxLength": 200 },
                "description": { "type": "string", "maxLength": 2000 },
                "priority": { "type": "string", "enum": ["LOW", "MEDIUM", "HIGH"] }
            },
            "additionalProperties": false
        });
        items[7].output_schema = serde_json::json!({
            "type": "object",
            "required": ["model_id", "revision_id", "task_id", "status", "validation"]
        });
        items[8].input_schema = serde_json::json!({
            "type": "object",
            "required": ["model_id", "expected_revision"],
            "minProperties": 2,
            "properties": {
                "model_id": { "type": "string", "minLength": 36 },
                "expected_revision": { "type": "string", "minLength": 36 },
                "title": { "type": "string", "maxLength": 200 },
                "description": { "type": "string", "maxLength": 2000 },
                "status": { "type": "string" },
                "priority": { "type": "string", "enum": ["LOW", "MEDIUM", "HIGH"] },
                "task_id": { "type": "string" }
            },
            "additionalProperties": false
        });
        items[8].output_schema = serde_json::json!({
            "type": "object",
            "required": ["model_id", "revision_id", "task_id", "status", "validation"]
        });
        items[9].input_schema = serde_json::json!({
            "type": "object",
            "required": ["task_id"],
            "properties": { "task_id": { "type": "string", "minLength": 36 } },
            "additionalProperties": false
        });
        items[9].output_schema = serde_json::json!({
            "type": "object",
            "required": ["model_id", "revision_id", "task_id", "status"]
        });
        // `schema.types.discover`：入参只接层级过滤，出参是类型字典而不是资产页。
        // 与 `model.discover` 的形状不共用（验收原文）由本契约的 `required` +
        // `tests/type_discovery_vs_model_discovery.rs` 的字段集互斥断言共同保证：内置子集引擎
        // 不支持 `not`，在这里写它只会得到一个「被当作通过」的装饰件（IMPL-05 §9）。
        items[10].input_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "layer": {
                    "type": "string",
                    "enum": ["BUSINESS", "REQUIREMENT", "DOMAIN", "SOFTWARE", "IMPLEMENTATION"]
                }
            },
            "additionalProperties": false
        });
        items[10].output_schema = serde_json::json!({
            "type": "object",
            "required": ["type_definitions", "total", "type_system"],
            "properties": {
                "type_definitions": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "required": ["type_key", "layer", "display_name", "schema", "declared_types"],
                        "properties": {
                            "type_key": { "type": "string", "minLength": 1 },
                            "layer": { "type": "string" },
                            "display_name": { "type": "string" },
                            "schema": {
                                "type": "object",
                                "required": ["schema_id", "version"]
                            },
                            "declared_types": {
                                "type": "array",
                                "items": {
                                    "type": "object",
                                    "required": ["key", "name", "base", "fields"]
                                }
                            }
                        }
                    }
                },
                "total": { "type": "integer" },
                "type_system": {
                    "type": "object",
                    "required": ["primitiveTypes", "extendedTypes", "engine"],
                    "properties": {
                        "primitiveTypes": { "type": "array", "minItems": 10, "maxItems": 10 },
                        "extendedTypes": { "type": "array", "minItems": 8, "maxItems": 8 }
                    }
                }
            }
        });
        items
    })
}

/// `model.create` / `model.read` 的共用输出契约。
fn model_outcome_schema() -> Value {
    serde_json::json!({
        "type": "object",
        "required": ["model_id", "revision_id", "model_type", "status", "payload", "validation"],
        "properties": {
            "model_id": { "type": "string" },
            "revision_id": { "type": "string" },
            "status": { "type": "string" },
            "validation": { "type": "object", "required": ["status"] }
        }
    })
}

/// 把示例侧失败抬升为能力层失败（保留 L1 分类，不吞冲突语义）。
///
/// 三条特例是刻意的：
/// - 冲突必须是 `Conflict`，否则 GP-07 的「过期修订 → 冲突」在执行结果里会退化成 FAILED；
/// - 未找到必须是 `CapabilityNotFound`，与「无权看到」区分（IMPL-05 §8 末段的同一条纪律）；
/// - 领域验证失败归 `InvalidInput`，其结构化结论已随错误文本上浮，验证记录另在库里可查。
fn lift(error: TaskFlowError) -> CapabilityError {
    match error.category() {
        modlattice_kernel::ErrorCategory::Conflict => {
            CapabilityError::conflict(true, error.to_string())
        }
        modlattice_kernel::ErrorCategory::NotFound => CapabilityError::new(
            CapabilityErrorKind::CapabilityNotFound,
            format!("能力执行的对象不存在：{error}"),
        ),
        modlattice_kernel::ErrorCategory::Validation => match error {
            TaskFlowError::ValidationFailed { ref reason, .. } => CapabilityError::new(
                CapabilityErrorKind::InvalidInput,
                format!("领域验证未通过：{reason}"),
            )
            .with_detail("validation"),
            other => CapabilityError::invalid_field("/input", other.to_string()),
        },
        _ => CapabilityError::new(
            CapabilityErrorKind::from_category(error.category()),
            error.to_string(),
        ),
    }
}

/// 全部能力共用的 Handler：按 `spec.id` 分派到一个应用服务用例。
///
/// 一个类型而非十个，是为了让「Handler 里没有业务判定」这件事可被一眼核对——
/// 分派表下面只有取字段、调用、拼装三种语句。
struct SpecHandler {
    spec: &'static CapabilitySpec,
    services: Arc<TaskFlowServices>,
}

impl CapabilityHandler for SpecHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        // 与 CapabilitySpec::handler_id 同源：此处不能重算，否则自报身份与
        // 登记身份会随格式调整而漂移（publish 在启动期即比对两者）。
        HANDLER_IDS.get_or_init(|| {
            catalogue()
                .iter()
                .map(|spec| (spec.id, spec.handler_id()))
                .collect::<std::collections::BTreeMap<_, _>>()
        })[self.spec.id]
            .as_str()
    }

    fn execute(
        &self,
        context: &ExecutionContext,
        input: CapabilityInput,
    ) -> Result<CapabilityOutput, CapabilityError> {
        let body = input.as_value();
        let (output, subject, artifact) = self.dispatch(context, body).map_err(lift)?;
        Ok(CapabilityOutput::object(output)?.with_artifact(artifact, subject))
    }
}

static HANDLER_IDS: OnceLock<std::collections::BTreeMap<&'static str, String>> = OnceLock::new();

impl SpecHandler {
    /// 契约转换分派。返回 `(输出对象, 被证明对象, 产物引用)`。
    fn dispatch(
        &self,
        context: &ExecutionContext,
        body: &Value,
    ) -> TaskFlowResult<(Value, String, String)> {
        match self.spec.id {
            "model.create" => {
                let model_type = text(body, "model_type")?;
                let name = text(body, "name")?;
                let payload = object(body, "payload")?;
                let outcome = self
                    .services
                    .create_model(context, model_type, name, payload)?;
                let json = outcome.to_json()?;
                Ok((
                    json,
                    outcome.model_id.to_text(),
                    model_revision_artifact(outcome.model_id, outcome.revision_id),
                ))
            }
            "model.read" => {
                let model_id = model_id(body, "model_id")?;
                let outcome = self.services.read_model(model_id)?;
                let json = outcome.to_json()?;
                Ok((
                    json,
                    model_id.to_text(),
                    model_revision_artifact(outcome.model_id, outcome.revision_id),
                ))
            }
            "model.validate" => {
                let model_id = model_id(body, "model_id")?;
                let revision = optional_revision(body, "revision_id")?;
                let result = self.services.validate_model(context, model_id, revision)?;
                let json = crate::application::validation_json(&result)?;
                Ok((
                    json,
                    model_id.to_text(),
                    format!("validation://{}", result.validation_id.to_text()),
                ))
            }
            "model.revision.create" => {
                let model_id = model_id(body, "model_id")?;
                let expected = optional_revision(body, "expected_revision")?;
                let payload = object(body, "payload")?;
                let summary = text(body, "change_summary")?;
                let outcome = self
                    .services
                    .create_model_revision(context, model_id, expected, payload, summary)?;
                let json = revision_json(&outcome)?;
                Ok((
                    json,
                    outcome.model_id.to_text(),
                    model_revision_artifact(outcome.model_id, outcome.revision_id),
                ))
            }
            "model.discover" => {
                let model_type = match body.get("model_type") {
                    Some(value) => Some(value.as_str().ok_or_else(|| {
                        TaskFlowError::InvalidInput("model_type 不是字符串".to_string())
                    })?),
                    None => None,
                };
                let items = self.services.discover_models(model_type)?;
                let total = items.len();
                let mut rendered = Vec::with_capacity(total);
                for summary in &items {
                    rendered.push(serde_json::json!({
                        "model_id": summary.model_id.to_text(),
                        "model_type": summary.model_type,
                        "name": summary.name,
                        "status": summary.status,
                        "schema_id": summary.schema_id,
                        "current_revision": summary.current_revision.map(|id| id.to_text()),
                        "created_at": summary.created_at.to_canonical_text(),
                        "updated_at": summary.updated_at.to_canonical_text(),
                        "revision_count": summary.revision_count,
                    }));
                }
                Ok((
                    serde_json::json!({ "items": rendered, "total": total }),
                    model_type.unwrap_or("model").to_string(),
                    format!("repository://models?filter={}", model_type.unwrap_or("*")),
                ))
            }
            // B05 第 1 条：类型字典入口。只读注册表与已装载契约，不查资产表，
            // 因此输出里根本没有 `model_id` 这个字段名——两个能力面的分离在数据
            // 来源层就不存在交叉，不是靠命名约定假装分开。
            "schema.types.discover" => {
                let layer = match body.get("layer") {
                    Some(value) => Some(value.as_str().ok_or_else(|| {
                        TaskFlowError::InvalidInput("layer 不是字符串".to_string())
                    })?),
                    None => None,
                };
                let entries = self.services.discover_model_types(layer)?;
                let total = entries.len();
                let rendered: Vec<Value> = entries.iter().map(|entry| entry.to_json()).collect();
                let engine = serde_json::to_value(EngineStamp::current())
                    .map_err(|error| TaskFlowError::Serialization(error.to_string()))?;
                Ok((
                    serde_json::json!({
                        "type_definitions": rendered,
                        "total": total,
                        "type_system": {
                            "primitiveTypes": PrimitiveType::ALL
                                .iter()
                                .map(|item| item.as_str())
                                .collect::<Vec<_>>(),
                            "extendedTypes": ExtendedType::ALL
                                .iter()
                                .map(|item| item.as_str())
                                .collect::<Vec<_>>(),
                            "engine": engine,
                        },
                    }),
                    layer.unwrap_or("model-types").to_string(),
                    format!("registry://model-types?layer={}", layer.unwrap_or("*")),
                ))
            }
            "taskflow.project.create" => {
                let name = text(body, "name")?;
                let description = optional_string(body, "description")?;
                let outcome = self.services.create_project(context, name, description)?;
                let json = project_json(&outcome)?;
                Ok((
                    json,
                    outcome.stored.project.project_id.to_text(),
                    model_revision_artifact(outcome.stored.model_id, outcome.stored.revision_id),
                ))
            }
            "taskflow.project.get" => {
                let project_id = ProjectId::parse(text(body, "project_id")?)?;
                let stored = self.services.get_project(project_id)?;
                Ok((
                    project_view(&stored),
                    project_id.to_text(),
                    model_revision_artifact(stored.model_id, stored.revision_id),
                ))
            }
            "taskflow.task.create" => {
                let request = NewTask {
                    project_id: ProjectId::parse(text(body, "project_id")?)?,
                    project_ref: optional_string(body, "project_ref")?,
                    title: text(body, "title")?.to_string(),
                    description: optional_string(body, "description")?,
                    priority: Priority::parse(text(body, "priority")?)?,
                };
                let outcome = self.services.create_task(context, request)?;
                let json = task_json(&outcome)?;
                Ok((
                    json,
                    outcome.stored.task.task_id.to_text(),
                    model_revision_artifact(outcome.stored.model_id, outcome.stored.revision_id),
                ))
            }
            "taskflow.task.update" => {
                let model_id = model_id(body, "model_id")?;
                let expected_revision = revision_id(body, "expected_revision")?;
                let changes = TaskChanges {
                    title: match body.get("title") {
                        Some(value) => Some(
                            value
                                .as_str()
                                .ok_or_else(|| {
                                    TaskFlowError::InvalidInput("title 不是字符串".to_string())
                                })?
                                .to_string(),
                        ),
                        None => None,
                    },
                    description: optional_string(body, "description")?,
                    status: optional_string(body, "status")?,
                    priority: match body.get("priority") {
                        Some(value) => Some(Priority::parse(value.as_str().ok_or_else(|| {
                            TaskFlowError::InvalidInput("priority 不是字符串".to_string())
                        })?)?),
                        None => None,
                    },
                    task_id: optional_string(body, "task_id")?,
                };
                let outcome =
                    self.services
                        .update_task(context, model_id, expected_revision, changes)?;
                let json = task_json(&outcome)?;
                Ok((
                    json,
                    outcome.stored.task.task_id.to_text(),
                    model_revision_artifact(outcome.stored.model_id, outcome.stored.revision_id),
                ))
            }
            "taskflow.task.get" => {
                let task_id = TaskId::parse(text(body, "task_id")?)?;
                let stored = self.services.get_task(task_id)?;
                Ok((
                    task_view(&stored),
                    task_id.to_text(),
                    model_revision_artifact(stored.model_id, stored.revision_id),
                ))
            }
            other => Err(TaskFlowError::InvalidInput(format!(
                "规格 `{other}` 没有对应的用例分派"
            ))),
        }
    }
}

/// 模型资产的产物引用（`model://<id>?revision=<id>`）——与 [`ProjectRef`] 同形态，
/// 因此证据里的 artifact_reference 与 payload 里的引用文本可直接对齐。
fn model_revision_artifact(model_id: ModelId, revision_id: RevisionId) -> String {
    ProjectRef::to_text(model_id, revision_id)
}

/// Project 业务视图：资产身份 + §3.1 业务事实。
///
/// 读路径与写路径共用这一份字段口径。刻意不返回裸 `payload`：§8.2 的「查询返回
/// 正确模型」要断言的是业务事实面（project_id / name / status），而 payload 是
/// 存储形态，字段名由 `Project::to_payload` 决定，两条链路各自演化就会让输出
/// 契约形同虚设——Executor 的输出 Schema 校验正是在这里生效（IMPL-07 §7.6 验收 2）。
fn project_view(stored: &StoredProject) -> Value {
    let project = &stored.project;
    serde_json::json!({
        "model_id": stored.model_id.to_text(),
        "revision_id": stored.revision_id.to_text(),
        "project_id": project.project_id.to_text(),
        "name": project.name,
        "description": project.description,
        "status": project.status.as_str(),
        "created_at": project.created_at.to_canonical_text(),
        "updated_at": project.updated_at.to_canonical_text(),
    })
}

/// Task 业务视图：资产身份 + §3.2 业务事实（含 §3.3 第 2 条要求的 project_ref）。
fn task_view(stored: &StoredTask) -> Value {
    let task = &stored.task;
    serde_json::json!({
        "model_id": stored.model_id.to_text(),
        "revision_id": stored.revision_id.to_text(),
        "task_id": task.task_id.to_text(),
        "project_id": task.project_id.to_text(),
        "project_ref": ProjectRef::to_text(task.project_ref.model_id, task.project_ref.revision_id),
        "title": task.title,
        "description": task.description,
        "status": task.status.as_str(),
        "priority": task.priority.as_str(),
        "created_at": task.created_at.to_canonical_text(),
        "updated_at": task.updated_at.to_canonical_text(),
    })
}

/// 把结构化验证结论并入业务视图（§8.4）。
///
/// 入参恒为 `json!` 字面量构造的对象，非对象分支不可达，但此处不写 `expect`
/// ——生产路径上任何 panic 都会被 workspace lints 以 `-D warnings` 拦下。
fn with_validation(mut view: Value, validation: Value) -> Value {
    if let Some(map) = view.as_object_mut() {
        map.insert("validation".to_string(), validation);
    }
    view
}

/// CreateProject 的输出契约形态。
fn project_json(outcome: &ProjectOutcome) -> TaskFlowResult<Value> {
    Ok(with_validation(
        project_view(&outcome.stored),
        crate::application::validation_json(&outcome.validation)?,
    ))
}

/// CreateTask / UpdateTask 的输出契约形态。
fn task_json(outcome: &TaskOutcome) -> TaskFlowResult<Value> {
    Ok(with_validation(
        task_view(&outcome.stored),
        crate::application::validation_json(&outcome.validation)?,
    ))
}

/// `RevisionOutcome` 的输出形态（§8.4 要求结论绑定确定修订）。
fn revision_json(outcome: &RevisionOutcome) -> TaskFlowResult<Value> {
    Ok(with_validation(
        serde_json::json!({
            "model_id": outcome.model_id.to_text(),
            "revision_id": outcome.revision_id.to_text(),
            "base_revision": outcome.base_revision.map(|id| id.to_text()),
            "event_id": outcome.event_id,
        }),
        crate::application::validation_json(&outcome.validation)?,
    ))
}

// ────────────────────────────── 取字段的原语 ──────────────────────────────

/// 必填字符串字段。
fn text<'a>(body: &'a Value, key: &str) -> TaskFlowResult<&'a str> {
    body.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| TaskFlowError::InvalidInput(format!("`{key}` 缺失或不是字符串")))
}

/// 可选字符串字段（缺席即 `None`；出现但类型不对即失败，不静默忽略）。
fn optional_string(body: &Value, key: &str) -> TaskFlowResult<Option<String>> {
    match body.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_str()
            .map(|text| Some(text.to_string()))
            .ok_or_else(|| TaskFlowError::InvalidInput(format!("`{key}` 不是字符串"))),
    }
}

/// 必填对象字段。
fn object(body: &Value, key: &str) -> TaskFlowResult<Value> {
    body.get(key)
        .filter(|value| value.is_object())
        .cloned()
        .ok_or_else(|| TaskFlowError::InvalidInput(format!("`{key}` 缺失或不是对象")))
}

/// 必填身份文本 → 类型化身份（格式不合法即失败，不退化成「查不到」）。
fn model_id(body: &Value, key: &str) -> TaskFlowResult<ModelId> {
    ModelId::parse(text(body, key)?)
        .map_err(|error| TaskFlowError::InvalidInput(format!("`{key}` 不是合法身份：{error}")))
}

fn revision_id(body: &Value, key: &str) -> TaskFlowResult<RevisionId> {
    RevisionId::parse(text(body, key)?)
        .map_err(|error| TaskFlowError::InvalidInput(format!("`{key}` 不是合法身份：{error}")))
}

fn optional_revision(body: &Value, key: &str) -> TaskFlowResult<Option<RevisionId>> {
    match body.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => {
            let text = value
                .as_str()
                .ok_or_else(|| TaskFlowError::InvalidInput(format!("`{key}` 不是字符串")))?;
            Ok(Some(RevisionId::parse(text).map_err(|error| {
                TaskFlowError::InvalidInput(format!("`{key}` 不是合法身份：{error}"))
            })?))
        }
    }
}

// ────────────────────────────── 装配 ──────────────────────────────

/// Golden Project 的一次完整装配：仓库 + 应用服务 + 十项 ACTIVE 能力 + 统一执行入口。
///
/// 装配即验收：本类型构造完成后，`capability_definitions` / `capability_registrations`
/// 里就有十行 ACTIVE 记录，§7「每项 Capability 必须拥有正式 Definition、输入输出契约
/// 和 Handler」因此是可查询的事实，而不是一句声明。
pub struct TaskFlowRuntime {
    services: Arc<TaskFlowServices>,
    coordinator: ExecutionCoordinator,
    registration: CapabilityRegistrationService,
    discovery: CapabilityDiscoveryService,
    execution: CapabilityExecutionService,
    store: Arc<modlattice_storage_sqlite::SqliteStore>,
}

impl TaskFlowRuntime {
    /// 在指定数据目录上装配全部能力并推进到 `Active`。
    ///
    /// 授权器由调用方给出：`main.rs` 与 GP 用例用生产 `PolicyGate::new()`，
    /// GP-10 的「未授权执行 → REJECTED 且不进 Handler」靠的是**受委托主体缺 Delegation**
    /// 这条内置规则，而不是为测试自造一套权限体系（IMPL-07 §8、ARCH-012 留阶段 6）。
    pub fn build(
        dir: &Path,
        actor: ActorId,
        authorizer: Arc<dyn PermissionCheckPort>,
    ) -> TaskFlowResult<Self> {
        let services = Arc::new(TaskFlowServices::open(dir, actor)?);
        let store = Arc::clone(&services.assets().store);
        let registry =
            persistent_registry(Arc::clone(&store) as Arc<dyn CapabilityRegistryRepository>);
        let journal = Arc::new(SqliteExecutionJournal::new(
            Arc::clone(&store) as Arc<dyn ExecutionRepository>
        ));
        let ledger = Arc::new(SqliteEvidenceLedger::new(
            Arc::clone(&store) as Arc<dyn EvidenceRepository>
        ));
        let coordinator = ExecutionCoordinator::builder(
            registry,
            Arc::new(StaticHandlerResolver::new()),
            Arc::clone(&journal) as Arc<dyn modlattice_capability::ExecutionJournal>,
            ledger as Arc<dyn modlattice_capability::EvidenceLedger>,
            authorizer,
        )
        .contracts(Arc::new(SchemaContractValidator::new()))
        .build()?;
        let registration = CapabilityRegistrationService::new(Arc::clone(coordinator.registry()));
        let discovery = CapabilityDiscoveryService::new(Arc::clone(coordinator.registry()));
        let execution = CapabilityExecutionService::new(Arc::clone(coordinator.executor()));
        let runtime = Self {
            services,
            coordinator,
            registration,
            discovery,
            execution,
            store,
        };
        runtime.publish_all()?;
        Ok(runtime)
    }

    /// 登记并激活全部能力：`publish`（Draft + Handler 绑定）→ Registered → Active。
    fn publish_all(&self) -> TaskFlowResult<()> {
        for spec in catalogue() {
            let definition = spec.definition()?;
            let handler = Arc::new(SpecHandler {
                spec,
                services: Arc::clone(&self.services),
            });
            self.coordinator
                .publish(&definition, handler as Arc<dyn CapabilityHandler>)?;
            // §4.3 状态表：Registered 之后才谈可执行，跳级 transition 会被端口拒绝。
            self.registration.transition(
                &spec.capability_id()?,
                spec.version()?,
                CapabilityStatus::Draft,
                CapabilityStatus::Registered,
            )?;
            self.registration
                .activate(&spec.capability_id()?, spec.version()?)?;
        }
        Ok(())
    }

    /// 用例层（直接读取资产、证据与验证记录时用）。
    #[must_use]
    pub fn services(&self) -> &Arc<TaskFlowServices> {
        &self.services
    }

    /// 注册表端口（§7 验收的查询面）。
    #[must_use]
    pub fn registry(&self) -> &Arc<dyn modlattice_capability::CapabilityRegistry> {
        self.coordinator.registry()
    }

    /// 发现服务（§3.4「不猜版本」的读取入口）。
    #[must_use]
    pub fn discovery(&self) -> &CapabilityDiscoveryService {
        &self.discovery
    }

    /// 登记服务（状态推进的写入入口）。
    #[must_use]
    pub fn registration(&self) -> &CapabilityRegistrationService {
        &self.registration
    }

    /// 真实 SQLite 句柄（GP 用例直接按表核对证据时用）。
    #[must_use]
    pub fn store(&self) -> &Arc<modlattice_storage_sqlite::SqliteStore> {
        &self.store
    }

    /// 统一能力入口（IMPL-07 §6.2：调用方不得伪造执行上下文之外的身份）。
    pub fn execute(
        &self,
        context: &ExecutionContext,
        capability: &str,
        input: Value,
        idempotency_key: Option<String>,
    ) -> TaskFlowResult<modlattice_capability::CapabilityExecutionResult> {
        Ok(self.execution.execute(
            context,
            capability,
            CAPABILITY_VERSION,
            input,
            idempotency_key,
        )?)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_capability::PolicyGate;
    use modlattice_kernel::{CorrelationId, EntityId, ExecutionId, TraceContext, WorkspaceId};

    /// 全部能力登记为 ACTIVE，且 Definition 的契约与风险等级逐项齐备（§7 验收）。
    #[test]
    fn ten_capabilities_are_registered_active_with_contracts() {
        let dir = crate::support::DataDir::new("cap-catalogue");
        let runtime = TaskFlowRuntime::build(
            dir.path(),
            ActorId::new(EntityId::now_v7()),
            Arc::new(PolicyGate::new()),
        )
        .expect("能力登记表必然可登记");
        // §7 原本是十项；B05 第 1 条把类型发现拆为独立入口后是十一项。
        // 这里断言具体数字而不是只断言 ≥ 1：新增一项能力必须同时改变本行，
        // 迫使改动者回到矩阵与 capability-mapping 里登记它。
        assert_eq!(
            catalogue().len(),
            11,
            "§7 十项 + B05 新增 schema.types.discover"
        );
        for spec in catalogue() {
            let found = runtime
                .registry()
                .resolve(&spec.capability_id().unwrap(), spec.version().unwrap())
                .expect("已登记契约必须可解析");
            assert_eq!(found.status, CapabilityStatus::Active);
            assert_eq!(found.risk_level, spec.risk);
            assert!(
                found.input_schema.is_object() && found.output_schema.is_object(),
                "`{}` 的契约不得为空壳",
                spec.id
            );
            assert!(
                !found.handler_id.as_str().is_empty(),
                "`{}` 必须绑定 Handler",
                spec.id
            );
        }
    }

    /// 端到端：`taskflow.project.create` 走执行器，产出执行结果并留下证据。
    #[test]
    fn project_create_through_executor_produces_execution_and_evidence() {
        let dir = crate::support::DataDir::new("cap-project");
        let actor = ActorId::new(EntityId::now_v7());
        let runtime =
            TaskFlowRuntime::build(dir.path(), actor, Arc::new(PolicyGate::new())).unwrap();
        let context = context(actor);
        let result = runtime
            .execute(
                &context,
                "taskflow.project.create",
                serde_json::json!({ "name": "装配自检" }),
                Some("cap-project-1".to_string()),
            )
            .expect("执行服务必然可调用");
        assert_eq!(
            result.status,
            modlattice_capability::ExecutionStatus::Succeeded,
            "错误：{:?}",
            result.error
        );
        let output = result.output.expect("成功执行必须带结构化输出");
        assert_eq!(output["name"], serde_json::json!("装配自检"));
        assert!(output["validation"]["status"].is_string());
        // 证据链：第 4 类由执行器写，其余四类由应用服务写，全部挂在同一次执行上。
        let records = modlattice_repository::EvidenceRepository::list_for_execution(
            &**runtime.store(),
            result.execution_id,
        )
        .expect("证据必须可按执行读取");
        let kinds: Vec<&str> = records.iter().map(|r| r.evidence_type.as_str()).collect();
        assert!(kinds.contains(&crate::application::EVIDENCE_TYPE_MODEL_CREATION));
        assert!(kinds.contains(&crate::application::EVIDENCE_TYPE_SCHEMA_VALIDATION));
        assert!(kinds.contains(&crate::application::EVIDENCE_TYPE_CAPABILITY_EXECUTION));
        assert!(kinds.contains(&crate::application::EVIDENCE_TYPE_REPOSITORY_PERSISTENCE));
    }

    fn context(actor: ActorId) -> ExecutionContext {
        ExecutionContext::builder()
            .execution_id(ExecutionId::generate())
            .actor_id(actor)
            .actor_type(modlattice_kernel::ActorType::User)
            .workspace_id(WorkspaceId::new(EntityId::now_v7()))
            .correlation_id(CorrelationId::new(EntityId::now_v7()))
            .timestamp(modlattice_kernel::Timestamp::now_utc())
            .trace_context(TraceContext::random())
            .build()
            .expect("上下文必然可构造")
    }

    /// `model.discover` 的 Handler 只做转换：未登记类型必须原样抛出失败。
    #[test]
    fn discover_reports_unregistered_type_instead_of_empty_page() {
        let dir = crate::support::DataDir::new("cap-discover");
        let actor = ActorId::new(EntityId::now_v7());
        let runtime =
            TaskFlowRuntime::build(dir.path(), actor, Arc::new(PolicyGate::new())).unwrap();
        let context = context(actor);
        let result = runtime
            .execute(
                &context,
                "model.discover",
                serde_json::json!({ "model_type": "taskflow.nope" }),
                None,
            )
            .expect("执行服务必然可调用");
        assert_eq!(
            result.status,
            modlattice_capability::ExecutionStatus::Failed,
            "拼错的类型键不得被伪装成「查到零条」"
        );
    }
}
