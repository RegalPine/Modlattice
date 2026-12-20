//! 执行侧记账与执行器装配（MLT-IMPL-07 §12 `execution_coordinator`）。
//!
//! ## 三个桥接件
//!
//! - [`SqliteExecutionJournal`]：`ExecutionJournal` ↔ `ExecutionRepository`。
//! - [`SqliteEvidenceLedger`]：`EvidenceLedger` ↔ `EvidenceRepository`。
//! - [`ExecutionCoordinator`]：把上述端口与注册表、Handler 解析器收成一个可调用对象，
//!   供 `modlattice-application` 的执行服务注入（应用层不得依赖本 crate，
//!   因此它拿到的是端口，不是本类型）。
//!
//! ## 记账幂等与「不覆盖已写事实」
//!
//! [`ExecutionJournal::begin`] 要求「同一 `execution_id` 重复写入幂等」（掉电重放不产生
//! 两条）。本实现的做法是：插入失败且原因是身份已存在时，读回既有记录并逐字段对账——
//! **一致才算重放成功，不一致即冲突**。绝不「忽略错误继续」，那会把一次真实的
//! 身份复用伪装成正常执行（IMPL-06 §9 两阶段写入同律）。
//!
//! 读不回自己的 `execution_id` 说明冲突落在**共享身份**上（幂等键被并发方先占），
//! 那是并发保护生效的正常结论，必须按冲突上浮，不得伪装成「记账链路断裂」。
//!
//! ## §11.1 十六字段之外的 `handler_id`
//!
//! [`ExecutionFinalization::handler_id`] 携带实际执行的实现标识，但 §11.1 的执行记录
//! 字段表**不含**该列，IMPL-06 §5 的 `executions` 表因此也没有。本桥接不擅自加列，
//! 而是把它当作**形态凭据**校验后丢弃：实现身份的权威落点是
//! `capability_registrations.handler_id`，按 `(capability_id, capability_version)` 可查回。
//! 一个格式非法的 handler_id 会在这里被拒，而不是静默消失在库里。

use std::sync::Arc;

use crate::capability::handler_resolver::StaticHandlerResolver;
use modlattice_capability::{
    CapabilityDefinition, CapabilityError, CapabilityErrorKind, CapabilityExecutionRequest,
    CapabilityExecutionResult, CapabilityExecutor, CapabilityExecutorService, CapabilityHandler,
    CapabilityId, CapabilityRegistry, CapabilityResult, ContractValidator, EvidenceEntry,
    EvidenceLedger, ExecutionDraft, ExecutionFinalization, ExecutionJournal, ExecutionStatus,
    HandlerId, PermissionCheckPort, PriorExecution, Registration, StructuralValidator,
};
use modlattice_kernel::{ExecutionContext, ExecutionId};
use modlattice_repository::{
    EvidenceRecord, EvidenceRepository, ExecutionRecord, ExecutionRepository, RepositoryError,
};

/// 仓储错误上浮（与 `handler_resolver` 同一单点口径）。
fn lift(error: &RepositoryError) -> CapabilityError {
    CapabilityError::from_domain_error(&error.to_domain_error())
}

/// 执行记录端口 ↔ SQLite `executions` 表。
pub struct SqliteExecutionJournal {
    executions: Arc<dyn ExecutionRepository>,
}

impl SqliteExecutionJournal {
    /// 以执行仓储构造。
    pub fn new(executions: Arc<dyn ExecutionRepository>) -> Self {
        Self { executions }
    }

    /// 「重复写入是否等价于既有事实」的判据：受理身份逐项一致。
    ///
    /// 只比身份与起点字段，不比 `completed_at`/状态——重放发生在起点，
    /// 若既有记录已被推进，说明并发方已在处理，那是冲突而非重放。
    fn is_replay(existing: &ExecutionRecord, draft: &ExecutionDraft) -> bool {
        existing.capability_id == draft.capability_id.as_str()
            && existing.capability_version == draft.capability_version.to_text()
            && existing.actor_id == draft.actor_id
            && existing.correlation_id == draft.correlation_id
            && existing.status == draft.status
            && existing.input_digest == draft.input_digest
            && existing.idempotency_key.as_deref() == draft.idempotency_key.as_deref()
    }

    /// 读回一条记录，缺失即依赖不可用（记账链路断裂不能当成「没有前次执行」）。
    fn require(&self, execution_id: ExecutionId) -> CapabilityResult<ExecutionRecord> {
        self.executions
            .get(execution_id)
            .map_err(|error| lift(&error))?
            .ok_or_else(|| {
                CapabilityError::new(
                    CapabilityErrorKind::DependencyUnavailable,
                    format!("执行记录 {execution_id} 不在库里，无法推进状态（§11.1）"),
                )
                .with_execution(execution_id)
            })
    }

