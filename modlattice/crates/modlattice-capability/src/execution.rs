//! 执行请求 / 执行结果 / 执行侧端口（MLT-IMPL-07 §6.2、§6.3、§11）。
//!
//! ## 为什么端口放在本 crate
//!
//! `modlattice-repository` 已依赖 `modlattice-capability`（能力定义是仓储签名的一部分），
//! 因此反向依赖不可能：执行器要落 ExecutionRecord / Evidence 只能通过**本 crate 定义的
//! 端口**，由装配层（`modlattice-runtime`）把端口桥到仓储实现上。这也是 ARCH-006 §7.1
//! 「Executor 不直接持有存储」的形状落点。
//!
//! ## §6.3 的六字段与两处显式增补
//!
//! 结构照抄 §6.3 的 `execution_id / capability_id / capability_version / status /
//! output / error`，另加两个**必需**字段：
//!
//! - `reused`：幂等命中时为真。没有它，调用方无法区分「本次真的执行了」与
//!   「拿到了上次结论」，§15「重复请求不产生第二次副作用」就只剩口头承诺。
//! - `error` 与 `status` 的一致性由 [`CapabilityExecutionResult::ensure_coherent`]
//!   由可信执行和协议输出路径显式检查；`new` 只构造，不冒充校验。
//!
//! ## 执行成功 ≠ 业务结果成功（§7.3）
//!
//! `status == SUCCEEDED` 只说明能力被正常执行完。`model.validate` 完全可能执行成功
//! 而产出 `ValidationResult = FAILED`。该区分由 [`business_outcome`] 落实，
//! 并有测试锁住「SUCCEEDED + 业务 FAILED」这一组合是合法结果。

use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, ExecutionId, ProjectId, TenantId, Timestamp,
    WorkspaceId,
};

use crate::definition::{CapabilityCategory, SideEffect};
use crate::error::{CapabilityError, CapabilityErrorKind};
use crate::handler::CapabilityInput;
use crate::idempotency::PriorExecution;
use crate::identity::{CapabilityId, CapabilityVersion};
use crate::permission::Delegation;
use crate::status::ExecutionStatus;

/// 执行类型（MLT-ARCH-011 §7.2 十种执行活动分类）。
///
/// 它由 capability 拥有而非 repository：`ExecutionDraft`（受理期事实）与
/// `ExecutionRecord`（落库形态）都要引用它，而 capability 不能反向依赖
/// repository（ARCH-006 §7.1「Executor 不直接持有存储」的依赖形状）。repository 侧
/// 经 `pub use modlattice_capability::ExecutionType;` 再导出，旧路径不破坏。
///
/// §7.2 末句：「执行类型用于分类和查询，不应替代 Capability ID」——因此这里只提供
/// 分类词表与一个**默认**归类别 [`ExecutionType::for_capability`]，身份判定一律走
/// [`CapabilityId`]，不得用执行类型反推能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExecutionType {
    /// 需求分析。
    RequirementAnalysis,
    /// 模型转换。
    ModelTransformation,
    /// 模型验证。
    ModelValidation,
    /// 原型验证。
    PrototypeValidation,
    /// 工程生成。
    Generation,
    /// 同步。
    Synchronization,
    /// 构建。
    Build,
    /// 测试。
    Test,
    /// 验证。
    Verification,
    /// 交付。
    Delivery,
}

