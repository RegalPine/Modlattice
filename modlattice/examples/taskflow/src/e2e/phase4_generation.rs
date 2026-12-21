//! Phase 4: 工程生成（BASE-04 §9.4）。
//!
//! B06 第 10 条：走**正式 generation 应用入口**——`GenerationPlanner` 造计划 →
//! `GenerationEngine::execute` 经 `RootedFs`（cap-std 根约束）+ `ArtifactWriter`
//! （授权 / 写前复检 / create_new + rename）真实落盘。**不再**直接
//! `MiniJinjaEngine::render` + `std::fs::write` 旁路写文件。

use std::collections::BTreeMap;
use std::path::Path;

use modlattice_generation::{
    GenerationEngine, GenerationOutput, GenerationPlanner, GenerationRequest, InputSelector,
    MappingRule, MiniJinjaEngine, OverwritePolicy, PrototypeMapping, RootedFs, TargetType,
    TemplateEngine, WriteGrant,
};
use modlattice_kernel::{EntityId, Timestamp};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Phase4Result {
    pub generation_plan: serde_json::Value,
    pub execution_record: serde_json::Value,
    pub generated_files: serde_json::Value,
    pub output_dir: String,
}

/// 模板清单：`(模板 ID, 模板源文件, 目标相对路径)`。
///
/// 模板 ID 与 `prototype/mapping.yaml` 的 `templateRefs` 严格一致，偏差由
/// `phase3_prototype.rs` 的漂移测试当场报红。
const TEMPLATES: &[(&str, &str, &str)] = &[
    (
        "cargo_toml",
        include_str!("../../prototype/templates/Cargo.toml.j2"),
        "Cargo.toml",
    ),
    (
        "main_rs",
        include_str!("../../prototype/templates/src/main.rs.j2"),
        "src/main.rs",
    ),
    (
        "domain_mod",
        include_str!("../../prototype/templates/src/domain/mod.rs.j2"),
        "src/domain/mod.rs",
    ),
    (
        "domain_project",
        include_str!("../../prototype/templates/src/domain/project.rs.j2"),
        "src/domain/project.rs",
    ),
    (
        "domain_task",
        include_str!("../../prototype/templates/src/domain/task.rs.j2"),
        "src/domain/task.rs",
    ),
    (
        "db_rs",
        include_str!("../../prototype/templates/src/db.rs.j2"),
        "src/db.rs",
    ),
    (
        "schema_sql",
        include_str!("../../prototype/templates/src/db/schema.sql.j2"),
        "src/db/schema.sql",
    ),
    (
        "readme_md",
        include_str!("../../prototype/templates/README.md.j2"),
        "README.md",
    ),
    (
        "package_json",
        include_str!("../../prototype/templates/package.json.j2"),
        "frontend/package.json",
    ),
    (
        "functional_test",
        include_str!("../../prototype/templates/tests/functional_test.rs.j2"),
        "tests/functional.rs",
    ),
    // 后端 lib 目标：集成测试需要 pub 路由与 handler（B11 §3）。
    (
        "lib_rs",
        include_str!("../../prototype/templates/src/lib.rs.j2"),
        "src/lib.rs",
    ),
    // 前端配置（B11 §3）：落在 frontend/ 下，与 package.json 同级。
    (
        "index_html",
        include_str!("../../prototype/templates/index.html.j2"),
        "frontend/index.html",
    ),
    (
        "tsconfig_json",
        include_str!("../../prototype/templates/tsconfig.json.j2"),
        "frontend/tsconfig.json",
    ),
    (
        "vite_config",
        include_str!("../../prototype/templates/vite.config.ts.j2"),
        "frontend/vite.config.ts",
    ),
    (
        "vitest_config",
        include_str!("../../prototype/templates/vitest.config.ts.j2"),
        "frontend/vitest.config.ts",
    ),
    (
        "playwright_config",
        include_str!("../../prototype/templates/playwright.config.ts.j2"),
        "frontend/playwright.config.ts",
    ),
    // 前端源码。
    (
        "frontend_main",
        include_str!("../../prototype/templates/frontend/main.tsx.j2"),
        "frontend/src/main.tsx",
    ),
    (
        "frontend_app",
        include_str!("../../prototype/templates/frontend/App.tsx.j2"),
        "frontend/src/App.tsx",
    ),
    (
        "frontend_api",
        include_str!("../../prototype/templates/frontend/api.ts.j2"),
        "frontend/src/api.ts",
    ),
    (
        "frontend_project_list",
        include_str!("../../prototype/templates/frontend/ProjectList.tsx.j2"),
        "frontend/src/ProjectList.tsx",
    ),
    (
        "frontend_task_list",
        include_str!("../../prototype/templates/frontend/TaskList.tsx.j2"),
        "frontend/src/TaskList.tsx",
    ),
    (
        "frontend_task_form",
        include_str!("../../prototype/templates/frontend/TaskForm.tsx.j2"),
        "frontend/src/TaskForm.tsx",
    ),
    (
        "frontend_styles",
        include_str!("../../prototype/templates/frontend/styles.css.j2"),
        "frontend/src/styles.css",
    ),
    // 前端测试：Vitest 组件/客户端测试 + Playwright 浏览器端到端。
    (
        "frontend_api_test",
        include_str!("../../prototype/templates/tests/api.test.ts.j2"),
        "frontend/tests/api.test.ts",
    ),
    (
        "frontend_unit_test",
        include_str!("../../prototype/templates/tests/task_form.test.tsx.j2"),
        "frontend/tests/task_form.test.tsx",
    ),
    (
        "frontend_e2e_spec",
        include_str!("../../prototype/templates/tests/taskflow.spec.ts.j2"),
        "frontend/tests/taskflow.spec.ts",
    ),
];

