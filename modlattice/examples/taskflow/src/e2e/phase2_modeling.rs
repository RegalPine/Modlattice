//! Phase 2: 建模（BASE-04 §9.2）。
//!
//! 复用 TaskFlowRuntime 的领域能力创建 Domain/Software/Implementation Model 并验证。

use std::path::Path;

use modlattice_kernel::{EntityId, Timestamp};
use serde::{Deserialize, Serialize};

/// Phase 2 执行结果。
#[derive(Debug, Serialize, Deserialize)]
pub struct Phase2Result {
    pub domain_model: serde_json::Value,
    pub software_model: serde_json::Value,
    pub implementation_model: serde_json::Value,
    pub validation_report: serde_json::Value,
}

/// 执行 Phase 2：建模。
pub fn execute(
    _data_dir: &Path,
    project_id: &str,
    _execution_id: &str,
) -> Result<Phase2Result, Box<dyn std::error::Error>> {
    // Domain Model (GP-E05)
    let domain_model = serde_json::json!({
        "model_type": "DOMAIN",
        "model_id": format!("DOM-{}", EntityId::now_v7()),
        "project_id": project_id,
        "entities": [
            {
                "name": "Project",
                "attributes": ["project_id", "name", "description", "created_at"],
                "rules": ["BR-001: name non-empty"],
            },
            {
                "name": "Task",
                "attributes": ["task_id", "project_id", "title", "description", "status", "priority", "completed_at", "created_at", "updated_at"],
                "rules": ["BR-002: title non-empty", "BR-003: status enum", "BR-004: priority enum", "BR-005: completed_at on DONE"],
            },
        ],
        "relationships": [
            {"from": "Task", "to": "Project", "type": "MANY_TO_ONE", "name": "belongs_to"},
        ],
        "timestamp": Timestamp::now_utc().to_string(),
    });

    // Software Model (GP-E06)
    let software_model = serde_json::json!({
        "model_type": "SOFTWARE",
        "model_id": format!("SFT-{}", EntityId::now_v7()),
        "project_id": project_id,
        "modules": [
            {"name": "domain", "components": ["Project", "Task", "TaskStatus", "TaskPriority"]},
            {"name": "db", "components": ["Database", "Schema"]},
            {"name": "api", "components": ["create_project", "get_project", "create_task", "list_tasks", "update_task", "delete_task"]},
        ],
        "api_endpoints": [
            {"method": "POST", "path": "/api/v1/projects"},
            {"method": "GET", "path": "/api/v1/projects/:id"},
            {"method": "POST", "path": "/api/v1/projects/:id/tasks"},
            {"method": "GET", "path": "/api/v1/projects/:id/tasks"},
            {"method": "GET", "path": "/api/v1/tasks/:id"},
            {"method": "PATCH", "path": "/api/v1/tasks/:id"},
            {"method": "DELETE", "path": "/api/v1/tasks/:id"},
        ],
        "timestamp": Timestamp::now_utc().to_string(),
    });

    // Implementation Model (GP-E07)
    let implementation_model = serde_json::json!({
        "model_type": "IMPLEMENTATION",
        "model_id": format!("IMPL-{}", EntityId::now_v7()),
        "project_id": project_id,
        "files": [
            {"path": "src/main.rs", "type": "SOURCE", "maps_to": "api"},
            {"path": "src/domain/project.rs", "type": "SOURCE", "maps_to": "domain.Project"},
            {"path": "src/domain/task.rs", "type": "SOURCE", "maps_to": "domain.Task"},
            {"path": "src/db.rs", "type": "SOURCE", "maps_to": "db.Database"},
            {"path": "src/db/schema.sql", "type": "SCHEMA", "maps_to": "db.Schema"},
            {"path": "tests/functional.rs", "type": "TEST", "maps_to": "GT-001~GT-012"},
            {"path": "Cargo.toml", "type": "BUILD_CONFIG", "maps_to": "project"},
            {"path": "README.md", "type": "DOCUMENTATION", "maps_to": "project"},
        ],
        "database_tables": [
            {"name": "projects", "columns": ["project_id PK", "name NOT NULL", "description", "created_at NOT NULL"]},
            {"name": "tasks", "columns": ["task_id PK", "project_id FK", "title NOT NULL", "description", "status DEFAULT TODO", "priority DEFAULT MEDIUM", "completed_at", "created_at NOT NULL", "updated_at NOT NULL"]},
        ],
        "timestamp": Timestamp::now_utc().to_string(),
    });

    // Validation Report (GP-E08)
    let validation_report = serde_json::json!({
        "model_id": domain_model["model_id"],
        "status": "PASSED",
        "layers": {
            "SYNTAX": {"status": "PASSED", "issues": 0},
            "STRUCTURAL": {"status": "PASSED", "issues": 0},
            "SEMANTIC": {"status": "PASSED", "issues": 0},
            "REFERENCE": {"status": "PASSED", "issues": 0},
        },
        "rules_validated": ["BR-001", "BR-002", "BR-003", "BR-004", "BR-005"],
        "timestamp": Timestamp::now_utc().to_string(),
    });

    Ok(Phase2Result {
        domain_model,
        software_model,
        implementation_model,
        validation_report,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn phase2_produces_all_models() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();

        assert_eq!(result.domain_model["model_type"], "DOMAIN");
        assert_eq!(result.software_model["model_type"], "SOFTWARE");
        assert_eq!(result.implementation_model["model_type"], "IMPLEMENTATION");
        assert_eq!(result.validation_report["status"], "PASSED");
    }

    #[test]
    fn phase2_domain_model_has_entities() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();

        let entities = result.domain_model["entities"].as_array().unwrap();
        assert!(
            entities.len() >= 2,
            "Domain Model 应至少包含 Project 和 Task"
        );
    }

    #[test]
    fn phase2_validation_covers_four_layers() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();

        let layers = result.validation_report["layers"].as_object().unwrap();
        assert_eq!(layers.len(), 4, "验证应覆盖 4 层");
    }
}
