//! MLT-IMPL-01 §7.6 验收 2「输入参数可以依据 Schema 校验」的差分证据。
//!
//! ## 为什么单独立一个文件
//!
//! `modlattice-capability` 只能提供不依赖引擎的结构级校验器 [`StructuralValidator`]
//! （它的依赖表里没有 `jsonschema`，`scripts/deps-check.py` 明列核心链不得引入 Schema
//! 引擎）。结构级子集只查 `type` / `required` / 一层 `properties.type`：`enum`、
//! `minLength`、`maximum`、`additionalProperties: false`、嵌套 `required` 这些声明会被
//! **当作通过**。而 IMPL-05 §9 的纪律是「未执行的检查不得记为通过」——所以验收 2 不能靠
//! 子集兑现，必须把 ADR-018 预留的接入点（`ExecutionCoordinatorBuilder::contracts`）真正
//! 接上 `modlattice-schema` 的引擎，并用差分证明接线有效。
//!
//! ## 覆盖对应关系
//!
//! | 断言目标 | 测试 |
//! |---|---|
//! | 引擎拦下结构级子集漏掉的声明（验收 2 的增量价值） | `engine_blocks_violations_the_structural_subset_misses` |
//! | 换引擎不回退已声明结构的判定（两侧结论一致） | `engine_and_structural_validator_agree_on_declared_structure` |
//! | 契约自身不可编译 → 依赖缺陷，不谎报调用方参数错 | `broken_contract_is_dependency_failure_not_caller_error` |
//! | 拒绝定位以 `/input` 为根可指认 | `rejection_points_at_the_input_body` |
//! | 被拒输入不进 Handler、不落证据（与验收 5 同向） | 前两条内联核对 |
//!
//! 装配用真实 SQLite（IMPL-07 §16「不以 Mock 测试代替真实 SQLite 集成测试」）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use modlattice_application::{CapabilityExecutionService, CapabilityRegistrationService};
use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityError, CapabilityErrorKind,
    CapabilityExecutionResult, CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput,
    CapabilityProvenance, CapabilityStatus, CapabilityVersion, ContractValidator, EvidenceLedger,
    ExecutionJournal, ExecutionMode, ExecutionStatus, IdempotencyPolicy, PermissionCheckPort,
    PolicyGate, RiskLevel, SideEffect, StructuralValidator, TimeoutPolicy,
};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ErrorCategory, ExecutionId, Timestamp,
    WorkspaceId, error::code,
};
use modlattice_repository::{
    CapabilityRegistryRepository, EvidenceRepository, ExecutionRecord, ExecutionRepository, Page,
};
use modlattice_runtime::capability::{
    ExecutionCoordinator, SchemaContractValidator, SqliteEvidenceLedger, SqliteExecutionJournal,
    StaticHandlerResolver, persistent_registry,
};
use modlattice_storage_sqlite::SqliteStore;
use serde_json::{Value, json};

const CAPABILITY: &str = "model.revision.create";
const HANDLER: &str = "svc.contract.probe.v1";
const VERSION: &str = "1.0.0";

/// 一份把「结构级子集」与「引擎级判定」区分开的契约。
///
/// 五类声明里只有 `type` / 顶层 `required` 会被子集看到，其余四类（enum、minLength、
/// maximum、additionalProperties）与嵌套 `required` 只有真接上引擎才可能被执行。
fn contract() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["model_type", "title"],
        "properties": {
            "model_type": { "type": "string", "enum": ["taskflow.project", "taskflow.task"] },
            "title": { "type": "string", "minLength": 3 },
            "priority": { "type": "integer", "minimum": 1, "maximum": 5 },
            "spec": {
                "type": "object",
                "additionalProperties": false,
                "required": ["owner"],
                "properties": { "owner": { "type": "string" } }
            }
        }
    })
}

/// 一份语法上就编译不了的契约（`type` 取了不存在的取值）。
fn broken_contract() -> Value {
    json!({
        "type": "object",
        "required": ["model_type"],
        "properties": { "model_type": { "type": "no-such-type" } }
    })
}

// ────────────────────────────── 临时数据目录 ──────────────────────────────

static SEQ: AtomicU64 = AtomicU64::new(0);