impl ExecutionType {
    /// 稳定标识串（列值）。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            ExecutionType::RequirementAnalysis => "REQUIREMENT_ANALYSIS",
            ExecutionType::ModelTransformation => "MODEL_TRANSFORMATION",
            ExecutionType::ModelValidation => "MODEL_VALIDATION",
            ExecutionType::PrototypeValidation => "PROTOTYPE_VALIDATION",
            ExecutionType::Generation => "GENERATION",
            ExecutionType::Synchronization => "SYNCHRONIZATION",
            ExecutionType::Build => "BUILD",
            ExecutionType::Test => "TEST",
            ExecutionType::Verification => "VERIFICATION",
            ExecutionType::Delivery => "DELIVERY",
        }
    }

    /// 词表（10 种）。
    pub const ALL: [ExecutionType; 10] = [
        ExecutionType::RequirementAnalysis,
        ExecutionType::ModelTransformation,
        ExecutionType::ModelValidation,
        ExecutionType::PrototypeValidation,
        ExecutionType::Generation,
        ExecutionType::Synchronization,
        ExecutionType::Build,
        ExecutionType::Test,
        ExecutionType::Verification,
        ExecutionType::Delivery,
    ];

    /// 从持久化列值还原（未知取值返回 `None`，由调用方决定报错口径，不就近归类）。
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.as_str() == text)
    }

    /// 按能力分类 + 副作用给出**默认**执行类型。
    ///
    /// 这是装配期缺省，不是权威身份：`executions.execution_type` 用来做分类查询，
    /// 具体能力若要更精确的类型应在能力定义处显式声明（§7.2 末句）。映射规则：
    /// - 需求域 → `REQUIREMENT_ANALYSIS`；模型/映射/项目域的写活动 → `MODEL_TRANSFORMATION`
    ///   （TaskFlow 的项目/任务本质是模型资产的创建），只读校验类 → `MODEL_VALIDATION`；
    ///   原型域只读 → `PROTOTYPE_VALIDATION`，产出包 → `GENERATION`；工程域外部执行 → `BUILD`，
    ///   否则 → `GENERATION`；项目域外部执行 → `TEST`；系统域 → `VERIFICATION`。
    /// - `SYNCHRONIZATION` 与 `DELIVERY` 无法仅由分类/副作用区分（与项目资产 CRUD 同域同副作用），
    ///   不从此缺省产生，需由相应工作区同步/交付能力在定义处显式声明。
    #[must_use]
    pub fn for_capability(category: CapabilityCategory, side_effect: SideEffect) -> Self {
        use CapabilityCategory as C;
        use SideEffect as S;
        match (category, side_effect) {
            (C::Requirement, _) => ExecutionType::RequirementAnalysis,
            (C::Model, S::ReadOnly) => ExecutionType::ModelValidation,
            (C::Model, _) => ExecutionType::ModelTransformation,
            (C::Schema, _) => ExecutionType::ModelValidation,
            (C::Mapping, _) => ExecutionType::ModelTransformation,
            (C::Prototype, S::ReadOnly) => ExecutionType::PrototypeValidation,
            (C::Prototype, _) => ExecutionType::Generation,
            (C::Engineering, S::ExternalExecution) => ExecutionType::Build,
            (C::Engineering, _) => ExecutionType::Generation,
            (C::Project, S::ReadOnly) => ExecutionType::ModelValidation,
            (C::Project, S::ExternalExecution) => ExecutionType::Test,
            (C::Project, _) => ExecutionType::ModelTransformation,
            (C::System, _) => ExecutionType::Verification,
        }
    }
}

/// 执行请求（§6.2）。
///
/// 版本是**必填**的：§3.4 要求「执行请求必须明确解析到具体能力版本」，因此本类型
/// 不接受空串或 `latest` 之类的别名——由 [`CapabilityExecutionRequest::new`] 在
/// 构造期用 [`CapabilityVersion::parse`] 拒掉。协议适配层只能递交版本文本，
/// 解析失败即返回稳定错误，不存在「默认取最新」这条通道。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityExecutionRequest {
    /// 目标能力。
    pub capability_id: CapabilityId,
    /// 目标契约版本。
    pub capability_version: CapabilityVersion,
    /// 输入体。
    pub input: CapabilityInput,
    /// 幂等键（策略要求去重时必填，见 `idempotency.rs`）。
    pub idempotency_key: Option<String>,
    /// 宿主可信侧解析出的 Agent 委托（§8.2）。
    ///
    /// 只能由装配/服务层从可信存储注入，**永不**取自客户端输入体（`new` 恒置 `None`）；
    /// 缺省 `None` 使 REST/CLI 及既有测试形状零回归。委托不参与输入摘要（`input_digest` 只取 `input`）。
    pub delegation: Option<Delegation>,
}

impl CapabilityExecutionRequest {
    /// 从协议层的文本字段构造（适配器唯一允许的入口：非法即返回错误，不做静默归一）。
    pub fn new(
        capability_id: &str,
        capability_version: &str,
        input: serde_json::Value,
        idempotency_key: Option<String>,
    ) -> Result<Self, CapabilityError> {
        Ok(Self {
            capability_id: CapabilityId::parse(capability_id)
                .map_err(|err| CapabilityError::from_domain_error(&err))?,
            capability_version: CapabilityVersion::parse(capability_version)
                .map_err(|err| CapabilityError::from_domain_error(&err))?,
            input: CapabilityInput::new(input),
            idempotency_key: normalize_key(idempotency_key),
            delegation: None,
        })
    }

    /// 贴入一份宿主可信侧解析的委托（§8.2 通道）。
    ///
    /// 唯一合法调用点是装配/应用层从可信委托存储解析之后；协议适配器/客户端不得据此伪造。
    #[must_use]
    pub fn with_delegation(mut self, delegation: Delegation) -> Self {
        self.delegation = Some(delegation);
        self
    }