/// 模板清单（ID, 模板源, 目标路径）：供资产漂移测试比对 `mapping.yaml` 与
/// `project_structure.yaml`，避免声明文件与真实渲染器双轨漂移。
pub fn template_inventory() -> &'static [(&'static str, &'static str, &'static str)] {
    TEMPLATES
}

pub fn execute(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    generate(data_dir, project_id, execution_id, &BTreeMap::new())
}

/// 原地再生成（增量演进入口）：用上一次 GP-E13 登记的产物摘要作为 `trusted_digest`。
///
/// 摘要必须来自**上一轮生成记录**，不能取当前磁盘字节：后者会让 `ArtifactWriter`
/// 的外部编辑检测变成空转。用户改过的产物会报冲突并保留现场，本函数随之返回错误。
///
/// # Errors
///
/// 渲染或写盘失败（含目标被外部编辑）时返回错误，已写入的产物不回滚。
pub fn regenerate(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
    previous: &Phase4Result,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    let trusted = previous_digests(previous)?;
    generate(data_dir, project_id, execution_id, &trusted)
}

/// 从上一轮生成结果抽出 `路径 → 内容摘要`（GP-E13 清单口径）。
fn previous_digests(
    previous: &Phase4Result,
) -> Result<BTreeMap<String, String>, Box<dyn std::error::Error>> {
    let files = previous.generated_files["files"]
        .as_array()
        .ok_or("上一轮生成结果缺少 files 数组，无法构造可信旧摘要")?;
    let mut trusted = BTreeMap::new();
    for entry in files {
        let path = entry["path"]
            .as_str()
            .ok_or("生成产物记录缺少 path 字段")?
            .to_string();
        let digest = entry["content_hash"]
            .as_str()
            .ok_or_else(|| format!("产物 {path} 缺少 content_hash"))?
            .to_string();
        trusted.insert(path, digest);
    }
    if trusted.len() != files.len() {
        return Err("生成产物清单存在重复路径，摘要来源不可信".into());
    }
    Ok(trusted)
}