/// 一次性数据目录，Drop 时递归删除。
struct Sandbox(PathBuf);

impl Sandbox {
    fn new(tag: &str) -> Self {
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        // 目录名带进程号：`cargo test --workspace` 并行拉起多个测试二进制，`SEQ` 是**进程内**
        // 静态量，不含 pid 时不同进程会算出同名目录、同时在同一个 `repo.db` 上跑迁移，
        // 后到一方撞上已存在的表（B12-A7-6 已就 taskflow 夹具修过，本文件同源收敛）。
        let path = std::env::temp_dir().join(format!(
            "modlattice-f6-contract-{}-{tag}-{seq}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path)
            .unwrap_or_else(|error| panic!("临时目录不可建 {}：{error}", path.display()));
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        if std::fs::remove_dir_all(&self.0).is_err() {
            eprintln!("临时目录清理失败：{}", self.0.display());
        }
    }
}

// ────────────────────────────── Handler ──────────────────────────────

/// 只计数：本文件关心的是「有没有抵达 Handler」，不是产物内容。
struct CountingHandler {
    calls: Arc<AtomicU32>,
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
        _input: CapabilityInput,
    ) -> Result<CapabilityOutput, CapabilityError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        // 对象形态的输出契约（IMPL-07 §6.3）：构造本身可失败，故直接透传 Result。
        CapabilityOutput::object(json!({ "revision_id": "revision-probe" }))
    }
}

// ────────────────────────────── 装配夹具 ──────────────────────────────

struct Harness {
    store: Arc<SqliteStore>,
    execution: CapabilityExecutionService,
    calls: Arc<AtomicU32>,
    workspace: WorkspaceId,
    actor: ActorId,
    correlation: CorrelationId,
    /// 放在最后声明且以 `_` 命名：它唯一的职责是随夹具析出时清掉数据目录（Drop 生效即可，
    /// 不需要被读到）。
    _sandbox: Sandbox,
}

impl Harness {
    /// 真实 SQLite + 指定契约校验器 + 指定输入契约，推进到 ACTIVE。
    fn assembled(tag: &str, validator: Arc<dyn ContractValidator>, input_schema: Value) -> Self {
        let sandbox = Sandbox::new(tag);
        let store = Arc::new(SqliteStore::open(sandbox.path()).expect("真实 SQLite 必然可开"));
        let registry =
            persistent_registry(Arc::clone(&store) as Arc<dyn CapabilityRegistryRepository>);
        let journal = Arc::new(SqliteExecutionJournal::new(
            Arc::clone(&store) as Arc<dyn ExecutionRepository>
        ));
        let ledger = Arc::new(SqliteEvidenceLedger::new(
            Arc::clone(&store) as Arc<dyn EvidenceRepository>
        ));
        let authorizer: Arc<dyn PermissionCheckPort> = Arc::new(PolicyGate::new());
        let coordinator = ExecutionCoordinator::builder(
            registry,
            Arc::new(StaticHandlerResolver::new()),
            Arc::clone(&journal) as Arc<dyn ExecutionJournal>,
            Arc::clone(&ledger) as Arc<dyn EvidenceLedger>,
            authorizer,
        )
        .contracts(validator)
        .build()
        .expect("端口齐备必然可装配");

        let calls = Arc::new(AtomicU32::new(0));
        let definition = CapabilityDefinition::builder(
            CapabilityId::parse(CAPABILITY).unwrap(),
            "契约校验差分探针",
            "实施专用能力，映射待评审（docs/decisions/capability-mapping.md §1）",
            CapabilityCategory::Model,
        )
        .version(CapabilityVersion::parse(VERSION).unwrap())
        .input_schema(input_schema)
        .output_schema(json!({ "type": "object", "required": ["revision_id"] }))
        .risk_level(RiskLevel::R1)
        .permission_requirement("model:revision-create")
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(IdempotencyPolicy::RequestKey)
        .side_effect(SideEffect::ModelMutation)
        .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
        .status(CapabilityStatus::Draft)
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build()
        .unwrap();
        let handler = Arc::new(CountingHandler {
            calls: Arc::clone(&calls),
        });
        coordinator
            .publish(&definition, handler as Arc<dyn CapabilityHandler>)
            .expect("合规定义必然可登记");

        let registration = CapabilityRegistrationService::new(Arc::clone(coordinator.registry()));
        registration
            .transition(
                &CapabilityId::parse(CAPABILITY).unwrap(),
                CapabilityVersion::parse(VERSION).unwrap(),
                CapabilityStatus::Draft,
                CapabilityStatus::Registered,
            )
            .expect("Draft -> Registered 合法");
        registration
            .activate(
                &CapabilityId::parse(CAPABILITY).unwrap(),
                CapabilityVersion::parse(VERSION).unwrap(),
            )
            .expect("Registered -> Active 合法");

        Self {
            execution: CapabilityExecutionService::new(Arc::clone(coordinator.executor())),
            store,
            calls,
            workspace: WorkspaceId::new(EntityId::now_v7()),
            actor: ActorId::new(EntityId::now_v7()),
            correlation: CorrelationId::new(EntityId::now_v7()),
            _sandbox: sandbox,
        }
    }

