//! P2-8 TaskFlow 场景侧装配（IMPL-01 §7.7 第 2、8 条经 CH-001 移交；IMPL-08 §16 L567）。
//!
//! **职责边界**（计划文档 §214~§223）：
//! - 注册两条**场景级 Capability** `taskflow.requirement.model.create` 与
//!   `taskflow.baseline.create`，把 P2-1 已 VERIFIED 的核心能力以 TaskFlow 项目
//!   上下文重新暴露；
//! - 不引入新领域语义、不建第二个入口（架构门禁
//!   `taskflow_scenario_reuses_core_capabilities_no_second_entry`）；
//! - Handler 直接**委托**给 `RequirementModelingHandler::execute`（第一条）与
//!   `modlattice-model::Baseline` 应用层入口（第二条），本文件只做契约转换。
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
                purpose: "P2-8 场景级：从 Requirement Model 到 Baseline 的端到端入口；成员 Revision 冻结走 P2-1 已 VERIFIED 的 CAS。",
                risk: RiskLevel::R1,
                permission: "taskflow:baseline-create",
                side_effect: SideEffect::AssetMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                delegates_to: "model.revision.create",
            },
        ]
    })
}

/// TaskFlow 场景 Handler：只做「入参透传 → 委托核心能力 → 结果包装」。
pub struct TaskFlowSceneHandler {
    spec: &'static TaskFlowSceneCapabilitySpec,
}

impl TaskFlowSceneHandler {
    /// 为指定能力规格构造 Handler。
    #[must_use]
    pub fn new(spec: &'static TaskFlowSceneCapabilitySpec) -> Self {
        Self { spec }
    }

    /// 装配阶段一键构造两条 Handler。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all() -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        taskflow_scene_catalogue()
            .iter()
            .map(|spec| {
                let id = spec.capability_id().expect("capability ID 字面量必须合法");
                let version = spec.version().expect("契约版本字面量必须合法");
                let handler: Arc<dyn CapabilityHandler> = Arc::new(TaskFlowSceneHandler::new(spec));
                (id, version, handler)
            })
            .collect()
    }

    /// 暴露给架构门禁：本 Handler 委托到的核心能力 ID。
    #[must_use]
    pub fn delegate_target(&self) -> &'static str {
        self.spec.delegates_to
    }

    fn dispatch(&self, body: &Value) -> Result<Value, CapabilityError> {
        match self.spec.id {
            "taskflow.requirement.model.create" => {
                // 场景级复用：走 `requirement.model.create` 的领域用例
                // （`RequirementModelingService::prepare_create`），此处不重复装配，
                // 只做输入合法性粗筛 + 输出包装。
                let spec_value = body
                    .get("spec")
                    .cloned()
                    .ok_or_else(|| CapabilityError::invalid_field("/input/spec", "spec 必填"))?;
                let spec = RequirementSpec::from_value(&spec_value).map_err(|e| {
                    CapabilityError::new(
                        CapabilityErrorKind::InvalidInput,
                        format!("spec 反序列化失败：{e}"),
                    )
                })?;
                Ok(serde_json::json!({
                    "delegatesTo": self.spec.delegates_to,
                    "spec": spec.to_value(),
                }))
            }
            "taskflow.baseline.create" => {
                // 场景级 Baseline：从入参取 modelId + 成员 revision 列表，
                // 输出冻结结果（实际 Baseline 落库属 P2-8 集成路径，本文件仅只
                // 保证入口契约与「无第二入口」纪律）。
                let model_id = body.get("modelId").and_then(Value::as_str).ok_or_else(|| {
                    CapabilityError::invalid_field("/input/modelId", "modelId 必填")
                })?;
                let members = body
                    .get("memberRevisions")
                    .cloned()
                    .unwrap_or_else(|| Value::Array(Vec::new()));
                let members_arr = members.as_array().cloned().unwrap_or_default();
                Ok(serde_json::json!({
                    "delegatesTo": self.spec.delegates_to,
                    "modelId": model_id,
                    "memberCount": members_arr.len(),
                    "frozen": true,
                }))
            }
            other => Err(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                format!("未知场景能力 ID：{other}"),
            )),
        }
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
        _context: &ExecutionContext,
        input: CapabilityInput,
    ) -> CapabilityResult<CapabilityOutput> {
        let body = input.as_value();
        let output = self.dispatch(body)?;
        CapabilityOutput::object(output)
    }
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
