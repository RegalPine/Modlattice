//! 统一能力执行器（MLT-IMPL-07 §6 + §7 + §11；端口形状按 ADR-016 全同步）。
//!
//! ## 固定流水线（计划 §F6 + IMPL-07 §6.1 十项职责逐一对应）
//!
//! ```text
//! 请求解析（构造期已完成：ID/版本确定性、键归一）
//!   → 能力版本解析（Registry 精确取 (id, version)，绝不回落「最新」）
//!   → 幂等预检（只读，命中即复用既有结论，不新建执行、不再入 RUNNING）
//!   → 受理落库（PENDING；见 execution.rs 对 ARCH-014 §8.1 的转录说明）
//!   → 执行前置检查（可用性 / 取消 / 超时预算 / 输入契约 / Handler 可得性）
//!   → 授权检查（PermissionCheckPort）
//!   → PENDING → AUTHORIZED → RUNNING
//!   → Handler 调用 → 输出契约核对
//!   → 输出正文可回读 → 原子提交 ExecutionRecord 终态与全部 Evidence
//! ```
//!
//! ## 三条不可让的语义
//!
//! 1. **授权失败不进 Handler**（§7.1 末句、§16 验收第 5 条）：前置与授权失败一律
//!    落 `REJECTED` 并保留拒绝原因；`FAILED` 只描述 Handler 已经跑过且没跑成。
//! 2. **执行成功 ≠ 业务成功**（§7.3）：执行器只申报 `SUCCEEDED`，业务结论由
//!    [`crate::execution::business_outcome`] 另行判定。
//! 3. **调用方不得伪造身份**（§6.2 末句）：`ExecutionContext` 由调用侧的执行器参数
//!    提供，输入体里的 `actor_id` / `permissions` 一类保留键直接拒。
//!
//! ## 返回约定
//!
//! `Err(CapabilityError)` 只用于**没能形成执行结论**的情形（能力未注册、幂等冲突、
//! 记账端口自身故障）；已形成结论的情形（含 REJECTED / FAILED / TIMED_OUT）走
//! `Ok(CapabilityExecutionResult)`，其 `status` 与 `error` 即 §6.3 的结果形状。

use std::sync::Arc;

use modlattice_kernel::{ExecutionContext, Timestamp};

use crate::definition::CapabilityDefinition;
use crate::error::{CapabilityError, CapabilityErrorKind, CapabilityResult};
use crate::execution::{
    CapabilityExecutionRequest, CapabilityExecutionResult, EvidenceEntry, EvidenceLedger,
    ExecutionDraft, ExecutionFinalization, ExecutionJournal, ExecutionType,
};
use crate::handler::{
    CapabilityHandler, CapabilityInput, CapabilityOutput, ContractValidator, HandlerResolver,
    forged_identity_field, forgery_error,
};
use crate::idempotency::{IdempotencyDecision, decide};
use crate::identity::{CapabilityId, CapabilityVersion};
use crate::permission::{AuthorizationDecision, AuthorizationRequest, PermissionCheckPort};
use crate::registry::CapabilityRegistry;
use crate::status::ExecutionStatus;

/// 执行器端口（IMPL-07 §13 的同步形状，语义不变）。
///
/// 与规范草案的两处差异已在 ADR-016 记录：① `async fn` → 同步 `fn`；
/// ② 参数按引用传递，避免为一次调用克隆整份输入。
pub trait CapabilityExecutor: Send + Sync {
    /// 执行一次能力调用。上下文可信、请求已由适配器解析。
    fn execute(
        &self,
        context: &ExecutionContext,
        request: &CapabilityExecutionRequest,
    ) -> CapabilityResult<CapabilityExecutionResult>;
}

/// 「未开始可取消」的阶段 1 形状（计划 §F6：只做未开始可取消 + 超时上抛留痕）。
///
/// 取消信号由调用方持有，执行器在进入 Handler 前查询一次。ARCH-014 §8.1 **没有**
/// `PENDING -> CANCELLED` 这条边，因此被撤回的执行按 `REJECTED` 记录（原因写明是
/// 取消），而不是伪造一个状态机里不存在的终态；协作式取消属 P1（§18 待验证）。
pub trait CancellationSignal: Send + Sync {
    /// 是否已被调用方撤回。
    fn is_cancelled(&self) -> bool;
}

/// 证据类型常量：执行器负责「能力执行」这一类（§11.2 举例之一）。
pub const EVIDENCE_TYPE_CAPABILITY_EXECUTION: &str = "CAPABILITY_EXECUTION";

/// 默认执行器：把端口注入进来，自身不持有任何基础设施。
///
/// 依赖方向（IMPL-02 §5.2）：本类型只依赖 `modlattice-kernel` 与本 crate 的端口，
/// 仓储/SQLite 适配由 `modlattice-runtime` 装配（见 `capability/execution_coordinator.rs`）。
pub struct CapabilityExecutorService {
    registry: Arc<dyn CapabilityRegistry>,
    handlers: Arc<dyn HandlerResolver>,
    contracts: Arc<dyn ContractValidator>,
    journal: Arc<dyn ExecutionJournal>,
    authorizer: Arc<dyn PermissionCheckPort>,
    evidence: Option<Arc<dyn EvidenceLedger>>,
    cancellation: Option<Arc<dyn CancellationSignal>>,
}

impl CapabilityExecutorService {
    /// 起装配：四个必需端口。
    pub fn builder(
        registry: Arc<dyn CapabilityRegistry>,
        handlers: Arc<dyn HandlerResolver>,
        contracts: Arc<dyn ContractValidator>,
        journal: Arc<dyn ExecutionJournal>,
    ) -> ExecutorBuilder {
        ExecutorBuilder::new(registry, handlers, contracts, journal)
    }

    /// 执行一次能力调用（流水线本体）。
    pub fn execute(
        &self,
        context: &ExecutionContext,
        request: &CapabilityExecutionRequest,
    ) -> CapabilityResult<CapabilityExecutionResult> {
        // ── 1. 能力版本解析（§4.2/§6.1：必须落到确定的定义版本）────────────────
        let stored = self
            .registry
            .get(&request.capability_id, request.capability_version)?
            .ok_or_else(|| {
                CapabilityError::new(
                    CapabilityErrorKind::CapabilityNotFound,
                    format!(
                        "能力 `{}` 的契约版本 {} 未注册（§4.2：不得回落到「最新」或同名其它版本）",
                        request.capability_id.as_str(),
                        request.capability_version.to_text()
                    ),
                )
                .with_correlation(context.correlation_id())
            })?;
        let definition = &stored.definition;

        // ── 2. 幂等预检（只读；命中即复用，不产生第二次副作用）─────────────────
        let input_digest = request.input_digest()?;
        if let Some(short_circuit) =
            self.idempotency_guard(definition, request, input_digest, context)?
        {
            return Ok(short_circuit);
        }

        // ── 3. 受理落库（同步路径起点为 PENDING）──────────────────────────────
        // 执行类型由能力定义的分类与副作用派生（ARCH-011 §7.2），不再硬编码。
        let draft = ExecutionDraft::start_synchronously(
            context,
            request,
            input_digest,
            ExecutionType::for_capability(definition.category(), definition.side_effect()),
        );
        let execution_id = draft.execution_id;
        self.journal.begin(&draft).map_err(|err| {
            err.with_execution(execution_id)
                .with_detail("stage=acceptance")
        })?;

        // ── 4. 执行前置检查（PENDING 之内完成，失败即 REJECTED）────────────────
        let handler = match self.prechecks(
            context,
            request,
            definition,
            &request.input,
            &stored.handler_id,
        ) {
            Ok(handler) => handler,
            Err(reason) => return self.reject(context, &draft, ExecutionStatus::Pending, reason),
        };

        // ── 5. 授权检查（§8.1：判定依据取自定义，不取自发现结果）───────────────
        if let Err(reason) = self.authorize(context, definition, input_digest, request) {
            return self.reject(context, &draft, ExecutionStatus::Pending, reason);
        }

        // ── 6. PENDING → AUTHORIZED → RUNNING（两段 CAS，中间态可追溯）─────────
        self.journal
            .advance(
                &execution_id,
                ExecutionStatus::Pending,
                ExecutionStatus::Authorized,
            )
            .map_err(|err| {
                err.with_execution(execution_id)
                    .with_detail("stage=authorization_bookkeeping")
            })?;
        self.journal
            .advance(
                &execution_id,
                ExecutionStatus::Authorized,
                ExecutionStatus::Running,
            )
            .map_err(|err| {
                err.with_execution(execution_id)
                    .with_detail("stage=start_bookkeeping")
            })?;

        // ── 7. Handler 调用 + 输出契约核对 + 终态落库 + Evidence 关联 ───────────
        self.run_handler(
            context,
            &draft,
            definition,
            &stored,
            handler,
            request.input.clone(),
        )
    }

