//! 增量演进集成测试（BASE-04 §12 / B07 §8）。
//!
//! 覆盖两类事实：
//! 1. **fail-closed**：上游无真实资产时增量必须失败，绝不合成标签需求或 GP-E18。
//! 2. **十三步全通**：跑完 Phase 1/2 后执行增量，标签需求入完整需求链、产生新领域
//!    修订、冻结独立 Project Baseline 并落库；升级前的需求与模型数据全部保留。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use taskflow::e2e::GoldenProjectE2E;

/// 无上游资产时增量必须 fail-closed，且不写出成功证据。
#[test]
fn incremental_fails_closed_without_upstream_assets() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::try_new(dir.path()).expect("宿主应装配成功");
    let err = e2e
        .run_incremental()
        .expect_err("无上游需求资产时增量应失败");
    assert!(
        err.to_string().contains("GP-E18") || err.to_string().contains("拒绝"),
        "失败原因应指向拒绝合成: {err}"
    );
    assert!(!dir.path().join("evidence/GP-E18.json").exists());
}

/// 只跑 Phase 1（有需求无模型基线）时增量仍应 fail-closed，不伪造十三步。
#[test]
fn incremental_requires_model_baseline_from_phase2() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::try_new(dir.path()).expect("宿主应装配成功");
    e2e.run_phase1().expect("Phase 1 应成功");
    let err = e2e
        .run_incremental()
        .expect_err("缺 Model Baseline 时增量应失败而非自造");
    assert!(
        err.to_string().contains("基线") || err.to_string().contains("模型"),
        "失败应指向缺失上游基线/模型资产: {err}"
    );
}

/// 十三步全通：标签需求入链、新领域修订、独立 Project Baseline 冻结落库、旧数据保留。
#[test]
fn tag_incremental_runs_thirteen_steps_and_preserves_prior_data() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::try_new(dir.path()).expect("宿主应装配成功");
    e2e.run_phase1().expect("Phase 1 应成功");
    e2e.run_phase2().expect("Phase 2 应成功");

    let requirement_count_before = e2e.run_context().requirements.len();
    let old_domain_revision = e2e
        .run_context()
        .require_model("taskflow.domain.model")
        .expect("Phase 2 应产出领域模型修订")
        .revision_id
        .clone();

    let phase = e2e.run_incremental().expect("上游齐备时十三步增量应成功");
    assert!(phase.success, "增量阶段应判定成功: {:?}", phase.details);

    let ev = &phase.details["incremental_evidence"];
    assert_eq!(ev["all_steps_completed"], true);

    // 标签需求进入完整需求链（独立身份 + 已确认修订）。
    let tag_model = ev["new_requirement"]["model_id"].as_str().unwrap();
    assert!(!tag_model.is_empty(), "标签需求应有真实资产身份");
    assert_eq!(
        ev["new_requirement"]["statement"].as_str().unwrap(),
        "任务应支持标签，用户可以为任务添加多个标签，并按照标签筛选任务"
    );

    // 新领域修订产生，且旧修订仍可回读（追加迁移不删旧数据）。
    let new_revision = ev["domain_model"]["new_revision_id"].as_str().unwrap();
    assert_ne!(
        new_revision, old_domain_revision,
        "增量应追加新修订而非复用旧 head"
    );
    assert_eq!(
        ev["domain_model"]["previous_revision_still_readable"], true,
        "增量后旧领域修订必须仍可回读"
    );
    assert!(
        ev["domain_model"]["entities_after"].as_u64().unwrap()
            > ev["domain_model"]["entities_before"].as_u64().unwrap(),
        "标签实体应被追加进领域模型"
    );

    // 差异由真实字节摘要计算：新增 tag.rs 至少 1 个。
    assert!(
        ev["change_diff"]["added"].as_u64().unwrap() >= 1,
        "工程差异应识别出新增产物: {ev}"
    );

    // 冲突显式报告 + 用户编辑未被覆盖（§2/§11：无授权不自动覆盖）。
    assert!(
        ev["conflicts_reported"].as_u64().unwrap() >= 1,
        "应显式报告用户编辑冲突"
    );
    assert_eq!(
        ev["user_edit_preserved"], true,
        "增量同步不得覆盖用户编辑（§2/§11）"
    );
    // 安全落盘或挂起二选一，但绝不允许未授权破坏性覆盖磁盘。
    let reported = ev["conflicts_reported"].as_u64().unwrap();
    let acted = ev["conflicts_held_pending"].as_array().unwrap().len()
        + ev["conflicts_resolved_safe"].as_array().unwrap().len();
    assert_eq!(
        acted as u64, reported,
        "每条冲突都应被显式处置（挂起或安全落盘），不得静默吞掉"
    );

    // 回归覆盖原有核心能力。
    assert_eq!(ev["regression"]["core_capabilities_preserved"], true);

    // Project Baseline 真冻结：独立身份、非别名、已验证、可回读。
    let pb = &ev["project_baseline"];
    assert_eq!(pb["independent_from_model_baseline"], true);
    assert_eq!(pb["verified"], true);
    assert!(pb["frozen_digest"].as_str().unwrap().len() == 64);
    assert!(pb["artifact_count"].as_u64().unwrap() >= 1);

    // 旧数据保留：需求链只增不减。
    assert_eq!(
        ev["preserved"]["requirement_count_before"]
            .as_u64()
            .unwrap() as usize,
        requirement_count_before
    );
    assert_eq!(
        e2e.run_context().requirements.len(),
        requirement_count_before + 1,
        "标签需求应以追加方式纳入，旧需求全部保留"
    );
}

/// 落库核对：重开运行时（不重复发布能力）后 Project Baseline 仍可从 SQLite 回读。
#[test]
fn project_baseline_persists_and_reads_back() {
    let dir = tempfile::tempdir().unwrap();
    let baseline_id = {
        let mut e2e = GoldenProjectE2E::try_new(dir.path()).expect("宿主应装配成功");
        e2e.run_phase1().expect("Phase 1 应成功");
        e2e.run_phase2().expect("Phase 2 应成功");
        let phase = e2e.run_incremental().expect("增量应成功");
        phase.details["incremental_evidence"]["project_baseline"]["baseline_id"]
            .as_str()
            .unwrap()
            .to_string()
    };

    // 新开一个只装配（不发布能力）的运行时句柄，按身份从同一 SQLite 回读，
    // 证明真的落库且追加迁移未删旧库，而非仅内存态。
    let runtime = modlattice_runtime::assembly::CoreRuntime::local_with_policy_gate(dir.path())
        .expect("重开运行时应成功");
    let parsed = modlattice_kernel::BaselineId::parse(&baseline_id).unwrap();
    let stored = runtime
        .project_baselines()
        .get(parsed)
        .expect("回读不应报错")
        .expect("重开后 Project Baseline 应仍可回读");
    assert!(stored.verified);
    assert_eq!(stored.frozen_digest.len(), 64);
}
