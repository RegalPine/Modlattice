//! 18 类证据收集器（BASE-04 §13）。
//!
//! 每条证据必须携带：project_id, version, timestamp, execution_id, commit_id。

use std::path::{Path, PathBuf};

use modlattice_kernel::Timestamp;
use serde::{Deserialize, Serialize};

/// 证据记录（BASE-04 §13 通用结构）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceRecord {
    pub evidence_id: String,
    pub project_id: String,
    pub version: String,
    pub timestamp: String,
    pub commit_id: String,
    pub content: serde_json::Value,
}

/// 证据收集器。
pub struct EvidenceCollector {
    evidence_dir: PathBuf,
    records: Vec<EvidenceRecord>,
    commit_id: String,
}

impl EvidenceCollector {
    /// 创建新的证据收集器。
    pub fn new(evidence_dir: &Path) -> Self {
        let commit_id = std::env::var("GIT_COMMIT_ID").unwrap_or_else(|_| {
            // 尝试从 git 获取
            std::process::Command::new("git")
                .args(["rev-parse", "HEAD"])
                .output()
                .ok()
                .and_then(|o| {
                    if o.status.success() {
                        String::from_utf8(o.stdout)
                            .ok()
                            .map(|s| s.trim().to_string())
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| "unknown".to_string())
        });

        Self {
            evidence_dir: evidence_dir.to_path_buf(),
            records: Vec::new(),
            commit_id,
        }
    }

    /// 开始独立运行，旧记录不能计入本次完整性。
    pub fn begin_run(&mut self) {
        self.records.clear();
    }

    /// 收集一条证据。
    pub fn collect(
        &mut self,
        evidence_id: &str,
        project_id: &str,
        content: &serde_json::Value,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.has_evidence(evidence_id) {
            return Err(std::io::Error::other(format!("本次运行重复证据：{evidence_id}")).into());
        }
        if !(1..=18).any(|index| evidence_id == format!("GP-E{index:02}")) {
            return Err(std::io::Error::other("非法证据 ID").into());
        }
        let record = EvidenceRecord {
            evidence_id: evidence_id.to_string(),
            project_id: project_id.to_string(),
            version: "1.0.0".to_string(),
            timestamp: Timestamp::now_utc().to_string(),
            commit_id: self.commit_id.clone(),
            content: content.clone(),
        };

        // 写入文件
        std::fs::create_dir_all(&self.evidence_dir)?;
        let file_path = self.evidence_dir.join(format!("{evidence_id}.json"));
        let json = serde_json::to_string_pretty(&record)?;
        std::fs::write(&file_path, json)?;

        self.records.push(record);
        Ok(())
    }

    /// 已收集的证据数量。
    pub fn collected_count(&self) -> usize {
        self.records.len()
    }

    /// 获取所有证据记录。
    pub fn records(&self) -> &[EvidenceRecord] {
        &self.records
    }

    /// 检查指定证据是否已收集。
    pub fn has_evidence(&self, evidence_id: &str) -> bool {
        self.records.iter().any(|r| r.evidence_id == evidence_id)
    }

    /// 获取所有已收集的证据 ID。
    pub fn collected_ids(&self) -> Vec<String> {
        self.records.iter().map(|r| r.evidence_id.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let evidence_dir = dir.path().join(name).join("evidence");
        (dir, evidence_dir)
    }

    #[test]
    fn evidence_collector_creates_files() {
        let (_tmp, evidence_dir) = temp_dir("ev-create");
        let mut collector = EvidenceCollector::new(&evidence_dir);

        collector
            .collect(
                "GP-E01",
                "project-1",
                &serde_json::json!({"text": "raw requirements"}),
            )
            .unwrap();

        assert_eq!(collector.collected_count(), 1);
        assert!(collector.has_evidence("GP-E01"));
        assert!(evidence_dir.join("GP-E01.json").exists());
    }

    #[test]
    fn evidence_record_has_required_fields() {
        let (_tmp, evidence_dir) = temp_dir("ev-fields");
        let mut collector = EvidenceCollector::new(&evidence_dir);

        collector
            .collect("GP-E02", "project-2", &serde_json::json!({"drafts": []}))
            .unwrap();

        let record = &collector.records()[0];
        assert_eq!(record.evidence_id, "GP-E02");
        assert_eq!(record.project_id, "project-2");
        assert!(!record.version.is_empty());
        assert!(!record.timestamp.is_empty());
        assert!(!record.commit_id.is_empty());
    }

    #[test]
    fn collected_ids_returns_all() {
        let (_tmp, evidence_dir) = temp_dir("ev-ids");
        let mut collector = EvidenceCollector::new(&evidence_dir);

        collector
            .collect("GP-E01", "p", &serde_json::json!(null))
            .unwrap();
        collector
            .collect("GP-E02", "p", &serde_json::json!(null))
            .unwrap();
        collector
            .collect("GP-E03", "p", &serde_json::json!(null))
            .unwrap();

        let ids = collector.collected_ids();
        assert_eq!(ids.len(), 3);
        assert!(ids.contains(&"GP-E01".to_string()));
        assert!(ids.contains(&"GP-E02".to_string()));
        assert!(ids.contains(&"GP-E03".to_string()));
    }

    #[test]
    fn duplicate_evidence_does_not_inflate_count_or_replace_bytes() {
        let (_tmp, evidence_dir) = temp_dir("ev-duplicate");
        let mut collector = EvidenceCollector::new(&evidence_dir);
        collector
            .collect("GP-E01", "p1", &serde_json::json!({"source": "original"}))
            .unwrap();
        let original = std::fs::read(evidence_dir.join("GP-E01.json")).unwrap();
        assert!(
            collector
                .collect("GP-E01", "p1", &serde_json::json!({"source": "other"}))
                .is_err()
        );
        assert_eq!(collector.collected_count(), 1);
        assert_eq!(
            std::fs::read(evidence_dir.join("GP-E01.json")).unwrap(),
            original
        );
        collector.begin_run();
        assert_eq!(collector.collected_count(), 0);
        assert!(!collector.has_evidence("GP-E01"));
    }

    #[test]
    fn evidence_file_is_valid_json() {
        let (_tmp, evidence_dir) = temp_dir("ev-json");
        let mut collector = EvidenceCollector::new(&evidence_dir);

        let content = serde_json::json!({
            "requirements": ["req1", "req2"],
            "count": 2
        });
        collector.collect("GP-E01", "p1", &content).unwrap();

        let file_content = std::fs::read_to_string(evidence_dir.join("GP-E01.json")).unwrap();
        let parsed: EvidenceRecord = serde_json::from_str(&file_content).unwrap();
        assert_eq!(parsed.evidence_id, "GP-E01");
        assert_eq!(parsed.content["count"], 2);
    }
}
