//! 治理度量的应用侧投影（MLT-FV-011 §8.3 / MLT-FV-009 §16 + 计划 D7/FVP5-05）。
//!
//! [`crate::verification::metrics::collect`] 把 [`crate::verification::outcome::VerificationCommand`]（语义前置：
//! completeness / semantic_translation / evidence_status / applicability）与
//! [`crate::verification::outcome::VerificationReceipt`]（逐义务结论：native / logical_result）
//! 按 `obligation_id` 联表成 [`modlattice_formal::metrics::ObligationSample`]，交
//! [`modlattice_formal::metrics::MetricsCollector`] 产四维指标。
//!
//! 红线（D7）：
//! - **[`crate::verification::outcome::decision_projection`] 不改**——非确定量绝不进 `decision_digest`；
//!   本模块只在回执之外另算度量，命中/真跑路径皆不触碰摘要；
//! - 台账收敛态**以回执 `tally_status` 为准**（[`modlattice_formal::tally`] 单一真源已由服务算出），
//!   度量不自建第二套裁决，仅把其余四维比例呈现进 `extensions`。

use modlattice_formal::metrics::{GovernanceMetrics, MetricsCollector, ObligationSample};
use serde_json::Value;

use super::outcome::{VerificationCommand, VerificationReceipt};

/// 联表命令语义前置 + 回执逐义务结论 → 四维治理度量。
#[must_use]
pub fn collect(cmd: &VerificationCommand, receipt: &VerificationReceipt) -> GovernanceMetrics {
    let samples = samples(cmd, receipt);
    let mut metrics = MetricsCollector::new().collect(&samples);
    // 收敛态以回执权威 tally_status 为准（服务已由 formal::tally 单一真源裁决，度量不重算）。
    metrics.execution_status = receipt.tally_status.clone();
    metrics
}

/// 四维指标 → 契约 `extensions` 自由对象值（供 REST/CLI/MCP 侧并入响应，非第二套门禁）。
#[must_use]
pub fn extensions_value(cmd: &VerificationCommand, receipt: &VerificationReceipt) -> Value {
    collect(cmd, receipt).to_extensions()
}

/// 按 `obligation_id` 联表出度量样本；回执有而命令无匹配时以**悲观默认**填充（不臆造达标）。
fn samples(cmd: &VerificationCommand, receipt: &VerificationReceipt) -> Vec<ObligationSample> {
    receipt
        .outcomes
        .iter()
        .map(|outcome| {
            let input = cmd
                .obligations
                .iter()
                .find(|i| i.obligation_id == outcome.obligation_id);
            ObligationSample {
                logical_result: outcome.logical_result.clone(),
                // 引擎缺位跳过行的 native 恒为 NOT_EXECUTED（服务保证），其余皆属已判定。
                executed: outcome.native != "NOT_EXECUTED",
                completeness: input
                    .map_or_else(|| "UNKNOWN".to_string(), |i| i.completeness.clone()),
                semantic_translation: input
                    .map_or_else(|| "LOSSY".to_string(), |i| i.semantic_translation.clone()),
                evidence_status: input
                    .map_or_else(|| "INVALID".to_string(), |i| i.evidence_status.clone()),
                applicability: input
                    .map_or_else(|| "NOT_APPLICABLE".to_string(), |i| i.applicability.clone()),
            }
        })
        .collect()
}
