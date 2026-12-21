//! MLT-IMPL-07 §16「集成测试」四项 + §17 验收 5/6 的跨 crate 端到端用例。
//!
//! ## 这一层证明的是什么
//!
//! `capability/tests/` 那两个文件证明的是**端口语义**（注册表契约、授权判定表）；
//! `storage-sqlite/tests/sqlite_capability_registry.rs` 证明的是**适配器契约**（表、
//! 约束、重启）。§16 的集成四项要求的是**接线本身**：真实 SQLite 装进 runtime 装配层，
//! 由 `modlattice-application` 的三个服务发起调用，再看库里到底落了什么。
//! 任何一环接错（journal 拿到了另一个 store、evidence 端口没接上、注册表与发现服务
//! 各建了一套视图）都只有在这一层才会暴露。
//!
//! ## 覆盖对应关系
//!
//! | §16 / 验收条目 | 测试 |
//! |---|---|
//! | 集成-1 Registry 与 SQLite Adapter 集成 | `registration_through_service_lands_in_sqlite`、`state_transitions_are_persisted` |
//! | 集成-2 Executor 与 Application Service 集成 | `execution_through_application_service_succeeds_end_to_end` |
//! | 集成-3 Execution Record 持久化 | 同上（读回库侧记录逐字段对账）+ `rejected_execution_is_recorded_without_handler_call` |
//! | 集成-4 执行结果与 Evidence 关联 | `evidence_is_linked_to_the_execution_and_the_result` |
//! | 验收 5 终态锁定（经端口桥接） | `terminal_state_cannot_be_reopened_through_the_journal` |
//! | 验收 6 适配器不得绕 Executor | `bypassing_the_executor_leaves_no_audit_trace` |
//! | §9.1 幂等复用 | `idempotent_replay_reuses_the_recorded_execution` |
//! | Executor-并发执行保护（真实 SQLite） | `concurrent_same_key_calls_produce_exactly_one_side_effect` |
//! | §7.6 验收 2 契约校验走引擎接线 | `Fixture::opened` 注入 `SchemaContractValidator`（差分证据见 `contract_validation.rs`） |
//! | §11.2 关联同源 + §3.4 不猜版本 | `discovery_and_linkage_share_one_registry_source` |
//! | §15 P0-11 跨重启可审计 | `registration_and_execution_history_survive_reopen` |
//! | 记账链路断裂不得伪装成「无前次执行」 | `journal_reports_missing_record_as_dependency_failure` |
//!
//! 依赖方向：本文件是 `modlattice-runtime` 的测试，允许同时看见 application 与
//! storage-sqlite（IMPL-02 §5.2 依赖矩阵末行）；被测生产 crate 之间不因此新增依赖边，
//! 该事实由 `tests/architecture.rs` 与 `scripts/deps-check.py` 守住。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicU32, AtomicU64, Ordering},
};

use modlattice_application::{
    ApplicationError, CapabilityDiscoveryService, CapabilityExecutionService,
    CapabilityRegistrationService,
};
use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityError, CapabilityErrorKind,
    CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput, CapabilityProvenance,
    CapabilityQuery, CapabilityStatus, CapabilityVersion, EVIDENCE_TYPE_CAPABILITY_EXECUTION,
    EvidenceLedger, ExecutionJournal, ExecutionMode, ExecutionStatus, HandlerId, HandlerLinkage,
    IdempotencyPolicy, PermissionCheckPort, PolicyGate, RiskLevel, SideEffect, TimeoutPolicy,
};
use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, EntityId, ErrorCategory, ExecutionId,
    ModelId, Timestamp, WorkspaceId, canonical, error::code,
};
use modlattice_repository::{
    CapabilityRegistryRepository, EvidenceRepository, ExecutionRecord, ExecutionRepository, Page,
    RegisteredCapability,
};
use modlattice_runtime::capability::{
    ExecutionCoordinator, SchemaContractValidator, SqliteEvidenceLedger, SqliteExecutionJournal,
    StaticHandlerResolver, persistent_registry,
};
use modlattice_storage_sqlite::SqliteStore;

const CAPABILITY: &str = "model.revision.create";
const HANDLER: &str = "svc.model.revision.create.v1";
const VERSION: &str = "1.0.0";

// ────────────────────────────── 临时数据目录 ──────────────────────────────

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// 一次性数据目录，最后一个持有者 Drop 时递归删除。
///
/// 与 `storage-sqlite/tests/support` 同一取舍：阶段 1 的依赖表由 `deps-check.py` 锁定，
/// 不为测试引入 `tempfile`。用 `Arc` 承载是为了让「重开同一目录」的用例能在不删盘的
/// 前提下把旧句柄整体释放掉——真正的重启必须是**所有连接都断开后再开**。
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("modlattice-f6-{}-{tag}-{seq}", std::process::id()));
        std::fs::create_dir_all(&path)
            .unwrap_or_else(|error| panic!("临时目录不可建 {}：{error}", path.display()));
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        if std::fs::remove_dir_all(&self.path).is_err() {
            eprintln!("临时目录清理失败：{}", self.path.display());
        }
    }
}

// ────────────────────────────── Handler 实现 ──────────────────────────────

/// 只计数与产出固定结果，不参与任何判定。
///
/// `subject` 取真实的 `ModelId`：这样「按被证明对象反查证据」这条查询维度才有命中可言
/// （IMPL-08 §10 要求执行证据既能按执行查、也能按模型查）。
struct CountingHandler {
    calls: Arc<AtomicU32>,
    subject: ModelId,
}

