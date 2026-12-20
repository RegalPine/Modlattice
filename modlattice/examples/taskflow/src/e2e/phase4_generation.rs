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

/// 模板清单：`(逻辑名, 模板源文件, 目标相对路径)`。
const TEMPLATES: &[(&str, &str, &str)] = &[
    (
        "Cargo.toml",
        include_str!("../../prototype/templates/Cargo.toml.j2"),
        "Cargo.toml",
    ),
    (
        "main.rs",
        include_str!("../../prototype/templates/src/main.rs.j2"),
        "src/main.rs",
    ),
    (
        "domain/mod.rs",
        include_str!("../../prototype/templates/src/domain/mod.rs.j2"),
        "src/domain/mod.rs",
    ),
    (
        "domain/project.rs",
        include_str!("../../prototype/templates/src/domain/project.rs.j2"),
        "src/domain/project.rs",
    ),
    (
        "domain/task.rs",
        include_str!("../../prototype/templates/src/domain/task.rs.j2"),
        "src/domain/task.rs",
    ),
    (
        "db.rs",
        include_str!("../../prototype/templates/src/db.rs.j2"),
        "src/db.rs",
    ),
    (
        "db/schema.sql",
        include_str!("../../prototype/templates/src/db/schema.sql.j2"),
        "src/db/schema.sql",
    ),
    (
        "README.md",
        include_str!("../../prototype/templates/README.md.j2"),
        "README.md",
    ),
    (
        "package.json",
        include_str!("../../prototype/templates/package.json.j2"),
        "frontend/package.json",
    ),
    (
        "functional_test",
        include_str!("../../prototype/templates/tests/functional_test.rs.j2"),
        "tests/functional.rs",
    ),
];

pub fn execute(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    let output_dir = data_dir.join("generated-taskflow");
    // 根目录本身是 IO 前置，不属于被生成产物：先建根，再由 RootedFs 约束内部写入。
    std::fs::create_dir_all(&output_dir)?;
    let fs = RootedFs::open(&output_dir)?;

    // 模板上下文（确定性来源：除 timestamp 外全固定；timestamp 不进任何字节比较的产物）。
    let mut context = BTreeMap::new();
    context.insert(
        "project_name".to_string(),
        serde_json::json!("taskflow-generated"),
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
    for (name, source, target) in TEMPLATES {
        if engine.add_template(name, source).is_err() {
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
    let result = GenerationEngine::execute(&plan, &engine, &context, &output);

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
}
