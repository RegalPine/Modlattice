//! P2-8 TaskFlow 场景侧装配（IMPL-01 §7.7 第 2、8 条经 CH-001 移交；IMPL-08 §16 L567）。
//!
//! **职责边界**（计划文档 §214~§223 + 完整 P0 收口 B04 §5）：
//! - 注册两条**场景级 Capability** `taskflow.requirement.model.create` 与
//!   `taskflow.baseline.create`，把核心能力以 TaskFlow 项目上下文重新暴露；
//! - 不引入新领域语义、不建第二个入口（架构门禁
//!   `taskflow_scenario_reuses_core_capabilities_no_second_entry`）；
//! - 真实执行形态：Handler 把入参**原样交给被委托的核心能力 Handler**，拿回核心侧
//!   的真实资产结论（`modelId` / `revisionId` / `baselineId`）。本文件因此不 import
//!   application crate——门禁要的是「必经核心 Handler 一层」，而不是场景自己
//!   拿仓储端口重写一遍用例（那才是旁路入口）。
//! - 未注入 [`CoreHandlerInvoker`] 时仍以 `DependencyUnavailable` 明确拒绝，不以
//!   输入粗筛通过冒充创建或冻结。
//!
//! **与 examples/taskflow 的分工**：examples/taskflow 承载 TaskFlow **业务领域**
//! 侧装配（Project / Task 模型），本文件承载阶段 2 新增的 **场景 × 需求建模** 桥接。
//! 两侧共享同一份 `modlattice-capability` 契约体系；`taskflow.requirement.model.create`
//! 的输出与 `requirement.model.create` 完全一致（同 spec 序列化路径），差别仅在
//! 能力 ID 与 permission（`taskflow:requirement-model-create` 域:动作 形态）。

use std::sync::{Arc, OnceLock};

use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityError, CapabilityErrorKind,
    CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput, CapabilityProvenance,
    CapabilityResult, CapabilityStatus, CapabilityVersion, ExecutionMode, IdempotencyPolicy,
    RiskLevel, SideEffect,
};
use modlattice_kernel::ExecutionContext;
use modlattice_requirement::RequirementSpec;
use serde_json::Value;

/// 场景能力的契约版本（与 `requirement.schema.json` 主版本对齐）。
pub const TASKFLOW_SCENE_CAPABILITY_VERSION: &str = "1.0.0";
/// 被委托核心能力的契约版本（三个 catalogue 目前同为 1.0.0）。
pub const CORE_DELEGATE_VERSION: &str = "1.0.0";

/// 场景 → 核心 Handler 的唯一委托端口（由装配层注入实现，本文件不依赖应用层）。
///
/// 存在理由：架构门禁禁止场景 Handler 引入应用服务 crate，而计划
/// B04 §5 又要求场景真正走到应用用例。两者唯一的交集就是「场景依赖一个本地端口，
/// 装配层把该端口接到核心 Handler」——依赖方向仍是 runtime → application 的正向。
pub trait CoreHandlerInvoker: Send + Sync {
    /// 按能力 ID + 契约版本调用核心 Handler，返回其结构化输出。
    fn invoke(
        &self,
        capability_id: &str,
        contract_version: &str,
        context: &ExecutionContext,
        input: &Value,
    ) -> CapabilityResult<Value>;
}

/// 两条 `taskflow.*` 场景能力的静态规格。
pub struct TaskFlowSceneCapabilitySpec {
    /// 能力 ID 文本。
    pub id: &'static str,
    /// 一句话名称。
    pub title: &'static str,
    /// 用途说明。
    pub purpose: &'static str,
    /// 风险等级：两条均属 R1 写侧。
    pub risk: RiskLevel,
    /// 权限要求。
    pub permission: &'static str,
    /// 副作用类别。
    pub side_effect: SideEffect,
    /// 幂等策略。
    pub idempotency: IdempotencyPolicy,
    /// 委托到的核心能力 ID（架构门禁据此验证「无第二入口」）。
    pub delegates_to: &'static str,
}