    /// 幂等预检。返回 `Some` 表示已给出结论、流水线到此为止。
    fn idempotency_guard(
        &self,
        definition: &CapabilityDefinition,
        request: &CapabilityExecutionRequest,
        input_digest: modlattice_kernel::ContentDigest,
        context: &ExecutionContext,
    ) -> CapabilityResult<Option<CapabilityExecutionResult>> {
        let policy = definition.idempotency();
        if !policy.deduplicates() {
            return Ok(None);
        }
        let key = request.normalized_key();
        if key.is_none() {
            if policy.requires_key() {
                return Err(CapabilityError::invalid_field(
                    "/idempotency_key",
                    format!(
                        "能力 `{}` 申报 {}，调用必须携带幂等键（§9.1）",
                        request.capability_id.as_str(),
                        policy.as_str()
                    ),
                ));
            }
            return Ok(None);
        }
        let prior = self
            .journal
            .find_prior(&request.capability_id, key.unwrap_or_default())?;
        match decide(policy, key, Some(input_digest), prior) {
            IdempotencyDecision::Fresh => Ok(None),
            IdempotencyDecision::Reuse { prior } => {
                // B03 §5：复用会把**既有执行的详情**（状态/输出摘要/身份）回带给调用方，
                // 因此必须先过授权——未授权者不得用幂等探针读取他人/他次的执行结果。
                // 授权是纯判定（不写执行记录）；拒绝即返回，不泄漏任何前次细节。
                self.authorize(context, definition, input_digest, request)?;
                let reused = CapabilityExecutionResult::reused(&prior, request);
                // 复用结论也必须自洽：§6.3「执行结果必须能关联 Execution Record」。
                reused.ensure_coherent()?;
                Ok(Some(reused))
            }
            IdempotencyDecision::Conflict { prior, reason } => {
                // B03 §5：冲突结论携既有执行身份，同样先授权再在可信范围内返回。
                self.authorize(context, definition, input_digest, request)?;
                Err(CapabilityError::conflict(false, reason)
                    .with_execution(prior.execution_id)
                    .with_correlation(context.correlation_id()))
            }
        }
    }