    /// 键归一：全空白等同缺键（避免「键存在但没意义」绕过 §9.1 的必填判定）。
    pub fn normalized_key(&self) -> Option<&str> {
        self.idempotency_key.as_deref()
    }

    /// 输入摘要（写 ExecutionRecord 与幂等判定共用，ADR-017 规范化口径）。
    pub fn input_digest(&self) -> Result<ContentDigest, CapabilityError> {
        self.input.digest()
    }
}

fn normalize_key(key: Option<String>) -> Option<String> {
    key.filter(|text| !text.trim().is_empty())
        .map(|text| text.trim().to_string())
}

/// 执行结果（§6.3 + 两处增补，见模块头）。
#[derive(Debug, Clone, PartialEq)]
pub struct CapabilityExecutionResult {
    /// 本次执行身份（幂等命中时是被复用执行的身份，§11.1 可关联 Execution Record）。
    pub execution_id: ExecutionId,
    /// 能力标识。
    pub capability_id: CapabilityId,
    /// 实际解析到的契约版本。
    pub capability_version: CapabilityVersion,
    /// 执行终态或短路态。
    pub status: ExecutionStatus,
    /// 结构化输出（拒绝/失败时为 `None`）。
    pub output: Option<serde_json::Value>,
    /// 能力层错误（成功时为 `None`）。
    pub error: Option<CapabilityError>,
    /// 是否为幂等复用结论（未产生第二次副作用）。
    pub reused: bool,
    /// 输出摘要（§11.1 落库项之一；复用路径靠它指认既有产物）。
    pub output_digest: Option<ContentDigest>,
}

impl CapabilityExecutionResult {
    /// 构造结果；可信调用路径必须另外调用 [`Self::ensure_coherent`]。
    pub fn new(
        execution_id: ExecutionId,
        capability_id: CapabilityId,
        capability_version: CapabilityVersion,
        status: ExecutionStatus,
        output: Option<serde_json::Value>,
        error: Option<CapabilityError>,
        reused: bool,
    ) -> Self {
        Self {
            execution_id,
            capability_id,
            capability_version,
            status,
            output,
            error,
            reused,
            output_digest: None,
        }
    }

    /// 附加输出摘要（执行器在终态落库前已算出，不重算）。
    pub fn with_output_digest(mut self, digest: Option<ContentDigest>) -> Self {
        self.output_digest = digest;
        self
    }

    /// 成功结论。
    pub fn succeeded(
        execution_id: ExecutionId,
        capability_id: CapabilityId,
        capability_version: CapabilityVersion,
        output: serde_json::Value,
    ) -> Self {
        Self::new(
            execution_id,
            capability_id,
            capability_version,
            ExecutionStatus::Succeeded,
            Some(output),
            None,
            false,
        )
    }

    /// 失败结论（Handler 或内部错误，非授权拒绝）。
    pub fn failed(
        execution_id: ExecutionId,
        capability_id: CapabilityId,
        capability_version: CapabilityVersion,
        status: ExecutionStatus,
        error: CapabilityError,
    ) -> Self {
        Self::new(
            execution_id,
            capability_id,
            capability_version,
            status,
            None,
            Some(error),
            false,
        )
    }

    /// 复用既有结论（§9.1 直接返回既有结果）。
    ///
    /// **复用是「指认」而不是「重放」**：`executions` 表按 §11.1 末句只存摘要，
    /// 既有产物正文经 `execution_id` 从 Evidence Registry / 内容存储取回。因此
    /// 这里刻意不伪造 `output`，只带 `execution_id` + `output_digest` 作为结论凭证
    /// ——守卫 [`CapabilityExecutionResult::ensure_coherent`] 要求这一对必须齐全。
    pub fn reused(prior: &PriorExecution, request: &CapabilityExecutionRequest) -> Self {
        let error = prior.error_code.as_ref().map(|code| {
            CapabilityError::from_stored_code(code, "既有执行已给出失败结论，本次未重新执行")
                .with_execution(prior.execution_id)
        });
        Self::new(
            prior.execution_id,
            request.capability_id.clone(),
            request.capability_version,
            prior.status,
            None,
            error,
            true,
        )
        .with_output_digest(prior.output_digest)
    }

    /// 执行本身是否成功（不含业务结果判定，§7.3）。
    pub fn executed_ok(&self) -> bool {
        self.status == ExecutionStatus::Succeeded
    }