impl CapabilityHandler for CountingHandler {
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
        let seq = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        let revision = format!("{}-r{seq}", self.subject.to_text());
        let output = CapabilityOutput::object(serde_json::json!({
            "revision_id": revision,
            "model_type": input.as_value()["model_type"],
        }))?
        // 让证据带上受影响对象与产物引用，§16 集成-4 才有可核对的东西。
        .with_artifact(format!("content://{revision}"), self.subject.to_text());
        Ok(output)
    }
}

// ────────────────────────────── 契约定义 ──────────────────────────────

fn definition(risk: RiskLevel, status: CapabilityStatus) -> CapabilityDefinition {
    CapabilityDefinition::builder(
        CapabilityId::parse(CAPABILITY).unwrap(),
        "创建模型修订",
        "实施专用能力，映射待评审（docs/decisions/capability-mapping.md §1）",
        CapabilityCategory::Model,
    )
    .version(CapabilityVersion::parse(VERSION).unwrap())
    .input_schema(serde_json::json!({
        "type": "object",
        "required": ["model_type"],
        "properties": { "model_type": { "type": "string" } }
    }))
    .output_schema(serde_json::json!({
        "type": "object",
        "required": ["revision_id"]
    }))
    .risk_level(risk)
    .permission_requirement("model:revision-create")
    .execution_mode(ExecutionMode::Synchronous)
    // 请求键策略：无键请求在执行器里即被拒（§9.1），与库侧全局唯一索引同向。
    .idempotency(IdempotencyPolicy::RequestKey)
    .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
    .status(status)
    .side_effect(SideEffect::ModelMutation)
    .provenance(CapabilityProvenance::ImplementationOnly)
    .build()
    .unwrap()
}

fn capability_id() -> CapabilityId {
    CapabilityId::parse(CAPABILITY).unwrap()
}

fn version() -> CapabilityVersion {
    CapabilityVersion::parse(VERSION).unwrap()
}

fn input(model_type: &str) -> serde_json::Value {
    serde_json::json!({ "model_type": model_type })
}

// ────────────────────────────── 装配夹具 ──────────────────────────────

struct Fixture {
    dir: Arc<TempDir>,
    store: Arc<SqliteStore>,
    coordinator: ExecutionCoordinator,
    registration: CapabilityRegistrationService,
    discovery: CapabilityDiscoveryService,
    execution: CapabilityExecutionService,
    journal: Arc<SqliteExecutionJournal>,
    calls: Arc<AtomicU32>,
    handler: Arc<CountingHandler>,
    workspace: WorkspaceId,
    actor: ActorId,
    correlation: CorrelationId,
    subject: ModelId,
}

impl Fixture {
    /// 数据目录。字段必须被持有：`TempDir` 靠最后一个持有者 Drop 清理，而重开
    /// 用例需要据此核对库文件确实落在指定目录内（ADR-014 存储布局）。
    fn dir_path(&self) -> &Path {
        self.dir.path()
    }

