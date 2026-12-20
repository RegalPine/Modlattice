//! P2-1 U4：`requirement.*` 五条能力端到端集成测试。
//!
//! **测试边界**：
//! - **Handler 契约分派**（用例 1~7）：直接构造 `RequirementModelingHandler` + `CapabilityInput`，
//!   验证 Handler → 应用服务 → 领域对象的三段收敛（无 Mock）。
//! - **SQLite + 契约登记**（用例 8）：`SqliteStore::open` 真实文件库，验证五条能力
//!   可经 `ExecutionCoordinator::publish` 落到 `capability_definitions` 表且形态合规。
//! - **6 条 Validation Rule**（用例 9~12）：走 `ValidationRuleSet::for_layer(Semantic)`
//!   + `rule.evaluate(&instance, "$")` 直调，避免装配整条 `ValidationEngine` 生命周期。
//!
//! 完整的 `CapabilityExecutionService::execute(...)` 路径属阶段 2 出口判据的跨切片
//! 集成（需 `SchemaRepository` 侧先把 `requirement.schema.json` 落库取回稳定 `SchemaId`
//! 才能构造 `Model`；此步骤属装配 rootmain，不属测试夹具）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_capability::{
    CapabilityCategory, CapabilityHandler, CapabilityInput, PermissionCheckPort, PolicyGate,
    RiskLevel,
};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, Timestamp, WorkspaceId,
};
use modlattice_repository::{CapabilityRegistryRepository, RegisteredCapability};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementId, RequirementSpec, RequirementStatement, Traceability,
    VerificationMethod,
};
use modlattice_runtime::capability::{
    ExecutionCoordinator, SchemaContractValidator, SqliteEvidenceLedger, SqliteExecutionJournal,
    StaticHandlerResolver, persistent_registry, requirement,
};
use modlattice_schema::{Severity, ValidationIssue, ValidationLayer};
use modlattice_storage_sqlite::SqliteStore;

// ────────────────────────────── 临时数据目录 ──────────────────────────────

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("modlattice-p21-{}-{tag}-{seq}", std::process::id()));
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

fn spec_json() -> serde_json::Value {
    minimal_spec().to_value()
}

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

fn invoke(capability_id: &'static str, body: serde_json::Value) -> serde_json::Value {
    let spec = requirement::requirement_catalogue()
        .iter()
        .find(|s| s.id == capability_id)
        .unwrap_or_else(|| panic!("未登记能力：{capability_id}"));
    let handler = requirement::RequirementModelingHandler::new(spec);
    let out = handler
        .execute(&ctx(), CapabilityInput::new(body))
        .unwrap_or_else(|e| panic!("{capability_id} 执行失败：{e}"));
    out.into_value()
}

fn try_invoke(
    capability_id: &'static str,
    body: serde_json::Value,
) -> Result<serde_json::Value, modlattice_capability::CapabilityError> {
    let spec = requirement::requirement_catalogue()
        .iter()
        .find(|s| s.id == capability_id)
        .unwrap();
    let handler = requirement::RequirementModelingHandler::new(spec);
    handler
        .execute(&ctx(), CapabilityInput::new(body))
        .map(|o| o.into_value())
}

// ────────────────────────────── 用例 1~2：create / read ──────────────────────────────

#[test]
fn create_returns_canonicalized_spec() {
    // 本例只验契约投影部分：真实落库见 `create_persists_requirement_asset_and_reads_back`。
    let out = invoke(
        "requirement.model.read",
        serde_json::json!({
            "modelId": "0180f100-0000-7000-8000-000000000abc",
            "revisionId": "0180f100-0000-7000-8000-000000000def",
            "spec": spec_json(),
        }),
    );
    let spec = out.get("spec").cloned().unwrap();
    assert!(spec.get("acceptanceCriteria").is_some());
    assert!(spec.get("traceability").is_some());
    assert!(spec.get("identity").is_some());
}

