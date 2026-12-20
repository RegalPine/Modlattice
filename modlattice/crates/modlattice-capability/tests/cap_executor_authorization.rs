//! MLT-IMPL-07 §16「安全测试」五项的端到端用例（端口层，无 Mock 替身参与判定）。
//!
//! ## 与内联测试的分工
//!
//! `executor.rs` 的内联测试证明的是「流水线在授权拒绝时不进 Handler」这一**顺序**
//! 事实；`permission.rs` 的内联测试证明的是 `PolicyGate` 的**判定表**。本文件证明的
//! 是两者合起来后的**安全后果**：拒绝不仅在控制流上绕过了 Handler，而且在落库面、
//! 错误面、证据面上都不留下可被滥用的痕迹——特别是「敏感输入不会无控制地进入日志」
//! 这一项，只有把输入送进真实流水线、再把 journal/ledger 捕获到的每条记录翻出来查，
//! 才算验到（`permission.rs` 模块头预告的本文件即为此）。
//!
//! 判定一律走生产策略 [`PolicyGate`]，不使用 `DenyAll` 之类的占位实现，
//! 否则测的是占位件而不是策略。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU32, Ordering},
};

use modlattice_capability::{
    ApprovalRecord, AuthorizationDecision, AuthorizationRequest, CapabilityCategory,
    CapabilityDefinition, CapabilityError, CapabilityErrorKind, CapabilityExecutionRequest,
    CapabilityExecutorService, CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput,
    CapabilityProvenance, CapabilityRegistry, CapabilityStatus, CapabilityVersion,
    ContractValidator, Delegation, EvidenceEntry, EvidenceLedger, ExecutionDraft,
    ExecutionFinalization, ExecutionJournal, ExecutionMode, ExecutionStatus, HandlerId,
    HandlerResolver, IdempotencyPolicy, InMemoryRegistry, PermissionCheckPort, PolicyGate,
    PriorExecution, RESERVED_INPUT_KEYS, RiskLevel, SideEffect, StructuralValidator, TimeoutPolicy,
};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, Timestamp, WorkspaceId, error::code,
};
use serde_json::json;

const CAPABILITY: &str = "model.create";
const HANDLER: &str = "svc.model.create.v1";
const SECRET: &str = "Bearer sk-live-token-do-not-log";

// ────────────────────────────── 测试替身 ──────────────────────────────

/// 只负责「有没有被调到」与「返回什么」，不参与任何安全判定。
struct SpyHandler {
    calls: Arc<AtomicU32>,
}

impl CapabilityHandler for SpyHandler {
    fn capability_id(&self) -> &str {
        CAPABILITY
    }

    fn handler_id(&self) -> &str {
        HANDLER
    }

    fn execute(
        &self,
        _context: &modlattice_kernel::ExecutionContext,
        input: CapabilityInput,
    ) -> Result<CapabilityOutput, CapabilityError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        CapabilityOutput::object(json!({ "echo": input.as_value()["name"].clone() }))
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

/// 记录型执行记录端口：本文件的安全断言全部依赖「到底落库了什么」。
#[derive(Default)]
struct RecordingJournal {
    begun: Mutex<Vec<ExecutionDraft>>,
    finals: Mutex<Vec<ExecutionFinalization>>,
    entries: Mutex<Vec<EvidenceEntry>>,
}

impl ExecutionJournal for RecordingJournal {
    fn begin(&self, draft: &ExecutionDraft) -> Result<(), CapabilityError> {
        self.begun.lock().unwrap().push(draft.clone());
        Ok(())
    }

    fn advance(
        &self,
        _execution_id: &modlattice_kernel::ExecutionId,
        _from: ExecutionStatus,
        _to: ExecutionStatus,
    ) -> Result<(), CapabilityError> {
        Ok(())
    }