    /// 守卫：状态与 error/output 是否自洽（供测试与装配自检使用）。
    pub fn ensure_coherent(&self) -> Result<(), CapabilityError> {
        match self.status {
            ExecutionStatus::Succeeded if self.error.is_some() => Err(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                "SUCCEEDED 结果不得携带错误",
            )),
            ExecutionStatus::Succeeded if self.output.is_none() => {
                // 复用路径没有产物正文，但必须有摘要凭证；否则「成功」无从证明。
                if self.reused && self.output_digest.is_some() {
                    Ok(())
                } else {
                    Err(CapabilityError::new(
                        CapabilityErrorKind::InternalError,
                        if self.reused {
                            "复用的成功结论必须至少携带既有输出摘要，否则无从指认产物"
                        } else {
                            "SUCCEEDED 结果必须携带结构化输出"
                        },
                    ))
                }
            }
            ExecutionStatus::Failed | ExecutionStatus::Rejected | ExecutionStatus::TimedOut
                if self.error.is_none() =>
            {
                Err(CapabilityError::new(
                    CapabilityErrorKind::InternalError,
                    format!("{} 结果必须携带拒绝或失败原因", self.status.as_str()),
                ))
            }
            _ => Ok(()),
        }
    }
}

/// 业务结果判定（§7.3）：从输出里读工程语义，与执行状态正交。
///
/// 识别 `status` / `result` 两处的 ValidationResult 口径
/// （`PASSED/FAILED/PARTIAL/NOT_EXECUTED`，MLT-IMPL-05 §9.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BusinessOutcome {
    /// 业务通过。
    Passed,
    /// 业务未通过（但执行可能成功）。
    Failed,
    /// 部分完成。
    Partial,
    /// 未执行（不得当成通过，IMPL-05 §9.2）。
    NotExecuted,
    /// 该能力不产出业务判定（纯查询/无 status 字段）。
    NotApplicable,
}

/// 从执行结果提取业务结论。
pub fn business_outcome(result: &CapabilityExecutionResult) -> BusinessOutcome {
    let Some(value) = result.output.as_ref() else {
        return if result.executed_ok() {
            BusinessOutcome::NotApplicable
        } else {
            BusinessOutcome::Failed
        };
    };
    for key in ["status", "result"] {
        let Some(text) = value.get(key).and_then(|v| v.as_str()) else {
            continue;
        };
        return match text.to_ascii_uppercase().as_str() {
            "PASSED" | "VALID" | "PUBLISHED" => BusinessOutcome::Passed,
            "FAILED" | "INVALID" => BusinessOutcome::Failed,
            "PARTIAL" => BusinessOutcome::Partial,
            "NOT_EXECUTED" => BusinessOutcome::NotExecuted,
            // 无法识别的取值不得归为通过：宁可表达为未执行，也不给假绿。
            _ => BusinessOutcome::NotExecuted,
        };
    }
    BusinessOutcome::NotApplicable
}

/// 受理时落库的执行事实（§11.1 前段字段，ACCEPTED 阶段可得的部分）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionDraft {
    /// 执行身份（由内核上下文提供，调用方不可指定）。
    pub execution_id: ExecutionId,
    /// 能力标识。
    pub capability_id: CapabilityId,
    /// 契约版本。
    pub capability_version: CapabilityVersion,
    /// 主体。
    pub actor_id: ActorId,
    /// 主体类型。
    pub actor_type: ActorType,
    /// 工作区。
    pub workspace_id: WorkspaceId,
    /// 项目（可空：跨项目能力）。
    pub project_id: Option<ProjectId>,
    /// 关联链。
    pub correlation_id: CorrelationId,
    /// 开始时间。
    pub started_at: Timestamp,
    /// 受理时的状态。同步执行恒为 `PENDING`（[`ExecutionDraft::start_synchronously`]，
    /// ARCH-014 §8.1）；`ACCEPTED` 只属于异步受理边界（[`ExecutionDraft::accept`]）。
    pub status: ExecutionStatus,
    /// 幂等键。
    pub idempotency_key: Option<String>,
    /// 输入摘要（不落原文，§11.1 末句）。
    pub input_digest: Option<ContentDigest>,
    /// W3C traceparent 文本。
    pub trace_context: String,
    /// 执行类型（ARCH-011 §7.2）：受理期由能力定义分类派生（
    /// [`ExecutionType::for_capability`]），不再由记账层硬编码为 `Generation`。
    pub execution_type: ExecutionType,
    /// 父执行身份（ARCH-011 §7.4 执行树）：同步根执行默认 `None`，
    /// 子执行由装配层用可信上下文显式设置（[`ExecutionDraft::with_parent`]）。
    pub parent_execution_id: Option<ExecutionId>,
    /// 租户身份：来自已认证的调用边界，不来自请求体（§6.2）。
    /// Local Edition 单租户无隔离面，合法为 `None`；Server Edition 由可信上下文填充。
    pub tenant_id: Option<TenantId>,
}