    /// PENDING 之内的全部执行前置检查；`Err` 的语义是「不予执行」，不是「执行失败」。
    fn prechecks(
        &self,
        context: &ExecutionContext,
        request: &CapabilityExecutionRequest,
        definition: &CapabilityDefinition,
        input: &CapabilityInput,
        handler_id: &crate::identity::HandlerId,
    ) -> Result<Arc<dyn CapabilityHandler>, CapabilityError> {
        // 4.1 生命周期可用性（§4.3：DRAFT/REGISTERED 未开放执行、DISABLED 禁止新执行）。
        if !definition.status().allows_execution() {
            return Err(CapabilityError::from_stored_code(
                modlattice_kernel::error::code::INVALID_STATE,
                format!(
                    "能力 `{}` 版本 {} 处于 {}，未开放执行（§4.3）",
                    definition.capability_id().as_str(),
                    definition.version().to_text(),
                    definition.status().as_str()
                ),
            ));
        }
        // 4.2 执行模式在阶段 1 的可执行性（ADR-016：无异步运行时）。
        if !definition.execution_mode().is_executable_in_phase_one() {
            return Err(CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                format!(
                    "能力 `{}` 申报 {}，阶段 1 无异步运行时故不予执行（ADR-016）",
                    definition.capability_id().as_str(),
                    definition.execution_mode().as_str()
                ),
            ));
        }
        // 4.3 未开始可取消。
        if self
            .cancellation
            .as_ref()
            .is_some_and(|signal| signal.is_cancelled())
        {
            return Err(CapabilityError::from_stored_code(
                modlattice_kernel::error::code::INVALID_STATE,
                format!(
                    "执行在进入 Handler 前已被调用方撤回（能力 `{}`）",
                    definition.capability_id().as_str()
                ),
            )
            .with_execution(context.execution_id()));
        }
        // 4.4 超时预算：同步执行无法抢占已开始的 Handler，只能在**尚未开始**时判定。
        if self.deadline_exhausted(context, definition) {
            return Err(CapabilityError::new(
                CapabilityErrorKind::ExecutionTimeout,
                format!(
                    "能力 `{}` 声明的 {}ms 预算在本次执行开始前已耗尽，未启动 Handler",
                    definition.capability_id().as_str(),
                    definition.timeout_policy().millis()
                ),
            ));
        }
        // 4.5 身份防伪（§6.2 末句）：输入里不得塞执行主体或权限字段。
        if let Some(field) = forged_identity_field(input.as_value()) {
            return Err(forgery_error(field).with_execution(context.execution_id()));
        }
        // 4.6 输入契约（§6.1「输入契约验证」，引擎由装配层注入，缺省为结构级校验器）。
        self.contracts
            .validate(definition.input_schema(), input.as_value())
            .map_err(|err| {
                err.with_execution(context.execution_id())
                    .with_detail(format!("validator={}", self.contracts.engine()))
            })?;
        // 4.7 Handler 可得性与对账（§5.1「正式能力必须绑定明确的 Handler」）。
        let handler = self
            .handlers
            .resolve(&request.capability_id, request.capability_version)
            .map_err(|err| {
                err.with_execution(context.execution_id())
                    .with_detail("stage=handler_resolution")
            })?;
        if handler.capability_id() != definition.capability_id().as_str() {
            return Err(CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                format!(
                    "Handler `{}` 自报能力 `{}` 与定义 `{}` 不符（§4.1 职责 7：定义与实现对账）",
                    handler.handler_id(),
                    handler.capability_id(),
                    definition.capability_id().as_str()
                ),
            ));
        }
        if handler.handler_id() != handler_id.as_str() {
            return Err(CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                format!(
                    "注册表绑定的 Handler `{}` 与实际解析到的 `{}` 不一致（§4.2 契约不可静默换体）",
                    handler_id.as_str(),
                    handler.handler_id()
                ),
            ));
        }
        Ok(handler)
    }

    /// 预算是否已耗尽。以执行上下文的时刻为请求产生时刻（内核口径，非本地时钟）。
    fn deadline_exhausted(
        &self,
        context: &ExecutionContext,
        definition: &CapabilityDefinition,
    ) -> bool {
        let budget = i128::from(definition.timeout_policy().millis()) * 1_000_000;
        let elapsed = Timestamp::now_utc().unix_nanos() - context.timestamp().unix_nanos();
        elapsed > budget
    }

    /// 授权判定（§8.1）。委托取自请求上由宿主可信侧解析并贴入的 `delegation`（§8.2 通道）：
    /// 服务层未注入解析器时该字段为 `None`，受委托主体（Agent / MCP 客户端）缺委托即拒（§16 安全项）。
    fn authorize(
        &self,
        context: &ExecutionContext,
        definition: &CapabilityDefinition,
        input_digest: modlattice_kernel::ContentDigest,
        execution_request: &CapabilityExecutionRequest,
    ) -> Result<(), CapabilityError> {
        let version_text = definition.version().to_text();
        let request = AuthorizationRequest {
            capability_id: definition.capability_id(),
            capability_version: version_text.as_str(),
            permission: definition.permission_requirement(),
            risk_level: definition.risk_level(),
            side_effect: definition.side_effect(),
            actor_id: context.actor_id(),
            actor_type: context.actor_type(),
            workspace_id: context.workspace_id(),
            project_id: context.project_id(),
            delegation: execution_request.delegation.as_ref(),
            now: context.timestamp(),
            correlation_id: Some(context.correlation_id()),
            execution_id: Some(context.execution_id()),
            input_digest: Some(input_digest),
        };
        match self.authorizer.check(&request) {
            AuthorizationDecision::Granted { .. } => Ok(()),
            denied @ AuthorizationDecision::Denied { .. } => Err(denied.into_error()),
        }
    }

    /// 已授权后的 Handler 调用与收尾。执行身份与输入摘要均取自受理记录。
    fn run_handler(
        &self,
        context: &ExecutionContext,
        draft: &ExecutionDraft,
        definition: &CapabilityDefinition,
        stored: &crate::registry::StoredCapability,
        handler: Arc<dyn CapabilityHandler>,
        input: CapabilityInput,
    ) -> CapabilityResult<CapabilityExecutionResult> {
        let execution_id = draft.execution_id;
        // 受理记录必须已携摘要（`execute` 第 2 步算好后写入 draft）；
        // 为空意味着记账链路断列，不得退化成「无凭据继续」。
        draft.input_digest.ok_or_else(|| {
            CapabilityError::new(
                CapabilityErrorKind::InternalError,
                "受理记录未携带输入摘要，无法完成产物关联",
            )
            .with_execution(execution_id)
        })?;
        // Handler 拿到的是**经过契约校验的真实业务输入**，身份只来自 ExecutionContext。
        let outcome = handler.execute(context, input);
        let (status, output, error) = match outcome {
            Ok(output) => match self.check_output(definition, &output) {
                Ok(()) => (ExecutionStatus::Succeeded, Some(output), None),
                Err(err) => (ExecutionStatus::Failed, None, Some(err)),
            },
            // Handler 自己上报超时 → TIMED_OUT（§7.1：RUNNING 之后才有的迁移）。
            Err(err) if err.kind() == CapabilityErrorKind::ExecutionTimeout => {
                (ExecutionStatus::TimedOut, None, Some(err))
            }
            Err(err) => (ExecutionStatus::Failed, None, Some(err)),
        };

        let output_digest = match &output {
            Some(value) => Some(value.digest()?),
            None => None,
        };
        let error_code = error.as_ref().map(|err| err.error_code());
        let finalization = ExecutionFinalization {
            execution_id,
            expected_from: ExecutionStatus::Running,
            status,
            completed_at: Some(Timestamp::now_utc()),
            error_code,
            output_digest,
            handler_id: Some(stored.handler_id.as_str().to_string()),
        };
        let result = CapabilityExecutionResult::new(
            execution_id,
            definition.capability_id().clone(),
            definition.version(),
            status,
            output.as_ref().map(|value| value.as_value().clone()),
            error.map(|err| err.with_execution(execution_id)),
            false,
        )
        .with_output_digest(output_digest);
        result.ensure_coherent()?;

        let evidence = match (self.evidence.as_ref(), output.as_ref(), output_digest) {
            (Some(_), Some(output), Some(digest)) => {
                vec![self.execution_evidence(context, definition, execution_id, output, digest)]
            }
            _ => Vec::new(),
        };
        // 一致性守卫在任何终态写入之前；不能成功后另行补登记证据。
        self.journal
            .commit_finalization(&finalization, result.output.as_ref(), &evidence)
            .map_err(|err| {
                err.with_execution(execution_id)
                    .with_detail("stage=finalization")
            })?;
        Ok(result)
    }

    /// 输出契约核对：Handler 产出不合声明的 output Schema 属 Handler 失败。
    fn check_output(
        &self,
        definition: &CapabilityDefinition,
        output: &CapabilityOutput,
    ) -> Result<(), CapabilityError> {
        self.contracts
            .validate(definition.output_schema(), output.as_value())
            .map_err(|err| {
                err.with_detail(format!(
                    "capability={} 的输出不符合其 output 契约",
                    definition.capability_id().as_str()
                ))
            })
    }

    /// 组装「能力执行」证据（§11.2：Execution Record 记事实，Evidence 存证明材料）。
    fn execution_evidence(
        &self,
        context: &ExecutionContext,
        definition: &CapabilityDefinition,
        execution_id: modlattice_kernel::ExecutionId,
        output: &CapabilityOutput,
        digest: modlattice_kernel::ContentDigest,
    ) -> EvidenceEntry {
        EvidenceEntry {
            // 确定性 ID：同一次执行的证据重复登记时内容一致 → 端口按幂等成功处置。
            evidence_id: format!("{}:capability-execution", execution_id),
            evidence_type: EVIDENCE_TYPE_CAPABILITY_EXECUTION.to_string(),
            execution_id,
            subject_id: output
                .subject_id()
                .map(str::to_string)
                .unwrap_or_else(|| definition.capability_id().as_str().to_string()),
            subject_revision_id: None,
            // 本证据证明执行输出正文；不能将 Handler 的其他引用配上输出摘要。
            artifact_reference: format!("content:{}", digest.to_hex()),
            content_digest: digest,
            created_at: Timestamp::now_utc(),
            created_by: context.actor_id(),
        }
    }

    /// 把一次「不予执行」的结论落成 REJECTED 记录，并作为执行结论返回。
    fn reject(
        &self,
        context: &ExecutionContext,
        draft: &ExecutionDraft,
        from: ExecutionStatus,
        reason: CapabilityError,
    ) -> CapabilityResult<CapabilityExecutionResult> {
        let execution_id = draft.execution_id;
        let retryable = reason.kind().transport_may_retry();
        let reason = reason
            .with_execution(execution_id)
            .with_correlation(context.correlation_id())
            .with_retryable(retryable);
        let code_text = reason.error_code();
        let finalization = ExecutionFinalization {
            execution_id,
            expected_from: from,
            status: ExecutionStatus::Rejected,
            completed_at: Some(Timestamp::now_utc()),
            error_code: Some(code_text.clone()),
            output_digest: None,
            handler_id: None,
        };
        let result = CapabilityExecutionResult::new(
            execution_id,
            draft.capability_id.clone(),
            draft.capability_version,
            ExecutionStatus::Rejected,
            None,
            Some(reason),
            false,
        );
        result.ensure_coherent()?;
        self.journal
            .commit_finalization(&finalization, None, &[])
            .map_err(|err| {
                err.with_detail(format!("stage=rejection_bookkeeping;original={code_text}"))
            })?;
        Ok(result)
    }
}

/// 执行器装配（四个必需端口 + 两个可选端口）。
pub struct ExecutorBuilder {
    registry: Arc<dyn CapabilityRegistry>,
    handlers: Arc<dyn HandlerResolver>,
    contracts: Arc<dyn ContractValidator>,
    journal: Arc<dyn ExecutionJournal>,
    authorizer: Option<Arc<dyn PermissionCheckPort>>,
    evidence: Option<Arc<dyn EvidenceLedger>>,
    cancellation: Option<Arc<dyn CancellationSignal>>,
}

impl ExecutorBuilder {
    fn new(
        registry: Arc<dyn CapabilityRegistry>,
        handlers: Arc<dyn HandlerResolver>,
        contracts: Arc<dyn ContractValidator>,
        journal: Arc<dyn ExecutionJournal>,
    ) -> Self {
        Self {
            registry,
            handlers,
            contracts,
            journal,
            authorizer: None,
            evidence: None,
            cancellation: None,
        }
    }

    /// 注入授权端口。**不提供默认放行实现**：缺失即在 `build` 失败。
    pub fn authorizer(mut self, port: Arc<dyn PermissionCheckPort>) -> Self {
        self.authorizer = Some(port);
        self
    }