    /// 走应用服务这条唯一被允许的入口（ADR-005）；每次调用换键，避免幂等短路掩盖判定差异。
    fn execute(&self, tag: &str, body: Value) -> CapabilityExecutionResult {
        self.execution
            .execute(
                &modlattice_kernel::ExecutionContext::start(
                    self.actor,
                    ActorType::User,
                    self.workspace,
                    self.correlation,
                ),
                CAPABILITY,
                VERSION,
                body,
                Some(format!("key-{tag}")),
            )
            .expect("拒绝与失败都是执行结论，不是调用异常")
    }

    fn record(&self, execution_id: ExecutionId) -> ExecutionRecord {
        ExecutionRepository::get(&*self.store, execution_id)
            .unwrap()
            .expect("执行记录必须可审计")
    }

    fn evidence_rows(&self, execution_id: ExecutionId) -> usize {
        EvidenceRepository::list_for_execution(&*self.store, execution_id)
            .unwrap()
            .len()
    }

    fn calls(&self) -> u32 {
        self.calls.load(Ordering::SeqCst)
    }
}

/// 取拒绝原因（`Rejected` 结论必须自带原因，§6.3）。
fn reason(result: &CapabilityExecutionResult) -> CapabilityError {
    result.error.clone().expect("被拒的执行必须带原因")
}

// ────────────────────────────── 验收 2：差分 ──────────────────────────────

