//! 真实核心运行时宿主（完整 P0 收口 B04 第 5、6 条）。
//!
//! ## 为什么需要这一层
//!
//! E2E 的旧形状是各阶段自己 `serde_json::json!({...})` 造一份「看起来像资产」的产物，
//! 于是 GP-E01~E08 的证据与被冻结的资产没有任何关系——「能力调用 → 真实资产变化 → 落库」
//! 这条成功标准在示例工程里是断的。本模块把 `modlattice-runtime` 的三组能力目录按生产形态
//! 装配到 E2E 使用的同一个 SQLite 数据目录上：
//!
//! - 核心 `requirement.*`：注入资产仓储用例与需求基线冻结用例，写侧真的落库；
//! - 核心 `model.*`：注入 Model Baseline 用例，冻结走 `BaselineRepository` 原子 create；
//! - 场景 `taskflow.*`：只拿核心 Handler 委托桥，拿不到任何仓储端口。
//!
//! 三组能力全部 `publish` → `Draft→Registered→Active`，阶段函数只能经
//! [`CoreHost::call`]（真正的 Executor 入口）取资产，因此示例与产品走的是同一条执行链，
//! 而不是平行流程（IMPL-08 §12）。
//!
//! ## 契约版本不得写死
//!
//! 宿主按 `publish` 时的 Definition 记录每个能力的契约版本（B05 第 2 条后
//! `model.validate.semantic` 已是 1.1.0，其余仍 1.0.0）。调用侧若统一用常量 1.0.0，
//! 契约提升会让装配直接失败——这正是「不回落最新、不静默代选」（MLT-BASE-03）要的效果，
//! 所以修正方式是按登记表推导，而不是把版本常量改大。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use modlattice_capability::{
    CapabilityError, CapabilityExecutionRequest, CapabilityExecutionResult, CapabilityHandler,
    CapabilityId, CapabilityStatus, CapabilityVersion, ExecutionStatus,
};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
};
use modlattice_runtime::assembly::CoreRuntime;
use modlattice_runtime::capability::{
    ModelMappingHandler, RequirementModelingHandler, TaskFlowSceneHandler, model_catalogue,
    requirement_catalogue, taskflow_scene_catalogue,
};
use serde_json::Value;

/// 已装配并激活全部核心＋场景能力的宿主。
pub struct CoreHost {
    runtime: CoreRuntime,
    actor: ActorId,
    workspace: WorkspaceId,
    /// 能力 ID → 契约版本（取自 `publish` 的 Definition，唯一真相源）。
    versions: HashMap<&'static str, CapabilityVersion>,
}

impl CoreHost {
    /// 在 E2E 数据目录上装配真实运行时，并把三组能力推进到 `Active`。
    ///
    /// 任一步失败都直接返回错误：能力没激活就意味着后续阶段拿不到执行入口，
    /// 与其在阶段里静默降级为「自造资产」，不如在装配处失败。
    pub fn open(data_dir: &Path, actor: ActorId) -> Result<Self, CapabilityError> {
        let runtime = CoreRuntime::local_with_policy_gate(data_dir)?;
        let mut versions: HashMap<&'static str, CapabilityVersion> = HashMap::new();
        for spec in requirement_catalogue() {
            let handler: Arc<dyn CapabilityHandler> =
                Arc::new(RequirementModelingHandler::with_store(
                    spec,
                    Arc::clone(runtime.requirement_store()),
                    Arc::clone(runtime.requirement_baselines()),
                ));
            let definition = spec.definition()?;
            let version = definition.version();
            runtime.publish(&definition, handler)?;
            activate(&runtime, spec.id, version)?;
            versions.insert(spec.id, version);
        }
        for spec in model_catalogue() {
            let handler: Arc<dyn CapabilityHandler> = Arc::new(
                ModelMappingHandler::with_baselines(spec, Arc::clone(runtime.baselines())),
            );
            let definition = spec.definition()?;
            let version = definition.version();
            runtime.publish(&definition, handler)?;
            activate(&runtime, spec.id, version)?;
            versions.insert(spec.id, version);
        }
        let invoker = runtime.scene_invoker();
        for spec in taskflow_scene_catalogue() {
            let handler: Arc<dyn CapabilityHandler> = Arc::new(TaskFlowSceneHandler::with_invoker(
                spec,
                Arc::clone(&invoker),
            ));
            let definition = spec.definition()?;
            let version = definition.version();
            runtime.publish(&definition, handler)?;
            activate(&runtime, spec.id, version)?;
            versions.insert(spec.id, version);
        }
        Ok(Self {
            runtime,
            actor,
            workspace: WorkspaceId::new(EntityId::now_v7()),
            versions,
        })
    }

