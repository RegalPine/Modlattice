//! 阶段 8 E2E 工作流编排（BASE-04 §9 Golden MCP Workflow）。
//!
//! ## 职责
//!
//! 将 Phase 2-7 已验证的 crate 能力在 TaskFlow 示例工程中装配成 BASE-04 定义的
//! 5 阶段工作流，并收集 18 类证据（GP-E01~E18）。
//!
//! ## 编排流程
//!
//! ```text
//! GoldenProjectE2E::run()
//!   ├── phase1_requirement()     → GP-E01~E04
//!   ├── phase2_modeling()        → GP-E05~E08
//!   ├── phase3_prototype()       → GP-E09~E10
//!   ├── phase4_generation()      → GP-E11~E13
//!   ├── phase5_verification()    → GP-E14~E16
//!   └── collect_traceability()   → GP-E17
//! ```
//!
//! 增量演进（GP-E18）由 [`incremental`] 模块独立执行。

#![allow(missing_docs)]

pub mod evidence;
pub mod incremental;
pub mod phase1_requirement;
pub mod phase2_modeling;
pub mod phase3_prototype;
pub mod phase4_generation;
pub mod phase5_verification;
pub mod traceability;

use std::path::{Path, PathBuf};

use modlattice_kernel::{EntityId, Timestamp};
use serde::{Deserialize, Serialize};

use self::evidence::EvidenceCollector;

/// E2E 执行结果。
#[derive(Debug, Serialize, Deserialize)]
pub struct E2EResult {
    pub execution_id: String,
    pub project_id: String,
    pub timestamp: String,
    pub phases: Vec<PhaseResult>,
    pub evidence_count: usize,
    pub success: bool,
}

/// 单阶段结果。
#[derive(Debug, Serialize, Deserialize)]
pub struct PhaseResult {
    pub phase: String,
    pub success: bool,
    pub evidence_ids: Vec<String>,
    pub details: serde_json::Value,
}

/// Phase 8 E2E 编排器。
pub struct GoldenProjectE2E {
    data_dir: PathBuf,
    evidence: EvidenceCollector,
}

impl GoldenProjectE2E {
    /// 创建新的 E2E 编排器。
    pub fn new(data_dir: &Path) -> Self {
        let evidence_dir = data_dir.join("evidence");
        Self {
            data_dir: data_dir.to_path_buf(),
            evidence: EvidenceCollector::new(&evidence_dir),
        }
    }

    /// 执行完整 5 阶段工作流。
    pub fn run(&mut self) -> E2EResult {
        let execution_id = format!("EXEC-E2E-{}", EntityId::now_v7());
        let project_id = format!("GP-TASKFLOW-{}", EntityId::now_v7());
        let timestamp = Timestamp::now_utc().to_string();

        let mut phases = Vec::new();
        let mut all_success = true;

        // Phase 1: 需求处理
        match self.run_phase1(&project_id, &execution_id) {
            Ok(result) => phases.push(result),
            Err(e) => {
                all_success = false;
                phases.push(PhaseResult {
                    phase: "phase1_requirement".into(),
                    success: false,
                    evidence_ids: vec![],
                    details: serde_json::json!({"error": e.to_string()}),
                });
            }
        }

        // Phase 2: 建模
        match self.run_phase2(&project_id, &execution_id) {
            Ok(result) => phases.push(result),
            Err(e) => {
                all_success = false;
                phases.push(PhaseResult {
                    phase: "phase2_modeling".into(),
                    success: false,
                    evidence_ids: vec![],
                    details: serde_json::json!({"error": e.to_string()}),
                });
            }
        }

        // Phase 3: Prototype 选择
        match self.run_phase3(&project_id, &execution_id) {
            Ok(result) => phases.push(result),
            Err(e) => {
                all_success = false;
                phases.push(PhaseResult {
                    phase: "phase3_prototype".into(),
                    success: false,
                    evidence_ids: vec![],
                    details: serde_json::json!({"error": e.to_string()}),
                });
            }
        }

        // Phase 4: 工程生成
        match self.run_phase4(&project_id, &execution_id) {
            Ok(result) => phases.push(result),
            Err(e) => {
                all_success = false;
                phases.push(PhaseResult {
                    phase: "phase4_generation".into(),
                    success: false,
                    evidence_ids: vec![],
                    details: serde_json::json!({"error": e.to_string()}),
                });
            }
        }

        // Phase 5: 工程验证
        match self.run_phase5(&project_id, &execution_id) {
            Ok(result) => phases.push(result),
            Err(e) => {
                all_success = false;
                phases.push(PhaseResult {
                    phase: "phase5_verification".into(),
                    success: false,
                    evidence_ids: vec![],
                    details: serde_json::json!({"error": e.to_string()}),
                });
            }
        }

        // 追踪关系收集 (GP-E17)
        match self.collect_traceability(&project_id, &execution_id) {
            Ok(result) => phases.push(result),
            Err(e) => {
                all_success = false;
                phases.push(PhaseResult {
                    phase: "traceability".into(),
                    success: false,
                    evidence_ids: vec![],
                    details: serde_json::json!({"error": e.to_string()}),
                });
            }
        }

        let evidence_count = self.evidence.collected_count();

        E2EResult {
            execution_id,
            project_id,
            timestamp,
            phases,
            evidence_count,
            success: all_success && evidence_count >= 17,
        }
    }