/// 证据登记条目（§11.2，与 `repository::EvidenceRecord` 字段一一对应，桥接零换算）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceEntry {
    /// 证据身份。
    pub evidence_id: String,
    /// 证据类型。
    pub evidence_type: String,
    /// 关联执行。
    pub execution_id: ExecutionId,
    /// 被证明对象。
    pub subject_id: String,
    /// 被证明对象的修订。
    pub subject_revision_id: Option<modlattice_kernel::RevisionId>,
    /// 产物引用。
    pub artifact_reference: String,
    /// 产物摘要。
    pub content_digest: ContentDigest,
    /// 登记时间。
    pub created_at: Timestamp,
    /// 登记主体。
    pub created_by: ActorId,
}

/// 终态写入内容（§7.2 终态不可重开的落库侧表达）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionFinalization {
    /// 目标执行。
    pub execution_id: ExecutionId,
    /// 期望的前置状态（CAS：库里不是这个状态即拒绝写入）。
    pub expected_from: ExecutionStatus,
    /// 目标状态。
    pub status: ExecutionStatus,
    /// 结束时间。
    pub completed_at: Option<Timestamp>,
    /// 稳定错误码。
    pub error_code: Option<String>,
    /// 输出摘要。
    pub output_digest: Option<ContentDigest>,
    /// 实际执行的 Handler。
    pub handler_id: Option<String>,
}

/// 执行记录端口（§11.1 的写入面 + §9.1 的读取面）。
pub trait ExecutionJournal: Send + Sync {
    /// 起点落库（同步路径写 PENDING，异步受理路径写 ACCEPTED）：
    /// 必须保证同一 `execution_id` 重复写入是幂等的（掉电重放不产生两条）。
    fn begin(&self, draft: &ExecutionDraft) -> Result<(), CapabilityError>;

    /// 中间态推进（AUTHORIZED/RUNNING）：以 `from -> to` 做 CAS，
    /// 状态不符即返回 `Conflict`，避免并发把已拒绝的执行推进到 RUNNING。
    fn advance(
        &self,
        execution_id: &ExecutionId,
        from: ExecutionStatus,
        to: ExecutionStatus,
    ) -> Result<(), CapabilityError>;

    /// 终态写入（带 `expected_from` 守卫，§7.2「终态记录不可通过普通更新重新打开」）。
    fn finalize(&self, update: &ExecutionFinalization) -> Result<(), CapabilityError>;

    /// 原子提交终态、输出摘要、Handler 和全部证据元数据。
    ///
    /// 输出正文必须先进入可回读的内容存储。未实现此协议的适配器拒绝提交，
    /// 不得退回 finalize 后逐条登记证据的分离路径。
    fn commit_finalization(
        &self,
        _update: &ExecutionFinalization,
        _output: Option<&serde_json::Value>,
        _evidence: &[EvidenceEntry],
    ) -> Result<(), CapabilityError> {
        Err(CapabilityError::new(
            crate::error::CapabilityErrorKind::DependencyUnavailable,
            "执行记录适配器尚未实现原子终态提交",
        ))
    }

    /// 按 (capability_id, idempotency_key) 取既有执行视图（§9.1）。
    fn find_prior(
        &self,
        capability_id: &CapabilityId,
        idempotency_key: &str,
    ) -> Result<Option<PriorExecution>, CapabilityError>;
}

/// 证据端口（§11.2）。
pub trait EvidenceLedger: Send + Sync {
    /// 登记证据；同 `evidence_id` 且内容一致 → 幂等成功，不一致 → `Conflict`。
    fn record(&self, entry: &EvidenceEntry) -> Result<(), CapabilityError>;
}

