//! 治理度量：四维指标（覆盖率 / 充分性 / 可信度 / 风险）—— MLT-FV-011 §8.3/§14.4/§16、
//! MLT-FV-009 §16（可信度多维、不采用简单平均分）+ 计划 D7/FVP5-05。
//!
//! ## 单一真源与复用面
//!
//! - 分母全部取自义务样本集（`|P_s|` / `|P_executed|` / `|P_proved|`，§8.3 三式），
//!   执行收敛态复用 [`crate::tally::Tally::into_status`]（`executed==0 → NOT_EXECUTED`），
//!   **不新造第四套状态词**（MLT-PLAN-FV-001 §1.3）；
//! - 输出投影进既有契约 `extensions` 自由对象（[`crate::metrics::GovernanceMetrics::to_extensions`]），
//!   **不新增 schema 文件**（`fv-contract-check` 的「Schema 份数=19」不变）。
//!
//! ## 三条硬禁令（本模块类型层落地，测试各配负向 + 变异）
//!
//! 1. **分母为零 → `MetricRatio::NotApplicable`**，绝不塌成 0% 或 100%（FV-011:382）；
//! 2. **多维而非单一覆盖率**：覆盖度分列 `execution / proved / proved_of_executed`，
//!    不得用一个数代替（FV-011:202）；
//! 3. **可信度不做简单平均 / 不塌成单一分数**：`CredibilityMetrics` 保留四维子比率，
//!    任一维度缺陷不被其余维度抵消（FV-009 §16.2）。

use serde_json::{Value, json};

use crate::tally::{Tally, TallyStatus};

/// 单条义务的度量样本（分母口径来源；由回执逐义务结论 + 命令语义前置联表投影）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObligationSample {
    /// 归一后的逻辑结论（§5.2 九值之一，或映射拒绝/错误的稳定码）。
    pub logical_result: String,
    /// 是否真判定过（对应 [`crate::tally::Tally::record_executed`]；引擎缺位跳过为 `false`）。
    pub executed: bool,
    /// 完整性（`COMPLETE` / `BOUNDED` / `PARTIAL` / `UNKNOWN`，state-registry `fv_result_completeness`）。
    pub completeness: String,
    /// 语义翻译保真度（`EXACT` / `PARTIAL` / `LOSSY`）。
    pub semantic_translation: String,
    /// 证据状态（state-registry `fv_proof_evidence`，`VALID` 为达标）。
    pub evidence_status: String,
    /// 适用性（`APPLICABLE` 为达标）。
    pub applicability: String,
}

/// 比率读数（FV-011:382：分母为零必为 [`crate::metrics::MetricRatio::NotApplicable`]，禁 0% / 100%）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MetricRatio {
    /// 分母为零：无目标可度量，报告 `N/A`（绝不塌成 0% 或 100%）。
    NotApplicable,
    /// 已度量：保留分子 / 分母原值（§14.4 分母完整性可审计）与百分比。
    Measured {
        /// 满足准则的单元数（分子）。
        numerator: u32,
        /// 目标单元总数（分母，非零）。
        denominator: u32,
        /// 百分比（0~100，由分子 / 分母实算）。
        percent: f64,
    },
}

impl MetricRatio {
    /// 由真实分子 / 分母构造；分母为 0 → [`crate::metrics::MetricRatio::NotApplicable`]（绝不 0% / 100%）。
    #[must_use]
    pub fn new(numerator: u32, denominator: u32) -> Self {
        if denominator == 0 {
            Self::NotApplicable
        } else {
            let percent = f64::from(numerator) / f64::from(denominator) * 100.0;
            Self::Measured {
                numerator,
                denominator,
                percent,
            }
        }
    }

    /// 投影为 `extensions` 自由对象的字段值（不进 `decision_projection` / `decision_digest`）。
    #[must_use]
    pub fn to_json(self) -> Value {
        match self {
            Self::NotApplicable => json!({ "status": "N/A" }),
            Self::Measured {
                numerator,
                denominator,
                percent,
            } => json!({
                "status": "MEASURED",
                "numerator": numerator,
                "denominator": denominator,
                "percent": percent,
            }),
        }
    }

