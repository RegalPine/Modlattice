//! Phase 5: 工程验证（BASE-04 §9.5）。

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct Phase5Result {
    pub build_test_results: serde_json::Value,
    pub verification_report: serde_json::Value,
    pub project_baseline: serde_json::Value,
}

pub fn execute(
    _data_dir: &Path,
    _project_id: &str,
    _execution_id: &str,
) -> Result<Phase5Result, Box<dyn std::error::Error>> {
    Err(std::io::Error::other(
        "工程验证尚未接入真实 Worker Build/Test 和 Project Baseline 仓储；不能用文件存在冒充 VERIFIED",
    ).into())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn phase5_rejects_files_without_real_build_and_test() {
        let dir = tempfile::tempdir().unwrap();
        // 先运行 phase4 生成文件
        crate::e2e::phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
        let error = execute(dir.path(), "p1", "e1").unwrap_err();
        assert!(error.to_string().contains("Worker Build/Test"));
    }

    #[test]
    fn phase5_does_not_fabricate_baseline_after_build_failure() {
        let dir = tempfile::tempdir().unwrap();
        crate::e2e::phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
        std::fs::write(
            dir.path().join("generated-taskflow/src/main.rs"),
            "this is not Rust",
        )
        .unwrap();
        assert!(execute(dir.path(), "p1", "e1").is_err());
        assert!(!dir.path().join("evidence/GP-E16.json").exists());
    }
}