    fn finalize(&self, update: &ExecutionFinalization) -> Result<(), CapabilityError> {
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
        Ok(None)
    }
}

#[derive(Default)]
struct RecordingLedger {
    entries: Mutex<Vec<EvidenceEntry>>,
}

impl EvidenceLedger for RecordingLedger {
    fn record(&self, entry: &EvidenceEntry) -> Result<(), CapabilityError> {
        self.entries.lock().unwrap().push(entry.clone());
        Ok(())
    }
}

// ────────────────────────────── 装配 ──────────────────────────────

fn definition(risk: RiskLevel, side_effect: SideEffect) -> CapabilityDefinition {
    definition_result(risk, side_effect).expect("测试用定义必须合法")
}

/// 同一个构造链暴露出未 unwrap 的形式，供「这种组合根本造不出来」的断言使用
/// （避开测试里用 `catch_unwind` 把预期拒绝做成 panic 噪声）。
fn definition_result(
    risk: RiskLevel,
    side_effect: SideEffect,
) -> Result<CapabilityDefinition, modlattice_kernel::DomainError> {
    CapabilityDefinition::builder(
        CapabilityId::parse(CAPABILITY).unwrap(),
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
    .execution_mode(ExecutionMode::Synchronous)
    .idempotency(IdempotencyPolicy::RequestKey)
    .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
    .status(CapabilityStatus::Active)
    .side_effect(side_effect)
    .provenance(CapabilityProvenance::ImplementationOnly)
    .build()
}

struct Harness {
    journal: Arc<RecordingJournal>,
    ledger: Arc<RecordingLedger>,
    calls: Arc<AtomicU32>,
    executor: CapabilityExecutorService,
}

impl Harness {
    fn new(risk: RiskLevel, authorizer: Arc<dyn PermissionCheckPort>) -> Self {
        Self::with_definition(definition(risk, SideEffect::ModelMutation), authorizer)
    }

    fn with_definition(
        definition: CapabilityDefinition,
        authorizer: Arc<dyn PermissionCheckPort>,
    ) -> Self {
        let registry = Arc::new(InMemoryRegistry::new());
        let handler_id = HandlerId::parse(HANDLER).unwrap();
        registry
            .register(&definition, &handler_id)
            .expect("测试用定义必须合法");
        let calls = Arc::new(AtomicU32::new(0));
        let handler = Arc::new(SpyHandler {
            calls: Arc::clone(&calls),
        });
        let journal = Arc::new(RecordingJournal::default());
        let ledger = Arc::new(RecordingLedger::default());
        let executor = CapabilityExecutorService::builder(
            registry as Arc<dyn modlattice_capability::CapabilityRegistry>,
            Arc::new(FixedResolver {
                handler: handler as Arc<dyn CapabilityHandler>,
            }),
            Arc::new(StructuralValidator::new()) as Arc<dyn ContractValidator>,
            Arc::clone(&journal) as Arc<dyn ExecutionJournal>,
        )
        .authorizer(authorizer)
        .evidence(Arc::clone(&ledger) as Arc<dyn EvidenceLedger>)
        .build()
        .expect("授权与证据端口齐备");
        Self {
            journal,
            ledger,
            calls,
            executor,
        }
    }

    fn execute(
        &self,
        context: &modlattice_kernel::ExecutionContext,
        input: serde_json::Value,
    ) -> Result<modlattice_capability::CapabilityExecutionResult, CapabilityError> {
        let request =
            CapabilityExecutionRequest::new(CAPABILITY, "1.0.0", input, Some("key-1".to_string()))
                .expect("请求形态合法");
        self.executor.execute(context, &request)
    }
}

/// 身份只从这里进入系统：`ExecutionContext` 由调用方（受信任的边界层）构造。
fn context(
    actor: ActorId,
    kind: ActorType,
    workspace: WorkspaceId,
) -> modlattice_kernel::ExecutionContext {
    modlattice_kernel::ExecutionContext::start(
        actor,
        kind,
        workspace,
        CorrelationId::new(EntityId::now_v7()),
    )
}

fn grant(
    subject: ActorId,
    permission: &str,
    workspace: &WorkspaceId,
    expires_at: Option<Timestamp>,
    approval: Option<ApprovalRecord>,
) -> modlattice_capability::GrantRecord {
    modlattice_capability::GrantRecord {
        grant_id: format!("grant-{permission}"),
        subject,
        permission: permission.to_string(),
        resource_scope: vec![format!("workspace:{workspace}")],
        issued_by: ActorId::new(EntityId::now_v7()),
        issued_at: Timestamp::now_utc(),
        expires_at,
        approval,
    }
}

/// 构造一条**绑定到 executor 将重建的请求**的有效批准（B03 §4）。
///
/// 批准必须逐项对上 executor 从定义/上下文/输入算出的字段：主体、`model:create`
/// 权限、工作区、无项目、以及 `CapabilityInput::digest()` 的输入摘要——否则 executor
/// 侧 `authorizes` 会判为跨输入/跨操作复用而拒。
fn bound_approval(
    actor: ActorId,
    workspace: &WorkspaceId,
    input: &serde_json::Value,
) -> ApprovalRecord {
    let capability = CapabilityId::parse(CAPABILITY).unwrap();
    let mirror = AuthorizationRequest {
        capability_id: &capability,
        capability_version: "1.0.0",
        permission: "model:create",
        risk_level: RiskLevel::R3,
        side_effect: SideEffect::ModelMutation,
        actor_id: actor,
        actor_type: ActorType::User,
        workspace_id: *workspace,
        project_id: None,
        delegation: None,
        now: Timestamp::now_utc(),
        correlation_id: None,
        execution_id: None,
        input_digest: Some(
            CapabilityInput::new(input.clone())
                .digest()
                .expect("输入可求摘要"),
        ),
    };
    ApprovalRecord::bound(
        &mirror,
        ActorId::new(EntityId::now_v7()),
        "CHG-0001",
        Timestamp::now_utc(),
        None,
    )
}

fn in_a_day() -> Timestamp {
    shift(DAY_NANOS)
}

fn a_day_ago() -> Timestamp {
    shift(-DAY_NANOS)
}

///  capability crate 不依赖 `time`（IMPL-02 §5.2 依赖矩阵），因此测试里的时间位移
/// 走 `Timestamp` 自身的纳秒接口，不引入第二个时钟库。
const DAY_NANOS: i128 = 24 * 3600 * 1_000_000_000;

fn shift(nanos: i128) -> Timestamp {
    Timestamp::from_unix_nanos(Timestamp::now_utc().unix_nanos() + nanos)
        .expect("仍在有效时刻范围内")
}

// ────────────────────────────── §16 安全项 ──────────────────────────────

/// §16-1 Agent 无 Delegation 时拒绝执行。
///
/// 阶段 1 的诚实形状：执行器**没有委托传递通道**（`authorize()` 恒传 `delegation:
/// None`），因此受委托主体一律被拒——这条断言同时锁住「将来加委托字段时，本测试会
/// 因为形状变化而需要显式修订」，不会静默放行。
#[test]
fn agent_without_delegation_is_rejected_and_never_reaches_the_handler() {
    let workspace = WorkspaceId::new(EntityId::now_v7());
    // 即便给 Agent 备了一条完全有效的授权记录，缺委托仍然必须被拒（§8.2 首句）。
    let agent = ActorId::new(EntityId::now_v7());
    let gate = PolicyGate::with_grants([grant(
        agent,
        "model:create",
        &workspace,
        Some(in_a_day()),
        None,
    )]);
    let harness = Harness::new(RiskLevel::R1, Arc::new(gate));

    let result = harness
        .execute(
            &context(agent, ActorType::Agent, workspace),
            json!({ "name": "draft" }),
        )
        .expect("拒绝是执行结论，不是端口故障");

    assert_eq!(result.status, ExecutionStatus::Rejected);
    assert_eq!(
        harness.calls.load(Ordering::SeqCst),
        0,
        "Handler 不得被调用"
    );
    let error = result.error.expect("拒绝必须携带原因");
    assert_eq!(error.kind(), CapabilityErrorKind::AuthorizationDenied);
    assert_eq!(error.code(), code::AUTHORIZATION_DENIED);
    assert!(error.message().contains("Delegation"), "{error}");
    // 拒绝必须留下终态记录，且不带输出摘要（什么都没发生）。
    let finals = harness.journal.finals.lock().unwrap();
    assert_eq!(finals.len(), 1);
    assert_eq!(finals[0].status, ExecutionStatus::Rejected);
    assert_eq!(finals[0].output_digest, None);
    assert!(finals[0].handler_id.is_none());
    assert!(harness.ledger.entries.lock().unwrap().is_empty());
}

/// 对照组：同一能力、同一授权表，人类主体可直接过（说明上一条的拒绝源于主体类型，
/// 而不是策略把一切都拒了）。
#[test]
fn user_without_delegation_is_not_subject_to_the_delegation_rule() {
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let harness = Harness::new(RiskLevel::R1, Arc::new(PolicyGate::new()));
    let result = harness
        .execute(
            &context(ActorId::new(EntityId::now_v7()), ActorType::User, workspace),
            json!({ "name": "draft" }),
        )
        .expect("执行有结论");
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "{:?}",
        result.error
    );
    assert_eq!(harness.calls.load(Ordering::SeqCst), 1);
}

/// §16-2 Delegation 超出范围时拒绝执行。
///
/// 判定在端口层验（委托对象的四种越界各自必须被拒），执行器层的现状（无委托通道）
/// 由上一条测试锁住；两者合起来才是 §16 这一项在阶段 1 的完整真值。
#[test]
fn delegation_out_of_capability_scope_is_refused() {
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let agent = ActorId::new(EntityId::now_v7());
    let capability_id = CapabilityId::parse(CAPABILITY).unwrap();
    let version = "1.0.0".to_string();

    let request = AuthorizationRequest {
        capability_id: &capability_id,
        capability_version: &version,
        permission: "model:create",
        risk_level: RiskLevel::R1,
        side_effect: SideEffect::ModelMutation,
        actor_id: agent,
        actor_type: ActorType::Agent,
        workspace_id: workspace,
        project_id: None,
        delegation: Some(&Delegation {
            delegation_id: "del-1".to_string(),
            delegator: ActorId::new(EntityId::now_v7()),
            agent,
            // 只委托 model.read——越界。
            capability_scope: vec!["model.read".to_string()],
            resource_scope: vec!["*".to_string()],
            expires_at: in_a_day(),
            risk_ceiling: RiskLevel::R3,
            approval: None,
        }),
        now: Timestamp::now_utc(),
        correlation_id: None,
        execution_id: None,
        input_digest: None,
    };
    let decision = PolicyGate::new().check(&request);
    assert!(
        matches!(decision, AuthorizationDecision::Denied { .. }),
        "越出能力范围的委托不得放行：{decision:?}"
    );
}

/// §16-2（续）风险上限、资源范围、期限三种越界。
#[test]
fn delegation_beyond_risk_ceiling_resource_or_deadline_is_refused() {
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let other_workspace = WorkspaceId::new(EntityId::now_v7());
    let agent = ActorId::new(EntityId::now_v7());
    let capability_id = CapabilityId::parse(CAPABILITY).unwrap();
    let version = "1.0.0".to_string();

    let check = |delegation: Delegation, risk: RiskLevel, scoped: WorkspaceId| {
        PolicyGate::new().check(&AuthorizationRequest {
            capability_id: &capability_id,
            capability_version: &version,
            permission: "model:create",
            risk_level: risk,
            side_effect: SideEffect::ModelMutation,
            actor_id: agent,
            actor_type: ActorType::Agent,
            workspace_id: scoped,
            project_id: None,
            delegation: Some(&delegation),
            now: Timestamp::now_utc(),
            correlation_id: None,
            execution_id: None,
            input_digest: None,
        })
    };
    let base = Delegation {
        delegation_id: "del-2".to_string(),
        delegator: ActorId::new(EntityId::now_v7()),
        agent,
        capability_scope: vec!["model.*".to_string()],
        resource_scope: vec![format!("workspace:{workspace}")],
        expires_at: in_a_day(),
        risk_ceiling: RiskLevel::R1,
        approval: None,
    };

    // 风险超出上限（R2 > ceiling R1）。
    assert!(!check(base.clone(), RiskLevel::R2, workspace).is_granted());
    // 资源越界（委托只覆盖另一个工作区）。
    assert!(!check(base.clone(), RiskLevel::R1, other_workspace).is_granted());
    // 已过期。
    let expired = Delegation {
        expires_at: a_day_ago(),
        ..base.clone()
    };
    assert!(!check(expired, RiskLevel::R1, workspace).is_granted());
    // 三项都满足时放行——证明上面三次拒绝是被对应维度命中的，不是无条件拒绝。
    assert!(check(base, RiskLevel::R1, workspace).is_granted());
}

/// §16-3 未授权主体不能执行高风险能力（R2 需授权记录、R3 需记录携带审批）。
#[test]
fn high_risk_capability_requires_an_explicit_grant_record() {
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let actor = ActorId::new(EntityId::now_v7());

    // R2 无授权记录：拒绝，且不进 Handler。
    let harness = Harness::new(RiskLevel::R2, Arc::new(PolicyGate::new()));
    let result = harness
        .execute(
            &context(actor, ActorType::User, workspace),
            json!({ "name": "draft" }),
        )
        .expect("执行有结论");
    assert_eq!(result.status, ExecutionStatus::Rejected);
    assert_eq!(harness.calls.load(Ordering::SeqCst), 0);
    let error = result.error.expect("拒绝原因");
    assert_eq!(error.code(), code::AUTHORIZATION_DENIED);

    // R3 有授权记录但缺审批：拒绝，且稳定码换成可操作的 APPROVAL_REQUIRED。
    let gate = PolicyGate::with_grants([grant(
        actor,
        "model:create",
        &workspace,
        Some(in_a_day()),
        None,
    )]);
    let harness = Harness::new(RiskLevel::R3, Arc::new(gate));
    let result = harness
        .execute(
            &context(actor, ActorType::User, workspace),
            json!({ "name": "draft" }),
        )
        .expect("执行有结论");
    assert_eq!(result.status, ExecutionStatus::Rejected);
    assert_eq!(harness.calls.load(Ordering::SeqCst), 0);
    let error = result.error.expect("拒绝原因");
    assert_eq!(error.code(), code::APPROVAL_REQUIRED);
    // 拒绝原因必须可直接行动：告知缺的是审批凭据（而非泛泛的「无权限」）。
    assert!(
        error.message().contains("审批凭据"),
        "稳定码之外的原因说明同样重要：{error}"
    );
    assert!(
        !error.retryable(),
        "缺审批不是传输层重试能解决的，不得误导调用方重试：{error}"
    );

    // 补上审批凭据即放行——证明上一条拒绝的原因确实是审批缺失。
    let mut gate = PolicyGate::new();
    gate.grant(grant(
        actor,
        "model:create",
        &workspace,
        Some(in_a_day()),
        Some(bound_approval(
            actor,
            &workspace,
            &json!({ "name": "draft" }),
        )),
    ));
    let harness = Harness::new(RiskLevel::R3, Arc::new(gate));
    let result = harness
        .execute(
            &context(actor, ActorType::User, workspace),
            json!({ "name": "draft" }),
        )
        .expect("执行有结论");
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "{:?}",
        result.error
    );
    assert_eq!(harness.calls.load(Ordering::SeqCst), 1);
}