    /// 在指定数据目录上装配一套「真实 SQLite + 生产策略」的服务。
    fn opened(dir: Arc<TempDir>, authorizer: Arc<dyn PermissionCheckPort>) -> Self {
        let store = Arc::new(SqliteStore::open(dir.path()).expect("真实 SQLite 必然可开"));
        // 注册表 → SQLite 目录（§15 P0-11 的唯一推荐构造路径）。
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
            Arc::clone(&journal) as Arc<dyn ExecutionJournal>,
            ledger as Arc<dyn EvidenceLedger>,
            authorizer,
        )
        // 契约校验注入引擎版接线（IMPL-01 §7.6 验收 2）：本文件证明的是「生产装配
        // 走的是 Schema 引擎而非结构级子集」，子集与引擎的差分证据在
        // `tests/contract_validation.rs`。
        .contracts(Arc::new(SchemaContractValidator::new()))
        .build()
        .expect("端口齐备必然可装配");
        let calls = Arc::new(AtomicU32::new(0));
        let workspace = WorkspaceId::new(EntityId::now_v7());
        let subject = ModelId::new(EntityId::now_v7());
        let handler = Arc::new(CountingHandler {
            calls: Arc::clone(&calls),
            subject,
        });
        Self {
            registration: CapabilityRegistrationService::new(Arc::clone(coordinator.registry())),
            discovery: CapabilityDiscoveryService::new(Arc::clone(coordinator.registry())),
            execution: CapabilityExecutionService::new(Arc::clone(coordinator.executor())),
            dir,
            store,
            journal,
            coordinator,
            calls,
            handler,
            workspace,
            actor: ActorId::new(EntityId::now_v7()),
            correlation: CorrelationId::new(EntityId::now_v7()),
            subject,
        }
    }

    fn new(tag: &str, authorizer: Arc<dyn PermissionCheckPort>) -> Self {
        Self::opened(Arc::new(TempDir::new(tag)), authorizer)
    }

    /// 登记契约（绑定与登记一步完成，序由 [`ExecutionCoordinator::publish`] 决定）。
    fn publish(&self, risk: RiskLevel) -> HandlerId {
        let handler = Arc::new(CountingHandler {
            calls: Arc::clone(&self.calls),
            subject: self.subject,
        });
        self.coordinator
            .publish(
                &definition(risk, CapabilityStatus::Draft),
                handler as Arc<dyn CapabilityHandler>,
            )
            .expect("合规定义必然可登记")
            .handler_id
    }

    /// R1 可执行形态：登记后按 §4.3 状态表推进到 ACTIVE——推进本身也走 SQLite CAS。
    fn published(self) -> Self {
        self.publish(RiskLevel::R1);
        self.registration
            .transition(
                &capability_id(),
                version(),
                CapabilityStatus::Draft,
                CapabilityStatus::Registered,
            )
            .expect("Draft -> Registered 合法");
        self.registration
            .activate(&capability_id(), version())
            .expect("Registered -> Active 合法");
        self
    }

    /// 推进到 ACTIVE 但不带风险等级前提（拒绝用例用 R2 定义走这条路）。
    fn activate(&self) {
        self.registration
            .transition(
                &capability_id(),
                version(),
                CapabilityStatus::Draft,
                CapabilityStatus::Registered,
            )
            .unwrap();
        self.registration
            .activate(&capability_id(), version())
            .unwrap();
    }

    fn context(&self) -> modlattice_kernel::ExecutionContext {
        modlattice_kernel::ExecutionContext::start(
            self.actor,
            ActorType::User,
            self.workspace,
            self.correlation,
        )
    }

    /// 走应用服务的执行入口（唯一被允许的通道，ADR-005）。
    fn execute(
        &self,
        body: serde_json::Value,
        key: Option<&str>,
    ) -> Result<modlattice_capability::CapabilityExecutionResult, ApplicationError> {
        self.execution.execute(
            &self.context(),
            CAPABILITY,
            VERSION,
            body,
            key.map(str::to_string),
        )
    }

    /// 库里该能力的执行记录数。
    fn execution_rows(&self) -> usize {
        ExecutionRepository::list_by_capability(&*self.store, CAPABILITY, Page::first())
            .unwrap()
            .items
            .len()
    }

    fn evidence_rows(&self, execution_id: ExecutionId) -> usize {
        EvidenceRepository::list_for_execution(&*self.store, execution_id)
            .unwrap()
            .len()
    }

    /// 直写一条仍处 RUNNING 的执行记录，用于验证恢复视图跨重启有效。
    ///
    /// 走公开端口而不是自己拼 SQL——本文件测的是接线，不是表结构（表结构属
    /// `storage-sqlite/tests`）。不经执行器是因为这里需要的正是一条「没走完」的记录。
    fn record_running(&self) -> ExecutionId {
        let execution_id = ExecutionId::new(EntityId::now_v7());
        ExecutionRepository::insert(
            &*self.store,
            &ExecutionRecord {
                execution_id,
                capability_id: CAPABILITY.to_string(),
                capability_version: VERSION.to_string(),
                actor_id: self.actor,
                actor_type: ActorType::User,
                workspace_id: self.workspace,
                project_id: None,
                correlation_id: self.correlation,
                started_at: Timestamp::now_utc(),
                completed_at: None,
                status: ExecutionStatus::Running,
                error_code: None,
                input_digest: Some(ContentDigest::of_bytes(b"probe-input")),
                output_digest: None,
                idempotency_key: None,
                trace_context: None,
                execution_type: modlattice_repository::ExecutionType::Generation,
                parent_execution_id: None,
                handler_id: None,
                // 本用例只验控制面恢复视图（不经协议层作用域读），所以留无主归属：
                // 它同时是 0015 前遗留行的形状，而控制读路径不依赖租户列。
                tenant_id: None,
            },
        )
        .expect("非终态执行记录必须可写入");
        execution_id
    }
}

// ────────────────────────────── §16 集成-1 ──────────────────────────────

/// 应用服务登记 → SQLite 目录里就有这一行，且形状与定义体一致。
///
/// 刻意**不**只从注册表读回，而是从 `CapabilityRegistryRepository` 端口读回：
/// 只有这样才能证明「服务写的」和「库里存的」是同一份事实，而不是两层各自缓存。
#[test]
fn registration_through_service_lands_in_sqlite() {
    let fx = Fixture::new("reg", Arc::new(PolicyGate::new()));
    let handler_id = fx.publish(RiskLevel::R1);

    let stored: Option<RegisteredCapability> =
        CapabilityRegistryRepository::find(&*fx.store, CAPABILITY, VERSION).unwrap();
    let registered = stored.expect("服务登记必须落到库里");
    assert_eq!(registered.handler_id, handler_id);
    assert_eq!(
        registered.definition.status(),
        CapabilityStatus::Draft,
        "登记态必须原样落库，不得被适配器抬成 ACTIVE"
    );
    assert_eq!(registered.definition.risk_level(), RiskLevel::R1);
    // §4.3：`is_enabled` 只表达「未被撤销」，DRAFT 也为其真——「DRAFT 不对外」是
    // 发现视图与执行受理层的事，不能拿这个投影位当状态闸门，两层必须分别核对。
    assert!(registered.is_enabled(), "仅 DISABLED 关闭对外提供（§4.3）");
    assert!(
        fx.discovery
            .discover(&CapabilityQuery::all())
            .unwrap()
            .is_empty(),
        "DRAFT 契约不得出现在对外发现结果里"
    );
    let audit = fx
        .discovery
        .discover_audit(&CapabilityQuery::all())
        .unwrap();
    assert_eq!(audit.len(), 1, "审计视图必须看得见未发布的契约");
    assert!(!audit[0].availability.discoverable);
    assert!(!audit[0].availability.executable, "可发现 ≠ 可执行（§4.4）");
    assert!(
        audit[0]
            .availability
            .blocked_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("DRAFT")),
        "不能跑的原因必须点名状态：{:?}",
        audit[0].availability.blocked_reason
    );
    // 时间线由端口写入，不是读回时现取 now()。
    assert!(registered.registered_at <= Timestamp::now_utc());
    assert_eq!(registered.registered_at, registered.updated_at);

    // 注册表视图与库视图同源（同一 store 的两条读路不得给出不同结论）。
    let via_service = fx
        .registration
        .registration(&capability_id(), version())
        .unwrap()
        .expect("注册表侧同样读得到");
    assert_eq!(via_service.definition, registered.definition);
    assert_eq!(via_service.handler_id, registered.handler_id);
}