    /// 是否已度量（分母非零）。
    #[must_use]
    pub fn is_measured(self) -> bool {
        matches!(self, Self::Measured { .. })
    }
}

/// 覆盖率（§8.3：`C_execution / C_proved / R_proved` 三项分列，绝不合并为单一覆盖率——FV-011:202）。
#[derive(Debug, Clone, PartialEq)]
pub struct CoverageMetrics {
    /// `C_execution = |已执行| / |目标集|`（验证执行覆盖率）。
    pub execution: MetricRatio,
    /// `C_proved = |PROVED| / |目标集|`（目标范围内的已证明比例）。
    pub proved: MetricRatio,
    /// `R_proved = |PROVED| / |已执行|`（已执行属性中的证明成功比例）。
    pub proved_of_executed: MetricRatio,
}

/// 充分性（§16：验证是否足以支持目标——取「判定决定性」与「完整性达标」两投影）。
#[derive(Debug, Clone, PartialEq)]
pub struct AdequacyMetrics {
    /// 决定性结论（`PROVED` / `DISPROVED`，§8.2 均属「已执行验证」）占已执行比例。
    pub decisive: MetricRatio,
    /// 完整性达标（`completeness==COMPLETE`）占目标集比例。
    pub completeness: MetricRatio,
}

/// 可信度（MLT-FV-009 §16.2：多维子比率，**绝不塌成单一分数、不做简单平均**）。
#[derive(Debug, Clone, PartialEq)]
pub struct CredibilityMetrics {
    /// 证据有效（`evidence_status==VALID`）占目标集比例。
    pub evidence_valid: MetricRatio,
    /// 语义翻译精确（`semantic_translation==EXACT`）占目标集比例。
    pub translation_exact: MetricRatio,
    /// 完整性无界（`completeness==COMPLETE`）占目标集比例。
    pub completeness_full: MetricRatio,
    /// 适用（`applicability==APPLICABLE`）占目标集比例。
    pub applicable: MetricRatio,
}

/// 风险（§15 缺口计数的有界投影；分母未知时比例 → `N/A`）。
#[derive(Debug, Clone, PartialEq)]
pub struct RiskMetrics {
    /// 未决出（诚实未执行）义务数（PROOF_GAP 信号）。
    pub unresolved: u32,
    /// 语义有损（`semantic_translation!=EXACT`）义务数（SEMANTIC_GAP 信号）。
    pub lossy_translation: u32,
    /// 证据缺失 / 无效（`evidence_status!=VALID`）义务数（EVIDENCE_GAP 信号）。
    pub evidence_gap: u32,
    /// 风险敞口：未决占目标集比例（分母 0 → `N/A`）。
    pub open_ratio: MetricRatio,
}

/// 四维治理度量（覆盖率 / 充分性 / 可信度 / 风险 + 台账收敛态复用 [`crate::tally::Tally`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct GovernanceMetrics {
    /// 台账收敛态码（复用 [`crate::tally::Tally::into_status`]；空实现 `executed==0 → NOT_EXECUTED`）。
    pub execution_status: String,
    /// 目标集大小（分母完整性可见，§14.4：部分识别集合不得冒充全模型）。
    pub target_count: u32,
    /// 覆盖率三维。
    pub coverage: CoverageMetrics,
    /// 充分性两维。
    pub adequacy: AdequacyMetrics,
    /// 可信度四维（非单一数）。
    pub credibility: CredibilityMetrics,
    /// 风险计数与敞口。
    pub risk: RiskMetrics,
}

/// 四维指标收集器（纯函数，无 IO / 无引擎依赖，可离线单测）。
#[derive(Debug, Default, Clone, Copy)]
pub struct MetricsCollector;

