//! 规范来源：MLT-FV-011 §8.3/§14.4、MLT-FV-009 §16.2 + 计划 D7/FVP5-05。
//!
//! 覆盖三条硬禁令的负向 + 变异翻转：
//! ① 分母为零 → `N/A`（绝不 0% / 100%，FV-011:382）；
//! ② 覆盖度多维分列、可信度四维，绝不塌成单一数（FV-011:202 / FV-009 §16.2）；
//! ③ 指标真由样本驱动（翻转逻辑结论 / 完整性 → 比例随之变），非硬编码。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_formal::metrics::{
    GovernanceMetrics, MetricRatio, MetricsCollector, ObligationSample,
};

fn sample(logical: &str, executed: bool, completeness: &str) -> ObligationSample {
    ObligationSample {
        logical_result: logical.to_string(),
        executed,
        completeness: completeness.to_string(),
        semantic_translation: "EXACT".to_string(),
        evidence_status: "VALID".to_string(),
        applicability: "APPLICABLE".to_string(),
    }
}

// ─────────────── 禁令①：分母零 → N/A，绝不 0% / 100% ───────────────

#[test]
fn empty_input_yields_na_ratios_and_not_executed_status() {
    let m = MetricsCollector::new().collect(&[]);
    assert_eq!(
        m.execution_status, "NOT_EXECUTED",
        "空台账必 NOT_EXECUTED（复用 Tally）"
    );
    assert_eq!(m.target_count, 0);
    // 四维比例全 N/A，无一塌成 0% 或 100%。
    assert_eq!(m.coverage.execution, MetricRatio::NotApplicable);
    assert_eq!(m.coverage.proved, MetricRatio::NotApplicable);
    assert_eq!(m.coverage.proved_of_executed, MetricRatio::NotApplicable);
    assert_eq!(m.credibility.evidence_valid, MetricRatio::NotApplicable);
    assert_eq!(m.risk.open_ratio, MetricRatio::NotApplicable);

    let ext = m.to_extensions();
    assert_eq!(ext["coverage"]["execution"]["status"], "N/A");
    // 反向锁：空实现不得在 extensions 里出现任何 percent=0 或 100 的伪读数。
    assert!(ext.to_string().contains("\"N/A\""), "空实现应报 N/A：{ext}");
    assert!(
        ext["coverage"]["execution"].get("percent").is_none(),
        "N/A 读数不得携带 percent（禁 0%）"
    );
}

#[test]
fn zero_denominator_ratio_is_always_not_applicable() {
    // 分子非零但分母零，同样 N/A（分母决定可读性，绝不外推 100%）。
    assert_eq!(MetricRatio::new(0, 0), MetricRatio::NotApplicable);
    assert_eq!(MetricRatio::new(5, 0), MetricRatio::NotApplicable);
    assert!(!MetricRatio::new(3, 0).is_measured());
    assert_eq!(MetricRatio::new(3, 0).to_json()["status"], "N/A");
    // 正常分母才 MEASURED。
    assert_eq!(MetricRatio::new(1, 2).to_json()["percent"], 50.0);
    assert!(MetricRatio::new(1, 2).is_measured());
}

// ─────────────── 禁令②：多维分列，绝不单一数 ───────────────

#[test]
fn coverage_and_credibility_are_multi_dimensional() {
    let samples = vec![
        sample("PROVED", true, "COMPLETE"),
        sample("UNKNOWN", true, "BOUNDED"),
    ];
    let m = MetricsCollector::new().collect(&samples);
    let ext = m.to_extensions();
    // 覆盖度三式分列（§8.3），非单一覆盖率。
    assert!(ext["coverage"]["execution"].is_object());
    assert!(ext["coverage"]["proved"].is_object());
    assert!(ext["coverage"]["proved_of_executed"].is_object());
    // 可信度四维并存（FV-009 §16.2），非单一分数。
    assert!(ext["credibility"]["evidence_valid"].is_object());
    assert!(ext["credibility"]["translation_exact"].is_object());
    assert!(ext["credibility"]["completeness_full"].is_object());
    assert!(ext["credibility"]["applicable"].is_object());
}