/// 状态推进是**持久化**的，且非法推进无痕。
#[test]
fn state_transitions_are_persisted() {
    let fx = Fixture::new("state", Arc::new(PolicyGate::new())).published();

    let stored = CapabilityRegistryRepository::find(&*fx.store, CAPABILITY, VERSION)
        .unwrap()
        .unwrap();
    assert_eq!(stored.definition.status(), CapabilityStatus::Active);
    assert!(stored.is_enabled(), "enabled 投影必须与定义体同向");

    // 注册表侧结论一致（§10 单一事实来源）。
    let descriptor = fx.discovery.resolve(&capability_id(), version()).unwrap();
    assert_eq!(descriptor.status, CapabilityStatus::Active);
    assert!(descriptor.availability.executable);
    assert!(descriptor.availability.discoverable);
    assert!(descriptor.availability.recommended, "ACTIVE 才是推荐项");

    // 非法推进：ACTIVE -> REGISTERED 越表，稳定码 INVALID_STATE，库里状态不变。
    let error = fx
        .registration
        .transition(
            &capability_id(),
            version(),
            CapabilityStatus::Active,
            CapabilityStatus::Registered,
        )
        .expect_err("越表迁移必须被拒");
    assert_eq!(error.code(), code::INVALID_STATE, "{error}");
    assert_eq!(
        CapabilityRegistryRepository::find(&*fx.store, CAPABILITY, VERSION)
            .unwrap()
            .unwrap()
            .definition
            .status(),
        CapabilityStatus::Active,
        "被拒的推进必须无痕"
    );

    // 停用是可逆下线，且既有执行记录不受影响（§4.3 末段）。
    fx.registration
        .disable(&capability_id(), version(), CapabilityStatus::Active)
        .unwrap();
    let disabled = CapabilityRegistryRepository::find(&*fx.store, CAPABILITY, VERSION)
        .unwrap()
        .unwrap();
    assert_eq!(disabled.definition.status(), CapabilityStatus::Disabled);
    assert!(!disabled.is_enabled());
    assert!(
        fx.discovery
            .discover(&CapabilityQuery::all())
            .unwrap()
            .is_empty(),
        "DISABLED 属隐藏项，不得出现在对外发现结果里"
    );
    // 停用后新执行必须被拒（§4.3）。
    let refused = fx
        .execute(input("taskflow.task"), Some("key-disabled"))
        .expect("拒绝是结论而非异常");
    assert_eq!(refused.status, ExecutionStatus::Rejected);
    assert_eq!(fx.calls.load(Ordering::SeqCst), 0, "停用后不得再调 Handler");
}

// ────────────────────────────── §16 集成-2 / 集成-3 ──────────────────────────────

/// 一次成功调用的完整落库面：结果、执行记录、契约行三者互相指认。
#[test]
fn execution_through_application_service_succeeds_end_to_end() {
    let fx = Fixture::new("exec_ok", Arc::new(PolicyGate::new())).published();
    let result = fx
        .execute(input("taskflow.task"), Some("key-1"))
        .expect("应用服务调用必须成功");

    assert_eq!(result.status, ExecutionStatus::Succeeded);
    assert!(!result.reused, "首次调用不是复用");
    assert_eq!(result.capability_id.as_str(), CAPABILITY);
    assert_eq!(result.capability_version, version());
    assert_eq!(fx.calls.load(Ordering::SeqCst), 1, "Handler 恰好被调一次");
    assert!(result.error.is_none());
    let output = result.output.clone().expect("成功必须有结构化输出");
    let digest = result.output_digest.expect("成功执行必须有输出摘要");

    // 库里查得到这条执行记录，且逐字段与返回结论一致。
    let record = ExecutionRepository::get(&*fx.store, result.execution_id)
        .unwrap()
        .expect("执行记录必须落库");
    assert_eq!(record.capability_id, CAPABILITY);
    assert_eq!(record.capability_version, VERSION);
    assert_eq!(record.status, ExecutionStatus::Succeeded);
    assert_eq!(record.output_digest, Some(digest), "结果与记录的摘要同源");
    assert!(
        record.input_digest.is_some(),
        "输入摘要必须落库（原文不落）"
    );
    assert!(record.completed_at.is_some(), "终态必须带结束时间");
    assert!(record.error_code.is_none());
    // 身份只来自 ExecutionContext：库里这三项必须等于上下文值。
    assert_eq!(record.actor_id, fx.actor);
    assert_eq!(record.actor_type, ActorType::User);
    assert_eq!(record.workspace_id, fx.workspace);
    assert_eq!(record.correlation_id, fx.correlation);
    assert_eq!(fx.execution_rows(), 1);

    // 摘要口径：ADR-017 的规范化序列化，而非任意 JSON 文本。
    assert_eq!(canonical::digest(&output).unwrap(), digest);
    assert!(
        !record
            .trace_context
            .as_ref()
            .is_some_and(|text| text.contains("model_type")),
        "追溯上下文不得复制输入内容"
    );
}