impl ExecutionDraft {
    /// 阶段 1 同步执行的起点落库形态。
    ///
    /// MLT-ARCH-014 §8.1 明确「同步执行可直接从 PENDING 开始，ACCEPTED 仅用于按
    /// MLT-14-01 §11 受理的异步操作」，因此同步流水线**不得**写 ACCEPTED；
    /// [`ExecutionDraft::accept`] 保留给阶段 3 的异步受理边界（ADR-016）。
    /// 计划 §F6 写的「受理(ACCEPTED)」在此按状态机权威表落为「受理阶段写 PENDING 记录」。
    pub fn start_synchronously(
        context: &modlattice_kernel::ExecutionContext,
        request: &CapabilityExecutionRequest,
        input_digest: ContentDigest,
        execution_type: ExecutionType,
    ) -> Self {
        Self {
            status: ExecutionStatus::Pending,
            ..Self::accept(context, request, input_digest, execution_type)
        }
    }

    /// 从执行上下文 + 请求 + 执行类型构造受理事实。
    ///
    /// 状态固定为 ACCEPTED：受理态由执行器决定而不是由调用方传入，
    /// 否则「调用方自称 SUCCEEDED」会污染生命周期。执行类型由调用方提供：
    /// 经执行器的正常链路由 [`ExecutionType::for_capability`] 从能力定义派生，
    /// 不经执行器的内联锚点则显式声明（§7.2：只用于分类，不替代身份）。
    /// 父执行与租户默认空，由可信装配层显式补齐。
    pub fn accept(
        context: &modlattice_kernel::ExecutionContext,
        request: &CapabilityExecutionRequest,
        input_digest: ContentDigest,
        execution_type: ExecutionType,
    ) -> Self {
        Self {
            execution_id: context.execution_id(),
            capability_id: request.capability_id.clone(),
            capability_version: request.capability_version,
            actor_id: context.actor_id(),
            actor_type: context.actor_type(),
            workspace_id: context.workspace_id(),
            project_id: context.project_id(),
            correlation_id: context.correlation_id(),
            started_at: context.timestamp(),
            status: ExecutionStatus::Accepted,
            idempotency_key: request.idempotency_key.clone(),
            input_digest: Some(input_digest),
            trace_context: context.trace_context().to_traceparent(),
            execution_type,
            parent_execution_id: None,
            tenant_id: None,
        }
    }

    /// 绑定父执行（ARCH-011 §7.4 执行树）：只由可信装配层在派生子执行时调用，
    /// 身份仍来自内核上下文，父链不来自请求体。
    #[must_use]
    pub fn with_parent(mut self, parent: ExecutionId) -> Self {
        self.parent_execution_id = Some(parent);
        self
    }