impl MetricsCollector {
    /// 新建收集器（无状态）。
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// 从义务样本集收集四维指标。空集 → 全维度 `N/A` + 台账 `NOT_EXECUTED`（绝不 0% / 100% 伪通过）。
    #[must_use]
    pub fn collect(&self, samples: &[ObligationSample]) -> GovernanceMetrics {
        let denominator = samples.len() as u32;
        let executed = samples.iter().filter(|s| s.executed).count() as u32;
        let proved = samples
            .iter()
            .filter(|s| s.logical_result == "PROVED")
            .count() as u32;
        let decisive = samples
            .iter()
            .filter(|s| matches!(s.logical_result.as_str(), "PROVED" | "DISPROVED"))
            .count() as u32;
        let completeness_full = samples
            .iter()
            .filter(|s| s.completeness == "COMPLETE")
            .count() as u32;
        let translation_exact = samples
            .iter()
            .filter(|s| s.semantic_translation == "EXACT")
            .count() as u32;
        let evidence_valid = samples
            .iter()
            .filter(|s| s.evidence_status == "VALID")
            .count() as u32;
        let applicable = samples
            .iter()
            .filter(|s| s.applicability == "APPLICABLE")
            .count() as u32;
        let unresolved = denominator - executed;
        let lossy = denominator - translation_exact;
        let evidence_gap = denominator - evidence_valid;

        // 台账收敛态复用 Tally 单一真源（不新造状态词）：已判定 → record_executed，未执行 → record_skip。
        let mut tally = Tally::new();
        for sample in samples {
            if sample.executed {
                tally.record_executed();
            } else {
                tally.record_skip("未执行", Some(sample.logical_result.clone()));
            }
        }
        let (status, _) = tally.into_status();

        GovernanceMetrics {
            execution_status: status_code(status).to_string(),
            target_count: denominator,
            coverage: CoverageMetrics {
                execution: MetricRatio::new(executed, denominator),
                proved: MetricRatio::new(proved, denominator),
                proved_of_executed: MetricRatio::new(proved, executed),
            },
            adequacy: AdequacyMetrics {
                decisive: MetricRatio::new(decisive, executed),
                completeness: MetricRatio::new(completeness_full, denominator),
            },
            credibility: CredibilityMetrics {
                evidence_valid: MetricRatio::new(evidence_valid, denominator),
                translation_exact: MetricRatio::new(translation_exact, denominator),
                completeness_full: MetricRatio::new(completeness_full, denominator),
                applicable: MetricRatio::new(applicable, denominator),
            },
            risk: RiskMetrics {
                unresolved,
                lossy_translation: lossy,
                evidence_gap,
                open_ratio: MetricRatio::new(unresolved, denominator),
            },
        }
    }
}

impl GovernanceMetrics {
    /// 投影进既有契约 schema 的 `extensions` 自由对象（不新增 schema 文件 → 19 不变）。
    ///
    /// 该投影**不进入** `decision_projection` / `decision_digest`（非确定量绝不进摘要，计划 D7）。
    #[must_use]
    pub fn to_extensions(&self) -> Value {
        json!({
            "execution_status": self.execution_status,
            "target_count": self.target_count,
            "coverage": {
                "execution": self.coverage.execution.to_json(),
                "proved": self.coverage.proved.to_json(),
                "proved_of_executed": self.coverage.proved_of_executed.to_json(),
            },
            "adequacy": {
                "decisive": self.adequacy.decisive.to_json(),
                "completeness": self.adequacy.completeness.to_json(),
            },
            "credibility": {
                "evidence_valid": self.credibility.evidence_valid.to_json(),
                "translation_exact": self.credibility.translation_exact.to_json(),
                "completeness_full": self.credibility.completeness_full.to_json(),
                "applicable": self.credibility.applicable.to_json(),
            },
            "risk": {
                "unresolved": self.risk.unresolved,
                "lossy_translation": self.risk.lossy_translation,
                "evidence_gap": self.risk.evidence_gap,
                "open_ratio": self.risk.open_ratio.to_json(),
            },
        })
    }
}

/// [`crate::tally::TallyStatus`] → 稳定 SCREAMING 码（复用既有词表，不新造）。
fn status_code(status: TallyStatus) -> &'static str {
    status.as_code()
}