/// 撤销即失效：授权记录被撤销后，同一主体同一能力回到拒绝分支（§8.1 可追踪 + 可回收）。
#[test]
fn revoked_grant_stops_authorizing() {
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let actor = ActorId::new(EntityId::now_v7());
    let mut gate = PolicyGate::with_grants([grant(
        actor,
        "model:create",
        &workspace,
        Some(in_a_day()),
        None,
    )]);
    let harness = Harness::new(RiskLevel::R2, Arc::new(gate.clone()));
    assert_eq!(
        harness
            .execute(
                &context(actor, ActorType::User, workspace),
                json!({ "name": "draft" })
            )
            .expect("有结论")
            .status,
        ExecutionStatus::Succeeded
    );
    assert!(gate.revoke("grant-model:create"));
    let harness = Harness::new(RiskLevel::R2, Arc::new(gate));
    assert_eq!(
        harness
            .execute(
                &context(actor, ActorType::User, workspace),
                json!({ "name": "draft" })
            )
            .expect("有结论")
            .status,
        ExecutionStatus::Rejected
    );
}

/// §16-4 调用方不能伪造 ExecutionContext。
///
/// 两层都要验：① 输入里出现保留身份字段 → 在契约校验之前就被拒；② 落库的主体身份
/// 只能等于上下文里的身份，即使输入塞了别的 actor_id 也不生效。
#[test]
fn caller_cannot_forge_the_execution_context() {
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let actor = ActorId::new(EntityId::now_v7());
    let harness = Harness::new(RiskLevel::R1, Arc::new(PolicyGate::new()));
    let ctf = context(actor, ActorType::User, workspace);

    for &field in RESERVED_INPUT_KEYS {
        let result = harness
            .execute(&ctf, json!({ "name": "draft", field: "forged" }))
            .unwrap_or_else(|err| panic!("{field} 应作为拒绝结论返回，而非端口故障：{err}"));
        assert_eq!(
            result.status,
            ExecutionStatus::Rejected,
            "保留字段 `{field}` 必须在进入 Handler 前被拦下"
        );
        assert_eq!(harness.calls.load(Ordering::SeqCst), 0, "{field}");
        let error = result.error.expect("拒绝原因");
        assert_eq!(error.kind(), CapabilityErrorKind::InvalidInput);
        assert!(
            error.details().iter().any(|detail| detail.contains(field)),
            "诊断必须点名是哪个保留字段：{:?}",
            error.details()
        );
    }

    // ② 身份唯一来源：输入里的 actor_id 不会改写落库主体。
    let forged = ActorId::new(EntityId::now_v7());
    let result = harness
        .execute(
            &ctf,
            json!({ "name": "draft", "actor_id": "00000000-0000-0000-0000-000000000000" }),
        )
        .expect("有结论");
    assert_eq!(result.status, ExecutionStatus::Rejected);
    let drafts = harness.journal.begun.lock().unwrap();
    assert!(
        drafts.iter().all(|draft| draft.actor_id == actor),
        "落库主体只能来自 ExecutionContext"
    );
    assert!(
        drafts.iter().all(|draft| draft.workspace_id == workspace),
        "落库工作区只能来自 ExecutionContext"
    );
    assert_ne!(drafts[0].actor_id, forged);
}

