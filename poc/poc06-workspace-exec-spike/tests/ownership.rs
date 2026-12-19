//! Artifact Ownership 最小样例（ARCH-015 §12.2 第 4 项，§12.3「用户修改文件不会被无条件覆盖」，R-006）。

#![allow(clippy::unwrap_used)]

mod support;

use poc01_domain_core::error::ErrorCategory;
use poc03_repo_port::sha256_hex;
use poc06_workspace_exec_spike::SafePath;
use poc06_workspace_exec_spike::ownership::{
    Ownership, WriteAction, guard_external_edit, plan_write,
};
use support::TempWorkspace;

/// 受守卫的写入执行器：只有 `Create` / `Overwrite` 才真正落盘，
/// `Blocked` / `SkipUnchanged` 一律不动磁盘——这就是 §12.3 那条验收的可执行形式。
/// 父目录不存在时需显式创建（已记录为阶段 5 必须接管的职责，见报告 §6）。
fn apply_plan(safe: &SafePath, content: &str, action: WriteAction) -> bool {
    match action {
        WriteAction::Create | WriteAction::Overwrite => {
            if let Some(parent) = safe.as_path().parent() {
                std::fs::create_dir_all(parent).expect("创建父目录");
            }
            std::fs::write(safe.as_path(), content).expect("写入")
        }
        WriteAction::Blocked | WriteAction::SkipUnchanged => {}
    }
    matches!(action, WriteAction::Create | WriteAction::Overwrite)
}

#[test]
fn generated_targets_get_create_overwrite_and_skip_decisions() {
    let ws = TempWorkspace::new("own-matrix");
    let root = ws.open();

    // 1) 目标不存在 → Create
    let fresh = root.resolve("src/generated/new.rs").expect("解析新建路径");
    let plan = plan_write(
        &fresh,
        "src/generated/new.rs".into(),
        Ownership::Generated,
        "fn generated() {}",
        None,
    )
    .expect("计划应成功");
    assert_eq!(plan.action, WriteAction::Create);
    assert_eq!(plan.previous_hash, None);
    assert_eq!(plan.intended_hash, sha256_hex("fn generated() {}"));

    // 2) 内容有变化 → Overwrite
    ws.write("src/generated/changed.rs", "old");
    let changed = root
        .resolve("src/generated/changed.rs")
        .expect("解析既有路径");
    let plan = plan_write(
        &changed,
        "src/generated/changed.rs".into(),
        Ownership::Generated,
        "new",
        Some(&ws.read("src/generated/changed.rs")),
    )
    .expect("计划应成功");
    assert_eq!(plan.action, WriteAction::Overwrite);
    assert_eq!(plan.previous_hash, Some(sha256_hex("old")));

    // 3) 内容摘要一致 → SkipUnchanged（幂等，不重复写盘）
    let same = plan_write(
        &changed,
        "src/generated/changed.rs".into(),
        Ownership::Generated,
        "old",
        Some("old"),
    )
    .expect("计划应成功");
    assert_eq!(same.action, WriteAction::SkipUnchanged);
    assert_eq!(same.previous_hash, Some(same.intended_hash.clone()));
}

#[test]
fn user_owned_targets_are_blocked_even_when_content_is_identical() {
    // 关键负面用例：「内容相同所以跳过」不能成为覆盖用户文件的借口——
    // Blocked 是安全决定，SkipUnchanged 是幂等优化，二者语义必须分离。
    let ws = TempWorkspace::new("own-blocked");
    let root = ws.open();
    ws.write("src/user-edit.rs", "fn user_logic() {}\n");
    let target = root.resolve("src/user-edit.rs").expect("解析用户文件");
    let disk = ws.read("src/user-edit.rs");

    for content in ["fn user_logic() {}\n", "// 平台想改写\n"] {
        let plan = plan_write(
            &target,
            "src/user-edit.rs".into(),
            Ownership::UserOwned,
            content,
            Some(&disk),
        )
        .expect("计划应成功");
        assert_eq!(plan.action, WriteAction::Blocked, "内容 = {content:?}");
        assert_eq!(plan.reason, "USER_OWNED 产出不被平台覆盖（R-006）");
    }

    // 执行器遵守计划 → 磁盘字节不变（无论内容相同还是不同，均不得写入）。
    let plan = plan_write(
        &target,
        "src/user-edit.rs".into(),
        Ownership::UserOwned,
        "x",
        Some(&disk),
    )
    .expect("计划");
    let wrote = apply_plan(&target, "x", plan.action);
    assert!(!wrote, "Blocked 不得触发写盘");
    assert_eq!(ws.read("src/user-edit.rs"), "fn user_logic() {}\n");
}