/// 完整 P0 收口 B04 §1：创建能力必须真落库并可回读，不再以结构投影冒充创建。
#[test]
fn create_persists_requirement_asset_and_reads_back() {
    let dir = TempDir::new("create-asset");
    let repositories = modlattice_runtime::assembly::RepositorySet::open_local(dir.path()).unwrap();
    let spec_line = requirement::requirement_catalogue()
        .iter()
        .find(|s| s.id == "requirement.model.create")
        .unwrap();
    let handler = requirement::RequirementModelingHandler::with_store(
        spec_line,
        Arc::clone(repositories.requirement_store()),
        Arc::clone(repositories.requirement_baselines()),
    );
    let out = handler
        .execute(&ctx(), CapabilityInput::new(spec_json()))
        .expect("已接仓储的创建必须成功")
        .into_value();

    assert_eq!(out["modelType"].as_str().unwrap(), "requirement.spec");
    let model_id = out["modelId"].as_str().unwrap();
    let revision_id = out["revisionId"].as_str().unwrap();
    assert!(!model_id.is_empty() && !revision_id.is_empty());
    assert!(!out["contentDigest"].as_str().unwrap().is_empty());

    // 回读：同一库内读回的聚合必须与返回的 spec 逐字段一致。
    let (read_revision, read_spec) = repositories
        .requirement_store()
        .read_requirement(modlattice_kernel::ModelId::parse(model_id).unwrap())
        .unwrap()
        .expect("创建后必须能读回 Requirement Model");
    assert_eq!(read_revision.to_text(), revision_id);
    assert_eq!(read_spec.to_value(), out["spec"]);

    // 修订状态必须是 COMMITTED（B04 验收：重开数据库能读到 COMMITTED Revision）。
    assert_eq!(
        repositories
            .assets()
            .revision_state(modlattice_kernel::RevisionId::parse(revision_id).unwrap())
            .unwrap(),
        Some(modlattice_repository::RevisionState::Committed)
    );
}

/// B04 §1 负例：未注入仓储时创建能力明确拒绝，不返回假成功。
#[test]
fn create_without_store_refuses_instead_of_faking_success() {
    let err = try_invoke("requirement.model.create", spec_json())
        .expect_err("未接仓储的创建必须拒绝，不得以投影冒充落库");
    assert_eq!(
        err.code(),
        modlattice_kernel::error::code::RESOURCE_UNAVAILABLE,
        "拒绝语义未上浮：{err}"
    );
}

#[test]
fn read_projects_model_and_revision_identity() {
    let body = serde_json::json!({
        "modelId": "0180f100-0000-7000-8000-000000000abc",
        "revisionId": "0180f100-0000-7000-8000-000000000def",
        "spec": spec_json()
    });
    let out = invoke("requirement.model.read", body);
    assert_eq!(
        out["modelId"].as_str().unwrap(),
        "0180f100-0000-7000-8000-000000000abc"
    );
    assert_eq!(
        out["revisionId"].as_str().unwrap(),
        "0180f100-0000-7000-8000-000000000def"
    );
    assert!(out.get("spec").is_some());
}

// ────────────────────────────── 用例 3~4：update CAS ──────────────────────────────

#[test]
fn update_rejects_expected_revision_mismatch() {
    let head = "0180f100-0000-7000-8000-000000000b0b";
    let stale = "0180f100-0000-7000-8000-000000000c0c";
    let body = serde_json::json!({
        "modelId": "0180f100-0000-7000-8000-000000000abc",
        "currentRevision": head,
        "expectedRevision": stale,
        "spec": spec_json()
    });
    let err = try_invoke("requirement.model.update", body).expect_err("CAS 不一致必须失败");
    let text = err.to_string();
    assert!(
        text.contains("REVISION_CONFLICT") || text.contains("不一致"),
        "冲突语义未上浮：{text}"
    );
}

#[test]
fn update_matches_head_returns_new_spec_projection() {
    let head = "0180f100-0000-7000-8000-000000000b0b";
    let body = serde_json::json!({
        "modelId": "0180f100-0000-7000-8000-000000000abc",
        "currentRevision": head,
        "expectedRevision": head,
        "spec": spec_json()
    });
    let out = invoke("requirement.model.update", body);
    assert!(out.get("spec").is_some());
}

// ────────────────────────────── 用例 5~7：element add / update ──────────────────────────────