/// §16-5 敏感输入不会无控制地进入日志。
///
/// 验的是**执行路径**而不是错误类型本身（后者在 `error.rs` 内联测试里已锁）：把带
/// 敏感值的输入送进真实流水线，触发契约失败，再把这条执行产生的每一份记录——受理
/// 草案、终态写入、错误面、证据条目——逐个字符串化检查，任何一处出现原文都算不合格。
#[test]
fn sensitive_input_never_reaches_persisted_or_loggable_surfaces() {
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let actor = ActorId::new(EntityId::now_v7());
    let harness = Harness::new(RiskLevel::R1, Arc::new(PolicyGate::new()));

    // name 类型不符（要求 string）→ 契约校验失败；同时携带敏感字段值。
    let result = harness
        .execute(
            &context(actor, ActorType::User, workspace),
            json!({ "name": 12345, "api_token": SECRET }),
        )
        .expect("有结论");
    assert_eq!(result.status, ExecutionStatus::Rejected);
    assert_eq!(harness.calls.load(Ordering::SeqCst), 0);

    let error = result.error.clone().expect("拒绝原因");
    let mut inspected: Vec<String> = vec![
        error.to_log_line(),
        error.render_details(),
        error.message().to_string(),
        error.to_string(),
        format!("{error:?}"),
        format!("{:?}", error.to_domain_error()),
    ];

    let drafts = harness.journal.begun.lock().unwrap();
    assert_eq!(drafts.len(), 1);
    let draft = &drafts[0];
    inspected.push(format!("{draft:?}"));
    inspected.push(draft.trace_context.clone());
    // 落库的是摘要，不是原文：摘要必须存在且不等于原文的任何编码形态。
    assert!(draft.input_digest.is_some());
    let finals = harness.journal.finals.lock().unwrap();
    for finalization in finals.iter() {
        inspected.push(format!("{finalization:?}"));
    }
    for entry in harness.journal.entries.lock().unwrap().iter() {
        inspected.push(format!("{entry:?}"));
    }
    // 结论视图也不得回显输入。
    inspected.push(format!("{result:?}"));
    inspected.push(serde_json::to_string(&result.output).expect("可序列化"));

    for surface in &inspected {
        assert!(
            !surface.contains(SECRET) && !surface.contains("sk-live"),
            "敏感输入泄漏到可记录面：{surface}"
        );
    }
    // 反向确认：这些面确实携带了非空内容，避免「因为什么都没记所以没泄漏」的假阳性。
    assert!(draft.input_digest.is_some());
    assert!(!finals.is_empty());
}