/// 引擎拦下结构级子集漏掉的四类声明——同一输入在两套装配下结论相反。
#[test]
fn engine_blocks_violations_the_structural_subset_misses() {
    let loose = Harness::assembled("loose", Arc::new(StructuralValidator::new()), contract());
    let strict = Harness::assembled(
        "strict",
        Arc::new(SchemaContractValidator::new()),
        contract(),
    );
    let probe = SchemaContractValidator::new();

    let violations: &[(&str, Value)] = &[
        (
            "enum 未声明的取值",
            json!({"model_type": "taskflow.secret", "title": "合规标题"}),
        ),
        (
            "minLength 不足",
            json!({"model_type": "taskflow.task", "title": "ab"}),
        ),
        (
            "maximum 越界",
            json!({"model_type": "taskflow.task", "title": "合规标题", "priority": 9}),
        ),
        (
            "additionalProperties 禁止的多余键",
            json!({"model_type": "taskflow.task", "title": "合规标题", "scope": "tenant-2"}),
        ),
        (
            "嵌套 required 缺失",
            json!({"model_type": "taskflow.task", "title": "合规标题", "spec": {}}),
        ),
    ];

    for (index, (declared, body)) in violations.iter().enumerate() {
        // 前提核对：这条差分必须真的是「子集放行、引擎拦下」。若子集也拦下，
        // 该用例对验收 2 就没有说服力（差分证据要求两侧结论确实不同）。
        assert!(
            !probe.structural_also_rejects(&contract(), body),
            "「{declared}」被结构级子集也判失败，换引擎不构成增量证据"
        );

        let accepted = loose.execute(&format!("loose-{index}"), body.clone());
        assert_eq!(
            accepted.status,
            ExecutionStatus::Succeeded,
            "「{declared}」在结构级子集下被判通过——正是子集冒充 Schema 校验的后果"
        );

        let rejected = strict.execute(&format!("strict-{index}"), body.clone());
        assert_eq!(
            rejected.status,
            ExecutionStatus::Rejected,
            "「{declared}」违反契约声明，引擎必须拦下"
        );
        let error = reason(&rejected);
        assert_eq!(error.kind(), CapabilityErrorKind::SchemaValidationFailed);
        assert_eq!(error.code(), code::SCHEMA_VALIDATION_FAILED);
        assert_eq!(error.category(), ErrorCategory::Validation);
        // 执行器追加的 validator 标注要能看出判定者是引擎接线，不是结构级子集。
        assert!(
            error
                .details()
                .iter()
                .any(|detail| detail == "validator=json-schema-contract"),
            "诊断必须点名判定层：{:?}",
            error.details()
        );
        assert!(rejected.output.is_none(), "契约不符不得产出结论体");
    }

    // 抵达 Handler 的次数是这套差分最直接的副作用口径。
    assert_eq!(
        loose.calls(),
        violations.len() as u32,
        "子集放行的每一次都真的产生了业务副作用"
    );
    assert_eq!(
        strict.calls(),
        0,
        "引擎拦下的输入一律不得进 Handler（与验收 5 同向）"
    );

    // 委托的引擎确实是 ADR-003/ADR-018 指认的那个，不是自己另写一套判定。
    assert_eq!(probe.inner_engine(), "jsonschema-2020-12");

    // 被拒的一侧库里既无证据、也没有把输入摘要冒充成输出摘要。
    let rows = ExecutionRepository::list_by_capability(&*strict.store, CAPABILITY, Page::first())
        .unwrap()
        .items;
    assert_eq!(rows.len(), violations.len());
    for row in &rows {
        assert_eq!(row.status, ExecutionStatus::Rejected);
        assert_eq!(
            row.error_code.as_deref(),
            Some(code::SCHEMA_VALIDATION_FAILED)
        );
        assert!(row.output_digest.is_none());
        assert_eq!(strict.evidence_rows(row.execution_id), 0);
    }
}

/// 已声明的结构层面，引擎与子集给出同样的结论：换接线不放宽也不改变既有语义。
#[test]
fn engine_and_structural_validator_agree_on_declared_structure() {
    let loose = Harness::assembled(
        "agree_loose",
        Arc::new(StructuralValidator::new()),
        contract(),
    );
    let strict = Harness::assembled(
        "agree_strict",
        Arc::new(SchemaContractValidator::new()),
        contract(),
    );
    let probe = SchemaContractValidator::new();

    // 两侧都该拦的：缺必填、字段类型不符。
    let rejected_cases: &[(&str, Value)] = &[
        ("缺必填 title", json!({"model_type": "taskflow.task"})),
        (
            "model_type 类型不符",
            json!({"model_type": 42, "title": "合规标题"}),
        ),
    ];
    for (index, (declared, body)) in rejected_cases.iter().enumerate() {
        assert!(
            probe.structural_also_rejects(&contract(), body),
            "「{declared}」本属结构级子集覆盖面，两侧都应判失败"
        );
        let tag = format!("agree-{index}");
        let by_structural = loose.execute(&tag, body.clone());
        let by_engine = strict.execute(&tag, body.clone());
        assert_eq!(
            by_structural.status,
            ExecutionStatus::Rejected,
            "「{declared}」结构级子集判失败"
        );
        assert_eq!(
            by_engine.status,
            ExecutionStatus::Rejected,
            "「{declared}」换引擎后结论必须一致"
        );
        assert_eq!(
            reason(&by_engine).code(),
            reason(&by_structural).code(),
            "同一缺陷在两套装配下必须给出同一个稳定码"
        );
    }

    // 两侧都该放的：完全合规的输入。
    let compliant = json!({
        "model_type": "taskflow.task",
        "title": "合规标题",
        "priority": 3,
        "spec": { "owner": "team-a" }
    });
    assert_eq!(
        loose.execute("agree-ok-loose", compliant.clone()).status,
        ExecutionStatus::Succeeded
    );
    assert_eq!(
        strict.execute("agree-ok-strict", compliant).status,
        ExecutionStatus::Succeeded,
        "接入引擎不得把合规输入误判为不符（否则是回退而非增强）"
    );
    assert_eq!(strict.calls(), 1);
}

