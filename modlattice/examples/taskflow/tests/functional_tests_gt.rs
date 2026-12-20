//! GT-001~GT-012 功能测试验证（BASE-04 §14.1）。
//!
//! 验证生成的 TaskFlow 项目模板中包含完整的 12 项功能测试定义。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use taskflow::e2e::phase4_generation;

/// 验证功能测试模板渲染后包含 GT-001~GT-012 全部 12 项测试。
#[test]
fn gt_all_twelve_tests_present_in_template() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();

    let functional_test_path = Path::new(&result.output_dir).join("tests/functional.rs");
    assert!(
        functional_test_path.exists(),
        "tests/functional.rs 应已生成"
    );

    let content = std::fs::read_to_string(&functional_test_path).unwrap();

    // GT-001~GT-012 各项测试函数名应出现
    let expected_tests = [
        "gt_001", "gt_002", "gt_003", "gt_004", "gt_005", "gt_006", "gt_007", "gt_008", "gt_009",
        "gt_010", "gt_011", "gt_012",
    ];
    for test_name in &expected_tests {
        assert!(
            content.contains(test_name),
            "功能测试模板应包含 {test_name}"
        );
    }
}

#[test]
fn gt_001_create_project() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("post") && content.contains("projects"),
        "GT-001: 创建项目应有 post /projects"
    );
}

#[test]
fn gt_002_empty_project_name() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("empty") || content.contains("400"),
        "GT-002: 空项目名称应返回 400"
    );
}

#[test]
fn gt_003_create_task() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(content.contains("tasks"), "GT-003: 创建任务应有 tasks 端点");
}

#[test]
fn gt_004_empty_task_title() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("title"),
        "GT-004: 空任务标题应有 title 验证"
    );
}

#[test]
fn gt_005_list_project_tasks() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("GET") || content.contains("get"),
        "GT-005: 查询项目任务应有 GET 请求"
    );
}

#[test]
fn gt_006_filter_by_status() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("status") || content.contains("TODO"),
        "GT-006: 按状态筛选应有 status 参数"
    );
}

#[test]
fn gt_007_update_task() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("PATCH") || content.contains("patch"),
        "GT-007: 修改任务应有 PATCH 方法"
    );
}

#[test]
fn gt_008_change_task_status() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("IN_PROGRESS") || content.contains("DONE"),
        "GT-008: 状态变化应含状态枚举"
    );
}

#[test]
fn gt_009_complete_task() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("completed"),
        "GT-009: 完成任务应有 completed 相关字段"
    );
}

#[test]
fn gt_010_nonexistent_task() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("404") || content.contains("not_found"),
        "GT-010: 查询不存在任务应返回 404"
    );
}

#[test]
fn gt_011_delete_task() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("DELETE") || content.contains("delete"),
        "GT-011: 删除任务应有 DELETE 方法"
    );
}

#[test]
fn gt_012_delete_nonempty_project() {
    let dir = tempfile::tempdir().unwrap();
    let result = phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
    let content =
        std::fs::read_to_string(Path::new(&result.output_dir).join("tests/functional.rs")).unwrap();
    assert!(
        content.contains("nonempty") || content.contains("has_tasks") || content.contains("reject"),
        "GT-012: 删除非空项目应被拒绝"
    );
}