    /// 前置态守卫：库里状态不是期望值即冲突，绝不覆盖别人的推进结果。
    fn ensure_expected(
        current: ExecutionStatus,
        expected: ExecutionStatus,
        execution_id: ExecutionId,
    ) -> CapabilityResult<()> {
        if current == expected {
            return Ok(());
        }
        Err(CapabilityError::conflict(
            false,
            format!(
                "执行 {execution_id} 当前状态是 {}，不是期望的 {}，未写入",
                current.as_str(),
                expected.as_str()
            ),
        )
        .with_execution(execution_id)
        .with_detail("$.execution.status"))
    }
}

impl ExecutionJournal for SqliteExecutionJournal {
    fn begin(&self, draft: &ExecutionDraft) -> CapabilityResult<()> {
        let record = ExecutionRecord {
            execution_id: draft.execution_id,
            capability_id: draft.capability_id.as_str().to_string(),
            capability_version: draft.capability_version.to_text(),
            actor_id: draft.actor_id,
            actor_type: draft.actor_type,
            workspace_id: draft.workspace_id,
            project_id: draft.project_id,
            correlation_id: draft.correlation_id,
            started_at: draft.started_at,
            completed_at: None,
            status: draft.status,
            // 起点没有结论：错误码与输出摘要必须由后续迁移写入，不得预填。
            error_code: None,
            input_digest: draft.input_digest,
            output_digest: None,
            idempotency_key: draft.idempotency_key.clone(),
            trace_context: (!draft.trace_context.is_empty()).then(|| draft.trace_context.clone()),
            // 阶段 6 新增字段：coordinator 层无执行类型上下文，默认 Generation。
            // 后续由应用层在创建 draft 前通过 ExecutionContext 传入具体类型（S8 集成时完善）。
            execution_type: modlattice_repository::ExecutionType::Generation,
            parent_execution_id: None,
        };
        match self.executions.insert(&record) {
            Ok(()) => Ok(()),
            Err(already @ RepositoryError::AlreadyExists { .. }) => {
                // 两种「已存在」必须分开：同一 `execution_id` 的重放（幂等续写），与
                // 幂等键被**另一条**执行抢先占用（并发撞车）。后者的诊断不能是
                // 「记录读不回来」——那会把一次正常的并发保护误报成记账链路断裂。
                let existing = match self.executions.get(draft.execution_id) {
                    Ok(Some(record)) => record,
                    Ok(None) => {
                        // 冲突落在**共享身份**（全局幂等键）上：并发方已抢先受理同一次请求。
                        // 这里刻意抬成与【幂等预检在途判定】同分类、同稳定码的冲突，
                        // 而不是把仓储层的 `BUSINESS_RULE_VIOLATION` 原样递上去——
                        // 同一个并发结论不得因为碰到的层不同而变成两种分类。
                        return Err(CapabilityError::conflict(
                            false,
                            format!("受理被并发方抢先：{already}（同键不得静默复用，§9.1）"),
                        )
                        .with_execution(draft.execution_id)
                        .with_detail("$.idempotency_key"));
                    }
                    Err(error) => return Err(lift(&error).with_execution(draft.execution_id)),
                };
                if Self::is_replay(&existing, draft) {
                    return Ok(());
                }
                Err(CapabilityError::conflict(
                    false,
                    format!(
                        "执行 {} 已存在且身份字段不符（{}@{}），拒绝改写受理记录",
                        draft.execution_id, existing.capability_id, existing.capability_version
                    ),
                )
                .with_execution(draft.execution_id))
            }
            Err(error) => Err(lift(&error)),
        }
    }

    fn advance(
        &self,
        execution_id: &ExecutionId,
        from: ExecutionStatus,
        to: ExecutionStatus,
    ) -> CapabilityResult<()> {
        let current = self.require(*execution_id)?;
        Self::ensure_expected(current.status, from, *execution_id)?;
        // 中间态既不结束也不产出，因此 completed_at / error_code 一律为空；
        // 非法迁移（含跨终态）由适配器内的 `ensure_transition` 拒绝。
        self.executions
            .update_status(*execution_id, to, None, None)
            .map_err(|error| lift(&error).with_execution(*execution_id))
    }

