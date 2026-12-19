//! 模型驱动生成链路证据（ARCH-015 §10.4 核心问题之「模型 → 产物」侧）。
//!
//! 证明 POC-02 的规范化模型可以直接作为 POC-04 的渲染上下文，且**同一语义模型
//! （键序不同）产出同一字节产物** —— 这是「模型驱动生成」相对「外部 AI 直接写码」
//! 的唯一可验证优势。反向问题（AI 参与生成的可控性）标注留阶段 4/8 验证。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::identity::SchemaId;
use poc02_model_schema::{ModelInstance, canonicalize};
use poc04_generation_spike::{
    Context, HandlebarsEngine, MiniJinjaEngine, TemplateEngine, TeraEngine, dry_run, poc03_hash,
};

const MANIFEST: &str = r#"{
  "manifest_version": 1,
  "outputs": [
    {"template": "project={{ project.name }} tasks={{ tasks | length }}\n", "target": "REPORT", "ownership": "Generated"}
  ]
}"#;

/// 同一语义、不同键序的两份模型文本。
const MODEL_A: &str =
    r#"{"project":{"name":"task-flow","id":"p-1"},"tasks":[{"id":"t-1"},{"id":"t-2"}]}"#;
const MODEL_B: &str =
    r#"{"tasks":[{"id":"t-1"},{"id":"t-2"}],"project":{"id":"p-1","name":"task-flow"}}"#;

fn context_from(model: &str) -> Context {
    let instance = ModelInstance::parse(SchemaId::new(), 1, model).unwrap();
    // 关键：上下文取自规范化后的模型，而非原始文本顺序。
    match canonicalize(&instance.data) {
        serde_json::Value::Object(map) => map,
        other => panic!("模型根必须是对象，实际: {other}"),
    }
}

/// 改写嵌套字段（模拟模型变更）。
fn patch(ctx: &mut Context, key: &str, value: serde_json::Value) {
    ctx.get_mut("project")
        .and_then(serde_json::Value::as_object_mut)
        .unwrap_or_else(|| panic!("上下文缺 project 对象"))
        .insert(key.into(), value);
}

#[test]
fn semantically_equal_models_produce_byte_identical_artifacts() {
    let manifest = poc04_generation_spike::Manifest::parse(MANIFEST).unwrap();
    // tera/minijinja 支持 `| length`，handlebars 不支持 → 只对 Jinja 系两引擎断言。
    let jinja_family: Vec<Box<dyn TemplateEngine>> =
        vec![Box::new(MiniJinjaEngine), Box::new(TeraEngine)];
    for engine in &jinja_family {
        let a = dry_run(engine.as_ref(), &manifest, &context_from(MODEL_A)).unwrap();
        let b = dry_run(engine.as_ref(), &manifest, &context_from(MODEL_B)).unwrap();
        assert_eq!(
            a[0].content_hash,
            b[0].content_hash,
            "{}: 同语义模型产出了不同摘要",
            engine.name()
        );
        assert_eq!(a[0].content, "project=task-flow tasks=2\n");
    }
}

#[test]
fn handlebars_renders_the_same_model_without_jinja_filters() {
    // 候选差异证据：Mustache 系需改写模板（`{{#each}}`），语法不通用 → 迁移成本非零。
    let engine = HandlebarsEngine::default();
    let tpl = "project={{ project.name }} tasks={{ project.count }}\n";
    let mut ctx = context_from(MODEL_A);
    patch(&mut ctx, "count", serde_json::json!(2));
    let out = engine.render(tpl, &ctx).unwrap();
    assert_eq!(out, "project=task-flow tasks=2\n");
}

#[test]
fn artifact_identity_is_content_addressed_and_model_sensitive() {
    let engine = MiniJinjaEngine;
    let tpl = "{{ project.name }}\n";
    let a = poc03_hash(&engine.render(tpl, &context_from(MODEL_A)).unwrap());
    let b = poc03_hash(&engine.render(tpl, &context_from(MODEL_B)).unwrap());
    let changed = {
        let mut ctx = context_from(MODEL_A);
        patch(&mut ctx, "name", serde_json::json!("renamed"));
        poc03_hash(&engine.render(tpl, &ctx).unwrap())
    };
    assert_eq!(a.len(), 64, "摘要须为 SHA-256 十六进制");
    assert_eq!(a, b, "键序不应改变产物身份");
    assert_ne!(a, changed, "模型语义变化必须改变产物身份");
}