fn generate(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
    trusted_digests: &BTreeMap<String, String>,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    let output_dir = data_dir.join("generated-taskflow");
    // 根目录本身是 IO 前置，不属于被生成产物：先建根，再由 RootedFs 约束内部写入。
    std::fs::create_dir_all(&output_dir)?;
    let fs = RootedFs::open(&output_dir)?;

    // 模板上下文（确定性来源：除 timestamp 外全固定；timestamp 不进任何字节比较的产物）。
    let mut context = BTreeMap::new();
    let project_name = "taskflow-generated";
    context.insert("project_name".to_string(), serde_json::json!(project_name));
    // Rust crate 名不能含连字符：模板据此渲染 [lib] name / 集成测试 use 路径与
    // `cargo run --bin`，缺失会静默渲染成空串并产出损坏工程，故必须显式提供。
    context.insert(
        "crate_name".to_string(),
        serde_json::json!(project_name.replace('-', "_")),
    );
    context.insert(
        "prototype_id".to_string(),
        serde_json::json!("taskflow-react-rust-sqlite"),
    );
    context.insert("prototype_version".to_string(), serde_json::json!("1.0.0"));
    context.insert("project_id".to_string(), serde_json::json!(project_id));

    // 注册模板引擎；仅收录能成功注册的模板，规则与之严格对应（缺模板即不进计划）。
    let engine = MiniJinjaEngine::new();
    let mut rules = Vec::new();
    let mut template_refs = BTreeMap::new();
    let mut rejected: Vec<String> = Vec::new();
    for (name, source, target) in TEMPLATES {
        if let Err(err) = engine.add_template(name, source) {
            // fail-closed：语法错误的模板不得被静默跳过（否则产物静默缺文件）。
            rejected.push(format!("{name}: {err}"));
            continue;
        }
        template_refs.insert((*name).to_string(), (*name).to_string());
        rules.push(MappingRule {
            rule_id: (*name).to_string(),
            name: (*name).to_string(),
            input: InputSelector::ModelLayer {
                layer: "implementation".into(),
            },
            target_type: TargetType::SourceFile,
            target_pattern: (*target).to_string(),
            transformation: None,
            template_ref: Some((*name).to_string()),
            priority: 100,
            optional: false,
            condition: None,
        });
    }

    if !rejected.is_empty() {
        return Err(format!("模板注册失败（fail-closed，不静默缺文件）：{rejected:?}").into());
    }

    let mapping = PrototypeMapping {
        mapping_id: "taskflow-mapping-v1".into(),
        prototype_id: "taskflow-react-rust-sqlite".into(),
        version: "1.0".into(),
        rules,
        template_refs,
    };

    let request = GenerationRequest {
        request_id: format!("gen-{}", EntityId::now_v7()),
        project_id: project_id.into(),
        prototype_id: "taskflow-react-rust-sqlite".into(),
        prototype_version: "1.0.0".into(),
        model_baseline_ref: "taskflow-baseline".into(),
        mapping_ref: "taskflow-mapping-v1".into(),
        output_root: output_dir.to_string_lossy().to_string(),
        dry_run: false,
        overwrite_policy: "SAFE_UPDATE".into(),
        parameters: BTreeMap::new(),
    };

    let plan = GenerationPlanner::create_plan(&request, &mapping)?;
    let grant = WriteGrant::generated(None);
    let output = GenerationOutput {
        fs: &fs,
        policy: OverwritePolicy::SafeUpdate,
        grant: &grant,
        dry_run: false,
    };
    // 首轮（无历史摘要）等价于正式入口本身；再生成时按产物携带旧摘要过授权。
    let result = if trusted_digests.is_empty() {
        GenerationEngine::execute(&plan, &engine, &context, &output)
    } else {
        GenerationEngine::execute_with_digests(&plan, &engine, &context, &output, trusted_digests)
    };

    let generated: Vec<serde_json::Value> = result
        .written_files
        .iter()
        .map(|wf| {
            serde_json::json!({
                "path": wf.path,
                "size_bytes": wf.size,
                "content_hash": wf.content_hash,
            })
        })
        .collect();

    // Generation Plan (GP-E11)
    let generation_plan = serde_json::json!({
        "plan_id": plan.plan_hash,
        "project_id": project_id,
        "prototype_id": "taskflow-react-rust-sqlite",
        "mapping_id": "taskflow-mapping-v1",
        "strategy": "FULL_PROJECT",
        "rules_count": mapping.rules.len(),
        "templates_count": mapping.rules.len(),
        "timestamp": Timestamp::now_utc().to_string(),
    });

    // Execution Record (GP-E12)
    let execution_record = serde_json::json!({
        "execution_id": execution_id,
        "plan_id": plan.plan_hash,
        "status": if result.success { "SUCCEEDED" } else { "FAILED" },
        "files_generated": result.written_files.len(),
        "errors": result.errors,
        "output_dir": output_dir.to_string_lossy(),
        "deterministic": result.success,
        "timestamp": Timestamp::now_utc().to_string(),
    });

    // Generated Files (GP-E13)
    let generated_files = serde_json::json!({
        "output_dir": output_dir.to_string_lossy(),
        "files": generated,
        "total_files": generated.len(),
    });

    if !result.success {
        return Err(format!("正式生成入口报告失败：{:?}", result.errors).into());
    }

    Ok(Phase4Result {
        generation_plan,
        execution_record,
        generated_files,
        output_dir: output_dir.to_string_lossy().to_string(),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn phase4_generates_files_via_official_entry() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        assert!(result.generated_files["total_files"].as_u64().unwrap_or(0) > 0);
    }

    #[test]
    fn phase4_output_dir_exists() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        assert!(Path::new(&result.output_dir).exists());
    }

    #[test]
    fn phase4_writes_real_files_through_writer() {
        // 正式入口必须真实落盘（磁盘断言），而不是仅登记。
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        let cargo = Path::new(&result.output_dir).join("Cargo.toml");
        assert!(cargo.exists(), "生成产物必须经 ArtifactWriter 真实写到磁盘");
        let bytes = std::fs::read(&cargo).unwrap();
        assert!(!bytes.is_empty());
        // content_hash 与磁盘字节同源（ContentDigest::of_bytes 口径）。
        let entry = result.generated_files["files"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["path"] == "Cargo.toml")
            .unwrap();
        assert_eq!(
            entry["content_hash"].as_str().unwrap(),
            modlattice_kernel::ContentDigest::of_bytes(&bytes).to_hex()
        );
    }

    #[test]
    fn phase4_generation_is_deterministic() {
        let dir1 = tempfile::tempdir().unwrap();
        let dir2 = tempfile::tempdir().unwrap();
        let r1 = execute(dir1.path(), "p1", "e1").unwrap();
        let r2 = execute(dir2.path(), "p1", "e1").unwrap();

        // 同一上下文生成的文件内容应一致
        let file1 = std::fs::read_to_string(Path::new(&r1.output_dir).join("Cargo.toml")).unwrap();
        let file2 = std::fs::read_to_string(Path::new(&r2.output_dir).join("Cargo.toml")).unwrap();
        assert_eq!(file1, file2, "确定性渲染：同输入应产生字节一致输出");
        // 内容摘要一致（同 model/mapping/prototype/参数 → 同生成字节，B06 验收口径）。
        let hash_of = |r: &Phase4Result| -> String {
            r.generated_files["files"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["path"] == "Cargo.toml")
                .unwrap()["content_hash"]
                .as_str()
                .unwrap()
                .to_string()
        };
        assert_eq!(hash_of(&r1), hash_of(&r2), "同输入产物字节摘要必须一致");
    }

    /// 每条模板都必须真实落盘且无未解析占位符（防静默丢文件 / 空串渲染）。
    #[test]
    fn phase4_renders_every_template_without_placeholders() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        let files = result.generated_files["files"].as_array().unwrap();
        assert_eq!(
            files.len(),
            TEMPLATES.len(),
            "模板数与落盘文件数必须一致，不得静默跳过"
        );

        for (name, _, target) in TEMPLATES {
            let entry = files
                .iter()
                .find(|f| f["path"] == *target)
                .unwrap_or_else(|| panic!("模板 {name} 未落盘到 {target}"));
            assert!(
                entry["size_bytes"].as_u64().unwrap_or(0) > 0,
                "{target} 不得为空产物"
            );
            let text = std::fs::read_to_string(Path::new(&result.output_dir).join(target))
                .unwrap_or_else(|e| panic!("{target} 未真实写入磁盘: {e}"));
            for marker in ["{{", "%}"] {
                assert!(
                    !text.contains(marker),
                    "{target} 残留未解析标记 {marker}（上下文变量缺失会静默渲染为空串）"
                );
            }
        }
    }

    /// B11 §3：前端产物（配置 + 源码 + 测试）必须出现在生成工程中。
    #[test]
    fn phase4_emits_frontend_assets() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        let paths: Vec<&str> = result.generated_files["files"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|f| f["path"].as_str())
            .collect();

        for expected in [
            "frontend/package.json",
            "frontend/index.html",
            "frontend/tsconfig.json",
            "frontend/vite.config.ts",
            "frontend/vitest.config.ts",
            "frontend/playwright.config.ts",
            "frontend/src/main.tsx",
            "frontend/src/App.tsx",
            "frontend/src/api.ts",
            "frontend/src/ProjectList.tsx",
            "frontend/src/TaskList.tsx",
            "frontend/src/TaskForm.tsx",
            "frontend/src/styles.css",
            "frontend/tests/api.test.ts",
            "frontend/tests/task_form.test.tsx",
            "frontend/tests/taskflow.spec.ts",
            "src/lib.rs",
        ] {
            assert!(paths.contains(&expected), "缺少前端产物 {expected}");
        }

        // crate_name 必须真实解析（空串会产出损坏工程）。
        let cargo =
            std::fs::read_to_string(Path::new(&result.output_dir).join("Cargo.toml")).unwrap();
        assert!(
            cargo.contains("name = \"taskflow_generated\""),
            "Cargo.toml 的 crate_name 未解析: {cargo}"
        );
        let playwright = std::fs::read_to_string(
            Path::new(&result.output_dir).join("frontend/playwright.config.ts"),
        )
        .unwrap();
        assert!(
            playwright.contains("cargo run --quiet --bin taskflow_generated"),
            "playwright 配置的 bin 名未解析"
        );
    }

    /// 原地再生成：携带上一轮摘要后必须能写完所有产物，且字节集合与首轮一致。
    ///
    /// 这一条把历史缺陷（复用输出目录重渲染被 `ArtifactWriter` 以「旧摘要与磁盘
    /// 现状不符」拦下）从「诚实边界」变成正向证据。
    #[test]
    fn phase4_regeneration_completes_in_place_and_is_deterministic() {
        let dir = tempfile::tempdir().unwrap();
        let first = execute(dir.path(), "p1", "e1").unwrap();
        let second = regenerate(dir.path(), "p1", "e2", &first).unwrap();

        let digest_map = |r: &Phase4Result| -> BTreeMap<String, String> {
            r.generated_files["files"]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| {
                    (
                        f["path"].as_str().unwrap().to_string(),
                        f["content_hash"].as_str().unwrap().to_string(),
                    )
                })
                .collect()
        };
        assert_eq!(
            digest_map(&first),
            digest_map(&second),
            "同输入原地再生成必须产出字节一致的产物集"
        );
        assert_eq!(
            second.generated_files["total_files"].as_u64().unwrap(),
            TEMPLATES.len() as u64,
            "再生成不得静默少写产物"
        );
    }

    /// 负例注入：产物被用户改过后，再生成必须报冲突并保留现场，不得覆盖。
    #[test]
    fn phase4_regeneration_reports_external_edit_and_preserves_it() {
        let dir = tempfile::tempdir().unwrap();
        let first = execute(dir.path(), "p1", "e1").unwrap();
        let readme = dir.path().join("generated-taskflow").join("README.md");
        let user_bytes = b"# user edited readme, must survive\n";
        std::fs::write(&readme, user_bytes).unwrap();

        let err =
            regenerate(dir.path(), "p1", "e2", &first).expect_err("被外部编辑的产物必须拦下来");
        assert!(
            err.to_string().contains("旧摘要"),
            "失败原因必须说明旧摘要不符，实际: {err}"
        );
        assert_eq!(
            std::fs::read(&readme).unwrap(),
            user_bytes,
            "冲突时必须保留用户现场"
        );
    }
}