impl TaskFlowSceneCapabilitySpec {
    /// 解析后的能力标识。
    pub fn capability_id(&self) -> CapabilityResult<CapabilityId> {
        CapabilityId::parse(self.id).map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// 解析后的契约版本。
    pub fn version(&self) -> CapabilityResult<CapabilityVersion> {
        CapabilityVersion::parse(TASKFLOW_SCENE_CAPABILITY_VERSION)
            .map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// Handler 自报身份。
    pub fn handler_id(&self) -> String {
        format!("taskflow.scene.handler.{}.v1", self.id.replace('.', "_"))
    }

    /// 派生正式 Definition。
    pub fn definition(&self) -> CapabilityResult<CapabilityDefinition> {
        let input_schema = serde_json::json!({
            "type": "object",
            "description": format!("委托至 {} 的透传入参", self.delegates_to),
        });
        let output_schema = serde_json::json!({
            "type": "object",
            "required": ["delegatesTo"],
            "properties": { "delegatesTo": { "type": "string" } }
        });
        let built = CapabilityDefinition::builder(
            self.capability_id()?,
            self.title,
            self.purpose,
            CapabilityCategory::Project,
        )
        .version(self.version()?)
        .input_schema(input_schema)
        .output_schema(output_schema)
        .risk_level(self.risk)
        .permission_requirement(self.permission)
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(self.idempotency)
        .timeout_millis(5_000)
        .status(CapabilityStatus::Draft)
        .side_effect(self.side_effect)
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build();
        built.map_err(|err| CapabilityError::from_domain_error(&err))
    }
}

/// 两条 TaskFlow 场景能力的登记表。
#[must_use]
pub fn taskflow_scene_catalogue() -> &'static [TaskFlowSceneCapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<TaskFlowSceneCapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        vec![
            TaskFlowSceneCapabilitySpec {
                id: "taskflow.requirement.model.create",
                title: "TaskFlow 场景内建 Requirement Model",
                purpose: "P2-8 场景级复用：直接委托 `requirement.model.create`（P2-1 已 VERIFIED），仅换权限前缀。",
                risk: RiskLevel::R1,
                permission: "taskflow:requirement-model-create",
                side_effect: SideEffect::ModelMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                delegates_to: "requirement.model.create",
            },
            TaskFlowSceneCapabilitySpec {
                id: "taskflow.baseline.create",
                title: "TaskFlow 场景内建 Baseline",
                purpose: "P2-8 场景级：从 Requirement Model 到 Baseline 的端到端入口；委托 `requirement.baseline.freeze` 冻确定修订，不走 `model.revision.create`（追加修订只改一个模型，不等于冻结一组）。",
                risk: RiskLevel::R1,
                permission: "taskflow:baseline-create",
                side_effect: SideEffect::AssetMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                delegates_to: "requirement.baseline.freeze",
            },
        ]
    })
}

/// TaskFlow 场景 Handler：把入参透传给被委托的核心能力 Handler。
pub struct TaskFlowSceneHandler {
    spec: &'static TaskFlowSceneCapabilitySpec,
    invoker: Option<Arc<dyn CoreHandlerInvoker>>,
}

impl TaskFlowSceneHandler {
    /// 为指定能力规格构造 Handler（未注入委托桥，只保留契约入口）。
    #[must_use]
    pub fn new(spec: &'static TaskFlowSceneCapabilitySpec) -> Self {
        Self {
            spec,
            invoker: None,
        }
    }

    /// 注入核心 Handler 委托桥后的完整 Handler。
    #[must_use]
    pub fn with_invoker(
        spec: &'static TaskFlowSceneCapabilitySpec,
        invoker: Arc<dyn CoreHandlerInvoker>,
    ) -> Self {
        Self {
            spec,
            invoker: Some(invoker),
        }
    }

