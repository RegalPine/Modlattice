//! Requirement 生命周期状态（MLT-02-02 §5.1 权威）。
//!
//! ## 词表来源与隔离纪律
//!
//! MLT-02-02 §5.1 的 Requirement 状态图给出**七态**（Imported / Analyzing / Draft /
//! InReview / Confirmed / Superseded / Archived）。这是全系统 Requirement 生命周期的
//! **唯一权威源**；MLT-05-02 §2.2 只列举 Draft / UnderReview / Confirmed 作为示意（含
//! "等"字，非完整），MLT-05-03 §3.1 `status` 字段仅指"当前状态"未给词表。因此本模块以
//! MLT-02-02 §5.1 为准。
//!
//! 与 MLT-IMPL-04 §12 ModelStatus 六态、MLT-ARCH-014 §8.1 ExecutionStatus 十一态是**三套
//! 独立词表**，不得互相扩充。交叉断言在 `modlattice-runtime/tests/architecture.rs` 集中校验。
//!
//! ## 转换必须由领域操作执行
//!
//! 本模块不提供任何 setter；状态变更只能经 [`RequirementStatus::transition_to`]。转换表
//! 直接镜像 MLT-02-02 §5.1 mermaid 图的 8 条边（`[*] → Imported` 由 initial() 承担）：
//!
//! ```text
//! Imported   → Analyzing
//! Analyzing  → Draft
//! Draft      → InReview
//! InReview   → Confirmed | Draft（评审退回）
//! Confirmed  → Superseded | Archived
//! Superseded → Archived
//! Archived   → （终态）
//! ```

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::RequirementFailure;

/// Requirement 生命周期七态，稳定串与 MLT-02-02 §5.1 图逐字一致。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RequirementStatus {
    /// 已导入：外部材料进入系统的起点，尚未分析。
    Imported,
    /// 分析中：识别 / 原子化 / 分类进行中（MLT-05-02 §11）。
    Analyzing,
    /// 草稿：结构化就绪，等待评审。
    Draft,
    /// 评审中：进入 InReview，可能退回 Draft。
    InReview,
    /// 已确认：正式生效，可被下游模型引用。
    Confirmed,
    /// 已被取代：新替代版本上线，本条进入历史（不删除，仍可追踪）。
    Superseded,
    /// 已归档：停止日常使用，历史资产保留。
    Archived,
}

impl RequirementStatus {
    /// 稳定标识串（契约与持久化列值）。
    pub fn as_str(self) -> &'static str {
        match self {
            RequirementStatus::Imported => "IMPORTED",
            RequirementStatus::Analyzing => "ANALYZING",
            RequirementStatus::Draft => "DRAFT",
            RequirementStatus::InReview => "IN_REVIEW",
            RequirementStatus::Confirmed => "CONFIRMED",
            RequirementStatus::Superseded => "SUPERSEDED",
            RequirementStatus::Archived => "ARCHIVED",
        }
    }

    /// 七态词表，顺序与 MLT-02-02 §5.1 状态图一致。
    pub const ALL: [RequirementStatus; 7] = [
        RequirementStatus::Imported,
        RequirementStatus::Analyzing,
        RequirementStatus::Draft,
        RequirementStatus::InReview,
        RequirementStatus::Confirmed,
        RequirementStatus::Superseded,
        RequirementStatus::Archived,
    ];

    /// 新建 Requirement 的起始状态（MLT-02-02 §5.1 `[*] --> Imported`）。
    pub fn initial() -> Self {
        RequirementStatus::Imported
    }

    /// 从持久化列值还原（与 [`RequirementStatus::as_str`] 严格互逆）。
    ///
    /// 未知取值返回 `None` 而不是静默归入 `Imported`：仓储读回时 `None` 必须成为
    /// 完整性错误，否则「库里写着没定义过的状态」会被掩盖（MLT-IMPL-06 §9.2）。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|status| status.as_str() == text)
    }

    /// 从本状态可以进入的目标状态集合（与 §5.1 转换图逐边一致）。
    pub fn allowed_targets(self) -> &'static [RequirementStatus] {
        use RequirementStatus as S;
        match self {
            S::Imported => &[S::Analyzing],
            S::Analyzing => &[S::Draft],
            S::Draft => &[S::InReview],
            S::InReview => &[S::Confirmed, S::Draft],
            S::Confirmed => &[S::Superseded, S::Archived],
            S::Superseded => &[S::Archived],
            S::Archived => &[],
        }
    }

    /// 是否允许该转换。
    pub fn can_transition_to(self, target: Self) -> bool {
        self.allowed_targets().contains(&target)
    }

    /// 受控转换：非法转换返回 `Conflict / INVALID_STATE`（IMPL-04 §12 同款契约）。
    pub fn transition_to(self, target: Self) -> DomainResult<Self> {
        if self.can_transition_to(target) {
            Ok(target)
        } else {
            Err(RequirementFailure::invalid_state(
                self.as_str(),
                target.as_str(),
                &self
                    .allowed_targets()
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            ))
        }
    }

    /// 是否允许内容编辑（新增/修改元素、生成新修订）。
    ///
    /// `IMPORTED` / `ANALYZING` / `DRAFT` / `IN_REVIEW` 均可继续演进；`CONFIRMED` 之后
    /// 进入冻结或退役，任何变更必须走 Superseded + 新 Requirement 或新 Baseline，
    /// 不留「静默改已确认」通道。
    pub fn is_editable(self) -> bool {
        use RequirementStatus as S;
        matches!(self, S::Imported | S::Analyzing | S::Draft | S::InReview)
    }

    /// 是否处于终态（无出边）。
    pub fn is_terminal(self) -> bool {
        self.allowed_targets().is_empty()
    }
}

