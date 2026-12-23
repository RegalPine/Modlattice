//! 解析保真度与语义损失记录（MLT-MODEL-IMPL-05 §11 / MLT-MODEL-03 §8.1 / MDP4-05）。
//!
//! ## 保真度与损失分开记录（§8.1）
//!
//! [`Fidelity`] 回答「整体保留到什么程度」这一**分级结论**；[`SemanticLoss`] 回答「具体丢了
//! 哪一类语义、为什么丢、丢了之后原文还在不在」这一**可枚举明细**。两者刻意分开：一个等级
//! 数字掩盖不了逐条损失清单，一份损失清单也不必强行压成单一等级（MLT-MODEL-03 §8.1 要求
//! 「语义损失可枚举且带 provenance」）。
//!
//! ## 与诊断、原生意向一致
//!
//! 每条 [`SemanticLoss`] 的 `preserved_in_native` 标记该语义是否仍完整存在于
//! [`crate::NativeContentReference`] 指向的原生字节里——即便统一表示未纳入，只要原文保留，
//! Round-trip 与后续升级就不算真正丢失（IMPL-03 §2 双表示）。

use serde::{Deserialize, Serialize};

/// 解析保真度等级（MLT-MODEL-03 §8.1 六档，词表锁死，不得擅自增删）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Fidelity {
    /// 完全一致：统一表示与原文语义逐条等价，可无损还原。
    Exact,
    /// 无损但含扩展：核心语义无损，语言扩展部分以原生引用原样保留。
    LosslessWithExtensions,
    /// 部分保留：已纳入可表达的子集，其余以诊断/损失清单暴露。
    Partial,
    /// 有损：确有语义在统一表示中无法承载（原文仍保留，供未来恢复）。
    Lossy,
    /// 不支持：该构造/语言首期明确不支持，未纳入。
    Unsupported,
    /// 未知：输入畸形到无法判定保真度。
    Unknown,
}

impl Fidelity {
    /// 稳定文本（进契约与摘要，避免依赖 Debug 形态）。
    pub fn as_str(self) -> &'static str {
        match self {
            Fidelity::Exact => "EXACT",
            Fidelity::LosslessWithExtensions => "LOSSLESS_WITH_EXTENSIONS",
            Fidelity::Partial => "PARTIAL",
            Fidelity::Lossy => "LOSSY",
            Fidelity::Unsupported => "UNSUPPORTED",
            Fidelity::Unknown => "UNKNOWN",
        }
    }

    /// 是否属于「核心可用」等级（Exact / 无损含扩展 / 部分）——供上层判断能否继续处理。
    pub fn is_usable(self) -> bool {
        matches!(
            self,
            Fidelity::Exact | Fidelity::LosslessWithExtensions | Fidelity::Partial
        )
    }
}

/// 一处语义损失的明细（带 provenance，§8.1）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticLoss {
    /// 损失类别（如 `profile-application`、`diagram-layout`、`stereotype`），非穷举枚举而是稳定标签。
    pub category: String,
    /// 人类可读说明：丢了什么、为何在统一表示里无法承载。
    pub detail: String,
    /// 该语义是否仍完整保留在原生字节里（`NativeContentReference` 指向的原文）。
    pub preserved_in_native: bool,
}

impl SemanticLoss {
    /// 构造一条损失记录。
    pub fn new(
        category: impl Into<String>,
        detail: impl Into<String>,
        preserved_in_native: bool,
    ) -> Self {
        Self {
            category: category.into(),
            detail: detail.into(),
            preserved_in_native,
        }
    }
}

/// 一次投影的保真结论 + 逐条损失清单。等级与明细同时在场，避免「用一个数字掩盖损失」。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FidelityReport {
    fidelity: Fidelity,
    losses: Vec<SemanticLoss>,
}

impl FidelityReport {
    /// 由等级与清单构造。
    pub fn new(fidelity: Fidelity, losses: Vec<SemanticLoss>) -> Self {
        Self { fidelity, losses }
    }

    /// 完全保留（无损失）。
    pub fn exact() -> Self {
        Self {
            fidelity: Fidelity::Exact,
            losses: Vec::new(),
        }
    }

    /// 保真等级。
    pub fn fidelity(&self) -> Fidelity {
        self.fidelity
    }

    /// 逐条损失清单。
    pub fn losses(&self) -> &[SemanticLoss] {
        &self.losses
    }

    /// 是否有任何语义损失被记录。
    pub fn has_loss(&self) -> bool {
        !self.losses.is_empty()
    }

    /// 确定性结构表示（键跟随语义，供摘要/契约共用）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "fidelity": self.fidelity.as_str(),
            "losses": self
                .losses
                .iter()
                .map(|loss| serde_json::json!({
                    "category": loss.category,
                    "detail": loss.detail,
                    "preservedInNative": loss.preserved_in_native,
                }))
                .collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn fidelity_wordlist_matches_the_six_documented_levels() {
        // MLT-MODEL-03 §8.1 六档，文本口径稳定，不得随意改名。
        assert_eq!(Fidelity::Exact.as_str(), "EXACT");
        assert_eq!(
            Fidelity::LosslessWithExtensions.as_str(),
            "LOSSLESS_WITH_EXTENSIONS"
        );
        assert_eq!(Fidelity::Partial.as_str(), "PARTIAL");
        assert_eq!(Fidelity::Lossy.as_str(), "LOSSY");
        assert_eq!(Fidelity::Unsupported.as_str(), "UNSUPPORTED");
        assert_eq!(Fidelity::Unknown.as_str(), "UNKNOWN");
        assert!(Fidelity::Partial.is_usable());
        assert!(!Fidelity::Unsupported.is_usable());
    }

    #[test]
    fn report_keeps_level_and_itemized_losses_together() {
        let report = FidelityReport::new(
            Fidelity::Partial,
            vec![SemanticLoss::new(
                "diagram-layout",
                "图形坐标未纳入统一表示",
                true,
            )],
        );
        assert!(report.has_loss());
        let value = report.to_value();
        assert_eq!(value["fidelity"], serde_json::json!("PARTIAL"));
        assert_eq!(value["losses"].as_array().unwrap().len(), 1);
        // 原文保留标记必须可见：损失不等于永久丢弃。
        assert_eq!(
            value["losses"][0]["preservedInNative"],
            serde_json::json!(true)
        );
    }
}