    fn finalize(&self, update: &ExecutionFinalization) -> CapabilityResult<()> {
        let execution_id = update.execution_id;
        if let Some(text) = update.handler_id.as_deref() {
            // 见模块头：§11.1 不含 handler_id 列，这里只做形态凭据校验。
            HandlerId::parse(text).map_err(|error| {
                CapabilityError::from_domain_error(&error)
                    .with_execution(execution_id)
                    .with_detail("$.execution.handler_id")
            })?;
        }
        let current = self.require(execution_id)?;
        Self::ensure_expected(current.status, update.expected_from, execution_id)?;
        self.executions
            .update_status(
                execution_id,
                update.status,
                update.error_code.as_deref(),
                update.completed_at,
            )
            .map_err(|error| lift(&error).with_execution(execution_id))?;
        // 输出摘要单独一次写入：终态与摘要分属两件事，写摘要不改状态，
        // 因此不会撞上终态锁定（`attach_output` 的契约）。
        if let Some(digest) = update.output_digest {
            self.executions
                .attach_output(execution_id, digest)
                .map_err(|error| lift(&error).with_execution(execution_id))?;
        }
        Ok(())
    }

    fn find_prior(
        &self,
        capability_id: &CapabilityId,
        idempotency_key: &str,
    ) -> CapabilityResult<Option<PriorExecution>> {
        let found = self
            .executions
            .find_by_idempotency_key(idempotency_key)
            .map_err(|error| lift(&error))?;
        let Some(record) = found else {
            return Ok(None);
        };
        // 幂等键在库层全局唯一：同键跨能力即身份撞车，必须报冲突而不是
        // 假装「没有前次执行」后另起一条（§9.1「同键不同输入不得静默复用」）。
        if record.capability_id != capability_id.as_str() {
            return Err(CapabilityError::conflict(
                false,
                format!(
                    "幂等键已被能力 `{}` 的执行 {} 占用，不属于 `{}`",
                    record.capability_id,
                    record.execution_id,
                    capability_id.as_str()
                ),
            )
            .with_detail("$.idempotency_key"));
        }
        Ok(Some(PriorExecution {
            execution_id: record.execution_id,
            input_digest: record.input_digest,
            status: record.status,
            output_digest: record.output_digest,
            error_code: record.error_code.clone(),
        }))
    }
}

/// 证据端口 ↔ SQLite `execution_evidence` 表。
pub struct SqliteEvidenceLedger {
    evidence: Arc<dyn EvidenceRepository>,
}

impl SqliteEvidenceLedger {
    /// 以证据仓储构造。
    pub fn new(evidence: Arc<dyn EvidenceRepository>) -> Self {
        Self { evidence }
    }

    fn to_record(entry: &EvidenceEntry) -> EvidenceRecord {
        EvidenceRecord {
            evidence_id: entry.evidence_id.clone(),
            evidence_type: entry.evidence_type.clone(),
            execution_id: entry.execution_id,
            subject_id: entry.subject_id.clone(),
            subject_revision_id: entry.subject_revision_id,
            artifact_reference: entry.artifact_reference.clone(),
            content_digest: entry.content_digest,
            created_at: entry.created_at,
            created_by: entry.created_by,
        }
    }
}

impl EvidenceLedger for SqliteEvidenceLedger {
    fn record(&self, entry: &EvidenceEntry) -> CapabilityResult<()> {
        let record = Self::to_record(entry);
        match self.evidence.register(&record) {
            Ok(()) => Ok(()),
            Err(RepositoryError::AlreadyExists { .. }) => {
                // 同 evidence_id 且内容一致 → 幂等成功（一次执行的证据重复登记常见于重放）；
                // 内容不一致说明证据身份被复用，属完整性问题。
                let identity = entry.evidence_id.clone();
                let existing = self
                    .evidence
                    .get(&entry.evidence_id)
                    .map_err(|error| lift(&error))?
                    .ok_or_else(|| {
                        CapabilityError::new(
                            CapabilityErrorKind::DependencyUnavailable,
                            format!("证据 {identity} 报已存在却读不回（§11.2）"),
                        )
                    })?;
                if existing == record {
                    return Ok(());
                }
                Err(CapabilityError::conflict(
                    false,
                    format!("证据 {identity} 已登记且内容不同，拒绝覆盖证明材料"),
                )
                .with_execution(entry.execution_id))
            }
            Err(error) => Err(lift(&error)),
        }
    }
}

/// 装配后的执行入口：注册表 + Handler 解析 + 执行器三件套的稳定组合。
pub struct ExecutionCoordinator {
    registry: Arc<dyn CapabilityRegistry>,
    handlers: Arc<StaticHandlerResolver>,
    executor: Arc<dyn CapabilityExecutor>,
}

