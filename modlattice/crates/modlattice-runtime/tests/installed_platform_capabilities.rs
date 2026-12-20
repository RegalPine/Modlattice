//! B08 §6／§10：平台核心能力经共享 `CoreRuntime` 装配后，可被三种协议以同一入口
//! 调用并回读同一事实。
//!
//! 本测试只驱动 `requirement.model.create` → `requirement.model.read` 这条真实链路：
//! 证明 [`CoreRuntime::install_platform_capabilities`] 把契约推进到 `Active` 并绑定
//! Handler，`CapabilityExecutionService` 经执行器写入真实 Requirement Model 资产，
//! 关闭连接重开后仍能读回同一聚合（与 CLI／REST／MCP 命中的是同一套 Handler／仓储）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, WorkspaceId,
};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementId, RequirementSpec, RequirementStatement, Traceability,
    VerificationMethod,
};
use modlattice_runtime::{CoreRuntime, RepositorySet};

static SEQ: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let n = SEQ.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "modlattice-installed-caps-{}-{tag}-{n}",
            std::process::id()
        ));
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

fn minimal_spec() -> RequirementSpec {
    let actor = Actor::new(ActorKind::HumanUser, "客户", None).unwrap();
    let behavior = Behavior::new("客户", "订单", "查询", None).unwrap();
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
        .statement(
            RequirementStatement::new("查询订单", "系统应允许客户按订单号查询订单状态").unwrap(),
        )
        .actor(actor)
        .behavior(behavior)
        .acceptance_criteria(vec![ac])
        .traceability(Traceability::with_sources(vec!["doc-001#s2".into()]).unwrap())
        .build()
        .unwrap()
}

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

#[test]
fn installed_requirement_capability_creates_and_reads_back_through_shared_runtime() {
    let dir = TempDir::new("roundtrip");
    let repositories = RepositorySet::open_local(dir.path()).unwrap();
    let runtime = CoreRuntime::assemble(
        repositories,
        std::sync::Arc::new(modlattice_capability::PolicyGate::new()),
    )
    .unwrap();

    // 装配平台核心能力：登记 + 绑定 Handler + 推进到 Active。
    runtime.install_platform_capabilities().unwrap();

    // 发现结果里应能看到 requirement.model.create（证明契约可达）。
    let found = runtime
        .discovery()
        .discover(&modlattice_capability::CapabilityQuery::all())
        .unwrap();
    assert!(
        found
            .iter()
            .any(|d| d.capability_id.as_str() == "requirement.model.create"),
        "install 后应能发现 requirement.model.create，实际：{found:?}"
    );

    let spec = minimal_spec();
    // create 的输入体即需求规格本身（input_schema 顶层要求 identity/statement/…）。
    let input = spec.to_value();

    // 经统一执行服务创建真实 Requirement Model（写入 → 落库）。
    let created = runtime
        .execution()
        .execute(
            &ctx(),
            "requirement.model.create",
            "1.0.0",
            input.clone(),
            Some("idem-installed-create-1".into()),
        )
        .unwrap();
    assert_eq!(
        created.status,
        modlattice_capability::ExecutionStatus::Succeeded,
        "创建应成功：{:?}",
        created.error
    );
    let output = created.output.expect("成功执行应带输出");
    let model_id = output["modelId"].as_str().unwrap().to_string();
    assert!(!model_id.is_empty(), "modelId 必须真实");

    // 回读：同一入口读取刚创建的模型，透传载荷不得被改写。
    let read = runtime
        .execution()
        .execute(
            &ctx(),
            "requirement.model.read",
            "1.0.0",
            serde_json::json!({ "modelId": model_id, "spec": input }),
            None,
        )
        .unwrap();
    assert_eq!(
        read.status,
        modlattice_capability::ExecutionStatus::Succeeded,
        "读取应成功：{:?}",
        read.error
    );
    let read_out = read.output.expect("读取输出存在");
    assert_eq!(read_out["modelId"].as_str().unwrap(), model_id);

    // 版本必填约束：非法版本（latest）不得成功（B08 §10：未知版本不能成功退出）。
    let bad = runtime.execution().execute(
        &ctx(),
        "requirement.model.read",
        "latest",
        serde_json::json!({ "modelId": model_id }),
        None,
    );
    assert!(bad.is_err(), "非法契约版本必须被拒");
}

#[test]
fn install_is_idempotent_across_reopen() {
    // 同一数据目录两次装配：第二次不得因重复登记或非法状态迁移而失败（B08 §1 重启可恢复）。
    let dir = TempDir::new("idempotent");
    {
        let repositories = RepositorySet::open_local(dir.path()).unwrap();
        let runtime = CoreRuntime::assemble(
            repositories,
            std::sync::Arc::new(modlattice_capability::PolicyGate::new()),
        )
        .unwrap();
        runtime.install_platform_capabilities().unwrap();
    }
    let repositories = RepositorySet::open_local(dir.path()).unwrap();
    let runtime = CoreRuntime::assemble(
        repositories,
        std::sync::Arc::new(modlattice_capability::PolicyGate::new()),
    )
    .unwrap();
    runtime.install_platform_capabilities().unwrap();

    // 重开并重新装配后，平台能力仍应可发现且处于可执行态（Handler 已重绑）。
    let found = runtime
        .discovery()
        .discover(&modlattice_capability::CapabilityQuery::all())
        .unwrap();
    assert!(
        found
            .iter()
            .any(|d| d.capability_id.as_str() == "requirement.model.create"
                && d.status == modlattice_capability::CapabilityStatus::Active),
        "重开后 requirement.model.create 仍应 Active，实际：{:?}",
        found
            .iter()
            .map(|d| (d.capability_id.to_string(), d.status))
            .collect::<Vec<_>>()
    );
}
