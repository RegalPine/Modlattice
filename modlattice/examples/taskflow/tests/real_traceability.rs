//! B07 §3 集成验收：TaskFlow 追踪阶段走真实仓储，覆盖率真算、无伪造。
//!
//! 跑 Phase 1/2 产生真实需求与三层模型资产，再直接调用追踪阶段：
//! - 追踪边由真实 UUID 身份产生并可回读；
//! - 覆盖率分母 = 真实需求数，绝非硬编码 83%；
//! - 完整需求链可正向追踪到模型集合。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use taskflow::e2e::GoldenProjectE2E;
use taskflow::e2e::traceability;

#[test]
fn traceability_derives_real_edges_and_coverage() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::try_new(dir.path()).expect("宿主应装配成功");
    e2e.run_phase1().expect("Phase 1 应成功");
    e2e.run_phase2().expect("Phase 2 应成功");

    let host = e2e.host().expect("Phase 1/2 成功后宿主可用");
    let run = e2e.run_context();

    let result = traceability::execute(host, run).expect("真实资产下追踪阶段应成功");
    let report = &result.traceability_report;

    // 覆盖率来自真实需求分母，且分母 = 上游真实入库需求数。
    let total = report["coverage"]["total_requirements"].as_u64().unwrap();
    assert_eq!(
        total as usize,
        run.requirements.len(),
        "覆盖率分母必须等于真实需求数"
    );
    assert!(total > 0, "应有真实需求参与覆盖计算");

    // 每条需求链都从真实资产正向可达至少领域模型（完整需求链可走通）。
    let chains = report["requirement_chains"].as_array().unwrap();
    assert_eq!(chains.len(), run.requirements.len());
    for chain in chains {
        let reachable = chain["reachable_models"].as_array().unwrap();
        assert!(!reachable.is_empty(), "需求应能追踪到派生模型: {chain:?}");
    }

    // 反证：不得残留伪造的固定覆盖率。
    let rendered = report["coverage"]["coverage_rate_percent"]
        .as_f64()
        .unwrap();
    assert!(
        (rendered - 83.0).abs() > f64::EPSILON,
        "覆盖率必须由真实边计算，不得等于历史伪造值 83"
    );
}

#[test]
fn traceability_fails_closed_without_model_assets() {
    // 只跑 Phase 1（有需求，无三层模型）→ 追踪阶段应因缺模型资产失败，而非自造身份。
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::try_new(dir.path()).expect("宿主应装配成功");
    e2e.run_phase1().expect("Phase 1 应成功");

    let host = e2e.host().unwrap();
    let run = e2e.run_context();
    let err = traceability::execute(host, run).expect_err("缺三层模型时必须失败，不得伪造链条");
    assert!(
        err.to_string().contains("模型") || err.to_string().contains("B04"),
        "失败原因应指向缺失真实上游资产: {err}"
    );
}
