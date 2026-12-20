//! E2E Golden Project 集成测试（阶段 8 / BASE-04 §9）。
//!
//! 验证 5 阶段工作流完整执行、18 类证据产出、编排顺序正确。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use taskflow::e2e::GoldenProjectE2E;

#[test]
fn e2e_full_pipeline_succeeds() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::new(dir.path());
    let result = e2e.run();
    assert!(result.success, "E2E 全链路应成功");
    assert!(result.evidence_count >= 17, "应产出至少 17 条证据");
}

#[test]
fn e2e_produces_all_phase_results() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::new(dir.path());
    let result = e2e.run();

    let phase_names: Vec<&str> = result.phases.iter().map(|p| p.phase.as_str()).collect();
    assert!(phase_names.contains(&"phase1_requirement"));
    assert!(phase_names.contains(&"phase2_modeling"));
    assert!(phase_names.contains(&"phase3_prototype"));
    assert!(phase_names.contains(&"phase4_generation"));
    assert!(phase_names.contains(&"phase5_verification"));
    assert!(phase_names.contains(&"traceability"));
}

#[test]
fn e2e_phases_execute_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::new(dir.path());
    let result = e2e.run();

    let expected_order = [
        "phase1_requirement",
        "phase2_modeling",
        "phase3_prototype",
        "phase4_generation",
        "phase5_verification",
        "traceability",
    ];
    for (i, expected) in expected_order.iter().enumerate() {
        assert_eq!(
            result.phases[i].phase, *expected,
            "阶段 {i} 应为 {expected}"
        );
    }
}

#[test]
fn e2e_evidence_files_written() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::new(dir.path());
    let _result = e2e.run();

    let evidence_dir = dir.path().join("evidence");
    assert!(evidence_dir.exists(), "evidence 目录应存在");

    let expected_ids = [
        "GP-E01", "GP-E02", "GP-E03", "GP-E04", "GP-E05", "GP-E06", "GP-E07", "GP-E08", "GP-E09",
        "GP-E10", "GP-E11", "GP-E12", "GP-E13", "GP-E14", "GP-E15", "GP-E16", "GP-E17",
    ];
    for id in &expected_ids {
        let path = evidence_dir.join(format!("{id}.json"));
        assert!(path.exists(), "证据文件 {id} 应存在");
        let content = std::fs::read_to_string(&path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();
        assert_eq!(parsed["evidence_id"], *id);
    }
}

#[test]
fn e2e_each_phase_succeeds() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::new(dir.path());
    let result = e2e.run();

    for phase in &result.phases {
        assert!(phase.success, "阶段 {} 应成功", phase.phase);
    }
}

#[test]
fn e2e_generation_produces_files() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::new(dir.path());
    let _result = e2e.run();

    let generated_dir = dir.path().join("generated-taskflow");
    assert!(generated_dir.exists(), "生成目录应存在");
    assert!(generated_dir.join("Cargo.toml").exists());
    assert!(generated_dir.join("src/main.rs").exists());
    assert!(generated_dir.join("src/domain/project.rs").exists());
    assert!(generated_dir.join("src/domain/task.rs").exists());
    assert!(generated_dir.join("src/db.rs").exists());
    assert!(generated_dir.join("src/db/schema.sql").exists());
}

#[test]
fn e2e_execution_id_is_unique() {
    let dir1 = tempfile::tempdir().unwrap();
    let dir2 = tempfile::tempdir().unwrap();
    let mut e2e1 = GoldenProjectE2E::new(dir1.path());
    let mut e2e2 = GoldenProjectE2E::new(dir2.path());
    let r1 = e2e1.run();
    let r2 = e2e2.run();
    assert_ne!(r1.execution_id, r2.execution_id, "两次执行的 ID 应不同");
}
#[test]
fn e2e_result_serializable() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::new(dir.path());
    let result = e2e.run();
    let json = serde_json::to_string(&result).unwrap();
    assert!(json.contains(&result.execution_id));
    let _deserialized: taskflow::e2e::E2EResult = serde_json::from_str(&json).unwrap();
}
