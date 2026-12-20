//! P0 收口 B06 §1／§3／§10：Prototype 与 Engineering 运行时能力经**真实协调器 + SQLite**
//! 的端到端发布、执行与重启回读。
//!
//! 与 `capability/prototype.rs`、`capability/engineering.rs` 里的单元测试不同，本测试
//! 不做任何旁路：Handler 注入的是 `CoreRuntime::prototypes()`（SQLite 权威仓储），
//! 调用统一走 `CoreRuntime::execute`（契约校验 + 授权 + 执行账本 + 证据落库），
//! 从而证明 B06 的三条硬要求同时成立：
//! - §231「薄适配与发布」：`prototype.*` / `engineering.plan` 可 publish→activate→execute；
//! - §234「Prototype Registry 以 Repository 为权威」：注册结果真实落到 SQLite，重启后仍读得到；
//! - 核心成功标准「能力调用 → 真实资产变化 → 落库 → 重启回读」在装配层闭环。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_capability::{
    CapabilityError, CapabilityExecutionRequest, CapabilityHandler, CapabilityId, CapabilityStatus,
    CapabilityVersion, ExecutionStatus,
};
use modlattice_generation::{
    GenerationRequest, InputSelector, MappingRule, PrototypeMapping, TargetType,
};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, Timestamp, WorkspaceId,
};
use modlattice_prototype::{
    PrototypeCategory, PrototypeDefinition, PrototypeId, PrototypeName, PrototypeVersion,
};
use modlattice_repository::DiscoveryRequest;
use modlattice_runtime::assembly::CoreRuntime;
use modlattice_runtime::capability::{
    EngineeringCapabilityHandler, PrototypeCapabilityHandler, engineering_catalogue,
    prototype_catalogue,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("modlattice-b06-{}-{tag}-{seq}", std::process::id()));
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

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

/// `publish` 只到 `Draft`，按状态表逐级推进到 `Active` 才可执行（§4.3 状态机）。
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

/// 发布并激活 `prototype.*`（注入 SQLite 权威 Registry）与 `engineering.plan`，返回契约版本表。
fn publish_and_activate(runtime: &CoreRuntime) -> HashMap<&'static str, CapabilityVersion> {
    let mut versions = HashMap::new();
    for spec in prototype_catalogue() {
        let handler: Arc<dyn CapabilityHandler> = Arc::new(
            PrototypeCapabilityHandler::with_registry(spec, runtime.prototypes()),
        );
        let definition = spec
            .definition()
            .unwrap_or_else(|e| panic!("{} 定义失败：{e}", spec.id));
        let version = definition.version();
        runtime.publish(&definition, handler).unwrap();
        activate(runtime, spec.id, version).unwrap();
        versions.insert(spec.id, version);
    }
    for spec in engineering_catalogue() {
        let handler: Arc<dyn CapabilityHandler> = Arc::new(EngineeringCapabilityHandler::new(spec));
        let definition = spec
            .definition()
            .unwrap_or_else(|e| panic!("{} 定义失败：{e}", spec.id));
        let version = definition.version();
        runtime.publish(&definition, handler).unwrap();
        activate(runtime, spec.id, version).unwrap();
        versions.insert(spec.id, version);
    }
    versions
}

fn call(
    runtime: &CoreRuntime,
    versions: &HashMap<&'static str, CapabilityVersion>,
    capability: &str,
    body: serde_json::Value,
    key: &str,
) -> serde_json::Value {
    let version = versions
        .get(capability)
        .copied()
        .unwrap_or_else(|| panic!("{capability} 未发布"))
        .to_text();
    let request =
        CapabilityExecutionRequest::new(capability, &version, body, Some(key.to_string())).unwrap();
    let result = runtime.execute(&ctx(), &request).unwrap();
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "{capability} 执行失败：{:?}",
        result.error
    );
    result.output.expect("成功执行必须带输出")
}

/// 可被 `discover` 命样的样本必须带最新版本（ARCH-008 §7.2：不猜版本）。
fn sample_definition() -> PrototypeDefinition {
    let mut def = PrototypeDefinition::create(
        PrototypeId::generate(),
        PrototypeName::new("E2E React App").unwrap(),
        "b06 integration sample",
        PrototypeCategory::Application,
        Timestamp::now_utc(),
    )
    .with_tag("b06-e2e");
    def.set_latest_version(
        PrototypeVersion::parse("1.0.0").unwrap(),
        Timestamp::now_utc(),
    );
    def
}

