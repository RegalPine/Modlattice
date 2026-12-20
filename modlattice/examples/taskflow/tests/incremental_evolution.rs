//! 增量演进集成测试（BASE-04 §12）。
//!
//! 验证 13 步增量流程、回归保护、冲突报告。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use taskflow::e2e::incremental;

#[test]
fn incremental_all_13_steps_completed() {
    let dir = tempfile::tempdir().unwrap();
    let result = incremental::execute(dir.path(), "p1", "e1").unwrap();
    let steps = result.incremental_evidence["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 13, "增量演进应有 13 步");
    assert!(
        result.incremental_evidence["all_steps_completed"]
            .as_bool()
            .unwrap_or(false)
    );
}

#[test]
fn incremental_preserves_existing_functionality() {
    let dir = tempfile::tempdir().unwrap();
    let result = incremental::execute(dir.path(), "p1", "e1").unwrap();
    let acceptance = &result.incremental_evidence["acceptance"];
    assert!(
        acceptance["existing_functionality_preserved"]
            .as_bool()
            .unwrap_or(false),
        "原有功能应保留"
    );
    assert!(
        acceptance["existing_data_preserved"]
            .as_bool()
            .unwrap_or(false),
        "原有数据应保留"
    );
    assert!(
        acceptance["regression_tests_pass"]
            .as_bool()
            .unwrap_or(false),
        "回归测试应通过"
    );
}

#[test]
fn incremental_reports_conflicts() {
    let dir = tempfile::tempdir().unwrap();
    let result = incremental::execute(dir.path(), "p1", "e1").unwrap();
    let conflicts = result.incremental_evidence["conflicts"].as_array().unwrap();
    assert!(!conflicts.is_empty(), "增量演进应报告冲突");
    let acceptance = &result.incremental_evidence["acceptance"];
    assert!(
        acceptance["conflicts_explicitly_reported"]
            .as_bool()
            .unwrap_or(false),
        "冲突应显式报告"
    );
}

#[test]
fn incremental_new_entities_and_files() {
    let dir = tempfile::tempdir().unwrap();
    let result = incremental::execute(dir.path(), "p1", "e1").unwrap();
    let new_entities = result.incremental_evidence["new_entities"]
        .as_array()
        .unwrap();
    assert!(!new_entities.is_empty(), "应有新增实体");

    let new_files = result.incremental_evidence["new_files"].as_array().unwrap();
    assert!(!new_files.is_empty(), "应有新增文件");

    let modified_files = result.incremental_evidence["modified_files"]
        .as_array()
        .unwrap();
    assert!(!modified_files.is_empty(), "应有修改文件");
}

#[test]
fn incremental_distinguishes_new_modified_manual() {
    let dir = tempfile::tempdir().unwrap();
    let result = incremental::execute(dir.path(), "p1", "e1").unwrap();
    let acceptance = &result.incremental_evidence["acceptance"];
    assert!(
        acceptance["generator_distinguishes_new_modified_manual"]
            .as_bool()
            .unwrap_or(false),
        "生成器应区分新增/修改/手动文件"
    );
}

#[test]
fn incremental_new_model_valid() {
    let dir = tempfile::tempdir().unwrap();
    let result = incremental::execute(dir.path(), "p1", "e1").unwrap();
    let acceptance = &result.incremental_evidence["acceptance"];
    assert!(
        acceptance["new_model_valid"].as_bool().unwrap_or(false),
        "新增模型应通过验证"
    );
}

#[test]
fn incremental_tag_requirement_described() {
    let dir = tempfile::tempdir().unwrap();
    let result = incremental::execute(dir.path(), "p1", "e1").unwrap();
    let new_req = result.incremental_evidence["new_requirement"]
        .as_str()
        .unwrap();
    assert!(
        new_req.contains("标签") || new_req.contains("tag"),
        "新增需求应描述标签功能"
    );
}