/// 结果 ↔ Evidence 关联：证据行指向这次执行，并带产物引用与同源摘要。
#[test]
fn evidence_is_linked_to_the_execution_and_the_result() {
    let fx = Fixture::new("evidence", Arc::new(PolicyGate::new())).published();
    let result = fx
        .execute(input("taskflow.task"), Some("key-evidence"))
        .expect("调用必须成功");
    let output = result.output.clone().unwrap();

    let rows = EvidenceRepository::list_for_execution(&*fx.store, result.execution_id).unwrap();
    assert_eq!(rows.len(), 1, "一次成功执行必须留下一条能力执行证据");
    let evidence = &rows[0];
    assert_eq!(evidence.evidence_type, EVIDENCE_TYPE_CAPABILITY_EXECUTION);
    assert_eq!(evidence.execution_id, result.execution_id);
    assert_eq!(
        evidence.evidence_id,
        format!("{}:capability-execution", result.execution_id)
    );
    // subject 来自 Handler；执行证据的 artifact 明确指向可回读的输出正文。
    assert_eq!(evidence.subject_id, fx.subject.to_text());
    assert_eq!(
        evidence.artifact_reference,
        format!("content:{}", evidence.content_digest.to_hex())
    );
    let bytes = fx
        .store
        .content_dir()
        .get(&evidence.content_digest)
        .unwrap()
        .unwrap();
    assert_eq!(ContentDigest::of_bytes(&bytes), evidence.content_digest);
    // 证据摘要 = 输出摘要 = 规范化摘要：三者不符说明「证明材料」与「执行结论」各说各话。
    assert_eq!(evidence.content_digest, result.output_digest.unwrap());
    assert_eq!(evidence.content_digest, canonical::digest(&output).unwrap());
    assert_eq!(evidence.created_by, fx.actor, "登记主体取自执行上下文");
    // 按被证明对象反查同样命中（IMPL-08 §10 的两条查询维度）：必须既查得到、
    // 又不会把无关模型的证据一并带出。
    let for_model =
        EvidenceRepository::list_for_model(&*fx.store, fx.subject, Page::first()).unwrap();
    assert_eq!(for_model.items.len(), 1, "按模型维度必须捞到这条证据");
    assert_eq!(for_model.items[0].evidence_id, evidence.evidence_id);
    assert_eq!(
        EvidenceRepository::list_for_model(
            &*fx.store,
            ModelId::new(EntityId::now_v7()),
            Page::first()
        )
        .unwrap()
        .items
        .len(),
        0,
        "无关模型不得被当作受影响对象"
    );
}

// ────────────────────────────── §16 集成-3 + 验收 5（拒绝侧）──────────────────────────────

/// 授权被拒也要留下执行记录，但不进 Handler、不产证据。
#[test]
fn rejected_execution_is_recorded_without_handler_call() {
    // R2 且无任何授权记录：默认策略拒绝（§8.1 默认拒给）。
    let fx = Fixture::new("exec_reject", Arc::new(PolicyGate::new()));
    fx.publish(RiskLevel::R2);
    fx.activate();

    let result = fx
        .execute(input("taskflow.task"), Some("key-denied"))
        .expect("拒绝是执行结论，不是调用异常");
    assert_eq!(result.status, ExecutionStatus::Rejected);
    let error = result.error.clone().expect("拒绝必须带原因");
    assert_eq!(error.kind(), CapabilityErrorKind::AuthorizationDenied);
    assert_eq!(error.code(), code::AUTHORIZATION_DENIED);
    assert_eq!(
        fx.calls.load(Ordering::SeqCst),
        0,
        "授权失败不得进 Handler（验收 5）"
    );

    // 库里留下一条 REJECTED 记录并带稳定错误码——「拒绝须记录原因」（§7.1）。
    let record = ExecutionRepository::get(&*fx.store, result.execution_id)
        .unwrap()
        .expect("被拒的执行同样必须可审计");
    assert_eq!(record.status, ExecutionStatus::Rejected);
    assert_eq!(
        record.error_code.as_deref(),
        Some(code::AUTHORIZATION_DENIED)
    );
    assert!(record.completed_at.is_some());
    assert!(
        record.output_digest.is_none(),
        "被拒的执行没有产物，不得留下输出摘要"
    );
    assert_eq!(
        fx.evidence_rows(result.execution_id),
        0,
        "没有执行就没有证明材料"
    );
}

// ────────────────────────────── 验收 6 ──────────────────────────────

