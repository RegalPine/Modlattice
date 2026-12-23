//! MDP4-01 语言 Adapter Capability 入口的端到端证据（计划 §7 MDP4-01 / MLT-14-05 §9）。
//!
//! 这里驱动的是**真实装配链**：`CoreRuntime::install_platform_capabilities` 把
//! `model.adapter.*` 三条能力推进到 `Active` 并绑定 Handler，随后经
//! `CapabilityExecutionService` 调用——CLI／REST／MCP 命中的是同一套入口。
//! 由此证明 Adapter 注册/解析**借道既有 capability 链**而非另建插件体系（MC-05），
//! 并且三条硬闸在对外契约里可见：身份作用域（§14-1）、未知元素逐条诊断（§14-2）、
//! 无匹配显式报错（IMPL-05 §9.5）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, ModelId, WorkspaceId,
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
            "modlattice-language-adapter-{tag}-{}-{n}",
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

fn ctx() -> ExecutionContext {
    ExecutionContext::start(
        ActorId::new(EntityId::now_v7()),
        ActorType::User,
        WorkspaceId::new(EntityId::now_v7()),
        CorrelationId::generate(),
    )
}

/// 带一个未知元类的 XMI 样本：用于核对零静默丢弃闸。
fn xmi_with_unknown() -> &'static str {
    concat!(
        "<?xml version=\"1.0\"?>\n",
        "<xmi:XMI xmi:version=\"2.4.2\">\n",
        "  <Package xmi:id=\"pkg-1\" name=\"订单域\"/>\n",
        "  <Class xmi:id=\"cls-1\" name=\"Order\"/>\n",
        "  <WeirdMetaclass xmi:id=\"unk-1\" name=\"?\"/>\n",
        "  <Stereotype xmi:id=\"st-1\" name=\"legacy\"/>\n",
        "</xmi:XMI>",
    )
}

fn runtime(dir: &TempDir) -> CoreRuntime {
    let repositories = RepositorySet::open_local(dir.path()).unwrap();
    let runtime = CoreRuntime::assemble(
        repositories,
        std::sync::Arc::new(modlattice_capability::PolicyGate::new()),
    )
    .unwrap();
    runtime.install_platform_capabilities().unwrap();
    runtime
}

