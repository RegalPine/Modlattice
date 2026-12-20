//! 增量演进（BASE-04 §12, GP-E18）。
//!
//! 演示添加"标签"需求的 13 步增量验证流程。

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct IncrementalResult {
    pub incremental_evidence: serde_json::Value,
}

/// 执行增量演进：添加"标签"需求。
pub fn execute(
    _data_dir: &Path,
    _project_id: &str,
    _execution_id: &str,
) -> Result<IncrementalResult, Box<dyn std::error::Error>> {
    Err(std::io::Error::other(
        "真实增量演进尚未接入 Revision、Generation、Workspace 和回归测试；拒绝生成合成 GP-E18",
    )
    .into())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn incremental_rejects_unwired_thirteen_steps() {
        let dir = tempfile::tempdir().unwrap();
        assert!(
            execute(dir.path(), "p1", "e1")
                .unwrap_err()
                .to_string()
                .contains("GP-E18")
        );
    }

    #[test]
    fn incremental_failure_preserves_existing_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let original = dir.path().join("user.txt");
        std::fs::write(&original, b"existing data").unwrap();
        assert!(execute(dir.path(), "p1", "e1").is_err());
        assert_eq!(std::fs::read(&original).unwrap(), b"existing data");
    }

    #[test]
    fn incremental_does_not_write_success_evidence() {
        let dir = tempfile::tempdir().unwrap();
        assert!(execute(dir.path(), "p1", "e1").is_err());
        assert!(!dir.path().join("evidence/GP-E18.json").exists());
    }
}