/// §16-5（续）外部副作用类能力不得走「低风险即放行」的捷径。
///
/// 两道防线都要验：① `EXTERNAL_EXECUTION` + R0 的定义**造不出来**（构造期就拒，
/// 风险申报与副作用声明必须自洽）；② 合法的 R1 + 外部副作用仍然必须带显式授权记录，
/// 不因「只是 R1」而绕过 §8.2 的副作用治理。
#[test]
fn external_side_effect_never_takes_the_low_risk_shortcut() {
    // ① 申报 R0 的外部副作用在构造期即被拒。
    assert!(
        definition_result(RiskLevel::R0, SideEffect::ExternalExecution).is_err(),
        "R0 + EXTERNAL_EXECUTION 不得成为合法定义"
    );

    // ② R1 + 外部副作用：无授权记录仍然被拒。
    let workspace = WorkspaceId::new(EntityId::now_v7());
    let actor = ActorId::new(EntityId::now_v7());
    let harness = Harness::with_definition(
        definition(RiskLevel::R1, SideEffect::ExternalExecution),
        Arc::new(PolicyGate::new()),
    );
    let result = harness
        .execute(
            &context(actor, ActorType::User, workspace),
            json!({ "name": "draft" }),
        )
        .expect("有结论");
    assert_eq!(result.status, ExecutionStatus::Rejected);
    assert_eq!(harness.calls.load(Ordering::SeqCst), 0);
    let reason = result.error.expect("拒绝原因");
    assert!(
        reason.message().contains("外部副作用"),
        "拒绝理由须点名副作用维度：{reason}"
    );

    // 对照组：同一主体同一能力的 MODEL_MUTATION 副作用在 R1 下放行，
    // 证明上一条拒绝来自副作用而非风险等级。
    let harness = Harness::new(RiskLevel::R1, Arc::new(PolicyGate::new()));
    assert_eq!(
        harness
            .execute(
                &context(actor, ActorType::User, workspace),
                json!({ "name": "draft" })
            )
            .expect("有结论")
            .status,
        ExecutionStatus::Succeeded
    );
}