    /// 绑定租户身份：只由已认证的调用边界注入（§6.2），不得由协议输入伪造。
    #[must_use]
    pub fn with_tenant(mut self, tenant: TenantId) -> Self {
        self.tenant_id = Some(tenant);
        self
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::{EntityId, ExecutionContext};

    fn context() -> ExecutionContext {
        ExecutionContext::start(
            ActorId::new(EntityId::now_v7()),
            ActorType::User,
            WorkspaceId::new(EntityId::now_v7()),
            CorrelationId::new(EntityId::now_v7()),
        )
    }

    fn request(key: Option<&str>) -> CapabilityExecutionRequest {
        CapabilityExecutionRequest::new(
            "model.validate",
            "1.0.0",
            serde_json::json!({ "model_id": "m-1" }),
            key.map(str::to_string),
        )
        .unwrap()
    }

    #[test]
    fn request_refuses_ambiguous_versions_and_derived_identity() {
        // §3.4「必须解析到具体能力版本」：latest 一类别名不得被当成合法版本。
        for bad in ["latest", "", "1.2", "v1.0.0"] {
            let err =
                CapabilityExecutionRequest::new("model.read", bad, serde_json::json!({}), None)
                    .expect_err(&format!("{bad} 不应被接受"));
            assert_eq!(err.kind(), CapabilityErrorKind::InvalidInput, "{bad}");
        }
        // 能力 ID 也不得是矩阵编号或大写形态（ARCH-006 §5.3）。
        assert!(
            CapabilityExecutionRequest::new("CAP-MOD-01", "1.0.0", serde_json::json!({}), None)
                .is_err()
        );
        assert!(request(None).capability_id == CapabilityId::parse("model.validate").unwrap());
    }

    #[test]
    fn idempotency_key_is_trimmed_and_blank_becomes_absent() {
        assert_eq!(request(Some("  key-1  ")).normalized_key(), Some("key-1"));
        assert_eq!(request(Some("   ")).normalized_key(), None);
        assert_eq!(request(None).normalized_key(), None);
    }

    #[test]
    fn draft_is_accepted_only_and_carries_kernel_identity() {
        let ctx = context();
        let req = request(Some("k"));
        let digest = req.input_digest().unwrap();
        let draft = ExecutionDraft::accept(
            &ctx,
            &req,
            digest,
            ExecutionType::for_capability(CapabilityCategory::Model, SideEffect::ReadOnly),
        );
        // 身份来自内核上下文，不是请求体（§6.2 末句）。
        assert_eq!(draft.execution_id, ctx.execution_id());
        assert_eq!(draft.actor_id, ctx.actor_id());
        assert_eq!(draft.actor_type, ActorType::User);
        assert_eq!(draft.status, ExecutionStatus::Accepted);
        assert_eq!(draft.input_digest, Some(digest));
        assert_eq!(draft.idempotency_key.as_deref(), Some("k"));
        assert!(
            draft.trace_context.starts_with("00-"),
            "{}",
            draft.trace_context
        );
        // 同一逻辑输入（键序不同）摘要相同 → 幂等判定可比。
        let reordered = CapabilityExecutionRequest::new(
            "model.validate",
            "1.0.0",
            serde_json::json!({ "model_id": "m-1", "z": 1 }),
            None,
        )
        .unwrap();
        assert_ne!(
            draft.input_digest,
            Some(reordered.input_digest().unwrap()),
            "字段集合不同的输入不得同摘要"
        );
    }

    #[test]
    fn synchronous_start_skips_accepted_per_arch014() {
        let ctx = context();
        let req = request(Some("k"));
        let digest = req.input_digest().unwrap();
        let draft = ExecutionDraft::start_synchronously(
            &ctx,
            &req,
            digest,
            ExecutionType::for_capability(CapabilityCategory::Model, SideEffect::ReadOnly),
        );
        assert_eq!(draft.status, ExecutionStatus::Pending);
        // 其余身份字段与受理路径完全一致，只有起点状态不同。
        assert_eq!(draft.execution_id, ctx.execution_id());
        assert_eq!(draft.input_digest, Some(digest));
        // 起点必须能直接走 REJECTED / AUTHORIZED 两支（§7.1 前置与授权检查）。
        assert!(draft.status.can_transition_to(ExecutionStatus::Authorized));
        assert!(draft.status.can_transition_to(ExecutionStatus::Rejected));
    }

    #[test]
    fn execution_type_is_derived_from_definition_not_hardcoded() {
        let ctx = context();
        let req = request(Some("k"));
        let digest = req.input_digest().unwrap();
        // 只读模型能力→ MODEL_VALIDATION；写副作用模型→ MODEL_TRANSFORMATION；
        // 工程域外部执行→ BUILD。同一受理入口必须给出不同分类，不再恒为 Generation。
        let validate = ExecutionDraft::accept(
            &ctx,
            &req,
            digest,
            ExecutionType::for_capability(CapabilityCategory::Model, SideEffect::ReadOnly),
        );
        assert_eq!(validate.execution_type, ExecutionType::ModelValidation);
        let mutate = ExecutionDraft::start_synchronously(
            &ctx,
            &req,
            digest,
            ExecutionType::for_capability(CapabilityCategory::Model, SideEffect::ModelMutation),
        );
        assert_eq!(mutate.execution_type, ExecutionType::ModelTransformation);
        // 默认同步根执行：无父、无租户（Local Edition 合法）。
        assert_eq!(mutate.parent_execution_id, None);
        assert_eq!(mutate.tenant_id, None);
    }

    #[test]
    fn execution_type_vocab_round_trips_and_parent_tenant_bind() {
        assert_eq!(ExecutionType::ALL.len(), 10);
        for kind in ExecutionType::ALL {
            assert_eq!(ExecutionType::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(ExecutionType::parse("NOT_A_TYPE"), None);
        // 装配层可显式绑定父链与租户（Server Edition 的可信上下文）。
        let ctx = context();
        let req = request(Some("k"));
        let draft = ExecutionDraft::accept(
            &ctx,
            &req,
            req.input_digest().unwrap(),
            ExecutionType::for_capability(
                CapabilityCategory::Engineering,
                SideEffect::ProjectMutation,
            ),
        )
        .with_parent(ExecutionId::new(EntityId::now_v7()))
        .with_tenant(TenantId::parse("acme").unwrap());
        assert_eq!(draft.tenant_id.as_ref().map(TenantId::as_str), Some("acme"));
        assert!(draft.parent_execution_id.is_some());
    }

    #[test]
    fn result_coherence_guard_rejects_contradictory_pairs() {
        let id = ExecutionId::new(EntityId::now_v7());
        let cid = CapabilityId::parse("model.read").unwrap();
        let ver = CapabilityVersion::new(1, 0, 0);
        // 成功且无输出 → 不自洽。
        let bare = CapabilityExecutionResult::new(
            id,
            cid.clone(),
            ver,
            ExecutionStatus::Succeeded,
            None,
            None,
            false,
        );
        assert!(bare.ensure_coherent().is_err());
        // 成功但带错误 → 不自洽。
        let odd = CapabilityExecutionResult::new(
            id,
            cid.clone(),
            ver,
            ExecutionStatus::Succeeded,
            Some(serde_json::json!({})),
            Some(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                "x",
            )),
            false,
        );
        assert!(odd.ensure_coherent().is_err());
        // 拒绝但不记原因 → 违反 §7.1「记录拒绝原因」。
        let silent = CapabilityExecutionResult::new(
            id,
            cid.clone(),
            ver,
            ExecutionStatus::Rejected,
            None,
            None,
            false,
        );
        assert!(silent.ensure_coherent().is_err());
        // 正常成功自洽。
        let ok =
            CapabilityExecutionResult::succeeded(id, cid, ver, serde_json::json!({ "models": [] }));
        assert!(ok.ensure_coherent().is_ok());
        assert!(ok.executed_ok());
        assert!(!ok.reused);
    }

    #[test]
    fn execution_success_is_not_business_success() {
        // §7.3：`model.validate` 执行成功而 ValidationResult = FAILED 是合法组合。
        let id = ExecutionId::new(EntityId::now_v7());
        let cid = CapabilityId::parse("model.validate").unwrap();
        let ver = CapabilityVersion::new(1, 0, 0);
        let ok_but_invalid = CapabilityExecutionResult::succeeded(
            id,
            cid.clone(),
            ver,
            serde_json::json!({ "validation_id": "v-1", "status": "FAILED" }),
        );
        assert!(ok_but_invalid.executed_ok());
        assert_eq!(business_outcome(&ok_but_invalid), BusinessOutcome::Failed);
        assert!(ok_but_invalid.ensure_coherent().is_ok());

        for (raw, expected) in [
            ("PASSED", BusinessOutcome::Passed),
            ("PARTIAL", BusinessOutcome::Partial),
            ("NOT_EXECUTED", BusinessOutcome::NotExecuted),
            ("PROBABLY_FINE", BusinessOutcome::NotExecuted),
        ] {
            let result = CapabilityExecutionResult::succeeded(
                id,
                cid.clone(),
                ver,
                serde_json::json!({ "status": raw }),
            );
            assert_eq!(business_outcome(&result), expected, "{raw}");
        }
        // 无判定语义的查询能力 → NotApplicable，而不是被推断成 Passed。
        let read =
            CapabilityExecutionResult::succeeded(id, cid, ver, serde_json::json!({ "name": "x" }));
        assert_eq!(business_outcome(&read), BusinessOutcome::NotApplicable);
        // 执行失败的输出为 None：不得被读成「业务未通过」之外的结论。
        let failed = CapabilityExecutionResult::failed(
            ExecutionId::new(EntityId::now_v7()),
            CapabilityId::parse("model.read").unwrap(),
            ver,
            ExecutionStatus::Failed,
            CapabilityError::new(CapabilityErrorKind::InternalError, "boom"),
        );
        assert_eq!(business_outcome(&failed), BusinessOutcome::Failed);
        assert!(failed.ensure_coherent().is_ok());
    }

    #[test]
    fn reused_result_carries_prior_identity_and_code() {
        let prior = PriorExecution {
            execution_id: ExecutionId::new(EntityId::now_v7()),
            input_digest: Some(ContentDigest::of_canonical("{}")),
            status: ExecutionStatus::Failed,
            output_digest: Some(ContentDigest::of_canonical("{}")),
            error_code: Some("EXECUTION_FAILED".to_string()),
        };
        let result = CapabilityExecutionResult::reused(&prior, &request(Some("k")));
        assert!(result.reused);
        assert_eq!(result.execution_id, prior.execution_id);
        assert_eq!(result.status, ExecutionStatus::Failed);
        let err = result.error.clone().expect("复用失败结论必须带回原因");
        assert_eq!(err.code(), "EXECUTION_FAILED");
        assert!(result.ensure_coherent().is_ok());
        // 复用成功结论：不带错误。
        let settled = PriorExecution {
            status: ExecutionStatus::Succeeded,
            error_code: None,
            ..prior.clone()
        };
        let reused_ok = CapabilityExecutionResult::reused(&settled, &request(Some("k")));
        assert!(reused_ok.error.is_none());
        assert_eq!(reused_ok.status, ExecutionStatus::Succeeded);
    }
}