#[test]
fn stale_disk_snapshot_is_refused_instead_of_guessing() {
    // SafePath 说「存在」但调用方给的快照说「不存在」→ 快照不可信，拒绝写入。
    let ws = TempWorkspace::new("own-stale");
    let root = ws.open();
    ws.write("src/generated/stale.rs", "on disk");
    let target = root
        .resolve("src/generated/stale.rs")
        .expect("解析既有路径");
    let err = plan_write(
        &target,
        "src/generated/stale.rs".into(),
        Ownership::Generated,
        "new content",
        None,
    )
    .expect_err("快照与探测不一致必须报错");
    assert_eq!(err.code, "WORKSPACE_STATE_MISMATCH");
    assert_eq!(err.category, ErrorCategory::Conflict);
    // 拒绝后磁盘保持原状。
    assert_eq!(ws.read("src/generated/stale.rs"), "on disk");
}

#[test]
fn external_edit_guard_keeps_the_scene_instead_of_rolling_back() {
    // ARCH-010 §12.4：恢复/覆盖前重新核对磁盘摘要，偏离即停手保留现场，不用历史快照回滚用户改动。
    let ws = TempWorkspace::new("own-external");
    let rel = "src/generated/task.rs";
    let baseline_content = "fn generated() {}\n";
    ws.write(rel, baseline_content);
    let baseline_hash = sha256_hex(baseline_content);

    // 1) 磁盘仍等于基线 → 放行。
    guard_external_edit(rel, &baseline_hash, &ws.read(rel)).expect("一致应放行");

    // 2) 用户手工编辑了生成物 → 必须检出，且错误可定位到该文件。
    let edited = "fn generated() { /* 用户改动 */ }\n";
    ws.write(rel, edited);
    let disk_now = ws.read(rel);
    let err = guard_external_edit(rel, &baseline_hash, &disk_now).expect_err("外部改动必须被检出");
    assert_eq!(err.code, "WORKSPACE_EXTERNAL_EDIT");
    assert_eq!(err.category, ErrorCategory::Conflict);
    assert_eq!(err.path.as_deref(), Some(rel));

    // 3) 关键：归属为 Generated 时计划本身会判为 Overwrite（可覆盖），
    //    拦住覆盖的只能是「写前重新核对摘要」这一步——顺序错了就会静默吞掉用户改动。
    let root = ws.open();
    let target = root.resolve(rel).expect("解析生成物路径");
    let plan = plan_write(
        &target,
        rel.into(),
        Ownership::Generated,
        "// 平台重写\n",
        Some(&disk_now),
    )
    .expect("计划");
    assert_eq!(plan.action, WriteAction::Overwrite);
    if guard_external_edit(rel, &baseline_hash, &ws.read(rel)).is_ok() {
        apply_plan(&target, "// 平台重写\n", plan.action);
    }
    // 现场保留：用户改动仍在，既没被覆盖也没被回滚成基线。
    assert_eq!(ws.read(rel), edited);
}

#[test]
fn create_then_overwrite_round_trip_is_hash_consistent() {
    // 端到端：计划 → 落盘 → 重新解析 → 摘要与计划一致（证明 hash 口径可用）。
    let ws = TempWorkspace::new("own-roundtrip");
    let root = ws.open();
    let rel = "src/generated/round.rs";
    let content = "// round 1\n";
    let target = root.resolve(rel).expect("解析");
    let plan = plan_write(&target, rel.into(), Ownership::Generated, content, None).expect("计划");
    assert!(apply_plan(&target, content, plan.action));

    let reread = root.resolve(rel).expect("重新解析");
    assert!(reread.exists());
    let disk = std::fs::read_to_string(reread.as_path()).expect("读回");
    assert_eq!(sha256_hex(&disk), plan.intended_hash);
    let second = plan_write(
        &reread,
        rel.into(),
        Ownership::Generated,
        content,
        Some(&disk),
    )
    .expect("计划");
    assert_eq!(second.action, WriteAction::SkipUnchanged);
    assert!(
        !apply_plan(&reread, content, second.action),
        "幂等跳过不得写盘"
    );
}