    /// 能力在本宿主登记的契约版本；未登记即拒绝，不按猜测版本调用。
    pub fn version_of(&self, capability: &str) -> Result<CapabilityVersion, CapabilityError> {
        self.versions.get(capability).copied().ok_or_else(|| {
            CapabilityError::new(
                modlattice_capability::CapabilityErrorKind::DependencyUnavailable,
                format!("能力 {capability} 未经本宿主 publish/activate，不存在可调用的契约版本"),
            )
        })
    }

    /// 底层运行时（回读资产与核对证据时用）。
    #[must_use]
    pub fn runtime(&self) -> &CoreRuntime {
        &self.runtime
    }

    /// 宿主使用的 Actor 身份（与 TaskFlowRuntime 同一身份，避免两套主体）。
    #[must_use]
    pub fn actor(&self) -> ActorId {
        self.actor
    }

    /// 宿主的工作区身份（golden 运行登记真实执行行时复用，避免另造一套作用域）。
    #[must_use]
    pub fn workspace(&self) -> WorkspaceId {
        self.workspace
    }

    fn context(&self) -> ExecutionContext {
        ExecutionContext::start(
            self.actor,
            ActorType::User,
            self.workspace,
            CorrelationId::generate(),
        )
    }

    /// 一次能力执行的原始结论（幂等复用核对需要 `reused` 字段）。
    pub fn execute(
        &self,
        capability: &str,
        body: Value,
        idempotency_key: &str,
    ) -> Result<CapabilityExecutionResult, CapabilityError> {
        let version = self.version_of(capability)?.to_text();
        let request = CapabilityExecutionRequest::new(
            capability,
            &version,
            body,
            Some(idempotency_key.to_string()),
        )?;
        self.runtime.execute(&self.context(), &request)
    }

    /// 一次能力调用并取出结构化输出。
    ///
    /// 复用路径不带载荷（`reused` 执行只回摘要），因此这里把它显式判为错误而不是
    /// 静默返回空对象——否则阶段会拿着「空资产」继续往下走。
    pub fn call(
        &self,
        capability: &str,
        body: Value,
        idempotency_key: &str,
    ) -> Result<Value, CapabilityError> {
        let result = self.execute(capability, body, idempotency_key)?;
        match result.status {
            ExecutionStatus::Succeeded => result.output.ok_or_else(|| {
                CapabilityError::new(
                    modlattice_capability::CapabilityErrorKind::InternalError,
                    format!(
                        "{capability} 命中幂等复用（键 {idempotency_key}），本次运行无法据重复键取资产"
                    ),
                )
            }),
            status => Err(result.error.unwrap_or_else(|| {
                CapabilityError::new(
                    modlattice_capability::CapabilityErrorKind::InternalError,
                    format!("{capability} 以 {status:?} 结束且未给出原因"),
                )
            })),
        }
    }
}

/// `publish` 只到 `Draft`，必须按状态表逐级推进后才可执行（§4.3 状态机）。
///
/// 注册服务返回 `ApplicationError`，其 `source` 就是承载 L1 分类与 L2 稳定码的领域
/// 错误，因此走 `From<DomainError>` 直通上抛，不做二次映射（ADR-002）。
fn activate(
    runtime: &CoreRuntime,
    id: &str,
    version: CapabilityVersion,
) -> Result<(), CapabilityError> {
    let capability = CapabilityId::parse(id)?;
    runtime
        .registration()
        .transition(
            &capability,
            version,
            CapabilityStatus::Draft,
            CapabilityStatus::Registered,
        )
        .map_err(|error| CapabilityError::from(error.source))?;
    runtime
        .registration()
        .activate(&capability, version)
        .map_err(|error| CapabilityError::from(error.source))?;
    Ok(())
}
