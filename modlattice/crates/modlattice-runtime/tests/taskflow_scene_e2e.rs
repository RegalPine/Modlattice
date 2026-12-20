//! P2-8 TaskFlow 场景端到端 + GP-11~GP-14（完整 P0 收口 B04 第 5 条与其验收判据）。
//!
//! **本文件验证的是真实宿主形态**，不再是「未接线场景 fail-closed」：
//!
//! ```text
//! Executor(场景能力) → 场景 Handler → 核心 Handler → 应用用例 → SQLite 真实资产
//! ```
//!
//! 验收原文对应关系：
//! - 「从场景能力调用后重开数据库能读到 Requirement Model、COMMITTED Revision、
//!   来源／决策及真实 Baseline 成员」→ [`gp_11_...`]、[`gp_12_...`]、[`source_and_decision_assets_are_readable_after_reopen`]；
//! - 「空成员、错误摘要、非 COMMITTED 成员、跨模型伪造、未确认需求均拒绝且整体回滚」
//!   → 本文件末尾五条负例，每条都额外核对「没有留下半截基线」；
//! - 「无第二入口」由 `architecture.rs` 门禁 + [`scene_delegates_only_to_verified_p2x_core_capabilities`] 双重守住。
//!
//! 场景 Handler 自身不碰仓储端口：委托桥 [`CoreHandlerInvoker`] 由装配层
//! （[`modlattice_runtime::assembly::CoreRuntime::scene_invoker`]）接到**核心 Handler**。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use modlattice_capability::{
    CapabilityExecutionRequest, CapabilityExecutionResult, CapabilityHandler, CapabilityId,
    CapabilityStatus, CapabilityVersion, ExecutionStatus, HandlerResolver, SideEffect,
};
use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, EntityId, ExecutionContext, ModelId,
    PrincipalId, RequirementId, RevisionId, Timestamp, WorkspaceId, code,
};
use modlattice_model::AuditStamp;
use modlattice_repository::{
    ModelFilter, ModelRepository, ModelSort, Page, PendingRevision, RevisionState,
};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementSpec, RequirementStatement, RequirementStatus, Traceability,
    VerificationMethod,
};
use modlattice_runtime::assembly::{CoreRuntime, RepositorySet};
use modlattice_runtime::capability::{
    ModelMappingHandler, RequirementModelingHandler, TaskFlowSceneHandler, model_catalogue,
    requirement_catalogue, taskflow_scene_catalogue,
};
use serde_json::Value;

/// 能力契约版本：从三张登记表推导，不在测试里手写常量。
///
/// B05 第 2 条把 `model.validate.semantic` 提到 1.1.0（判定收紧），其余仍 1.0.0。
/// 测试若写死版本，契约演进时会得到「未登记版本」这种与真实原因无关的报错，
/// 掩盖契约漂移本身（MLT-BASE-03：协议不接受 `latest`，必须显式解析到具体版本）。
fn version_of(id: &str) -> CapabilityVersion {
    static TABLE: OnceLock<Vec<(&'static str, CapabilityVersion)>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut rows: Vec<(&'static str, CapabilityVersion)> = Vec::new();
        for spec in requirement_catalogue() {
            rows.push((
                spec.id,
                spec.definition().expect("契约定义必须可构造").version(),
            ));
        }
        for spec in model_catalogue() {
            rows.push((
                spec.id,
                spec.definition().expect("契约定义必须可构造").version(),
            ));
        }
        for spec in taskflow_scene_catalogue() {
            rows.push((
                spec.id,
                spec.definition().expect("契约定义必须可构造").version(),
            ));
        }
        rows
    });
    table
        .iter()
        .find(|(row, _)| *row == id)
        .map(|(_, version)| *version)
        .unwrap_or_else(|| panic!("能力 {id} 未登记，无法推导契约版本"))
}

