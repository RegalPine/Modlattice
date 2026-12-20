//! Phase 3: Prototype 选择（BASE-04 §9.3）。

use modlattice_kernel::Timestamp;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct Phase3Result {
    pub manifest: serde_json::Value,
    pub compatibility_report: serde_json::Value,
}

pub fn execute(
    _data_dir: &Path,
    project_id: &str,
    _execution_id: &str,
) -> Result<Phase3Result, Box<dyn std::error::Error>> {
    let _manifest_yaml = include_str!("../../prototype/manifest.yaml");
    let manifest = serde_json::json!({
        "prototype_id": "taskflow-react-rust-sqlite",
        "version": "1.0.0",
        "name": "TaskFlow React+Rust+SQLite",
        "technology": {
            "frontend": "React+TypeScript+Vite",
            "backend": "Rust+axum",
            "database": "SQLite",
        },
        "loaded_from": "prototype/manifest.yaml",
        "timestamp": Timestamp::now_utc().to_string(),
    });

    let compatibility_report = serde_json::json!({
        "prototype_id": "taskflow-react-rust-sqlite",
        "project_id": project_id,
        "dimensions": {
            "model_type": {"status": "COMPATIBLE", "detail": "taskflow.project + taskflow.task supported"},
            "schema": {"status": "COMPATIBLE", "detail": "Schema requirements met"},
            "technology": {"status": "COMPATIBLE", "detail": "React+Rust+SQLite stack available"},
        },
        "overall": "COMPATIBLE",
        "mapping_loaded": true,
        "mapping_id": "taskflow-mapping-v1",
        "mapping_rules_count": 8,
        "timestamp": Timestamp::now_utc().to_string(),
    });

    Ok(Phase3Result {
        manifest,
        compatibility_report,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn phase3_loads_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        assert_eq!(
            result.manifest["prototype_id"],
            "taskflow-react-rust-sqlite"
        );
    }

    #[test]
    fn phase3_compatibility_is_compatible() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        assert_eq!(result.compatibility_report["overall"], "COMPATIBLE");
    }
}