/// 契约自身编译不了 = 登记方的缺陷，不得伪装成调用方的参数错误。
#[test]
fn broken_contract_is_dependency_failure_not_caller_error() {
    // 启动自检口径：预热就应该发现契约不可编译（不留到第一次调用才炸）。
    let probe = SchemaContractValidator::new();
    let warm_up = probe.prepare(&broken_contract());
    assert!(
        matches!(
            warm_up,
            Err(ref error) if error.kind() == CapabilityErrorKind::DependencyUnavailable
        ),
        "预热必须把不可编译的契约报成依赖缺陷：{warm_up:?}"
    );

    let harness = Harness::assembled(
        "broken",
        Arc::new(SchemaContractValidator::new()),
        broken_contract(),
    );
    let result = harness.execute(
        "broken",
        json!({ "model_type": "taskflow.task", "title": "合规标题" }),
    );
    assert_eq!(result.status, ExecutionStatus::Rejected);
    let error = reason(&result);
    assert_eq!(error.kind(), CapabilityErrorKind::DependencyUnavailable);
    assert_eq!(error.code(), code::RESOURCE_UNAVAILABLE);
    assert_eq!(error.category(), ErrorCategory::Dependency);
    assert_ne!(
        error.code(),
        code::SCHEMA_VALIDATION_FAILED,
        "契约缺陷报成输入违规会把调用方引向错误的修正方向"
    );
    assert!(
        error.details().iter().any(|detail| detail == "$.schema"),
        "定位必须指向契约自身：{:?}",
        error.details()
    );
    assert_eq!(harness.calls(), 0, "判定者不可用时不得照常执行");

    // 缺陷结论同样落库可审计。
    let record = harness.record(result.execution_id);
    assert_eq!(record.status, ExecutionStatus::Rejected);
    assert_eq!(
        record.error_code.as_deref(),
        Some(code::RESOURCE_UNAVAILABLE)
    );
}

/// 拒绝定位一律以 `/input` 为根：根级违规指到 `/input`，字段级指到 `/input/<字段>`。
#[test]
fn rejection_points_at_the_input_body() {
    let harness = Harness::assembled("path", Arc::new(SchemaContractValidator::new()), contract());

    let cases: &[(&str, Value, &str)] = &[
        // 引擎对「缺必填」报的是实例根（空 Pointer）→ 换算成 `/input`。
        ("缺必填", json!({"model_type": "taskflow.task"}), "/input"),
        (
            "字段级",
            json!({"model_type": "taskflow.task", "title": "ab"}),
            "/input/title",
        ),
        (
            "嵌套对象",
            json!({"model_type": "taskflow.task", "title": "合规标题", "spec": {}}),
            "/input/spec",
        ),
    ];

    for (index, (declared, body, expected)) in cases.iter().enumerate() {
        let result = harness.execute(&format!("path-{index}"), body.clone());
        assert_eq!(result.status, ExecutionStatus::Rejected, "「{declared}」");
        let error = reason(&result);
        // `contract_violation` 把定位串作为首条 detail，执行器再追加 validator 标注——
        // 顺序即约定：调用方取第一条就能指认改哪里。
        assert_eq!(
            error.details().first().map(String::as_str),
            Some(*expected),
            "「{declared}」的定位必须是可指认的输入路径"
        );
        assert!(
            error.message().contains(expected),
            "消息正文也要带上定位，便于只看 message 的适配器给出反馈：{}",
            error.message()
        );
    }

    assert_eq!(harness.calls(), 0);
    // 时间戳字段留痕：拒绝同样是有时间的历史事实（§11.1）。
    let rows = ExecutionRepository::list_by_capability(&*harness.store, CAPABILITY, Page::first())
        .unwrap()
        .items;
    assert_eq!(rows.len(), cases.len());
    assert!(
        rows.iter().all(|row| row.completed_at.is_some()),
        "REJECTED 记录必须带完成时间"
    );
    assert!(
        rows.iter()
            .all(|row| row.started_at <= Timestamp::now_utc())
    );
}