#[test]
fn element_add_appends_new_acceptance_criterion() {
    let payload = serde_json::json!({
        "id": "ac-2",
        "statement": "错误码可枚举",
        "verificationMethod": "TEST",
        "expectedResult": "至少 3 类错误码可查询",
        "priority": "MAJOR",
        "status": "NOT_EVALUATED"
    });
    let body = serde_json::json!({
        "kind": "ACCEPTANCE",
        "payload": payload,
        "spec": spec_json()
    });
    let out = invoke("requirement.element.add", body);
    let list = out["spec"]["acceptanceCriteria"].as_array().unwrap();
    assert_eq!(list.len(), 2);
}

#[test]
fn element_add_rejects_duplicate_ac_id() {
    let payload = serde_json::json!({
        "id": "ac-1",
        "statement": "重复 id 应被拒",
        "verificationMethod": "TEST",
        "expectedResult": "n/a",
        "priority": "MAJOR",
        "status": "NOT_EVALUATED"
    });
    let body = serde_json::json!({
        "kind": "ACCEPTANCE",
        "payload": payload,
        "spec": spec_json()
    });
    let err = try_invoke("requirement.element.add", body).expect_err("重复 AC id 应被拒");
    assert!(
        err.to_string().contains("ac-1") || err.to_string().contains("VERSION_CONFLICT"),
        "重复 id 语义未上浮：{err}"
    );
}

#[test]
fn element_update_replaces_ac_by_id() {
    let patch = serde_json::json!({
        "id": "ac-1",
        "statement": "查询响应可观察（更新）",
        "verificationMethod": "TEST",
        "expectedResult": "P95 ≤ 300ms",
        "priority": "CRITICAL",
        "status": "PASSED"
    });
    let body = serde_json::json!({
        "kind": "ACCEPTANCE",
        "elementId": "ac-1",
        "patch": patch,
        "spec": spec_json()
    });
    let out = invoke("requirement.element.update", body);
    let ac = &out["spec"]["acceptanceCriteria"][0];
    assert_eq!(ac["expectedResult"].as_str().unwrap(), "P95 ≤ 300ms");
    assert_eq!(ac["status"].as_str().unwrap(), "PASSED");
}

// ────────────────────────────── 用例 8：真实 SQLite + publish ──────────────────────────────

#[test]
fn five_requirement_capabilities_register_into_sqlite() {
    let dir = TempDir::new("req");
    let store = Arc::new(SqliteStore::open(dir.path()).expect("真实 SQLite 必然可开"));
    let registry = persistent_registry(Arc::clone(&store) as Arc<dyn CapabilityRegistryRepository>);
    let journal = Arc::new(SqliteExecutionJournal::new(
        Arc::clone(&store) as Arc<dyn modlattice_repository::ExecutionRepository>
    ));
    let ledger = Arc::new(SqliteEvidenceLedger::new(
        Arc::clone(&store) as Arc<dyn modlattice_repository::EvidenceRepository>
    ));
    let handlers: Vec<(
        modlattice_capability::CapabilityId,
        modlattice_capability::CapabilityVersion,
        Arc<dyn CapabilityHandler>,
    )> = Vec::new();
    let resolver = Arc::new(StaticHandlerResolver::with(handlers).expect("空 resolver 起步"));
    let coordinator = ExecutionCoordinator::builder(
        registry,
        resolver,
        Arc::clone(&journal) as Arc<dyn modlattice_capability::ExecutionJournal>,
        ledger as Arc<dyn modlattice_capability::EvidenceLedger>,
        Arc::new(PolicyGate::new()) as Arc<dyn PermissionCheckPort>,
    )
    .contracts(Arc::new(SchemaContractValidator::new()))
    .build()
    .expect("端口齐备必然可装配");

    for spec in requirement::requirement_catalogue() {
        let definition = spec.definition().unwrap();
        let handler: Arc<dyn CapabilityHandler> =
            Arc::new(requirement::RequirementModelingHandler::new(spec));
        coordinator
            .publish(&definition, handler)
            .unwrap_or_else(|e| panic!("{} publish 失败：{e}", spec.id));
        let found: Option<RegisteredCapability> =
            CapabilityRegistryRepository::find(&*store, spec.id, "1.0.0").unwrap();
        let entry = found.expect("登记必须落到 SQLite");
        assert_eq!(entry.definition.category(), CapabilityCategory::Requirement);
        let expected_risk = if matches!(
            spec.side_effect,
            modlattice_capability::SideEffect::ReadOnly
        ) {
            RiskLevel::R0
        } else {
            RiskLevel::R1
        };
        assert_eq!(entry.definition.risk_level(), expected_risk);
    }
}

