//! E2E Golden Project 集成测试（阶段 8 / BASE-04 §9）。
//!
//! 验证 5 阶段工作流完整执行、18 类证据产出、编排顺序正确。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use taskflow::e2e::GoldenProjectE2E;

#[test]
fn e2e_cannot_pass_without_real_verification() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::new(dir.path());
    let result = e2e.run();
    // phase5 尚未接入真实 Worker Build/Test：整个 golden 验收必须判 false。
    assert!(!result.success, "未接线 Build/Test 不得通过验收");
    assert!(result.evidence_count < 18);
    // 验证类证据（GP-E14~E16）必须缺席——不得用文件存在冒充 VERIFIED。
    assert!(!dir.path().join("evidence/GP-E14.json").exists());
    assert!(!dir.path().join("evidence/GP-E15.json").exists());
    assert!(!dir.path().join("evidence/GP-E16.json").exists());
    // §3 追踪与 §8 增量只消费 phase1→4 的真实资产、独立于 phase5，应已真实产出。
    assert!(dir.path().join("evidence/GP-E17.json").exists());
    assert!(dir.path().join("evidence/GP-E18.json").exists());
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
    assert!(phase_names.contains(&"incremental"));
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
        "incremental",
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
    let result = e2e.run();

    let evidence_dir = dir.path().join("evidence");
    assert!(evidence_dir.exists(), "evidence 目录应存在");

    let collected: Vec<_> = result
        .phases
        .iter()
        .flat_map(|p| p.evidence_ids.iter())
        .collect();
    assert_eq!(result.evidence_count, collected.len());
    for id in collected {
        let path = evidence_dir.join(format!("{id}.json"));
        assert!(path.exists(), "证据文件 {id} 应存在");
        let content = std::fs::read_to_string(&path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();
        assert_eq!(parsed["evidence_id"], *id);
    }
}

#[test]
fn e2e_phase5_failure_does_not_suppress_independent_tail_stages() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::new(dir.path());
    let result = e2e.run();

    // phase5 未接真实 Worker Build/Test，必须诚实 FAILED（不得冒充 VERIFIED），验证证据缺席。
    let phase5 = result
        .phases
        .iter()
        .find(|p| p.phase == "phase5_verification")
        .unwrap();
    assert!(!phase5.success);
    assert_eq!(phase5.details["status"], "FAILED");
    assert!(phase5.evidence_ids.is_empty());
    assert!(!dir.path().join("evidence/GP-E16.json").exists());
    // §3 追踪与 §8 增量只依赖 phase1→4 的真实资产，phase5 失败不得连带压制它们。
    let trace = result
        .phases
        .iter()
        .find(|p| p.phase == "traceability")
        .unwrap();
    let incremental = result
        .phases
        .iter()
        .find(|p| p.phase == "incremental")
        .unwrap();
    assert!(trace.success, "phase5 失败不得压制 §3 追踪");
    assert!(incremental.success, "phase5 失败不得压制 §8 增量");
    // 但整体验收仍判失败——缺验证证据即不通过。
    assert!(!result.success);
}

#[test]
fn e2e_generation_produces_files() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::new(dir.path());
    let result = e2e.run();
    assert!(!result.success);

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
fn e2e_input_io_failure_does_not_generate_downstream_assets() {
    let dir = tempfile::tempdir().unwrap();
    let data_file = dir.path().join("not-a-directory");
    std::fs::write(&data_file, b"user data").unwrap();
    let result = GoldenProjectE2E::new(&data_file).run();
    assert!(!result.success);
    assert_eq!(result.phases[0].details["status"], "FAILED");
    assert!(
        result.phases[1..]
            .iter()
            .all(|p| p.details["status"] == "NOT_EXECUTED")
    );
    assert_eq!(result.evidence_count, 0);
    assert_eq!(std::fs::read(data_file).unwrap(), b"user data");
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