impl std::fmt::Display for RequirementStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::ErrorCategory;

    #[test]
    fn status_vocabulary_is_seven_and_stable() {
        let rendered: Vec<&str> = RequirementStatus::ALL
            .iter()
            .copied()
            .map(RequirementStatus::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec![
                "IMPORTED",
                "ANALYZING",
                "DRAFT",
                "IN_REVIEW",
                "CONFIRMED",
                "SUPERSEDED",
                "ARCHIVED"
            ]
        );
        assert_eq!(RequirementStatus::initial(), RequirementStatus::Imported);
        assert_eq!(RequirementStatus::Archived.to_string(), "ARCHIVED");
    }

    /// 转换表**逐边**对齐 MLT-02-02 §5.1：7×7 = 49 组合中，7 个自环 + 8 条允许边 + 34 条拒绝边。
    #[test]
    fn transition_table_mirrors_the_spec_exactly() {
        let mut allowed = 0usize;
        let mut rejected = 0usize;
        for from in RequirementStatus::ALL {
            for to in RequirementStatus::ALL {
                let ok = from.can_transition_to(to);
                if from == to {
                    assert!(!ok, "{from} 不应允许进入自身");
                    continue;
                }
                assert_eq!(
                    ok,
                    from.transition_to(to).is_ok(),
                    "{from} → {to} 的判定与执行不一致"
                );
                if ok {
                    allowed += 1;
                    assert_eq!(from.transition_to(to).unwrap(), to);
                } else {
                    rejected += 1;
                }
            }
        }
        assert_eq!(allowed, 8, "MLT-02-02 §5.1 图的边数已变化");
        assert_eq!(rejected, 34);
        assert_eq!(allowed + rejected + 7, 49);
    }

    #[test]
    fn illegal_transition_reports_the_documented_pair() {
        let error = RequirementStatus::Draft
            .transition_to(RequirementStatus::Confirmed)
            .unwrap_err();
        assert_eq!(error.category, ErrorCategory::Conflict);
        assert_eq!(error.code, modlattice_kernel::code::INVALID_STATE);
        assert!(error.message.contains("DRAFT"));
        assert!(error.message.contains("IN_REVIEW"));
    }

    #[test]
    fn archived_is_terminal_and_editability_is_explicit() {
        assert!(RequirementStatus::Archived.is_terminal());
        assert!(!RequirementStatus::Archived.is_editable());
        assert!(RequirementStatus::Imported.is_editable());
        assert!(RequirementStatus::Analyzing.is_editable());
        assert!(RequirementStatus::Draft.is_editable());
        assert!(RequirementStatus::InReview.is_editable());
        assert!(!RequirementStatus::Confirmed.is_editable());
        assert!(!RequirementStatus::Superseded.is_editable());
    }

    #[test]
    fn in_review_can_fall_back_to_draft() {
        // MLT-02-02 §5.1 图中 InReview → Draft 是显式边（评审退回）。
        assert!(RequirementStatus::InReview.can_transition_to(RequirementStatus::Draft));
        assert_eq!(
            RequirementStatus::InReview
                .transition_to(RequirementStatus::Draft)
                .unwrap(),
            RequirementStatus::Draft
        );
    }

    #[test]
    fn status_serde_uses_the_stable_column_text() {
        let value = serde_json::to_value(RequirementStatus::InReview).unwrap();
        assert_eq!(value, serde_json::json!("IN_REVIEW"));
        let back: RequirementStatus = serde_json::from_value(value).unwrap();
        assert_eq!(back, RequirementStatus::InReview);
        // 宽松写法必须被拒，避免持久化列值出现两套拼写。
        assert!(
            serde_json::from_value::<RequirementStatus>(serde_json::json!("in_review")).is_err()
        );
    }

    #[test]
    fn parse_is_inverse_of_as_str_and_rejects_unknown() {
        for status in RequirementStatus::ALL {
            assert_eq!(RequirementStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(RequirementStatus::parse("UNDER_REVIEW"), None);
        assert_eq!(RequirementStatus::parse("draft"), None);
        assert_eq!(RequirementStatus::parse(""), None);
    }
}
