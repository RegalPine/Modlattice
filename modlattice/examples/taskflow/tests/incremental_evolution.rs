//! 增量演进集成测试（BASE-04 §12）。
//!
//! B01 验证未接线增量的失败与资产保留；真实十三步验收在 B07 恢复。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use taskflow::e2e::incremental;

#[test]
fn incremental_cannot_report_unexecuted_thirteen_steps_as_complete() {
    let dir = tempfile::tempdir().unwrap();
    let error = incremental::execute(dir.path(), "p1", "e1").unwrap_err();
    assert!(error.to_string().contains("尚未接入"));
    assert!(!dir.path().join("evidence/GP-E18.json").exists());
}

#[test]
fn incremental_failure_preserves_existing_data() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("taskflow.db");
    std::fs::write(&database, [0, 1, 255, 2]).unwrap();
    assert!(incremental::execute(dir.path(), "p1", "e1").is_err());
    assert_eq!(std::fs::read(database).unwrap(), [0, 1, 255, 2]);
}

#[test]
fn incremental_does_not_apply_synthetic_conflict_resolution() {
    let dir = tempfile::tempdir().unwrap();
    let schema = dir.path().join("schema.sql");
    std::fs::write(&schema, b"-- user schema").unwrap();
    assert!(incremental::execute(dir.path(), "p1", "e1").is_err());
    assert_eq!(std::fs::read(schema).unwrap(), b"-- user schema");
}

#[test]
fn incremental_does_not_create_assets_without_upstream_baseline() {
    let dir = tempfile::tempdir().unwrap();
    assert!(incremental::execute(dir.path(), "p1", "e1").is_err());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn incremental_failure_preserves_manual_files() {
    let dir = tempfile::tempdir().unwrap();
    let manual = dir.path().join("manual.txt");
    std::fs::write(&manual, b"manual edit").unwrap();
    assert!(incremental::execute(dir.path(), "p1", "e1").is_err());
    assert_eq!(std::fs::read(manual).unwrap(), b"manual edit");
}

#[test]
fn incremental_invalid_model_cannot_produce_validation_success() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("model.json"), b"{bad JSON").unwrap();
    assert!(incremental::execute(dir.path(), "p1", "e1").is_err());
    assert!(!dir.path().join("evidence/GP-E08.json").exists());
}

#[test]
fn incremental_missing_source_cannot_fabricate_tag_requirement() {
    let dir = tempfile::tempdir().unwrap();
    assert!(incremental::execute(dir.path(), "p1", "e1").is_err());
    assert!(!dir.path().join("evidence/GP-E01.json").exists());
}