/// 适配器不得绕 Executor（§17 验收 6）。
///
/// 这条禁令可检验的形式是：**绕过执行器的调用在审计面上等于没发生过**——库里没有执行
/// 记录、没有证据、恢复视图也看不到。正因为它是「静默无痕」的，禁止只能靠测试与依赖
/// 方向共同守住，不能指望事后审计发现。对照组：走应用服务的同一次业务动作三处俱全。
#[test]
fn bypassing_the_executor_leaves_no_audit_trace() {
    let fx = Fixture::new("bypass", Arc::new(PolicyGate::new())).published();
    let context = fx.context();

    // 直接拿 Handler 调用：这是协议适配器「图省事」的写法。
    let direct = fx
        .handler
        .execute(&context, CapabilityInput::new(input("taskflow.task")))
        .expect("Handler 本身是可用的");
    assert!(direct.as_value().get("revision_id").is_some());
    assert_eq!(fx.calls.load(Ordering::SeqCst), 1);
    assert_eq!(fx.execution_rows(), 0, "绕过执行器不会留下执行记录");
    assert_eq!(
        ExecutionRepository::list_unfinished(&*fx.store, Page::first())
            .unwrap()
            .items
            .len(),
        0,
        "恢复视图同样看不到——这类调用一旦中断无人接手"
    );

    // 走正式入口：同一次业务动作的三件东西齐备。
    let result = fx
        .execute(input("taskflow.task"), Some("key-via-executor"))
        .expect("经执行器必须成功");
    assert_eq!(fx.execution_rows(), 1);
    assert_eq!(fx.evidence_rows(result.execution_id), 1);

    // 伪造身份在到达执行器之前就被拒：库里连一条受理记录都不该有（§6.2）。
    let forged = fx.execution.execute(
        &context,
        CAPABILITY,
        VERSION,
        serde_json::json!({ "model_type": "taskflow.task", "actor_id": fx.actor.to_text() }),
        Some("key-forged".to_string()),
    );
    let error = forged.expect_err("输入体携带身份字段必须被拒");
    assert_eq!(error.code(), code::INVALID_ARGUMENT, "{error}");
    assert_eq!(
        error.use_case,
        Some("execute_capability"),
        "错误包络必须点名用例，便于定位是哪个适配器在伪造"
    );
    // 上两步共调 Handler 两次；伪造请求在进执行器前就被拒，不得再抬计数。
    assert_eq!(
        fx.calls.load(Ordering::SeqCst),
        2,
        "伪造身份的请求不得抵达 Handler"
    );
    assert_eq!(fx.execution_rows(), 1, "被拒的伪造请求不得新增执行记录");
}

// ────────────────────────────── §9.1 幂等 ──────────────────────────────

/// 同键同输入 → 复用既有执行，不产生第二次副作用；同键异输入 → 冲突。
#[test]
fn idempotent_replay_reuses_the_recorded_execution() {
    let fx = Fixture::new("idempotency", Arc::new(PolicyGate::new())).published();
    let first = fx
        .execute(input("taskflow.task"), Some("same-key"))
        .expect("首次执行成功");

    let replay = fx
        .execute(input("taskflow.task"), Some("same-key"))
        .expect("同键同输入必须成功");
    assert!(replay.reused, "复用结论必须自己说明是复用");
    assert_eq!(
        replay.execution_id, first.execution_id,
        "复用指认同一条执行"
    );
    assert_eq!(replay.output_digest, first.output_digest);
    assert_eq!(
        fx.calls.load(Ordering::SeqCst),
        1,
        "复用路径不得产生第二次副作用（§9.1）"
    );
    assert_eq!(fx.execution_rows(), 1, "库里仍只有一条执行记录");

    // 同键不同输入：静默复用等于篡改调用意图，必须报冲突。
    let diverged = fx
        .execute(input("taskflow.project"), Some("same-key"))
        .expect_err("同键不同输入不得复用既有结论");
    assert_eq!(diverged.category(), ErrorCategory::Conflict);
    assert_eq!(diverged.code(), code::REVISION_CONFLICT, "{diverged}");
    assert_eq!(
        fx.calls.load(Ordering::SeqCst),
        1,
        "冲突判定发生在 Handler 之前"
    );
    assert_eq!(fx.execution_rows(), 1, "冲突请求不得另插一条执行记录");

    // 申报了 REQUEST_KEY 却不带键：不得退化成「每次都新执行」。
    let keyless = fx.execute(input("taskflow.task"), None);
    let error = keyless.expect_err("请求键策略要求带键");
    assert_eq!(
        error.category(),
        ErrorCategory::Validation,
        "缺键是请求不合法：{error}"
    );
    assert_eq!(fx.execution_rows(), 1, "缺键请求不得留下执行记录");
}

// ────────────────────────────── §16 Executor 测试 · 并发执行保护 ──────────────────────────────