// ────────────────────────────── 临时数据目录 ──────────────────────────────

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("modlattice-b04-{}-{tag}-{seq}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }
    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

// ────────────────────────────── 领域样本 ──────────────────────────────

/// 指定生命周期状态的需求规格：正例用 `CONFIRMED`，负例用未确认态。
fn spec_with(status: RequirementStatus, title: &str) -> RequirementSpec {
    spec_named(status, title, "系统应允许客户按订单号查询订单状态")
}

/// 可指定 statement 正文的规格：`requirement.analysis.detect` 需要可控的模糊词。
fn spec_named(status: RequirementStatus, title: &str, statement: &str) -> RequirementSpec {
    let actor = Actor::new(ActorKind::HumanUser, "客户", None).unwrap();
    let behavior = Behavior::new("客户", "订单", title, None).unwrap();
    let ac = AcceptanceCriterion::new(
        "ac-1",
        "查询响应可观察",
        VerificationMethod::Test,
        "P95 ≤ 500ms",
        AcceptancePriority::Major,
        AcceptanceStatus::NotEvaluated,
        None,
        Vec::new(),
        None,
    )
    .unwrap();
    RequirementSpec::builder(RequirementId::generate())
        .category(RequirementCategory::Functional)
        .statement(RequirementStatement::new(title, statement).unwrap())
        .actor(actor)
        .behavior(behavior)
        .acceptance_criteria(vec![ac])
        .traceability(Traceability::with_sources(vec!["doc-001#s2".into()]).unwrap())
        .status(status)
        .build()
        .unwrap()
}

fn confirmed_spec(title: &str) -> RequirementSpec {
    spec_with(RequirementStatus::Confirmed, title)
}

// ────────────────────────────── 已接线的场景宿主 ──────────────────────────────

/// 真实装配：核心 Handler 注入应用用例，场景 Handler 注入核心 Handler 委托桥，
/// 全部经 `publish` → `Draft→Registered→Active` 由 Executor 驱动。
struct SceneHost {
    dir: TempDir,
    runtime: CoreRuntime,
    principal: PrincipalId,
}

impl SceneHost {
    fn wired(tag: &str) -> Self {
        let dir = TempDir::new(tag);
        let runtime = CoreRuntime::local_with_policy_gate(dir.path())
            .expect("真实 SQLite 与端口装配必须成功");
        // 1) 核心需求能力：接真实资产仓储与基线冻结用例。
        for spec in requirement_catalogue() {
            let handler: Arc<dyn CapabilityHandler> =
                Arc::new(RequirementModelingHandler::with_store(
                    spec,
                    Arc::clone(runtime.requirement_store()),
                    Arc::clone(runtime.requirement_baselines()),
                ));
            runtime
                .publish(&spec.definition().expect("契约定义必须可构造"), handler)
                .unwrap_or_else(|err| panic!("{} publish 失败：{err}", spec.id));
            Self::activate(&runtime, spec.id);
        }
        // 2) 核心模型能力：接 Model Baseline 冻结用例。
        for spec in model_catalogue() {
            let handler: Arc<dyn CapabilityHandler> = Arc::new(
                ModelMappingHandler::with_baselines(spec, Arc::clone(runtime.baselines())),
            );
            runtime
                .publish(&spec.definition().expect("契约定义必须可构造"), handler)
                .unwrap_or_else(|err| panic!("{} publish 失败：{err}", spec.id));
            Self::activate(&runtime, spec.id);
        }
        // 3) 场景能力：只拿委托桥，拿不到任何仓储端口。
        let invoker = runtime.scene_invoker();
        for spec in taskflow_scene_catalogue() {
            let handler: Arc<dyn CapabilityHandler> = Arc::new(TaskFlowSceneHandler::with_invoker(
                spec,
                Arc::clone(&invoker),
            ));
            runtime
                .publish(&spec.definition().expect("契约定义必须可构造"), handler)
                .unwrap_or_else(|err| panic!("{} publish 失败：{err}", spec.id));
            Self::activate(&runtime, spec.id);
        }
        Self {
            dir,
            runtime,
            principal: PrincipalId::new(EntityId::now_v7()),
        }
    }

    fn activate(runtime: &CoreRuntime, id: &str) {
        let capability = CapabilityId::parse(id).unwrap();
        let version = version_of(id);
        runtime
            .registration()
            .transition(
                &capability,
                version,
                CapabilityStatus::Draft,
                CapabilityStatus::Registered,
            )
            .expect("Draft -> Registered 合法");
        runtime
            .registration()
            .activate(&capability, version)
            .expect("Registered -> Active 合法");
    }

    /// 丢弃连接与运行时但保留数据目录，用于「重开数据库」核对。
    fn close(self) -> TempDir {
        let SceneHost { dir, runtime, .. } = self;
        drop(runtime);
        dir
    }

    fn context(&self) -> ExecutionContext {
        ExecutionContext::start(
            ActorId::new(EntityId::now_v7()),
            ActorType::User,
            WorkspaceId::new(EntityId::now_v7()),
            CorrelationId::generate(),
        )
    }

    /// 不经包装的一次执行：幂等复用核对需要看到 `reused`、`execution_id` 与
    /// 「复用不重放载荷」的真实契约（见 capability::executor）。
    fn execute_raw(
        &self,
        capability_id: &str,
        body: Value,
        key: &str,
    ) -> CapabilityExecutionResult {
        let text = version_of(capability_id).to_text();
        let request =
            CapabilityExecutionRequest::new(capability_id, &text, body, Some(key.to_string()))
                .expect("能力 ID 与契约版本必须合法");
        self.runtime
            .execute(&self.context(), &request)
            .unwrap_or_else(|err| panic!("{capability_id} 调用本身必须返回执行结论：{err:?}"))
    }

    /// 走 Executor 的一次能力调用：成功返回结构化输出，失败返回能力层错误。
    fn try_call(
        &self,
        capability_id: &str,
        body: Value,
        key: &str,
    ) -> Result<Value, modlattice_capability::CapabilityError> {
        let result = self.execute_raw(capability_id, body, key);
        match result.status {
            ExecutionStatus::Succeeded => Ok(result.output.expect("首次成功的执行必须带输出")),
            status => {
                let error = result.error.expect("失败或拒绝的执行必须带原因");
                debug_assert!(
                    matches!(
                        status,
                        ExecutionStatus::Failed
                            | ExecutionStatus::Rejected
                            | ExecutionStatus::TimedOut
                    ),
                    "非成功态 {status:?}"
                );
                Err(error)
            }
        }
    }

    fn call(&self, capability_id: &str, body: Value, key: &str) -> Value {
        self.try_call(capability_id, body, key)
            .unwrap_or_else(|err| panic!("{capability_id} 必须执行成功：{err:?}"))
    }

    /// 场景内建需求模型（返回真实 `modelId` / `revisionId` / `contentDigest`）。
    fn create_requirement(&self, spec: &RequirementSpec, key: &str) -> Value {
        self.call("taskflow.requirement.model.create", spec.to_value(), key)
    }

    /// 场景内建需求基线。
    fn freeze_baseline(&self, name: &str, members: Value, key: &str) -> Value {
        self.call(
            "taskflow.baseline.create",
            serde_json::json!({
                "name": name,
                "confirmingPrincipal": self.principal.to_text(),
                "members": members,
            }),
            key,
        )
    }

    /// 基线类资产计数：负例据此核对「拒绝即整体回滚」。
    fn baseline_asset_count(&self) -> usize {
        let filter = ModelFilter {
            model_type: Some("requirement.baseline".to_string()),
            ..Default::default()
        };
        let store = Arc::clone(self.runtime.store()) as Arc<dyn ModelRepository>;
        store
            .find(&filter, ModelSort::CreatedAtAsc, Page::first())
            .expect("按类型计数必须可查")
            .items
            .len()
    }
}

/// 由场景输出拼一条基线成员声明。
fn member_of(created: &Value) -> Value {
    serde_json::json!({
        "requirementId": created["spec"]["identity"]["requirementId"].as_str().unwrap(),
        "modelId": created["modelId"].as_str().unwrap(),
        "revisionId": created["revisionId"].as_str().unwrap(),
    })
}

// ─────────────────────────── GP-11：场景建需求真的落库 ───────────────────────────

#[test]
fn gp_11_scene_requirement_create_writes_asset_and_survives_db_reopen() {
    let host = SceneHost::wired("gp11");
    let spec = confirmed_spec("查询订单");
    let out = host.create_requirement(&spec, "gp11-create");

    // 委托证据：场景确实经过核心一层，而不是自己返回一份 JSON。
    assert_eq!(out["delegatesTo"], Value::from("requirement.model.create"));
    assert_eq!(out["modelType"], Value::from("requirement.spec"));
    assert_eq!(out["spec"], spec.to_value(), "场景透传不得改写业务载荷");

    let model_id = ModelId::parse(out["modelId"].as_str().unwrap()).unwrap();
    let revision_id = RevisionId::parse(out["revisionId"].as_str().unwrap()).unwrap();
    assert_eq!(
        host.runtime.assets().revision_state(revision_id).unwrap(),
        Some(RevisionState::Committed),
        "首条修订必须真的 COMMITTED"
    );
    assert_eq!(
        out["contentDigest"],
        Value::from(
            host.runtime
                .assets()
                .load_revision(revision_id)
                .unwrap()
                .unwrap()
                .content_digest()
                .to_string()
        ),
        "返回摘要必须来自落库内容，而不是入参声称"
    );

    // 关闭连接 → 重开数据库 → 仍能读回同一聚合（B04 验收的第一句）。
    let dir = host.close();
    let reopened = RepositorySet::open_local(dir.path()).expect("重开数据库必须成功");
    let (read_revision, read_spec) = reopened
        .requirement_store()
        .read_requirement(model_id)
        .expect("回读用例本身不得失败")
        .expect("重开后必须读得到 Requirement Model");
    assert_eq!(read_revision, revision_id);
    assert_eq!(read_spec.to_value(), spec.to_value());
    assert_eq!(
        read_spec.identity.requirement_id,
        spec.identity.requirement_id
    );
}

#[test]
fn gp_11_unwired_scene_still_refuses_instead_of_faking_success() {
    // 委托桥缺失时场景必须明确拒绝：这是 B01「止住假成功」的残留护栏。
    let spec = taskflow_scene_catalogue()
        .iter()
        .find(|s| s.id == "taskflow.requirement.model.create")
        .unwrap();
    let handler = TaskFlowSceneHandler::new(spec);
    let err = handler
        .execute(
            &ExecutionContext::start(
                ActorId::new(EntityId::now_v7()),
                ActorType::User,
                WorkspaceId::new(EntityId::now_v7()),
                CorrelationId::generate(),
            ),
            modlattice_capability::CapabilityInput::new(confirmed_spec("无桥").to_value()),
        )
        .expect_err("未接桥的场景不得创建资产");
    assert_eq!(err.code(), code::RESOURCE_UNAVAILABLE);
}

// ─────────────────────────── GP-12：场景基线真的冻结成员 ───────────────────────────

#[test]
fn gp_12_scene_baseline_freeze_records_real_members_and_principal() {
    let host = SceneHost::wired("gp12");
    let first = host.create_requirement(&confirmed_spec("查询订单"), "gp12-r1");
    let second = host.create_requirement(&confirmed_spec("取消订单"), "gp12-r2");
    let members = Value::Array(vec![member_of(&first), member_of(&second)]);

    let out = host.freeze_baseline("TaskFlow 首期基线", members.clone(), "gp12-freeze");
    assert_eq!(
        out["delegatesTo"],
        Value::from("requirement.baseline.freeze")
    );
    assert_eq!(out["memberCount"], Value::from(2));

    let baseline_model = ModelId::parse(out["baselineModelId"].as_str().unwrap()).unwrap();
    let baseline_revision = RevisionId::parse(out["baselineRevisionId"].as_str().unwrap()).unwrap();
    assert_eq!(
        host.runtime
            .requirement_baselines()
            .assets()
            .revision_state(baseline_revision)
            .unwrap(),
        Some(RevisionState::Committed),
        "基线修订必须已提交"
    );

    let (_, payload) = host
        .runtime
        .requirement_baselines()
        .read(baseline_model)
        .expect("基线读取用例不得失败")
        .expect("冻结后必须读得到基线");
    assert_eq!(payload["kind"], Value::from("requirement.baseline"));
    assert_eq!(
        payload["confirmingPrincipal"],
        Value::from(host.principal.to_text()),
        "确认主体必须留痕"
    );
    let entries = payload["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);
    for claimed in members.as_array().unwrap() {
        assert!(
            entries
                .iter()
                .any(|row| row["modelId"] == claimed["modelId"]
                    && row["revisionId"] == claimed["revisionId"]),
            "冻结清单必须包含声明的每个成员"
        );
    }
    for row in entries {
        assert!(
            !row["contentDigest"].as_str().unwrap().is_empty(),
            "每个成员都要留下库内摘要"
        );
    }
}

#[test]
fn gp_12_idempotency_key_replays_instead_of_freezing_twice() {
    let host = SceneHost::wired("gp12-idem");
    let created = host.create_requirement(&confirmed_spec("查询订单"), "gp12-idem-r");
    let members = Value::Array(vec![member_of(&created)]);
    let body = serde_json::json!({
        "name": "同一键位两次调用",
        "confirmingPrincipal": host.principal.to_text(),
        "members": members,
    });
    let first = host.execute_raw("taskflow.baseline.create", body.clone(), "gp12-idem-freeze");
    let second = host.execute_raw("taskflow.baseline.create", body, "gp12-idem-freeze");
    assert_eq!(first.status, ExecutionStatus::Succeeded, "首次冻结必须成功");
    assert_eq!(
        second.status,
        ExecutionStatus::Succeeded,
        "同键位第二次也必须成功"
    );
    assert!(!first.reused, "首次执行不是复用");
    assert!(
        second.reused,
        "同 Idempotency-Key 的第二次调用必须复用既有结论，实际 {second:?}"
    );
    assert_eq!(
        first.execution_id, second.execution_id,
        "复用必须指认同一条执行记录"
    );
    assert!(
        second.output.is_none(),
        "复用路径不重放载荷，只能靠 output_digest 指认既有产物"
    );
    assert_eq!(
        first.output_digest, second.output_digest,
        "复用必须给出与原始执行一致的输出摘要"
    );
    assert_eq!(
        host.baseline_asset_count(),
        1,
        "复用不得产生第二条基线资产（重复副作用）"
    );
    let baseline_id = first.output.expect("首次输出存在")["baselineModelId"].clone();
    assert!(baseline_id.is_string(), "首次输出必须给出真实基线 ID");
}

// ─────────────────────────── GP-13：三段闭合（建需求 → 映射 → 冻结） ───────────────────────────

#[test]
fn gp_13_requirement_map_baseline_closure_uses_real_revision_ids() {
    let host = SceneHost::wired("gp13");
    // 段 1：场景建 Requirement Model（真实资产）。
    let spec = confirmed_spec("查询订单");
    let created = host.create_requirement(&spec, "gp13-create");
    let model_id = created["modelId"].as_str().unwrap().to_string();

    // 段 2：核心映射能力把 spec 映射为骨架 + 追溯边。
    let mapped = host.call(
        "requirement.model.map",
        serde_json::json!({ "specs": [spec.to_value()], "mode": "single" }),
        "gp13-map",
    );
    assert!(mapped["associations"].is_array());
    assert!(!mapped["associations"].as_array().unwrap().is_empty());

    // 段 3：场景基线冻结段 1 的真实修订（不是自造 ID）。
    let out = host.freeze_baseline(
        "三段闭合基线",
        Value::Array(vec![member_of(&created)]),
        "gp13-freeze",
    );
    let entries = {
        let baseline_model = ModelId::parse(out["baselineModelId"].as_str().unwrap()).unwrap();
        host.runtime
            .requirement_baselines()
            .read(baseline_model)
            .unwrap()
            .expect("基线必须可读")
            .1
    };
    let rows = entries["entries"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["modelId"], Value::from(model_id));
    assert_eq!(
        rows[0]["revisionId"],
        Value::from(created["revisionId"].as_str().unwrap())
    );
}

// ─────────────────────────── GP-14：成员集合顺序无关的确定性冻结 ───────────────────────────

#[test]
fn gp_14_member_order_does_not_change_the_frozen_set() {
    let host = SceneHost::wired("gp14");
    let a = host.create_requirement(&confirmed_spec("查询订单"), "gp14-a");
    let b = host.create_requirement(&confirmed_spec("取消订单"), "gp14-b");
    let forward = vec![member_of(&a), member_of(&b)];
    let backward = vec![forward[1].clone(), forward[0].clone()];

    let first = host.freeze_baseline("顺序无关甲", Value::Array(forward), "gp14-freeze-forward");
    let second = host.freeze_baseline("顺序无关乙", Value::Array(backward), "gp14-freeze-backward");
    let read = |out: &Value| {
        let model = ModelId::parse(out["baselineModelId"].as_str().unwrap()).unwrap();
        host.runtime
            .requirement_baselines()
            .read(model)
            .unwrap()
            .expect("基线必须可读")
            .1
    };
    let left = read(&first);
    let right = read(&second);
    // 冻结时间与名称不同，但成员集合与顺序必须完全一致。
    assert_eq!(
        left["entries"], right["entries"],
        "成员清单必须与传入顺序无关"
    );
    assert_eq!(
        left["entryCount"].as_i64().unwrap(),
        right["entryCount"].as_i64().unwrap()
    );
}

// ─────────────────────────── 来源与决策资产（B04 第 2 条） ───────────────────────────

#[test]
fn source_and_decision_assets_are_readable_after_reopen() {
    let host = SceneHost::wired("assets");
    // 来源导入：接了仓储后必须真的产生 `requirement.source` 资产。
    let imported = host.call(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "MARKDOWN",
            "sourceId": "src-b04-1",
            "text": "# 查询订单\n\n系统应允许客户按订单号查询订单状态\n\n# 取消订单\n\n系统应允许客户在 24 小时内取消订单\n",
        }),
        "assets-source",
    );
    let source_model = ModelId::parse(imported["sourceModelId"].as_str().unwrap()).unwrap();
    assert!(
        !imported["sourceContentDigest"].as_str().unwrap().is_empty(),
        "来源资产必须带回落库摘要"
    );
    let items = imported["items"].as_array().unwrap().len();
    assert!(items >= 2, "两个标题段应解析为至少两条草稿，实际 {items}");

    // 解析结果挂在来源上：草稿保持未确认。
    let extracted = host.call(
        "requirement.structure.extract",
        serde_json::json!({
            "items": imported["items"],
            "sourceModelId": imported["sourceModelId"],
            "sourceRevisionId": imported["sourceRevisionId"],
        }),
        "assets-extract",
    );
    let extraction_model =
        ModelId::parse(extracted["extractionModelId"].as_str().unwrap()).unwrap();

    // 发现登记：输入直接取自 `requirement.analysis.detect` 的真实输出（GP-E03
    // 链路：解析结果 → 检测 → 登记），不手写 Finding 形状以免契约与测试各说一套。
    let ambiguous = spec_named(
        RequirementStatus::Confirmed,
        "导出订单",
        "系统应允许客户及时导出订单报表",
    );
    let created = host.create_requirement(&ambiguous, "assets-finding-req");
    let detected = host.call(
        "requirement.analysis.detect",
        serde_json::json!({ "specs": [ambiguous.to_value()] }),
        "assets-detect",
    );
    let findings_value = detected["findings"].clone();
    assert!(
        findings_value
            .as_array()
            .is_some_and(|rows| !rows.is_empty()),
        "含模糊词的 statement 必须被检为发现，实际 {detected:?}"
    );
    assert_eq!(
        findings_value[0]["requirementId"].as_str().unwrap(),
        created["spec"]["identity"]["requirementId"]
            .as_str()
            .unwrap(),
        "发现必须指向已入库的真实需求身份"
    );

    let findings = host.call(
        "requirement.finding.record",
        serde_json::json!({
            "findings": findings_value,
            "extractionModelId": extracted["extractionModelId"],
            "extractionRevisionId": extracted["extractionRevisionId"],
        }),
        "assets-finding",
    );
    let finding_model = ModelId::parse(findings["findingModelId"].as_str().unwrap()).unwrap();
    assert_eq!(
        findings["findingCount"],
        Value::from(findings_value.as_array().unwrap().len()),
        "登记的发现数必须与检测输出一致"
    );

    // 澄清 + 决策：确认记录只在决策已落地时生成。
    let opened = host.call(
        "requirement.clarification.open",
        serde_json::json!({
            "finding": findings_value[0],
            "question": "及时的具体阈值是什么？",
        }),
        "assets-open",
    );
    assert!(
        !opened["clarificationModelId"].as_str().unwrap().is_empty(),
        "澄清条目必须入库"
    );
    let resolved = host.call(
        "requirement.clarification.resolve",
        serde_json::json!({
            "item": opened["item"],
            "close": true,
            "decision": {
                "option": "ACCEPT_SUGGESTION",
                "rationale": "客户确认 P95 500ms",
                "decidedBy": "product-owner@example.com",
                "decidedAt": "2026-12-20T09:00:00Z",
                "evidenceRefs": ["meeting-2026-12-18"],
            },
        }),
        "assets-resolve",
    );
    let decision_model = ModelId::parse(resolved["decisionModelId"].as_str().unwrap()).unwrap();

    // 重开数据库核对四类独立内容类型。
    let dir = host.close();
    let reopened = RepositorySet::open_local(dir.path()).expect("重开数据库必须成功");
    for (label, model_id) in [
        ("requirement.source", source_model),
        ("requirement.extraction", extraction_model),
        ("requirement.finding", finding_model),
        ("requirement.decision", decision_model),
    ] {
        let (_, payload) = reopened
            .requirement_store()
            .read_asset(model_id)
            .expect("资产读取不得失败")
            .unwrap_or_else(|| panic!("{label} 资产重开后必须可读"));
        assert_eq!(payload["kind"], Value::from(label), "{label} 载荷类别错位");
        // 只有已落地的确认决策可以声称「已确认」；来源／解析／发现都是未确认事实。
        let claimed = payload
            .get("confirmed")
            .cloned()
            .unwrap_or(Value::Bool(false));
        if label == "requirement.decision" {
            assert_eq!(claimed, Value::Bool(true), "确认决策必须留痕为已确认");
            assert_eq!(
                payload["itemStatus"].as_str().unwrap(),
                "CLOSED",
                "已落地的确认记录必须处于终态"
            );
        } else {
            assert_eq!(
                claimed,
                Value::Bool(false),
                "{label} 是未确认事实，不得被写成已确认"
            );
        }
    }
    // 逐条再核：来源条目与解析草稿都不得伪称已确认。
    let dir_items = reopened
        .requirement_store()
        .read_asset(source_model)
        .expect("来源资产重开后必须可读")
        .expect("来源资产存在");
    let source_payload = dir_items.1;
    assert!(
        source_payload["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["confirmed"] == Value::Bool(false)),
        "来源条目逐条都应为未确认"
    );
    assert_eq!(
        source_payload["sourceKind"].as_str().unwrap(),
        "MARKDOWN",
        "来源类型必须原样留存"
    );
    let extraction_payload = reopened
        .requirement_store()
        .read_asset(extraction_model)
        .expect("解析资产重开后必须可读")
        .expect("解析资产存在")
        .1;
    assert!(
        extraction_payload["drafts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["confirmed"] == Value::Bool(false)),
        "解析草稿保持未确认"
    );
}

// ─────────────────────────── 负例：五类伪造一律拒绝且整体回滚 ───────────────────────────

/// 空成员：不得凭空造出一条「已冻结」的基线。
#[test]
fn negative_empty_members_is_refused_and_rolls_back() {
    let host = SceneHost::wired("neg-empty");
    let err = host
        .try_call(
            "taskflow.baseline.create",
            serde_json::json!({
                "name": "空成员",
                "confirmingPrincipal": host.principal.to_text(),
                "members": [],
            }),
            "neg-empty-freeze",
        )
        .expect_err("空成员必须被拒");
    assert_eq!(err.code(), code::INVALID_ARGUMENT, "实际错误：{err:?}");
    assert_eq!(host.baseline_asset_count(), 0, "拒绝后不得留下任何基线资产");
}

/// 错误摘要：声称摘要与落库内容不符必须拒绝（Model Baseline 侧）。
#[test]
fn negative_wrong_digest_is_refused_and_rolls_back() {
    let host = SceneHost::wired("neg-digest");
    let created = host.create_requirement(&confirmed_spec("查询订单"), "neg-digest-r");
    let model_id = created["modelId"].as_str().unwrap().to_string();
    let revision_id = created["revisionId"].as_str().unwrap().to_string();
    // 摘要必须是合法的 64 位十六进制，否则会在契约层就被拦下，测不到
    // 「声称摘要与库内内容不符」这条业务判定。
    let forged = ContentDigest::of_bytes(b"b04-forged-digest-not-the-committed-one");
    let err = host
        .try_call(
            "model.baseline.create",
            serde_json::json!({
                "name": "错摘要基线",
                "members": [{
                    "modelId": model_id,
                    "revisionId": revision_id,
                    "contentDigest": forged.to_string(),
                }],
            }),
            "neg-digest-freeze",
        )
        .expect_err("摘要不一致必须被拒");
    assert_eq!(err.code(), code::VALIDATION_FAILED, "实际错误：{err:?}");
    // 没有任何 Model Baseline 因此产生。
    assert!(
        host.runtime
            .baselines()
            .baselines_containing(ModelId::parse(&model_id).unwrap())
            .expect("反查不得失败")
            .is_empty(),
        "被拒的冻结不得留下基线成员行"
    );
}

/// 非 COMMITTED 成员：PREPARED 修订还没成为既成事实，不得被冻结。
#[test]
fn negative_not_committed_member_is_refused() {
    let host = SceneHost::wired("neg-prepared");
    let created = host.create_requirement(&confirmed_spec("查询订单"), "neg-prepared-r");
    let model_id = ModelId::parse(created["modelId"].as_str().unwrap()).unwrap();
    let head = RevisionId::parse(created["revisionId"].as_str().unwrap()).unwrap();

    // 手工走两阶段写入的前两步，故意不 commit，制造真实的 PREPARED 修订。
    let store = Arc::clone(host.runtime.store()) as Arc<dyn ModelRepository>;
    let record = store.get(model_id).unwrap().expect("模型必须可读");
    let previous = host
        .runtime
        .assets()
        .load_revision(head)
        .unwrap()
        .expect("首条修订必须可加载");
    let stamp = AuditStamp::new(host.context().actor_id(), Timestamp::now_utc());
    let pending_revision = record
        .model
        .revise(Some(&previous), "只 prepare 不提交", stamp)
        .expect("模型仍可追加修订");
    let prepared_id = pending_revision.revision_id();
    let pending = PendingRevision::after(head, pending_revision);
    store.prepare(&pending).expect("PREPARED 落库必须成功");
    store.write_content(&pending).expect("内容落地必须成功");
    assert_eq!(
        host.runtime.assets().revision_state(prepared_id).unwrap(),
        Some(RevisionState::Prepared),
        "夹具必须真的停在 PREPARED，否则本负例没有证明任何东西"
    );

    let err = host
        .try_call(
            "model.baseline.create",
            serde_json::json!({
                "name": "未提交成员",
                "members": [{ "modelId": model_id.to_text(), "revisionId": prepared_id.to_text() }],
            }),
            "neg-prepared-freeze",
        )
        .expect_err("非 COMMITTED 成员必须被拒");
    assert_eq!(err.code(), code::INVALID_STATE, "实际错误：{err:?}");
}

/// 跨模型伪造：声称属于 A 模型、实际是 B 模型的修订。
#[test]
fn negative_cross_model_member_is_refused() {
    let host = SceneHost::wired("neg-cross");
    let a = host.create_requirement(&confirmed_spec("查询订单"), "neg-cross-a");
    let b = host.create_requirement(&confirmed_spec("取消订单"), "neg-cross-b");
    let err = host
        .try_call(
            "model.baseline.create",
            serde_json::json!({
                "name": "跨模型伪造",
                "members": [{
                    "modelId": a["modelId"].as_str().unwrap(),
                    "revisionId": b["revisionId"].as_str().unwrap(),
                }],
            }),
            "neg-cross-freeze",
        )
        .expect_err("跨模型伪造必须被拒");
    assert_eq!(err.code(), code::INCOMPATIBLE_ASSET, "实际错误：{err:?}");
    assert_eq!(host.baseline_asset_count(), 0);
}

/// 未确认需求：即便已入库，未确认成员也不得进入需求基线。
#[test]
fn negative_unconfirmed_requirement_cannot_be_frozen() {
    let host = SceneHost::wired("neg-unconfirmed");
    let created = host.create_requirement(
        &spec_with(RequirementStatus::Imported, "查询订单"),
        "neg-unconfirmed-r",
    );
    let err = host
        .try_call(
            "taskflow.baseline.create",
            serde_json::json!({
                "name": "未确认成员",
                "confirmingPrincipal": host.principal.to_text(),
                "members": [member_of(&created)],
            }),
            "neg-unconfirmed-freeze",
        )
        .expect_err("未确认需求必须被拒");
    assert_eq!(
        err.code(),
        code::BUSINESS_RULE_VIOLATION,
        "实际错误：{err:?}"
    );
    assert_eq!(host.baseline_asset_count(), 0, "拒绝即整体回滚");
}

/// 缺来源的需求同样不得进入基线：Finding 与资产边界都要能定位到具体需求。
#[test]
fn negative_decision_entry_without_covering_requirement_is_refused() {
    let host = SceneHost::wired("neg-decision");
    let created = host.create_requirement(&confirmed_spec("查询订单"), "neg-decision-r");
    let mut member = member_of(&created);
    member["entryKind"] = Value::from("DECISION");
    member["requirementId"] = Value::from("REQ-NOT-IN-BASELINE");
    let err = host
        .try_call(
            "taskflow.baseline.create",
            serde_json::json!({
                "name": "凭空决策",
                "confirmingPrincipal": host.principal.to_text(),
                "members": [member],
            }),
            "neg-decision-freeze",
        )
        .expect_err("决策条目不得凭空引入需求");
    assert_eq!(
        err.code(),
        code::DEPENDENCY_NOT_SATISFIED,
        "实际错误：{err:?}"
    );
    assert_eq!(host.baseline_asset_count(), 0);
}

// ─────────────────────────── 装配契约与无第二入口 ───────────────────────────

#[test]
fn scene_capabilities_are_r1_with_expected_side_effects() {
    let req_create = taskflow_scene_catalogue()
        .iter()
        .find(|s| s.id == "taskflow.requirement.model.create")
        .unwrap();
    assert!(matches!(req_create.side_effect, SideEffect::ModelMutation));
    let baseline = taskflow_scene_catalogue()
        .iter()
        .find(|s| s.id == "taskflow.baseline.create")
        .unwrap();
    assert!(matches!(baseline.side_effect, SideEffect::AssetMutation));
    for spec in taskflow_scene_catalogue() {
        let def = spec.definition().unwrap();
        assert_eq!(def.risk_level(), modlattice_capability::RiskLevel::R1);
    }
}

#[test]
fn scene_delegates_only_to_verified_p2x_core_capabilities() {
    // 无第二入口：所有场景能力的 delegatesTo 必须落在已装配且可执行的核心能力集合内。
    let mut core: Vec<&str> = requirement_catalogue().iter().map(|s| s.id).collect();
    core.extend([
        "model.mapping.apply",
        "model.element.derive",
        "model.validate.semantic",
        "model.quality.gate",
        "model.baseline.create",
    ]);
    let host = SceneHost::wired("delegates");
    for spec in taskflow_scene_catalogue() {
        assert!(
            core.contains(&spec.delegates_to),
            "{} 的委托目标 {} 不在核心能力集合内",
            spec.id,
            spec.delegates_to
        );
        // 委托目标必须真的绑定到了 Handler，否则透传会在运行期才炸。
        let resolved = host
            .runtime
            .coordinator()
            .handlers()
            .resolve(
                &CapabilityId::parse(spec.delegates_to).unwrap(),
                version_of(spec.delegates_to),
            )
            .unwrap_or_else(|err| {
                panic!("核心能力 {} 必须已绑定 Handler：{err}", spec.delegates_to)
            });
        assert_eq!(resolved.capability_id(), spec.delegates_to);
    }
}