    /// 注入证据端口。缺省时执行器不产出证据（装配自检会拒绝这种组合）。
    pub fn evidence(mut self, ledger: Arc<dyn EvidenceLedger>) -> Self {
        self.evidence = Some(ledger);
        self
    }

    /// 注入取消信号（阶段 1 只支持「未开始可取消」）。
    pub fn cancellation(mut self, signal: Arc<dyn CancellationSignal>) -> Self {
        self.cancellation = Some(signal);
        self
    }

    /// 收敛为执行器：授权与证据缺失即拒绝装配（§8.1 默认拒绝、§11.2 无证据不得申报完成）。
    pub fn build(self) -> CapabilityResult<CapabilityExecutorService> {
        let authorizer = self.authorizer.ok_or_else(|| {
            CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                "执行器缺少 PermissionCheckPort：阶段 1 不允许无授权端口装配（§8.1 默认拒绝）",
            )
        })?;
        let evidence = self.evidence.ok_or_else(|| {
            CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                "执行器缺少 EvidenceLedger：没有证据关联的执行不得申报完成（§11.2）",
            )
        })?;
        Ok(CapabilityExecutorService {
            registry: self.registry,
            handlers: self.handlers,
            contracts: self.contracts,
            journal: self.journal,
            authorizer,
            evidence: Some(evidence),
            cancellation: self.cancellation,
        })
    }
}

impl CapabilityExecutor for CapabilityExecutorService {
    fn execute(
        &self,
        context: &ExecutionContext,
        request: &CapabilityExecutionRequest,
    ) -> CapabilityResult<CapabilityExecutionResult> {
        CapabilityExecutorService::execute(self, context, request)
    }
}

