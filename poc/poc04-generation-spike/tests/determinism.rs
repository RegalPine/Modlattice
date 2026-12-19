//! 确定性渲染证据（ARCH-015 §10.2「同输入必同输出」）。
//!
//! 结论属性：预研 spike —— 只证明候选 API 可产出字节稳定输出，不代表选型结论。
#![allow(clippy::unwrap_used)]

use poc04_generation_spike::{
    Context, HandlebarsEngine, MiniJinjaEngine, TemplateEngine, TeraEngine, poc03_hash,
};

/// 三引擎通用语法子集：纯插值（Jinja 与 Mustache 的循环/条件写法不通用，见报告 §4）。
const INTERP: &str = "// generated for {{ project }}\nconst NAME = \"{{ name }}\";\n";

fn ctx() -> Context {
    serde_json::from_str(r#"{"project":"TaskFlow","name":"task-service"}"#).unwrap()
}

fn engines() -> Vec<Box<dyn TemplateEngine>> {
    vec![
        Box::new(HandlebarsEngine::default()),
        Box::new(MiniJinjaEngine),
        Box::new(TeraEngine),
    ]
}

#[test]
fn every_candidate_engine_renders_identical_bytes_across_repeats() {
    let c = ctx();
    for engine in engines() {
        let first = engine.render(INTERP, &c).unwrap();
        let first_hash = poc03_hash(&first);
        // 重复 50 次：任何跨次状态/随机序/HashMap 序都会在这里暴露。
        for _ in 0..50 {
            let again = engine.render(INTERP, &c).unwrap();
            assert_eq!(first, again, "{} 输出非字节稳定", engine.name());
            assert_eq!(first_hash, poc03_hash(&again), "{} 摘要漂移", engine.name());
        }
        assert_eq!(
            first,
            "// generated for TaskFlow\nconst NAME = \"task-service\";\n",
            "{} 插值结果不符",
            engine.name()
        );
    }
}

#[test]
fn candidate_engines_agree_on_common_syntax_subset() {
    // 选型可迁移性证据：通用子集下三引擎输出一致 → 换引擎不改变已生成内容摘要。
    let c = ctx();
    let outs: Vec<(String, String)> = engines()
        .iter()
        .map(|e| (e.name().to_string(), e.render(INTERP, &c).unwrap()))
        .collect();
    let baseline = &outs[0].1;
    for (name, out) in &outs[1..] {
        assert_eq!(baseline, out, "{name} 与 {} 输出不同", outs[0].0);
    }
}

#[test]
fn context_key_order_does_not_change_output() {
    // Context 底层为 serde_json::Map（BTreeMap 序）→ 插入顺序不影响渲染。
    let mut a = Context::new();
    a.insert("name".into(), serde_json::json!("x"));
    a.insert("project".into(), serde_json::json!("P"));
    let mut b = Context::new();
    b.insert("project".into(), serde_json::json!("P"));
    b.insert("name".into(), serde_json::json!("x"));

    for engine in engines() {
        assert_eq!(
            engine.render(INTERP, &a).unwrap(),
            engine.render(INTERP, &b).unwrap(),
            "{} 输出受上下文插入顺序影响",
            engine.name()
        );
    }
}

#[test]
fn minijinja_drops_trailing_newline_unless_configured() {
    // 候选差异实测证据（写入报告 §4.3）：裸 Environment 沿用 Jinja 行尾剔除语义，
    // 与 handlebars / tera 不一致 → 生成源码产物前必须显式开启 keep_trailing_newline。
    let bare = minijinja::Environment::new();
    let bare_out = bare
        .render_named_str(
            "<inline>",
            "{{ name }}\n",
            minijinja::value::Value::from_serialize(ctx()),
        )
        .unwrap();
    assert_eq!(bare_out, "task-service", "裸 env 默认剔除了末尾换行");

    let configured = MiniJinjaEngine.render("{{ name }}\n", &ctx()).unwrap();
    assert_eq!(configured, "task-service\n", "封装后的引擎必须保留行尾");
}

#[test]
fn escaping_defaults_differ_and_must_be_pinned_per_candidate() {
    // 生成的是源码而非 HTML：默认转义会破坏 `<` / `&` / `"` → 逐引擎实测（报告 §4.3）。
    let mut c = Context::new();
    c.insert("expr".into(), serde_json::json!("a<b && \"q\""));
    let tpl = "{{ expr }}";
    let raw = "a<b && \"q\"";

    // handlebars 默认转义：不注册 no_escape 就会污染产物 → 封装必须内置该注册。
    let hb_default = handlebars::Handlebars::new()
        .render_template(tpl, &c)
        .unwrap();
    assert_eq!(hb_default, "a&lt;b &amp;&amp; &quot;q&quot;");
    assert_eq!(HandlebarsEngine::default().render(tpl, &c).unwrap(), raw);

    // minijinja 默认不转义；tera 的 autoescape 仅在 `Tera::new(glob)` 按后缀生效，
    // `render_str` / `add_raw_template` 路径不转义（本 spike 实测）。
    assert_eq!(MiniJinjaEngine.render(tpl, &c).unwrap(), raw);
    assert_eq!(TeraEngine.render(tpl, &c).unwrap(), raw);
}

#[test]
fn render_failure_is_classified_as_dependency_error() {
    // 未闭合的块语法：错误必须落进 DomainError 分类，而非 panic。
    let bad = "{% for item in items %}{{ item }}";
    let err = MiniJinjaEngine.render(bad, &Context::new()).unwrap_err();
    assert_eq!(err.code, "TEMPLATE_RENDER_FAILED");
    assert_eq!(
        err.category,
        poc01_domain_core::error::ErrorCategory::Dependency
    );
}
