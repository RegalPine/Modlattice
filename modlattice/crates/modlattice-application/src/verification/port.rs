//! 验证服务的外部端口（消费者拥有、runtime/infra 实现）。
//!
//! 沿用 formal-engine 的依赖倒置纪律：应用层只**声明**它需要的读侧端口，具体仓储实现由
//! 装配层反向注入，避免 application 直接依赖存储 Adapter（MLT-IMPL-02 §5.2 / ADR-018）。
//! 本阶段 [`crate::verification::port::VerificationBaselineSource`] 服务 `get_baseline` 读侧
//! （计划 C4/C6）；缺注入时 [`crate::verification::VerificationService::model_baseline`] 返回
//! `None`，由 REST handler 记未装配 503，绝不伪造基线。

use crate::error::ApplicationResult;
use crate::verification::outcome::ModelBaselineSummary;

/// 模型基线读侧端口：取模型当前修订的确定摘要（`get_baseline` 用）。
pub trait VerificationBaselineSource: Send + Sync {
    /// 取模型当前基线摘要；模型不存在返回 `Ok(None)`（区别于「未装配」的错误）。
    fn baseline_summary(&self, model_id: &str) -> ApplicationResult<Option<ModelBaselineSummary>>;
}