/// 六线程同键并发打真实 SQLite：同键并发只能留下一次副作用（§9.1 + §16）。
///
/// 这条只能落在集成层：幂等键的全局唯一约束是 `ux_executions_idempotency`，内存
/// 替身没有它，拿 Mock 测出来的「并发保护」不算数（§17 验收 8）——与 F5 的六线程
/// CAS 用例同一取舍。
///
/// 结果分布随时序而定（晚到者可能读到已结算的执行而拿到复用，早到者撞上在途
/// 的执行而拿到冲突），因此断言只锁**不变量**：一条执行、一次 Handler 调用、一份
/// 证据；所有成功调用指认同一条执行；所有落败方得到明确的并发冲突而不是静默重做。
#[test]
fn concurrent_same_key_calls_produce_exactly_one_side_effect() {
    let fx = Arc::new(Fixture::new("race", Arc::new(PolicyGate::new())).published());
    let joins: Vec<_> = (0..6)
        .map(|_| {
            let fx = Arc::clone(&fx);
            std::thread::spawn(move || fx.execute(input("taskflow.task"), Some("race-key")))
        })
        .collect();
    let outcomes: Vec<_> = joins.into_iter().map(|join| join.join().unwrap()).collect();

    let mut settled: Vec<ExecutionId> = Vec::new();
    let mut conflicts = 0;
    for outcome in &outcomes {
        match outcome {
            Ok(result) => {
                assert_eq!(result.status, ExecutionStatus::Succeeded, "{result:?}");
                assert_eq!(result.capability_id.as_str(), CAPABILITY);
                settled.push(result.execution_id);
            }
            Err(error) => {
                assert_eq!(
                    error.category(),
                    ErrorCategory::Conflict,
                    "并发落败方必须是冲突而非其它分类：{error}"
                );
                assert_eq!(error.code(), code::REVISION_CONFLICT, "{error}");
                conflicts += 1;
            }
        }
    }

    assert!(!settled.is_empty(), "六次调用至少有一次必须真正完成");
    assert!(
        settled.windows(2).all(|pair| pair[0] == pair[1]),
        "成功的调用必须都指认同一条执行：{settled:?}"
    );
    assert_eq!(
        outcomes
            .iter()
            .filter_map(|result| result.as_ref().ok())
            .filter(|result| !result.reused)
            .count(),
        1,
        "同键并发只能受理一次，其余要么是复用要么是冲突"
    );
    assert_eq!(
        conflicts + settled.len(),
        outcomes.len(),
        "每个调用方都必须得到明确结论"
    );
    assert_eq!(
        fx.calls.load(Ordering::SeqCst),
        1,
        "Handler 必须恰好被调一次——并发复用不得变成重复副作用"
    );
    assert_eq!(fx.execution_rows(), 1, "库里只能有一条执行记录");
    assert_eq!(fx.evidence_rows(settled[0]), 1, "证据也只能有一份");

    // 事后用端口重查同键：必须能一次取到那条执行（恢复与重放的依据）。
    let prior = ExecutionRepository::find_by_idempotency_key(&*fx.store, "race-key")
        .unwrap()
        .expect("同键执行必须可回查");
    assert_eq!(prior.execution_id, settled[0]);
}

// ────────────────────────────── §3.4 / §4.1 职责 7 ──────────────────────────────

/// 发现视图、对账结论与实际执行共用同一个注册表实例。
#[test]
fn discovery_and_linkage_share_one_registry_source() {
    let fx = Fixture::new("discovery", Arc::new(PolicyGate::new())).published();
    let id = capability_id();
    let version = version();

    // 对外发现看得到它，且 descriptor 的实现绑定来自登记而非猜测。
    let found = fx.discovery.discover(&CapabilityQuery::all()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].capability_id, id);
    assert_eq!(found[0].handler_id.as_str(), HANDLER);
    assert_eq!(found[0].domain, "model");
    assert_eq!(found[0].risk_level, RiskLevel::R1);
    // 审计视图与对外视图同源，只是包含隐藏项。
    let audit = fx
        .discovery
        .discover_audit(&CapabilityQuery::all())
        .unwrap();
    assert_eq!(audit.len(), 1);

    // 未登记的版本：解析必须失败，不得回落到「最新」（§3.4）。
    let missing = fx
        .discovery
        .resolve(&id, CapabilityVersion::new(9, 9, 9))
        .expect_err("未登记的版本不存在「最新可执行」");
    assert_eq!(missing.code(), code::RESOURCE_NOT_FOUND, "{missing}");
    assert_eq!(missing.category(), ErrorCategory::NotFound);

    // 对账：装配层的 resolver 能解析到自报身份一致的 Handler → Linked。
    let linked = fx
        .discovery
        .check_linkage(&id, version, &**fx.coordinator.handlers())
        .expect("对账本身不得失败");
    assert_eq!(linked, HandlerLinkage::Linked);

    // 换一个没有绑定的 resolver：必须是「解析不到」的错误，而不是拿 NotChecked 冒充通过。
    let empty = StaticHandlerResolver::new();
    let unresolved = fx
        .discovery
        .check_linkage(&id, version, &empty)
        .expect_err("没有实现可解析时不得给出「已关联」结论");
    assert_eq!(
        unresolved.category(),
        ErrorCategory::Dependency,
        "{unresolved}"
    );
    assert_eq!(unresolved.code(), code::RESOURCE_UNAVAILABLE);

    // 登记详情可查（§4.1 职责 4），且携带注册表认定的实现标识。
    let registration = fx.registration.registration(&id, version).unwrap().unwrap();
    assert_eq!(registration.definition.version(), version);
    assert_eq!(registration.handler_id.as_str(), HANDLER);
}

// ────────────────────────────── 重启后仍可审计 ──────────────────────────────

