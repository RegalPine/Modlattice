//! Manifest 解析与 Dry Run 零副作用证据（ARCH-015 §10.2 / §10.3 风险 R-006 缓解方向）。
//!
//! 结论属性：预研 spike。Dry Run 只证明「计划可完全留在内存」，正式生成器留阶段 4。
#![allow(clippy::unwrap_used)]

use poc04_generation_spike::{
    HandlebarsEngine, Manifest, MiniJinjaEngine, Ownership, TemplateEngine, TeraEngine, dry_run,
    poc03_hash,
};

const OK: &str = r#"{
  "manifest_version": 1,
  "outputs": [
    {"template": "export const name = \"{{ name }}\";\n", "target": "src/generated/name.ts", "ownership": "Generated"},
    {"template": "// hand written, must never be touched\n", "target": "src/user/handler.ts", "ownership": "UserOwned"}
  ]
}"#;

fn base() -> poc04_generation_spike::Context {
    serde_json::from_str(r#"{"name":"task-service"}"#).unwrap()
}

#[test]
fn manifest_parses_and_preserves_ownership() {
    let m = Manifest::parse(OK).unwrap();
    assert_eq!(m.manifest_version, 1);
    assert_eq!(m.outputs.len(), 2);
    assert_eq!(m.outputs[0].ownership, Ownership::Generated);
    assert_eq!(m.outputs[1].ownership, Ownership::UserOwned);
}

#[test]
fn manifest_rejects_unknown_field_zero_version_and_empty_outputs() {
    let unknown = r#"{"manifest_version":1,"outputs":[],"extra":true}"#;
    assert_eq!(
        Manifest::parse(unknown).unwrap_err().code,
        "MANIFEST_INVALID",
        "未知字段必须被 deny_unknown_fields 拒绝"
    );

    let zero = r#"{"manifest_version":0,"outputs":[{"template":"t","target":"a","ownership":"Generated"}]}"#;
    assert_eq!(
        Manifest::parse(zero).unwrap_err().code,
        "MANIFEST_VERSION_UNSUPPORTED"
    );

    let empty = r#"{"manifest_version":1,"outputs":[]}"#;
    let err = Manifest::parse(empty).unwrap_err();
    assert_eq!(err.code, "MANIFEST_EMPTY");
    assert_eq!(err.path.as_deref(), Some("outputs"), "错误必须可定位");
}

#[test]
fn manifest_rejects_escaping_targets() {
    for target in ["/etc/passwd", "../outside.ts", "src/../secrets/key"] {
        let raw = format!(
            r#"{{"manifest_version":1,"outputs":[{{"template":"t","target":"{target}","ownership":"Generated"}}]}}"#
        );
        let err = Manifest::parse(&raw).unwrap_err();
        assert_eq!(err.code, "MANIFEST_TARGET_ESCAPE", "{target} 未被拒绝");
        assert_eq!(err.path.as_deref(), Some("outputs[0].target"));
    }
}

fn engines() -> Vec<Box<dyn TemplateEngine>> {
    vec![
        Box::new(HandlebarsEngine::default()),
        Box::new(MiniJinjaEngine),
        Box::new(TeraEngine),
    ]
}

#[test]
fn dry_run_produces_plan_without_touching_the_filesystem() {
    // 以临时目录充当「工程根」：Dry Run 计划里声明的产出路径必须尚未出现。
    let dir = std::env::temp_dir().join(format!("poc04-dryrun-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let manifest = Manifest::parse(OK).unwrap();
    for engine in engines() {
        let plan = dry_run(engine.as_ref(), &manifest, &base()).unwrap();
        assert_eq!(plan.len(), 2);

        let generated = &plan[0];
        assert!(!generated.skipped);
        assert_eq!(generated.content, "export const name = \"task-service\";\n");
        assert_eq!(
            generated.content_hash,
            poc03_hash(&generated.content),
            "摘要必须对应内容"
        );

        let user = &plan[1];
        assert!(user.skipped, "USER_OWNED 必须在计划阶段跳过");
        assert!(user.content.is_empty() && user.content_hash.is_empty());

        // 零副作用：内容只存在于内存计划里，计划目标路径与工程根均无写入。
        for p in &plan {
            assert!(
                !dir.join(&p.target).exists(),
                "{} 把 {} 写到了磁盘",
                engine.name(),
                p.target
            );
        }
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            0,
            "{} 渲染期间产生了文件系统写入",
            engine.name()
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dry_run_plan_is_reproducible_and_user_owned_template_is_never_evaluated() {
    // 用户所有项故意放非法模板：若 Dry Run 真的渲染它就会报错 → 跳过语义的反证。
    let raw = r#"{
      "manifest_version": 1,
      "outputs": [
        {"template": "{{ name }}\n", "target": "a.ts", "ownership": "Generated"},
        {"template": "{% for x in y %}", "target": "b.ts", "ownership": "UserOwned"}
      ]
    }"#;
    let manifest = Manifest::parse(raw).unwrap();
    let engine = MiniJinjaEngine;

    let once = dry_run(&engine, &manifest, &base()).unwrap();
    let twice = dry_run(&engine, &manifest, &base()).unwrap();
    assert_eq!(once, twice, "同一输入必须得到同一计划（幂等）");
    assert_eq!(once[1].target, "b.ts");
    assert!(once[1].skipped);
}

#[test]
fn render_error_is_located_to_the_offending_output() {
    let raw = r#"{
      "manifest_version": 1,
      "outputs": [
        {"template": "{{ name }}\n", "target": "a.ts", "ownership": "Generated"},
        {"template": "{% for x in y %}", "target": "b.ts", "ownership": "Generated"}
      ]
    }"#;
    let manifest = Manifest::parse(raw).unwrap();
    let err = dry_run(&MiniJinjaEngine, &manifest, &base()).unwrap_err();
    assert_eq!(err.code, "TEMPLATE_RENDER_FAILED");
    assert_eq!(err.path.as_deref(), Some("outputs[1].template"));
}