#[test]
fn credibility_defect_in_one_dimension_is_not_averaged_away() {
    // 仅证据维度不达标（其余 EXACT/COMPLETE/APPLICABLE 皆好）→ evidence_valid 比例应独立暴露缺口，
    // 不被其余维度平均掩盖（FV-009 §16.2「不能通过简单平均分掩盖关键缺陷」）。
    let mut bad = sample("PROVED", true, "COMPLETE");
    bad.evidence_status = "INVALID".to_string();
    let good = sample("PROVED", true, "COMPLETE");
    let m = MetricsCollector::new().collect(&[bad, good]);
    assert_eq!(m.credibility.evidence_valid, MetricRatio::new(1, 2)); // 50%，缺口可见
    assert_eq!(m.credibility.translation_exact, MetricRatio::new(2, 2)); // 100%，未被拖累
    assert_eq!(m.risk.evidence_gap, 1, "无效证据计入 EVIDENCE_GAP 风险信号");
}

// ─────────────── 禁令③：分母完整性可见（§14.4 部分集不冒充全集） ───────────────

#[test]
fn proved_of_executed_does_not_masquerade_as_full_model_coverage() {
    // 目标集 2，仅执行 1 且该 1 为 PROVED：R_proved=100%（已执行中全证），
    // 但 C_proved=50%（占目标集）——两个口径并存 + target_count 暴露，禁把 1/1 说成全模型 100%。
    let m = MetricsCollector::new().collect(&[
        sample("PROVED", true, "COMPLETE"),
        sample("NOT_EVALUATED", false, "UNKNOWN"),
    ]);
    assert_eq!(m.coverage.proved_of_executed, MetricRatio::new(1, 1));
    assert_eq!(m.coverage.proved, MetricRatio::new(1, 2));
    assert_eq!(m.coverage.execution, MetricRatio::new(1, 2));
    assert_eq!(m.execution_status, "PARTIAL", "有跳过 → 不得读成 PASSED");
    assert_eq!(m.risk.unresolved, 1);
    let ext = m.to_extensions();
    assert_eq!(ext["target_count"], 2, "分母完整性须在 extensions 可见");
}

// ─────────────── 变异：比例真由样本驱动 ───────────────

#[test]
fn mutation_flip_proved_to_unknown_moves_ratios() {
    let before = MetricsCollector::new().collect(&[
        sample("PROVED", true, "COMPLETE"),
        sample("PROVED", true, "COMPLETE"),
    ]);
    // 变异：把一条 PROVED 翻成 UNKNOWN（模拟引擎结论翻转）。
    let after = MetricsCollector::new().collect(&[
        sample("PROVED", true, "COMPLETE"),
        sample("UNKNOWN", true, "COMPLETE"),
    ]);
    assert_eq!(before.coverage.proved, MetricRatio::new(2, 2));
    assert_eq!(after.coverage.proved, MetricRatio::new(1, 2));
    assert_ne!(
        before.coverage.proved, after.coverage.proved,
        "翻转结论必须改变已证明比例（指标非硬编码）"
    );
}

#[test]
fn mutation_flip_completeness_drops_adequacy_and_credibility() {
    let complete = MetricsCollector::new().collect(&[sample("PROVED", true, "COMPLETE")]);
    let bounded = MetricsCollector::new().collect(&[sample("PROVED", true, "BOUNDED")]);
    assert_eq!(complete.adequacy.completeness, MetricRatio::new(1, 1));
    assert_eq!(bounded.adequacy.completeness, MetricRatio::new(0, 1));
    assert_eq!(
        bounded.credibility.completeness_full,
        MetricRatio::new(0, 1)
    );
}

// ─────────────── 辅助：确收全执行全通过态 ───────────────

#[test]
fn all_executed_no_skip_converges_to_passed() {
    let m: GovernanceMetrics = MetricsCollector::new().collect(&[
        sample("PROVED", true, "COMPLETE"),
        sample("DISPROVED", true, "COMPLETE"),
    ]);
    assert_eq!(m.execution_status, "PASSED");
    assert_eq!(m.target_count, 2);
    // decisive = PROVED + DISPROVED = 2/2（§8.2 二者均属已执行验证）。
    assert_eq!(m.adequacy.decisive, MetricRatio::new(2, 2));
}