    /// 装配阶段一键构造两条 Handler（无委托桥，fail-closed）。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all() -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        Self::build(|spec| Arc::new(TaskFlowSceneHandler::new(spec)))
    }

    /// 装配阶段一键构造两条真实可执行的 Handler。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all_with_invoker(
        invoker: Arc<dyn CoreHandlerInvoker>,
    ) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        Self::build(move |spec| {
            Arc::new(TaskFlowSceneHandler::with_invoker(
                spec,
                Arc::clone(&invoker),
            ))
        })
    }

    #[allow(clippy::expect_used)]
    fn build(
        make: impl Fn(&'static TaskFlowSceneCapabilitySpec) -> Arc<TaskFlowSceneHandler>,
    ) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        taskflow_scene_catalogue()
            .iter()
            .map(|spec| {
                let id = spec.capability_id().expect("capability ID 字面量必须合法");
                let version = spec.version().expect("契约版本字面量必须合法");
                let handler: Arc<dyn CapabilityHandler> = make(spec);
                (id, version, handler)
            })
            .collect()
    }

    /// 暴露给架构门禁：本 Handler 委托到的核心能力 ID。
    #[must_use]
    pub fn delegate_target(&self) -> &'static str {
        self.spec.delegates_to
    }

    fn dispatch(&self, context: &ExecutionContext, body: &Value) -> Result<Value, CapabilityError> {
        // 场景不新设语义：先按委托目标做入参契约粗筛，再原样转给核心 Handler。
        match self.spec.id {
            "taskflow.requirement.model.create" => {
                // 与核心能力同契约：入参本体就是 RequirementSpec，不做包裹。
                RequirementSpec::from_value(body).map_err(|err| {
                    CapabilityError::new(
                        CapabilityErrorKind::InvalidInput,
                        format!("spec 反序列化失败：{err}"),
                    )
                })?;
            }
            "taskflow.baseline.create" => {
                if text(body, "name").is_none() {
                    return Err(CapabilityError::invalid_field(
                        "/input/name",
                        "基线名称必填（与 requirement.baseline.freeze 同契约）",
                    ));
                }
                let members = body
                    .get("members")
                    .and_then(Value::as_array)
                    .ok_or_else(|| {
                        CapabilityError::invalid_field(
                            "/input/members",
                            "members 必填且为数组（空成员不构成基线）",
                        )
                    })?;
                if members.is_empty() {
                    return Err(CapabilityError::invalid_field(
                        "/input/members",
                        "空成员集合不得进入基线冻结",
                    ));
                }
            }
            other => {
                return Err(CapabilityError::new(
                    CapabilityErrorKind::InternalError,
                    format!("未知场景能力 ID：{other}"),
                ));
            }
        }
        let invoker = self.invoker.as_ref().ok_or_else(|| {
            CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                format!(
                    "场景未接入核心 Handler 委托桥（{} 应当先发布），未创建任何资产",
                    self.spec.delegates_to
                ),
            )
        })?;
        let core = invoker.invoke(self.spec.delegates_to, CORE_DELEGATE_VERSION, context, body)?;
        // 输出包络：保留核心结论的完整形状，只补上「本次确实经由核心一层」的可证据。
        let mut output = match core {
            Value::Object(map) => map,
            _ => {
                return Err(CapabilityError::new(
                    CapabilityErrorKind::InternalError,
                    format!("核心能力 {} 返回的不是 JSON 对象", self.spec.delegates_to),
                ));
            }
        };
        output.insert(
            "delegatesTo".to_string(),
            Value::String(self.spec.delegates_to.to_string()),
        );
        Ok(Value::Object(output))
    }
}

impl CapabilityHandler for TaskFlowSceneHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        static IDS: OnceLock<Vec<(&str, String)>> = OnceLock::new();
        let table = IDS.get_or_init(|| {
            taskflow_scene_catalogue()
                .iter()
                .map(|s| (s.id, s.handler_id()))
                .collect()
        });
        table
            .iter()
            .find(|(id, _)| *id == self.spec.id)
            .map(|(_, h)| h.as_str())
            .unwrap_or(self.spec.id)
    }

    fn execute(
        &self,
        context: &ExecutionContext,
        input: CapabilityInput,
    ) -> CapabilityResult<CapabilityOutput> {
        let body = input.as_value();
        let output = self.dispatch(context, body)?;
        CapabilityOutput::object(output)
    }
}

fn text<'a>(body: &'a Value, key: &str) -> Option<&'a str> {
    body.get(key).and_then(Value::as_str)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn scene_catalogue_has_two_lines() {
        let cat = taskflow_scene_catalogue();
        assert_eq!(cat.len(), 2);
        let ids: Vec<&str> = cat.iter().map(|s| s.id).collect();
        assert_eq!(
            ids,
            vec![
                "taskflow.requirement.model.create",
                "taskflow.baseline.create"
            ]
        );
    }

    #[test]
    fn both_delegate_to_existing_core_capabilities() {
        // 无第二入口：委托目标必须是 P2-1 已 VERIFIED 的核心能力 ID。
        for spec in taskflow_scene_catalogue() {
            assert!(
                spec.delegates_to.starts_with("requirement.")
                    || spec.delegates_to.starts_with("model."),
                "{} 委托目标必须落在核心域：{}",
                spec.id,
                spec.delegates_to
            );
        }
    }

    #[test]
    fn every_definition_builds_clean() {
        for spec in taskflow_scene_catalogue() {
            let def = spec
                .definition()
                .unwrap_or_else(|e| panic!("{} 定义失败：{e}", spec.id));
            assert_eq!(def.category(), CapabilityCategory::Project);
            assert!(matches!(def.risk_level(), RiskLevel::R1));
        }
    }

    #[test]
    fn handler_ids_are_prefixed() {
        for spec in taskflow_scene_catalogue() {
            assert!(spec.handler_id().starts_with("taskflow.scene.handler."));
        }
    }
}