impl ExecutionCoordinator {
    /// 起装配：必需端口（Handler 解析器由调用方提供，以便共享同一绑定表）。
    pub fn builder(
        registry: Arc<dyn CapabilityRegistry>,
        handlers: Arc<StaticHandlerResolver>,
        journal: Arc<dyn ExecutionJournal>,
        evidence: Arc<dyn EvidenceLedger>,
        authorizer: Arc<dyn PermissionCheckPort>,
    ) -> ExecutionCoordinatorBuilder {
        ExecutionCoordinatorBuilder::new(registry, handlers, journal, evidence, authorizer)
    }

    /// 注册表端口（发现服务共用同一实例，§16「注册、发现、执行均经过正式服务」）。
    pub fn registry(&self) -> &Arc<dyn CapabilityRegistry> {
        &self.registry
    }

    /// Handler 解析器（启动自检与 `check_linkage` 需要它）。
    pub fn handlers(&self) -> &Arc<StaticHandlerResolver> {
        &self.handlers
    }

    /// 执行端口。
    pub fn executor(&self) -> &Arc<dyn CapabilityExecutor> {
        &self.executor
    }

    /// 一次调用（原样转给执行器，本层不加判定）。
    pub fn execute(
        &self,
        context: &ExecutionContext,
        request: &CapabilityExecutionRequest,
    ) -> CapabilityResult<CapabilityExecutionResult> {
        self.executor.execute(context, request)
    }

    /// 登记契约并绑定实现（IMPL-07 §5.1「正式能力必须绑定明确的 Handler」）。
    ///
    /// 序定得故意是「先绑定后登记」：登记失败只会留下一个无人引用的绑定
    /// ——执行入口总是先查注册表（§6.1），该绑定不可能被执行；
    /// 而反向序会留下「已登记却无实现」的契约，那才是调用方能命中的断裂状态。
    pub fn publish(
        &self,
        definition: &CapabilityDefinition,
        handler: Arc<dyn CapabilityHandler>,
    ) -> CapabilityResult<Registration> {
        let handler_id = HandlerId::parse(handler.handler_id()).map_err(|error| {
            CapabilityError::from_domain_error(&error).with_detail("/handler/handler_id")
        })?;
        // §4.1 职责 7 的启动期版本：自报身份与定义不符即装配失败。
        if handler.capability_id() != definition.capability_id().as_str() {
            return Err(CapabilityError::new(
                CapabilityErrorKind::InvalidInput,
                format!(
                    "Handler 自称实现 `{}`，与要登记的契约 `{}` 不一致",
                    handler.capability_id(),
                    definition.capability_id().as_str()
                ),
            )
            .with_detail("/handler/capability_id"));
        }
        self.handlers
            .register(definition.capability_id(), definition.version(), handler)?;
        self.registry.register(definition, &handler_id)
    }
}

/// 执行器装配（可选注入契约校验器，缺省为结构级校验）。
pub struct ExecutionCoordinatorBuilder {
    registry: Arc<dyn CapabilityRegistry>,
    handlers: Arc<StaticHandlerResolver>,
    journal: Arc<dyn ExecutionJournal>,
    evidence: Arc<dyn EvidenceLedger>,
    authorizer: Arc<dyn PermissionCheckPort>,
    contracts: Arc<dyn ContractValidator>,
}

impl ExecutionCoordinatorBuilder {
    fn new(
        registry: Arc<dyn CapabilityRegistry>,
        handlers: Arc<StaticHandlerResolver>,
        journal: Arc<dyn ExecutionJournal>,
        evidence: Arc<dyn EvidenceLedger>,
        authorizer: Arc<dyn PermissionCheckPort>,
    ) -> Self {
        Self {
            registry,
            handlers,
            journal,
            evidence,
            authorizer,
            contracts: Arc::new(StructuralValidator::new()),
        }
    }

    /// 替换契约校验器（Schema 引擎接入点，ADR-018）。
    pub fn contracts(mut self, validator: Arc<dyn ContractValidator>) -> Self {
        self.contracts = validator;
        self
    }

    /// 收敛为协调器：授权与证据缺省由 [`CapabilityExecutorService::builder`] 守住
    /// （§8.1 默认拒给、§11.2 无证据不得申报完成），本层不再叠一套缺省。
    pub fn build(self) -> CapabilityResult<ExecutionCoordinator> {
        let executor = CapabilityExecutorService::builder(
            self.registry.clone(),
            self.handlers.clone(),
            self.contracts,
            self.journal,
        )
        .authorizer(self.authorizer)
        .evidence(self.evidence)
        .build()?;
        Ok(ExecutionCoordinator {
            registry: self.registry,
            handlers: self.handlers,
            executor: Arc::new(executor),
        })
    }
}