/// 能力身份 + 版本的稳定文本，供诊断与日志复用（不含输入原文，§11.1 末句）。
pub fn subject_label(capability_id: &CapabilityId, version: CapabilityVersion) -> String {
    format!("{}@{}", capability_id.as_str(), version.to_text())
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::definition::{
        CapabilityCategory, CapabilityStatus, ExecutionMode, RiskLevel, SideEffect, TimeoutPolicy,
    };
    use crate::handler::StructuralValidator;
    use crate::idempotency::{IdempotencyPolicy, PriorExecution};
    use crate::identity::HandlerId;
    use crate::registry::InMemoryRegistry;
    use modlattice_kernel::error::code;
    use modlattice_kernel::{
        ActorId, ActorType, ContentDigest, CorrelationId, EntityId, WorkspaceId,
    };
    use serde_json::json;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    /// 契约校验器：与装配层缺省一致的结构级实现（不引 jsonschema 依赖，见 ADR-018）。
    fn contracts() -> Arc<dyn ContractValidator> {
        Arc::new(StructuralValidator::new())
    }

    const HANDLER: &str = "svc.model.create.v1";

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Behavior {
        Echo,
        Fail,
        Timeout,
        BadOutput,
        WrongCapability,
        WrongHandler,
    }

    struct TestHandler {
        capability: &'static str,
        behavior: Behavior,
        calls: Arc<AtomicU32>,
        seen: Arc<Mutex<Vec<serde_json::Value>>>,
    }

    impl TestHandler {
        fn new(behavior: Behavior) -> Arc<Self> {
            Arc::new(Self {
                capability: "model.create",
                behavior,
                calls: Arc::new(AtomicU32::new(0)),
                seen: Arc::new(Mutex::new(Vec::new())),
            })
        }
    }

    impl CapabilityHandler for TestHandler {
        fn capability_id(&self) -> &str {
            // WrongCapability 模拟「Handler 自报另一个能力」：定义与实现对账必须拦住它。
            if self.behavior == Behavior::WrongCapability {
                "model.read"
            } else {
                self.capability
            }
        }

        fn handler_id(&self) -> &str {
            match self.behavior {
                Behavior::WrongHandler => "svc.other.v9",
                _ => HANDLER,
            }
        }

        fn execute(
            &self,
            _context: &ExecutionContext,
            input: CapabilityInput,
        ) -> CapabilityResult<CapabilityOutput> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.seen
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .push(input.as_value().clone());
            match self.behavior {
                Behavior::Echo => {
                    let name = input.as_value()["name"].as_str().unwrap_or("?").to_string();
                    let output = CapabilityOutput::object(json!({ "echo": name }))?;
                    Ok(output.with_artifact("artifact://model-1", "model-1"))
                }
                Behavior::Fail => Err(CapabilityError::new(
                    CapabilityErrorKind::DomainRuleViolation,
                    "Handler 申报业务规则未满足",
                )),
                Behavior::Timeout => Err(CapabilityError::new(
                    CapabilityErrorKind::ExecutionTimeout,
                    "Handler 自报超时",
                )),
                // 产出不符合声明的 output 契约（缺 echo 字段）。
                Behavior::BadOutput => CapabilityOutput::object(json!({ "unexpected": 1 })),
                Behavior::WrongCapability | Behavior::WrongHandler => {
                    CapabilityOutput::object(json!({ "echo": "unused" }))
                }
            }
        }
    }

    struct FixedResolver {
        handler: Arc<dyn CapabilityHandler>,
    }

    impl HandlerResolver for FixedResolver {
        fn resolve(
            &self,
            _capability_id: &CapabilityId,
            _version: CapabilityVersion,
        ) -> Result<Arc<dyn CapabilityHandler>, CapabilityError> {
            Ok(self.handler.clone())
        }
    }

    struct MissingResolver;

    impl HandlerResolver for MissingResolver {
        fn resolve(
            &self,
            capability_id: &CapabilityId,
            version: CapabilityVersion,
        ) -> Result<Arc<dyn CapabilityHandler>, CapabilityError> {
            Err(CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                format!(
                    "`{}` 版本 {} 没有可用实现",
                    capability_id.as_str(),
                    version.to_text()
                ),
            ))
        }
    }

    #[derive(Default)]
    struct RecJournal {
        begun: Mutex<Vec<ExecutionDraft>>,
        advances: Mutex<Vec<(ExecutionStatus, ExecutionStatus)>>,
        finals: Mutex<Vec<ExecutionFinalization>>,
        entries: Mutex<Vec<EvidenceEntry>>,
        prior: Mutex<Option<PriorExecution>>,
        break_finalize: AtomicBool,
    }

    impl ExecutionJournal for RecJournal {
        fn begin(&self, draft: &ExecutionDraft) -> Result<(), CapabilityError> {
            self.begun.lock().unwrap().push(draft.clone());
            Ok(())
        }

        fn advance(
            &self,
            _execution_id: &modlattice_kernel::ExecutionId,
            from: ExecutionStatus,
            to: ExecutionStatus,
        ) -> Result<(), CapabilityError> {
            // 状态机纪律由执行器负责，这里如实记录，便于逐条断言迁移序列。
            self.advances.lock().unwrap().push((from, to));
            Ok(())
        }

        fn finalize(&self, update: &ExecutionFinalization) -> Result<(), CapabilityError> {
            if self.break_finalize.load(Ordering::SeqCst) {
                return Err(CapabilityError::new(
                    CapabilityErrorKind::InternalError,
                    "记账端口故障",
                ));
            }
            self.finals.lock().unwrap().push(update.clone());
            Ok(())
        }

        fn commit_finalization(
            &self,
            update: &ExecutionFinalization,
            _output: Option<&serde_json::Value>,
            evidence: &[EvidenceEntry],
        ) -> Result<(), CapabilityError> {
            self.finalize(update)?;
            self.entries.lock().unwrap().extend_from_slice(evidence);
            Ok(())
        }

        fn find_prior(
            &self,
            _capability_id: &CapabilityId,
            _idempotency_key: &str,
        ) -> Result<Option<PriorExecution>, CapabilityError> {
            Ok(self.prior.lock().unwrap().clone())
        }
    }

    #[derive(Default)]
    struct RecLedger {
        entries: Mutex<Vec<EvidenceEntry>>,
    }

    impl EvidenceLedger for RecLedger {
        fn record(&self, entry: &EvidenceEntry) -> Result<(), CapabilityError> {
            self.entries.lock().unwrap().push(entry.clone());
            Ok(())
        }
    }

    #[derive(Default)]
    struct AlwaysCancelled;

    impl CancellationSignal for AlwaysCancelled {
        fn is_cancelled(&self) -> bool {
            true
        }
    }

    fn context_as(kind: ActorType) -> ExecutionContext {
        ExecutionContext::start(
            ActorId::new(EntityId::now_v7()),
            kind,
            WorkspaceId::new(EntityId::now_v7()),
            CorrelationId::new(EntityId::now_v7()),
        )
    }

    fn definition(
        status: CapabilityStatus,
        mode: ExecutionMode,
        risk: RiskLevel,
        policy: IdempotencyPolicy,
    ) -> CapabilityDefinition {
        CapabilityDefinition::builder(
            CapabilityId::parse("model.create").unwrap(),
            "创建模型",
            "创建一个草稿模型",
            CapabilityCategory::Model,
        )
        .version(CapabilityVersion::new(1, 0, 0))
        .input_schema(json!({
            "type": "object",
            "required": ["name"],
            "properties": { "name": { "type": "string" } }
        }))
        .output_schema(json!({
            "type": "object",
            "required": ["echo"],
            "properties": { "echo": { "type": "string" } }
        }))
        .risk_level(risk)
        .permission_requirement("model:create")
        .execution_mode(mode)
        .idempotency(policy)
        .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
        .status(status)
        .side_effect(SideEffect::ModelMutation)
        .provenance(crate::identity::CapabilityProvenance::ImplementationOnly)
        .build()
        .unwrap()
    }

    struct Harness {
        journal: Arc<RecJournal>,
        ledger: Arc<RecLedger>,
        handler: Arc<TestHandler>,
        executor: CapabilityExecutorService,
    }

    impl Harness {
        /// 常规装配：ACTIVE + 同步 + R1 + REQUEST_KEY，授权走生产策略 `PolicyGate`。
        fn active() -> Self {
            Self::build(
                definition(
                    CapabilityStatus::Active,
                    ExecutionMode::Synchronous,
                    RiskLevel::R1,
                    IdempotencyPolicy::RequestKey,
                ),
                TestHandler::new(Behavior::Echo),
                Arc::new(crate::permission::PolicyGate::new()),
                None,
                true,
            )
        }

        fn with_behavior(behavior: Behavior) -> Self {
            Self::build(
                definition(
                    CapabilityStatus::Active,
                    ExecutionMode::Synchronous,
                    RiskLevel::R1,
                    IdempotencyPolicy::RequestKey,
                ),
                TestHandler::new(behavior),
                Arc::new(crate::permission::PolicyGate::new()),
                None,
                true,
            )
        }

        /// 用给定定义装配。**授权端固定用生产策略 `PolicyGate`**——R2/R3 若无显式
        /// 授权记录即拒，这正是需要被断言的行为，不另造放行替身。
        fn with_definition(def: CapabilityDefinition) -> Self {
            Self::build(
                def,
                TestHandler::new(Behavior::Echo),
                Arc::new(crate::permission::PolicyGate::new()),
                None,
                true,
            )
        }

        fn cancelled() -> Self {
            Self::build(
                definition(
                    CapabilityStatus::Active,
                    ExecutionMode::Synchronous,
                    RiskLevel::R1,
                    IdempotencyPolicy::RequestKey,
                ),
                TestHandler::new(Behavior::Echo),
                Arc::new(crate::permission::PolicyGate::new()),
                Some(Arc::new(AlwaysCancelled)),
                true,
            )
        }

        #[allow(clippy::too_many_arguments)]
        fn build(
            def: CapabilityDefinition,
            handler: Arc<TestHandler>,
            authorizer: Arc<dyn PermissionCheckPort>,
            cancellation: Option<Arc<dyn CancellationSignal>>,
            with_ledger: bool,
        ) -> Self {
            let registry = Arc::new(InMemoryRegistry::new());
            registry
                .register(&def, &HandlerId::parse(HANDLER).unwrap())
                .unwrap();
            let journal = Arc::new(RecJournal::default());
            let ledger = Arc::new(RecLedger::default());
            let mut builder = CapabilityExecutorService::builder(
                registry,
                Arc::new(FixedResolver {
                    handler: handler.clone(),
                }),
                contracts(),
                journal.clone(),
            )
            .authorizer(authorizer);
            if with_ledger {
                builder = builder.evidence(ledger.clone());
            }
            if let Some(signal) = cancellation {
                builder = builder.cancellation(signal);
            }
            Self {
                journal,
                ledger,
                handler,
                executor: builder.build().unwrap(),
            }
        }

        fn execute_with(
            &self,
            context: &ExecutionContext,
            req: &CapabilityExecutionRequest,
        ) -> CapabilityExecutionResult {
            self.executor.execute(context, req).unwrap()
        }

        fn execute(&self, req: &CapabilityExecutionRequest) -> CapabilityExecutionResult {
            self.execute_with(&context_as(ActorType::User), req)
        }

        fn calls(&self) -> u32 {
            self.handler.calls.load(Ordering::SeqCst)
        }

        fn finalization(&self) -> ExecutionFinalization {
            self.journal.finals.lock().unwrap()[0].clone()
        }

        fn trail(&self) -> Vec<(ExecutionStatus, ExecutionStatus)> {
            self.journal.advances.lock().unwrap().clone()
        }
    }

    fn request(input: serde_json::Value, key: Option<&str>) -> CapabilityExecutionRequest {
        CapabilityExecutionRequest::new("model.create", "1.0.0", input, key.map(str::to_string))
            .unwrap()
    }

    fn digest_of(input: &serde_json::Value) -> ContentDigest {
        CapabilityInput::new(input.clone()).digest().unwrap()
    }

    #[test]
    fn success_walks_pending_authorized_running_and_records_evidence() {
        let harness = Harness::active();
        let input = json!({ "name": "m-1" });
        let result = harness.execute(&request(input.clone(), Some("k1")));

        assert_eq!(result.status, ExecutionStatus::Succeeded);
        assert_eq!(result.output, Some(json!({ "echo": "m-1" })));
        assert!(result.error.is_none());
        assert!(!result.reused);
        assert_eq!(harness.calls(), 1);
        // Handler 收到的是真实业务输入，不是执行器造出来的信封。
        assert_eq!(harness.handler.seen.lock().unwrap()[0], input);

        // 起点是 PENDING：ARCH-014 §8.1「同步执行可直接从 PENDING 开始，
        // ACCEPTED 仅用于异步受理」。
        let begun = harness.journal.begun.lock().unwrap();
        assert_eq!(begun.len(), 1);
        assert_eq!(begun[0].status, ExecutionStatus::Pending);
        assert_eq!(begun[0].input_digest, Some(digest_of(&input)));
        assert_eq!(begun[0].idempotency_key.as_deref(), Some("k1"));
        drop(begun);

        // 两段中间态迁移，顺序与规范迁移表一致。
        assert_eq!(
            harness.trail(),
            vec![
                (ExecutionStatus::Pending, ExecutionStatus::Authorized),
                (ExecutionStatus::Authorized, ExecutionStatus::Running),
            ]
        );

        let finalization = harness.finalization();
        assert_eq!(finalization.status, ExecutionStatus::Succeeded);
        assert_eq!(finalization.expected_from, ExecutionStatus::Running);
        assert!(finalization.completed_at.is_some());
        assert!(finalization.error_code.is_none());
        assert_eq!(finalization.handler_id.as_deref(), Some(HANDLER));
        assert_eq!(
            finalization.output_digest,
            Some(digest_of(&result.output.clone().unwrap()))
        );
        // 结果体上的摘要与落库摘要一致（调用方无需重算即可比对产物）。
        assert_eq!(result.output_digest, finalization.output_digest);

        // 证据关联（§11.2）：execution_id 是唯一联结键。
        let entries = harness.journal.entries.lock().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].evidence_type, EVIDENCE_TYPE_CAPABILITY_EXECUTION);
        assert_eq!(entries[0].execution_id, result.execution_id);
        assert_eq!(entries[0].subject_id, "model-1");
        assert_eq!(
            entries[0].artifact_reference,
            format!("content:{}", entries[0].content_digest.to_hex())
        );
        assert!(
            harness.ledger.entries.lock().unwrap().is_empty(),
            "不能在终态提交后另补写证据"
        );
        assert_eq!(
            entries[0].evidence_id,
            format!("{}:capability-execution", result.execution_id)
        );
    }

    #[test]
    fn execution_success_is_not_business_success() {
        // §7.3：执行器申报 SUCCEEDED，业务结论必须另行判定。
        let harness = Harness::active();
        let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));
        assert_eq!(result.status, ExecutionStatus::Succeeded);
        assert_ne!(
            crate::execution::business_outcome(&result),
            crate::execution::BusinessOutcome::Passed,
            "Handler 未给出业务结论字段时不得给出假绿"
        );
    }

    #[test]
    fn authorization_denial_never_reaches_the_handler() {
        // §16 验收第 5 条 + §7.1 末句。
        let harness = Harness::with_definition(definition(
            CapabilityStatus::Active,
            ExecutionMode::Synchronous,
            RiskLevel::R2,
            IdempotencyPolicy::RequestKey,
        ));
        let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));

        assert_eq!(harness.calls(), 0, "授权失败不得进入 Handler");
        assert_eq!(result.status, ExecutionStatus::Rejected);
        assert!(result.output.is_none());
        let err = result.error.clone().unwrap();
        assert_eq!(err.kind(), CapabilityErrorKind::AuthorizationDenied);
        assert_eq!(err.code(), code::AUTHORIZATION_DENIED);
        assert!(err.message().contains("显式授权记录"), "{}", err.message());

        // 拒绝是「执行前置/授权未通过」，落 REJECTED 且保留原因（§11.1 error_code）。
        let finalization = harness.finalization();
        assert_eq!(finalization.status, ExecutionStatus::Rejected);
        assert_eq!(finalization.expected_from, ExecutionStatus::Pending);
        assert_eq!(
            finalization.error_code.as_deref(),
            Some(code::AUTHORIZATION_DENIED)
        );
        assert!(
            finalization.handler_id.is_none(),
            "未调用 Handler 就不该有实现身份"
        );
        assert!(
            harness.trail().is_empty(),
            "被拒的执行不得进入 AUTHORIZED/RUNNING"
        );
        assert!(harness.ledger.entries.lock().unwrap().is_empty());
    }

    #[test]
    fn delegated_subject_without_delegation_is_rejected() {
        // §16 安全项：Agent 缺 Delegation 即拒。§8.2 通道已存在，但 `new()` 缺省 `None`，
        // 未由宿主可信侧贴入委托时受委托主体仍一律被拒（不静默放行）。
        let harness = Harness::active();
        let result = harness.execute_with(
            &context_as(ActorType::Agent),
            &request(json!({ "name": "m" }), Some("k")),
        );
        assert_eq!(harness.calls(), 0);
        assert_eq!(result.status, ExecutionStatus::Rejected);
        let err = result.error.clone().unwrap();
        assert_eq!(err.kind(), CapabilityErrorKind::AuthorizationDenied);
        assert!(err.message().contains("Delegation"), "{}", err.message());
    }

    #[test]
    fn agent_with_valid_delegation_reaches_the_handler() {
        // §8.2 通道正例：宿主可信侧解析并贴入一份覆盖范围/风险/期限均合法的委托后，
        // 受委托 Agent 越过 delegated_verdict，落入 R0/R1 默认放行分支并抵达 Handler。
        let harness = Harness::active();
        let agent = ActorId::new(EntityId::now_v7());
        let context = ExecutionContext::start(
            agent,
            ActorType::Agent,
            WorkspaceId::new(EntityId::now_v7()),
            CorrelationId::new(EntityId::now_v7()),
        );
        let delegation = crate::permission::Delegation {
            delegation_id: "dlg-exec-test".to_string(),
            delegator: ActorId::new(EntityId::now_v7()),
            agent,
            capability_scope: vec!["*".to_string()],
            resource_scope: vec!["*".to_string()],
            // 远未来时间戳（2100-01-01），确保未过期。
            expires_at: Timestamp::from_unix_nanos(4_102_444_800_000_000_000).unwrap(),
            risk_ceiling: RiskLevel::R1,
            approval: None,
        };
        let req = request(json!({ "name": "m" }), Some("k")).with_delegation(delegation);

        let result = harness.execute_with(&context, &req);
        assert_eq!(harness.calls(), 1, "有效委托应放行进入 Handler");
        assert_eq!(result.status, ExecutionStatus::Succeeded);
    }

    #[test]
    fn input_contract_violation_is_rejected_not_handler_failure() {
        let harness = Harness::active();
        // 缺 required 字段 name。
        let result = harness.execute(&request(json!({ "other": 1 }), Some("k")));
        assert_eq!(harness.calls(), 0, "契约未过就不该调用 Handler");
        assert_eq!(result.status, ExecutionStatus::Rejected);
        let err = result.error.clone().unwrap();
        assert_eq!(err.kind(), CapabilityErrorKind::SchemaValidationFailed);
        assert_eq!(err.code(), code::SCHEMA_VALIDATION_FAILED);
        assert_eq!(
            harness.finalization().error_code.as_deref(),
            Some(code::SCHEMA_VALIDATION_FAILED)
        );
    }

    #[test]
    fn forged_identity_fields_in_input_are_refused_before_the_contract() {
        // §6.2 末句：调用方不得通过输入伪造 actor_id / 权限 / 审批结果。
        let harness = Harness::active();
        let result = harness.execute(&request(
            json!({ "name": "m", "actor_id": "attacker" }),
            Some("k"),
        ));
        assert_eq!(harness.calls(), 0);
        assert_eq!(result.status, ExecutionStatus::Rejected);
        let err = result.error.clone().unwrap();
        assert_eq!(err.kind(), CapabilityErrorKind::InvalidInput);
        assert!(err.message().contains("§6.2"), "{}", err.message());
    }

    #[test]
    fn unregistered_contract_version_is_refused_without_an_execution_record() {
        // §4.2/§3.4：不得回落到「最新」或同名其它版本。
        let registry = Arc::new(InMemoryRegistry::new());
        registry
            .register(
                &definition(
                    CapabilityStatus::Active,
                    ExecutionMode::Synchronous,
                    RiskLevel::R1,
                    IdempotencyPolicy::RequestKey,
                ),
                &HandlerId::parse(HANDLER).unwrap(),
            )
            .unwrap();
        let journal = Arc::new(RecJournal::default());
        let handler = TestHandler::new(Behavior::Echo);
        let executor = CapabilityExecutorService::builder(
            registry,
            Arc::new(FixedResolver {
                handler: handler.clone(),
            }),
            contracts(),
            journal.clone(),
        )
        .authorizer(Arc::new(crate::permission::PolicyGate::new()))
        .evidence(Arc::new(RecLedger::default()))
        .build()
        .unwrap();
        let bogus = CapabilityExecutionRequest::new(
            "model.create",
            "2.0.0",
            json!({ "name": "m" }),
            Some("k".to_string()),
        )
        .unwrap();
        let err = executor
            .execute(&context_as(ActorType::User), &bogus)
            .expect_err("未注册的契约版本必须被拒");
        assert_eq!(err.kind(), CapabilityErrorKind::CapabilityNotFound);
        assert!(
            journal.begun.lock().unwrap().is_empty(),
            "没有定义就没有执行事实"
        );
        assert_eq!(handler.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn capabilities_that_are_not_open_for_execution_are_rejected() {
        // §4.3：DRAFT/REGISTERED 尚未开放执行、DISABLED 禁止新执行。
        for status in [
            CapabilityStatus::Draft,
            CapabilityStatus::Registered,
            CapabilityStatus::Disabled,
        ] {
            let harness = Harness::with_definition(definition(
                status,
                ExecutionMode::Synchronous,
                RiskLevel::R1,
                IdempotencyPolicy::RequestKey,
            ));
            let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));
            assert_eq!(
                harness.calls(),
                0,
                "{} 状态不应调用 Handler",
                status.as_str()
            );
            assert_eq!(
                result.status,
                ExecutionStatus::Rejected,
                "{} 应落 REJECTED",
                status.as_str()
            );
            let err = result.error.clone().unwrap();
            assert_eq!(err.code(), code::INVALID_STATE);
            assert!(err.message().contains(status.as_str()), "{}", err.message());
        }
        // 反面：DEPRECATED 仍可执行（§4.3「可供兼容性查询」），不得误列进拒绝集合。
        let deprecated = Harness::with_definition(definition(
            CapabilityStatus::Deprecated,
            ExecutionMode::Synchronous,
            RiskLevel::R1,
            IdempotencyPolicy::RequestKey,
        ));
        assert_eq!(
            deprecated
                .execute(&request(json!({ "name": "m" }), Some("k")))
                .status,
            ExecutionStatus::Succeeded
        );
    }

    #[test]
    fn asynchronous_capabilities_are_discoverable_but_not_executable_in_phase_one() {
        // ADR-016：阶段 1 无异步运行时。
        let harness = Harness::with_definition(definition(
            CapabilityStatus::Active,
            ExecutionMode::Asynchronous,
            RiskLevel::R1,
            IdempotencyPolicy::RequestKey,
        ));
        let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));
        assert_eq!(harness.calls(), 0);
        assert_eq!(result.status, ExecutionStatus::Rejected);
        assert_eq!(
            result.error.clone().unwrap().kind(),
            CapabilityErrorKind::DependencyUnavailable
        );
    }

    #[test]
    fn missing_handler_is_rejected_instead_of_reported_as_handler_failure() {
        // 「Handler 取不到」≠「Handler 跑挂了」——两者状态与分类都必须分开。
        let registry = Arc::new(InMemoryRegistry::new());
        registry
            .register(
                &definition(
                    CapabilityStatus::Active,
                    ExecutionMode::Synchronous,
                    RiskLevel::R1,
                    IdempotencyPolicy::RequestKey,
                ),
                &HandlerId::parse(HANDLER).unwrap(),
            )
            .unwrap();
        let journal = Arc::new(RecJournal::default());
        let executor = CapabilityExecutorService::builder(
            registry,
            Arc::new(MissingResolver),
            contracts(),
            journal.clone(),
        )
        .authorizer(Arc::new(crate::permission::PolicyGate::new()))
        .evidence(Arc::new(RecLedger::default()))
        .build()
        .unwrap();
        let result = executor
            .execute(
                &context_as(ActorType::User),
                &request(json!({ "name": "m" }), Some("k")),
            )
            .unwrap();
        assert_eq!(result.status, ExecutionStatus::Rejected);
        assert_eq!(
            result.error.clone().unwrap().kind(),
            CapabilityErrorKind::DependencyUnavailable
        );
        assert!(
            journal.advances.lock().unwrap().is_empty(),
            "Handler 取不到属前置未通过，不得留下 AUTHORIZED/RUNNING 痕迹"
        );
        // 拒绝同样要落终态记录（否则「不予执行」在库里无痕可查）。
        let finals = journal.finals.lock().unwrap();
        assert_eq!(finals.len(), 1);
        assert_eq!(finals[0].status, ExecutionStatus::Rejected);
        assert_eq!(finals[0].expected_from, ExecutionStatus::Pending);
        assert!(finals[0].handler_id.is_none());
    }

    #[test]
    fn handler_self_report_mismatch_is_rejected() {
        // §4.1 职责 7：定义与实现对账在执行路径上也要成立。
        let harness = Harness::with_behavior(Behavior::WrongCapability);
        let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));
        assert_eq!(result.status, ExecutionStatus::Rejected);
        let err = result.error.clone().unwrap();
        assert_eq!(err.kind(), CapabilityErrorKind::DependencyUnavailable);
        assert!(err.message().contains("与定义"), "{}", err.message());

        let harness = Harness::with_behavior(Behavior::WrongHandler);
        let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));
        assert_eq!(result.status, ExecutionStatus::Rejected);
        assert!(
            result
                .error
                .clone()
                .unwrap()
                .message()
                .contains("实际解析到"),
            "{}",
            result.error.unwrap().message()
        );
    }

    #[test]
    fn handler_failure_is_recorded_as_failed_after_running() {
        let harness = Harness::with_behavior(Behavior::Fail);
        let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));
        assert_eq!(harness.calls(), 1);
        assert_eq!(result.status, ExecutionStatus::Failed);
        assert_eq!(
            result.error.clone().unwrap().kind(),
            CapabilityErrorKind::DomainRuleViolation
        );
        assert_eq!(
            harness.trail(),
            vec![
                (ExecutionStatus::Pending, ExecutionStatus::Authorized),
                (ExecutionStatus::Authorized, ExecutionStatus::Running),
            ],
            "失败也必须留下进入 RUNNING 的痕迹"
        );
        let finalization = harness.finalization();
        assert_eq!(finalization.expected_from, ExecutionStatus::Running);
        assert_eq!(
            finalization.error_code.as_deref(),
            Some(code::BUSINESS_RULE_VIOLATION)
        );
        assert!(finalization.output_digest.is_none());
        assert!(harness.ledger.entries.lock().unwrap().is_empty());
    }

    #[test]
    fn handler_reported_timeout_becomes_timed_out() {
        // 计划 §F6：超时「上抛并留痕」——同步执行无法抢占 Handler，故只认 Handler 上报。
        let harness = Harness::with_behavior(Behavior::Timeout);
        let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));
        assert_eq!(result.status, ExecutionStatus::TimedOut);
        assert_eq!(
            result.error.clone().unwrap().kind(),
            CapabilityErrorKind::ExecutionTimeout
        );
        assert_eq!(
            harness.finalization().expected_from,
            ExecutionStatus::Running
        );
    }

    #[test]
    fn output_contract_violation_is_a_handler_failure_not_a_success() {
        let harness = Harness::with_behavior(Behavior::BadOutput);
        let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));
        assert_eq!(harness.calls(), 1);
        assert_eq!(result.status, ExecutionStatus::Failed);
        let err = result.error.clone().unwrap();
        assert_eq!(err.kind(), CapabilityErrorKind::SchemaValidationFailed);
        assert!(
            err.render_details().contains("输出不符合"),
            "{:?}",
            err.details()
        );
    }

    #[test]
    fn replay_returns_the_prior_conclusion_without_a_second_side_effect() {
        // §9.1 末句 + §16「重复幂等请求不产生重复副作用」。
        let harness = Harness::active();
        let input = json!({ "name": "m" });
        let prior_execution = modlattice_kernel::ExecutionId::new(EntityId::now_v7());
        *harness.journal.prior.lock().unwrap() = Some(PriorExecution {
            execution_id: prior_execution,
            input_digest: Some(digest_of(&input)),
            status: ExecutionStatus::Succeeded,
            output_digest: Some(digest_of(&json!({ "echo": "m" }))),
            error_code: None,
        });
        let result = harness.execute(&request(input.clone(), Some("same-key")));

        assert_eq!(harness.calls(), 0, "复用路径不得再调 Handler");
        assert!(result.reused);
        assert_eq!(result.execution_id, prior_execution);
        assert_eq!(result.status, ExecutionStatus::Succeeded);
        assert!(result.output.is_none(), "复用不重放载荷");
        assert_eq!(
            result.output_digest,
            Some(digest_of(&json!({ "echo": "m" }))),
            "复用结论必须带既有产物凭证"
        );
        assert!(
            harness.journal.begun.lock().unwrap().is_empty(),
            "复用不应新建执行记录"
        );
        assert!(harness.journal.finals.lock().unwrap().is_empty());
    }

    #[test]
    fn reuse_without_a_digest_is_refused_instead_of_claiming_success() {
        // 复用靠 execution_id + output_digest 指认产物；两者缺位就是无凭的「成功」。
        let harness = Harness::active();
        let input = json!({ "name": "m" });
        *harness.journal.prior.lock().unwrap() = Some(PriorExecution {
            execution_id: modlattice_kernel::ExecutionId::new(EntityId::now_v7()),
            input_digest: Some(digest_of(&input)),
            status: ExecutionStatus::Succeeded,
            output_digest: None,
            error_code: None,
        });
        let err = harness
            .executor
            .execute(&context_as(ActorType::User), &request(input, Some("k")))
            .expect_err("无摘要的复用结论不得过关");
        assert_eq!(err.kind(), CapabilityErrorKind::InternalError);
        assert!(err.message().contains("无从指认产物"), "{}", err.message());
        assert_eq!(harness.calls(), 0);
    }

    #[test]
    fn same_key_with_different_input_conflicts_without_a_new_record() {
        // §9.1「同一个幂等键不能在不同输入内容下静默复用」。
        let harness = Harness::active();
        *harness.journal.prior.lock().unwrap() = Some(PriorExecution {
            execution_id: modlattice_kernel::ExecutionId::new(EntityId::now_v7()),
            input_digest: Some(digest_of(&json!({ "name": "other" }))),
            status: ExecutionStatus::Succeeded,
            output_digest: None,
            error_code: None,
        });
        let err = harness
            .executor
            .execute(
                &context_as(ActorType::User),
                &request(json!({ "name": "m" }), Some("same-key")),
            )
            .expect_err("同键不同输入必须冲突");
        assert_eq!(err.kind(), CapabilityErrorKind::RevisionConflict);
        assert_eq!(harness.calls(), 0);
        assert!(harness.journal.begun.lock().unwrap().is_empty());
    }

    #[test]
    fn keyless_call_to_a_key_requiring_capability_is_refused() {
        let harness = Harness::active();
        let err = harness
            .executor
            .execute(
                &context_as(ActorType::User),
                &request(json!({ "name": "m" }), None),
            )
            .expect_err("REQUEST_KEY 能力缺键必须拒绝");
        assert_eq!(err.kind(), CapabilityErrorKind::InvalidInput);
        assert!(err.message().contains("幂等键"), "{}", err.message());
        assert_eq!(harness.calls(), 0);
    }

    #[test]
    fn cancellation_before_start_is_recorded_as_rejected_not_cancelled() {
        // ARCH-014 §8.1 没有 PENDING -> CANCELLED 这条边，故不得伪造 CANCELLED。
        assert!(
            !ExecutionStatus::Pending.can_transition_to(ExecutionStatus::Cancelled),
            "若这条边出现，说明词表被改动了"
        );
        let harness = Harness::cancelled();
        let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));
        assert_eq!(harness.calls(), 0);
        assert_eq!(result.status, ExecutionStatus::Rejected);
        let err = result.error.clone().unwrap();
        assert!(err.message().contains("撤回"), "{}", err.message());
        assert_eq!(
            harness.finalization().error_code.as_deref(),
            Some(code::INVALID_STATE)
        );
    }

    #[test]
    fn assembly_refuses_to_run_without_authorizer_or_evidence() {
        // 默认放行 = 静默失守；证据缺失 = 无凭据的「成功」。
        let registry: Arc<dyn CapabilityRegistry> = Arc::new(InMemoryRegistry::new());
        let journal: Arc<dyn ExecutionJournal> = Arc::new(RecJournal::default());
        let handlers: Arc<dyn HandlerResolver> = Arc::new(FixedResolver {
            handler: TestHandler::new(Behavior::Echo),
        });
        let contracts: Arc<dyn ContractValidator> = contracts();
        let without_authorizer = CapabilityExecutorService::builder(
            registry.clone(),
            handlers.clone(),
            contracts.clone(),
            journal.clone(),
        )
        .evidence(Arc::new(RecLedger::default()))
        .build();
        assert_eq!(
            without_authorizer.err().unwrap().kind(),
            CapabilityErrorKind::DependencyUnavailable
        );
        let without_evidence =
            CapabilityExecutorService::builder(registry, handlers, contracts, journal)
                .authorizer(Arc::new(crate::permission::DenyAll))
                .build();
        assert_eq!(
            without_evidence.err().unwrap().kind(),
            CapabilityErrorKind::DependencyUnavailable
        );
    }

    #[test]
    fn deny_all_assembly_rejects_every_call_without_touching_the_handler() {
        let harness = Harness::build(
            definition(
                CapabilityStatus::Active,
                ExecutionMode::Synchronous,
                // R1 + MODEL_MUTATION：风险与副作用必须自洽（definition.rs 校验）。
                // 本例要断的是 DenyAll 一律拒，与风险等级无关。
                RiskLevel::R1,
                IdempotencyPolicy::RequestKey,
            ),
            TestHandler::new(Behavior::Echo),
            Arc::new(crate::permission::DenyAll),
            None,
            true,
        );
        let result = harness.execute(&request(json!({ "name": "m" }), Some("k")));
        assert_eq!(result.status, ExecutionStatus::Rejected);
        assert_eq!(harness.calls(), 0);
    }

    #[test]
    fn rejection_bookkeeping_failure_is_surfaced_not_swallowed() {
        // REJECTED 写不进去就没有拒绝记录，必须报基础设施错误。
        let harness = Harness::with_definition(definition(
            CapabilityStatus::Disabled,
            ExecutionMode::Synchronous,
            RiskLevel::R1,
            IdempotencyPolicy::RequestKey,
        ));
        harness.journal.break_finalize.store(true, Ordering::SeqCst);
        let err = harness
            .executor
            .execute(
                &context_as(ActorType::User),
                &request(json!({ "name": "m" }), Some("k")),
            )
            .expect_err("终态写不进去必须报错");
        assert!(
            err.render_details().contains("stage=rejection_bookkeeping"),
            "{:?}",
            err.details()
        );
        assert!(harness.journal.finals.lock().unwrap().is_empty());
    }

    #[test]
    fn execution_record_carries_every_field_of_section_11_1() {
        // §11.1 十六项：受理侧 13 项 + 收尾 3 项，逐项对位。
        let harness = Harness::active();
        let context = context_as(ActorType::User);
        let input = json!({ "name": "m" });
        let result = harness.execute_with(&context, &request(input.clone(), Some("k1")));
        let begun = harness.journal.begun.lock().unwrap()[0].clone();
        let finalization = harness.finalization();

        assert_eq!(begun.execution_id, context.execution_id());
        assert_eq!(begun.capability_id.as_str(), "model.create");
        assert_eq!(begun.capability_version, CapabilityVersion::new(1, 0, 0));
        assert_eq!(begun.actor_id, context.actor_id());
        assert_eq!(begun.actor_type, context.actor_type());
        assert_eq!(begun.workspace_id, context.workspace_id());
        assert_eq!(begun.project_id, None);
        assert_eq!(begun.correlation_id, context.correlation_id());
        assert_eq!(begun.started_at, context.timestamp());
        assert_eq!(begun.status, ExecutionStatus::Pending);
        assert_eq!(begun.idempotency_key.as_deref(), Some("k1"));
        assert_eq!(begun.input_digest, Some(digest_of(&input)));
        assert!(!begun.trace_context.is_empty());
        assert!(finalization.completed_at.is_some());
        assert_eq!(finalization.status, result.status);
        // 敏感输入不落日志：受理记录只留摘要与身份，不留输入字段原文。
        assert!(
            !begun.trace_context.contains("name"),
            "{}",
            begun.trace_context
        );
    }
}