/// 所有连接释放后重开同一目录：登记与执行历史都必须仍在。
#[test]
fn registration_and_execution_history_survive_reopen() {
    let dir = Arc::new(TempDir::new("reopen"));
    let (recorded, probe, data_dir) = {
        let fx = Fixture::opened(Arc::clone(&dir), Arc::new(PolicyGate::new())).published();
        let result = fx
            .execute(input("taskflow.task"), Some("key-reopen"))
            .expect("调用必须成功");
        // 故意留一个非终态执行：重开后它必须仍出现在恢复视图里（NEEDS_RECOVERY 依据）。
        let probe = fx.record_running();
        (result.execution_id, probe, fx.dir_path().to_path_buf())
    };
    // 上面那套句柄已随 Fixture 释放，这里重开同一数据目录。
    let store = SqliteStore::open(dir.path()).expect("重开同一数据目录");

    let stored = CapabilityRegistryRepository::find(&store, CAPABILITY, VERSION)
        .unwrap()
        .expect("重启后登记项必须仍在");
    // 库文件必须就在指定数据目录里，不是临时目录的某个别处——否则重开读到的是空库。
    assert_eq!(store.database_path().parent(), Some(data_dir.as_path()));
    assert_eq!(
        store
            .database_path()
            .file_name()
            .and_then(|name| name.to_str()),
        Some("repo.db"),
        "存储布局为〈数据目录〉/repo.db（ADR-014）"
    );
    assert_eq!(stored.definition.status(), CapabilityStatus::Active);
    assert_eq!(stored.handler_id.as_str(), HANDLER);

    let record = ExecutionRepository::get(&store, recorded)
        .unwrap()
        .expect("重启后执行记录必须仍可审计");
    assert_eq!(record.status, ExecutionStatus::Succeeded);
    assert_eq!(
        EvidenceRepository::list_for_execution(&store, record.execution_id)
            .unwrap()
            .len(),
        1,
        "证据同样跨重启可查，否则审计链在重启处断开"
    );
    assert_eq!(
        ExecutionRepository::list_unfinished(&store, Page::first())
            .unwrap()
            .items
            .len(),
        1,
        "未结束的执行跨重启仍可被恢复检查捞出"
    );
    assert_eq!(
        ExecutionRepository::list_unfinished(&store, Page::first())
            .unwrap()
            .items[0]
            .execution_id,
        probe,
        "捞出的必须是那条未走完的执行，而不是已成功的"
    );
}

// ────────────────────────────── 验收 5（端口桥接侧）──────────────────────────────

/// 终态锁定在 journal 桥接层同样生效：已定格的执行不得被重开（§7.2）。
#[test]
fn terminal_state_cannot_be_reopened_through_the_journal() {
    let fx = Fixture::new("terminal", Arc::new(PolicyGate::new())).published();
    let result = fx
        .execute(input("taskflow.task"), Some("key-terminal"))
        .expect("调用必须成功");
    assert_eq!(result.status, ExecutionStatus::Succeeded);

    let error = fx
        .journal
        .advance(
            &result.execution_id,
            ExecutionStatus::Succeeded,
            ExecutionStatus::Running,
        )
        .expect_err("终态不得被重开");
    assert_eq!(error.kind(), CapabilityErrorKind::RevisionConflict);
    assert_eq!(
        error.code(),
        code::EXECUTION_TERMINAL_LOCKED,
        "稳定码必须可与修订指针冲突区分：{error}"
    );
    // 库里仍是终态：拒绝无痕。
    assert_eq!(
        ExecutionRepository::get(&*fx.store, result.execution_id)
            .unwrap()
            .unwrap()
            .status,
        ExecutionStatus::Succeeded
    );

    // 前置态不符同样拒写（并发方已推进时不得覆盖其结论）。
    let stale = fx
        .journal
        .advance(
            &result.execution_id,
            ExecutionStatus::Pending,
            ExecutionStatus::Running,
        )
        .expect_err("期望前置态不符必须拒写");
    assert_eq!(stale.code(), code::EXECUTION_TERMINAL_LOCKED, "{stale}");
    assert_eq!(
        ExecutionRepository::get(&*fx.store, result.execution_id)
            .unwrap()
            .unwrap()
            .status,
        ExecutionStatus::Succeeded
    );

    // 未登记契约的执行请求：在解析契约期就被拒，且不产生执行记录（§3.4）。
    let ghost = fx.execution.execute(
        &fx.context(),
        "model.undiscovered",
        VERSION,
        input("taskflow.task"),
        Some("key-ghost".to_string()),
    );
    let error = ghost.expect_err("未注册能力不可执行");
    assert_eq!(error.code(), code::RESOURCE_NOT_FOUND, "{error}");
    assert_eq!(fx.execution_rows(), 1, "解析失败不得留下一条无主记录");
}

/// 记账链路断裂必须以依赖不可用上浮，不得伪装成「没有前次执行」。
#[test]
fn journal_reports_missing_record_as_dependency_failure() {
    let fx = Fixture::new("missing", Arc::new(PolicyGate::new())).published();
    let ghost = ExecutionId::new(EntityId::now_v7());
    let error = fx
        .journal
        .advance(&ghost, ExecutionStatus::Pending, ExecutionStatus::Running)
        .expect_err("不存在的执行无法推进");
    assert_eq!(
        error.kind(),
        CapabilityErrorKind::DependencyUnavailable,
        "{error}"
    );
    assert_eq!(fx.execution_rows(), 0);

    // 读端口本身仍区分「查无此记录」与「查询失败」。
    assert!(
        ExecutionRepository::get(&*fx.store, ghost)
            .unwrap()
            .is_none()
    );
    assert!(
        CapabilityRegistryRepository::find(&*fx.store, CAPABILITY, "0.0.1")
            .unwrap()
            .is_none()
    );
    // 未使用的契约版本不进列表；分页探针在无数据时为假。
    let listed = CapabilityRegistryRepository::list(&*fx.store, Page::first()).unwrap();
    assert_eq!(listed.items.len(), 1);
    assert!(!listed.has_more);
    assert_eq!(
        CapabilityRegistryRepository::list_versions(&*fx.store, CAPABILITY).unwrap(),
        vec![VERSION.to_string()]
    );
    assert!(
        CapabilityRegistryRepository::list_versions(&*fx.store, "model.undiscovered")
            .unwrap()
            .is_empty()
    );
}