/// 能力调用（register）→ 真实资产落 SQLite → 发现回读命中同一 ID（B06 §234 权威 + §8 闭环）。
#[test]
fn prototype_register_then_discover_through_coordinator_and_sqlite() {
    let dir = TempDir::new("proto-roundtrip");
    let runtime = CoreRuntime::local_with_policy_gate(dir.path()).unwrap();
    let versions = publish_and_activate(&runtime);

    let def = sample_definition();
    let id = def.prototype_id().to_text();
    let registered = call(
        &runtime,
        &versions,
        "prototype.register",
        serde_json::json!({ "definition": serde_json::to_value(&def).unwrap() }),
        "b06-register-1",
    );
    assert_eq!(registered["prototypeId"], id);
    assert_eq!(registered["status"], "DRAFT");
    assert_eq!(registered["latestVersion"], "1.0.0");

    let found = call(
        &runtime,
        &versions,
        "prototype.discover",
        serde_json::json!({ "tags": ["b06-e2e"] }),
        "b06-discover-1",
    );
    assert_eq!(found["count"], 1, "注册的 Prototype 必须被同库发现命中");
    assert_eq!(found["candidates"][0]["prototypeId"], id);
}

/// 重启（新库连接指向同一目录）后仍读得到资产：Prototype Registry 以 SQLite 为权威（B06 §234）。
#[test]
fn prototype_asset_survives_restart_via_sqlite_authority() {
    let dir = TempDir::new("proto-restart");
    let id = {
        let runtime = CoreRuntime::local_with_policy_gate(dir.path()).unwrap();
        let versions = publish_and_activate(&runtime);
        let def = sample_definition();
        let id = def.prototype_id().to_text();
        let registered = call(
            &runtime,
            &versions,
            "prototype.register",
            serde_json::json!({ "definition": serde_json::to_value(&def).unwrap() }),
            "b06-register-restart",
        );
        assert_eq!(registered["prototypeId"], id);
        id
    }; // 运行时（含连接）在此释放，模拟进程重启。

    // 新连接指向同一数据目录：不经任何内存缓存，直接查权威仓储。
    let reopened = CoreRuntime::local_with_policy_gate(dir.path()).unwrap();
    let request = DiscoveryRequest {
        tags: vec!["b06-e2e".to_string()],
        ..Default::default()
    };
    let candidates = reopened.prototypes().discover(&request).unwrap();
    assert!(
        candidates
            .iter()
            .any(|c| c.definition.prototype_id().to_text() == id),
        "重启后必须能从 SQLite 读回已注册 Prototype（Repository 权威）"
    );
}

/// `engineering.plan` 经协调器执行：确定输入 → 确定 planHash，且真实落执行账本（B06 §10）。
#[test]
fn engineering_plan_executes_deterministically_through_coordinator() {
    let dir = TempDir::new("engineering-plan");
    let runtime = CoreRuntime::local_with_policy_gate(dir.path()).unwrap();
    let versions = publish_and_activate(&runtime);

    let request = GenerationRequest {
        request_id: "req-e2e-1".into(),
        project_id: "proj-e2e".into(),
        prototype_id: "com.example.web".into(),
        prototype_version: "1.0.0".into(),
        model_baseline_ref: "baseline-e2e".into(),
        mapping_ref: "map-e2e".into(),
        output_root: "/tmp/out-e2e".into(),
        dry_run: true,
        overwrite_policy: "SAFE_UPDATE".into(),
        parameters: Default::default(),
    };
    let mapping = PrototypeMapping {
        mapping_id: "map-e2e".into(),
        prototype_id: "com.example.web".into(),
        version: "1.0".into(),
        rules: vec![MappingRule {
            rule_id: "r-1".into(),
            name: "main".into(),
            input: InputSelector::ModelLayer {
                layer: "implementation".into(),
            },
            target_type: TargetType::SourceFile,
            target_pattern: "src/main.rs".into(),
            transformation: None,
            template_ref: None,
            priority: 100,
            optional: false,
            condition: None,
        }],
        template_refs: Default::default(),
    };
    let body = serde_json::json!({
        "request": serde_json::to_value(&request).unwrap(),
        "mapping": serde_json::to_value(&mapping).unwrap(),
    });

    let first = call(
        &runtime,
        &versions,
        "engineering.plan",
        body.clone(),
        "b06-plan-1",
    );
    let second = call(&runtime, &versions, "engineering.plan", body, "b06-plan-2");
    assert_eq!(first["planHash"], second["planHash"], "确定输入 → 确定计划");
    assert_eq!(first["artifacts"].as_array().unwrap().len(), 1);
    assert_eq!(first["artifacts"][0]["artifactId"], "req-e2e-1-r-1");
}