// ────────────────────────────── 用例 9~12：6 条 Validation Rule ──────────────────────────────

fn run_rules(instance: serde_json::Value) -> Vec<ValidationIssue> {
    let set = requirement::requirement_rules().unwrap();
    let mut issues = Vec::new();
    // 逐层取规则（涵盖 Semantic + Reference）：绕开 ValidationEngine 生命周期，聚焦规则语义本身。
    for layer in [
        ValidationLayer::Syntax,
        ValidationLayer::Structural,
        ValidationLayer::Semantic,
        ValidationLayer::Reference,
    ] {
        for rule in set.for_layer(layer) {
            issues.extend(rule.evaluate(&instance, "$"));
        }
    }
    issues
}

#[test]
fn identity_rule_fires_when_requirement_id_blank() {
    let mut v = spec_json();
    v["identity"]["requirementId"] = serde_json::json!("");
    let issues = run_rules(v);
    assert!(
        issues
            .iter()
            .any(|i| i.code == requirement::RULE_IDENTITY_STABLE),
        "identity 空白必须触发稳定规则"
    );
}

#[test]
fn traceability_rule_fires_when_sources_empty() {
    let mut v = spec_json();
    v["traceability"]["sourceReferences"] = serde_json::json!([]);
    let issues = run_rules(v);
    assert!(
        issues
            .iter()
            .any(|i| i.code == requirement::RULE_TRACEABILITY_SOURCE_PRESENT)
    );
}

#[test]
fn acceptance_observability_rule_flags_blank_expected_result() {
    let mut v = spec_json();
    v["acceptanceCriteria"][0]["expectedResult"] = serde_json::json!("   ");
    let issues = run_rules(v);
    let target = issues
        .iter()
        .find(|i| i.code == requirement::RULE_ACCEPTANCE_OBSERVABILITY);
    assert!(target.is_some());
    assert_eq!(target.unwrap().severity, Severity::Warning);
}

#[test]
fn constraint_quantified_rule_fires_on_incomplete_numeric() {
    let mut v = spec_json();
    v["constraints"] = serde_json::json!([{
        "id": "c-1",
        "kind": "NUMERIC",
        "statement": "响应时延",
        "numeric": {
            "value": 500,
            "unit": "ms",
            "operator": "LTE",
            "applicability": "   ",
            "testEnvironment": "PROD",
            "measurementMethod": "APM"
        }
    }]);
    let issues = run_rules(v);
    assert!(
        issues
            .iter()
            .any(|i| i.code == requirement::RULE_CONSTRAINT_QUANTIFIED)
    );
}

#[test]
fn vague_term_rule_emits_info_not_blocking() {
    let mut v = spec_json();
    v["statement"]["statement"] = serde_json::json!("系统应快速响应用户查询");
    let issues = run_rules(v);
    let info = issues
        .iter()
        .find(|i| i.code == requirement::RULE_VERIFIABILITY_VAGUE_TERM_HINT);
    assert!(info.is_some());
    assert_eq!(info.unwrap().severity, Severity::Info);
}

#[test]
fn wellformed_spec_produces_no_error_severity_issue() {
    let issues = run_rules(spec_json());
    assert!(
        !issues.iter().any(|i| i.severity == Severity::Error),
        "良构样本触发了 ERROR：{issues:?}"
    );
}

// 让 Timestamp 出现在 imports 里以免死代码告警（时间戳在跨表集成时才用得上）。
#[allow(dead_code)]
fn _ts_marker() -> Timestamp {
    Timestamp::now_utc()
}
