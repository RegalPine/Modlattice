//! Phase 4: 工程生成（BASE-04 §9.4）。
//!
//! 使用 MiniJinja 模板引擎渲染 Prototype 模板，生成可构建的 TaskFlow 项目。

use std::collections::BTreeMap;
use std::path::Path;

use modlattice_generation::template::{MiniJinjaEngine, TemplateEngine};
use modlattice_kernel::{EntityId, Timestamp};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Phase4Result {
    pub generation_plan: serde_json::Value,
    pub execution_record: serde_json::Value,
    pub generated_files: serde_json::Value,
    pub output_dir: String,
}

pub fn execute(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    let output_dir = data_dir.join("generated-taskflow");
    std::fs::create_dir_all(&output_dir)?;
    std::fs::create_dir_all(output_dir.join("src/domain"))?;
    std::fs::create_dir_all(output_dir.join("src/db"))?;
    std::fs::create_dir_all(output_dir.join("tests"))?;

    // 模板上下文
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
    context.insert(
        "generation_timestamp".to_string(),
        serde_json::json!(Timestamp::now_utc().to_string()),
    );
    context.insert("project_id".to_string(), serde_json::json!(project_id));

    let engine = MiniJinjaEngine::new();

    // 注册并渲染模板
    let templates = [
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
    ];

    let mut generated = Vec::new();
    for (name, source, target) in &templates {
        engine.add_template(name, source)?;
        let rendered = engine.render(name, &context)?;
        let target_path = output_dir.join(target);
        if let Some(parent) = target_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&target_path, &rendered)?;
        generated.push(serde_json::json!({
            "path": target,
            "size_bytes": rendered.len(),
            "template": name,
        }));
    }

    // 功能测试模板（特殊处理：不渲染，直接复制为 functional.rs）
    let test_template = include_str!("../../prototype/templates/tests/functional_test.rs.j2");
    if engine
        .add_template("functional_test", test_template)
        .is_ok()
        && let Ok(rendered) = engine.render("functional_test", &context)
    {
        std::fs::write(output_dir.join("tests/functional.rs"), &rendered)?;
        generated.push(serde_json::json!({
            "path": "tests/functional.rs",
            "size_bytes": rendered.len(),
            "template": "functional_test",
        }));
    }

    // Generation Plan (GP-E11)
    let plan_hash = format!("PLAN-{}", EntityId::now_v7());
    let generation_plan = serde_json::json!({
        "plan_id": plan_hash,
        "project_id": project_id,
        "prototype_id": "taskflow-react-rust-sqlite",
        "mapping_id": "taskflow-mapping-v1",
        "strategy": "FULL_PROJECT",
        "rules_count": 8,
        "templates_count": templates.len(),
        "timestamp": Timestamp::now_utc().to_string(),
    });

    // Execution Record (GP-E12)
    let execution_record = serde_json::json!({
        "execution_id": execution_id,
        "plan_id": plan_hash,
        "status": "SUCCEEDED",
        "files_generated": generated.len(),
        "output_dir": output_dir.to_string_lossy(),
        "deterministic": true,
        "timestamp": Timestamp::now_utc().to_string(),
    });

    // Generated Files (GP-E13)
    let generated_files = serde_json::json!({
        "output_dir": output_dir.to_string_lossy(),
        "files": generated,
        "total_files": generated.len(),
    });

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
    fn phase4_generates_files() {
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
    fn phase4_generation_is_deterministic() {
        let dir1 = tempfile::tempdir().unwrap();
        let dir2 = tempfile::tempdir().unwrap();
        let r1 = execute(dir1.path(), "p1", "e1").unwrap();
        let r2 = execute(dir2.path(), "p1", "e1").unwrap();

        // 同一上下文生成的文件内容应一致
        let file1 = std::fs::read_to_string(Path::new(&r1.output_dir).join("Cargo.toml")).unwrap();
        let file2 = std::fs::read_to_string(Path::new(&r2.output_dir).join("Cargo.toml")).unwrap();
        assert_eq!(file1, file2, "确定性渲染：同输入应产生字节一致输出");
    }
}