#[test]
fn adapter_capabilities_are_installed_and_discoverable() {
    let dir = TempDir::new("discovery");
    let runtime = runtime(&dir);

    let found = runtime
        .discovery()
        .discover(&modlattice_capability::CapabilityQuery::all())
        .unwrap();
    for id in [
        "model.adapter.catalogue",
        "model.adapter.detect",
        "model.adapter.parse",
    ] {
        assert!(
            found.iter().any(|d| d.capability_id.as_str() == id),
            "install 后应能发现 {id}，实际：{:?}",
            found
                .iter()
                .map(|d| d.capability_id.as_str())
                .collect::<Vec<_>>()
        );
    }

    let out = runtime
        .execution()
        .execute(
            &ctx(),
            "model.adapter.catalogue",
            "1.0.0",
            serde_json::json!({}),
            None,
        )
        .unwrap();
    assert_eq!(
        out.status,
        modlattice_capability::ExecutionStatus::Succeeded,
        "目录调用应成功：{:?}",
        out.error
    );
    let body = out.output.unwrap();
    assert_eq!(body["adapterCount"], 3, "首期内置三语言 Adapter");
    let languages: Vec<&str> = body["adapters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["languageId"].as_str().unwrap())
        .collect();
    assert_eq!(languages, vec!["bpmn", "c4", "uml"]);
}

#[test]
fn parse_through_the_shared_runtime_exposes_all_three_gates() {
    let dir = TempDir::new("parse");
    let runtime = runtime(&dir);
    let model_id = ModelId::generate().to_text();

    let executed = runtime
        .execution()
        .execute(
            &ctx(),
            "model.adapter.parse",
            "1.0.0",
            serde_json::json!({
                "modelId": model_id,
                "language": "uml",
                "format": "xmi-2.4.2",
                "content": xmi_with_unknown(),
            }),
            Some("idem-adapter-parse-1".into()),
        )
        .unwrap();
    assert_eq!(
        executed.status,
        modlattice_capability::ExecutionStatus::Succeeded,
        "解析应成功：{:?}",
        executed.error
    );
    let body = executed.output.unwrap();

    // §14-1：元素身份以调用方给定的 modelId 为作用域，回显可核对。
    assert_eq!(body["modelId"].as_str().unwrap(), model_id);
    assert_eq!(
        body["identityCount"].as_u64(),
        body["elementCount"].as_u64(),
        "每个纳入统一表示的元素都应有原生标识→身份映射：{body}"
    );
    assert!(
        body["elementCount"].as_u64().unwrap() >= 3,
        "投影回显：{body}"
    );
    assert!(!body["documentDigest"].as_str().unwrap().is_empty());

    // §14-2：未知元类逐条诊断并带来源定位，绝不静默丢弃。
    assert!(body["unknownElementCount"].as_u64().unwrap() >= 1);
    let located = body["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|row| row["code"] == "UnknownElement" && row["location"]["native_id"] == "unk-1");
    assert!(located, "未知元素诊断必须可定位到原生标识：{body}");

    // 保真与原生引用分离上报（IMPL-03 双表示）。
    assert_eq!(body["fidelity"]["fidelity"], "PARTIAL");
    assert_eq!(body["native"]["mediaType"], "application/xmi+xml");
    assert!(body["native"]["byteLen"].as_u64().unwrap() > 0);
}

#[test]
fn repeated_parse_yields_the_same_projection_through_the_entry() {
    // 身份稳定性可证伪：同一入口两次调用得到同一文档摘要与同一身份计数。
    let dir = TempDir::new("stability");
    let runtime = runtime(&dir);
    let model_id = ModelId::generate().to_text();
    let input = serde_json::json!({
        "modelId": model_id,
        "language": "c4",
        "format": "structurizr-dsl",
        "content": "workspace \"口径\" { model { system a \"A\"; system b \"B\"; a -> b \"调用\" } }",
    });

    let once = runtime
        .execution()
        .execute(&ctx(), "model.adapter.parse", "1.0.0", input.clone(), None)
        .unwrap();
    let twice = runtime
        .execution()
        .execute(&ctx(), "model.adapter.parse", "1.0.0", input, None)
        .unwrap();
    let first = once.output.unwrap();
    let second = twice.output.unwrap();
    assert_eq!(first["documentDigest"], second["documentDigest"]);
    assert_eq!(first["identityCount"], second["identityCount"]);
}

#[test]
fn unmatched_language_fails_with_a_stable_code_instead_of_guessing() {
    let dir = TempDir::new("unmatched");
    let runtime = runtime(&dir);

    let executed = runtime
        .execution()
        .execute(
            &ctx(),
            "model.adapter.parse",
            "1.0.0",
            serde_json::json!({
                "modelId": ModelId::generate().to_text(),
                "language": "sysml",
                "format": "xmi-2.4.2",
                "content": "<xmi:XMI/>",
            }),
            None,
        )
        .unwrap();
    assert_ne!(
        executed.status,
        modlattice_capability::ExecutionStatus::Succeeded,
        "未登记语言必须显式失败"
    );
    let error = executed.error.expect("失败应带能力层错误");
    assert_eq!(error.code(), modlattice_kernel::code::INCOMPATIBLE_ASSET);

    // 嗅探入口同样不猜测：非建模语言文本 → 同一稳定码。
    let sniffed = runtime
        .execution()
        .execute(
            &ctx(),
            "model.adapter.detect",
            "1.0.0",
            serde_json::json!({ "content": "hello, not a model" }),
            None,
        )
        .unwrap();
    assert_ne!(
        sniffed.status,
        modlattice_capability::ExecutionStatus::Succeeded,
        "嗅探不到 Adapter 时不得回落成功"
    );
    assert_eq!(
        sniffed.error.expect("嗅探失败应带能力层错误").code(),
        modlattice_kernel::code::INCOMPATIBLE_ASSET
    );
}