    fn run_phase1(
        &mut self,
        project_id: &str,
        execution_id: &str,
    ) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let result = phase1_requirement::execute(&self.data_dir, project_id, execution_id)?;
        // 收集证据 GP-E01~E04
        self.evidence
            .collect("GP-E01", project_id, &result.raw_requirement)?;
        self.evidence
            .collect("GP-E02", project_id, &result.extraction_report)?;
        self.evidence
            .collect("GP-E03", project_id, &result.findings)?;
        self.evidence
            .collect("GP-E04", project_id, &result.baseline_id)?;
        Ok(PhaseResult {
            phase: "phase1_requirement".into(),
            success: true,
            evidence_ids: vec![
                "GP-E01".into(),
                "GP-E02".into(),
                "GP-E03".into(),
                "GP-E04".into(),
            ],
            details: serde_json::to_value(&result).unwrap_or_default(),
        })
    }

    fn run_phase2(
        &mut self,
        project_id: &str,
        execution_id: &str,
    ) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let result = phase2_modeling::execute(&self.data_dir, project_id, execution_id)?;
        self.evidence
            .collect("GP-E05", project_id, &result.domain_model)?;
        self.evidence
            .collect("GP-E06", project_id, &result.software_model)?;
        self.evidence
            .collect("GP-E07", project_id, &result.implementation_model)?;
        self.evidence
            .collect("GP-E08", project_id, &result.validation_report)?;
        Ok(PhaseResult {
            phase: "phase2_modeling".into(),
            success: true,
            evidence_ids: vec![
                "GP-E05".into(),
                "GP-E06".into(),
                "GP-E07".into(),
                "GP-E08".into(),
            ],
            details: serde_json::to_value(&result).unwrap_or_default(),
        })
    }

    fn run_phase3(
        &mut self,
        project_id: &str,
        execution_id: &str,
    ) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let result = phase3_prototype::execute(&self.data_dir, project_id, execution_id)?;
        self.evidence
            .collect("GP-E09", project_id, &result.manifest)?;
        self.evidence
            .collect("GP-E10", project_id, &result.compatibility_report)?;
        Ok(PhaseResult {
            phase: "phase3_prototype".into(),
            success: true,
            evidence_ids: vec!["GP-E09".into(), "GP-E10".into()],
            details: serde_json::to_value(&result).unwrap_or_default(),
        })
    }

    fn run_phase4(
        &mut self,
        project_id: &str,
        execution_id: &str,
    ) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let result = phase4_generation::execute(&self.data_dir, project_id, execution_id)?;
        self.evidence
            .collect("GP-E11", project_id, &result.generation_plan)?;
        self.evidence
            .collect("GP-E12", project_id, &result.execution_record)?;
        self.evidence
            .collect("GP-E13", project_id, &result.generated_files)?;
        Ok(PhaseResult {
            phase: "phase4_generation".into(),
            success: true,
            evidence_ids: vec!["GP-E11".into(), "GP-E12".into(), "GP-E13".into()],
            details: serde_json::to_value(&result).unwrap_or_default(),
        })
    }

    fn run_phase5(
        &mut self,
        project_id: &str,
        execution_id: &str,
    ) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let result = phase5_verification::execute(&self.data_dir, project_id, execution_id)?;
        self.evidence
            .collect("GP-E14", project_id, &result.build_test_results)?;
        self.evidence
            .collect("GP-E15", project_id, &result.verification_report)?;
        self.evidence
            .collect("GP-E16", project_id, &result.project_baseline)?;
        Ok(PhaseResult {
            phase: "phase5_verification".into(),
            success: true,
            evidence_ids: vec!["GP-E14".into(), "GP-E15".into(), "GP-E16".into()],
            details: serde_json::to_value(&result).unwrap_or_default(),
        })
    }

    fn collect_traceability(
        &mut self,
        project_id: &str,
        execution_id: &str,
    ) -> Result<PhaseResult, Box<dyn std::error::Error>> {
        let result = traceability::execute(&self.data_dir, project_id, execution_id)?;
        self.evidence
            .collect("GP-E17", project_id, &result.traceability_report)?;
        Ok(PhaseResult {
            phase: "traceability".into(),
            success: true,
            evidence_ids: vec!["GP-E17".into()],
            details: serde_json::to_value(&result).unwrap_or_default(),
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn e2e_result_is_serializable() {
        let result = E2EResult {
            execution_id: "test".into(),
            project_id: "test".into(),
            timestamp: "2026-01-01T00:00:00Z".into(),
            phases: vec![],
            evidence_count: 0,
            success: true,
        };
        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("test"));
    }

    #[test]
    fn e2e_result_deserializable() {
        let json = r#"{"execution_id":"e","project_id":"p","timestamp":"t","phases":[],"evidence_count":0,"success":true}"#;
        let result: E2EResult = serde_json::from_str(json).unwrap();
        assert!(result.success);
    }
}
