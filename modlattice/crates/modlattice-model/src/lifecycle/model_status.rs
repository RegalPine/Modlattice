//! 模型生命周期状态（MLT-IMPL-04 §12）。
//!
//! ## 词表来源与隔离纪律
//!
//! 本枚举描述**模型资产**的生命周期，与 `MLT-ARCH-014` §8.1 的**执行**十一态是两个
//! 不同对象的状态词表，不得混用、不得互相扩充（`MLT-IMPL-04` §12 六态表为唯一来源）。
//! 交叉断言（两个词表交集为空、执行态未被本 crate 引用）落在
//! `modlattice-runtime/tests/architecture.rs`，因为只有装配层能同时看到两侧。
//!
//! ## 转换必须由领域操作执行
//!
//! §12 末句「状态转换必须由领域操作执行，不允许直接修改状态字段绕过规则」→ 本模块
//! 不提供任何 setter；`Model` 的状态变更只能经 [`ModelStatus::transition_to`]，而该
//! 方法只在非法目标上返回错误，因此「绕过」在类型层不可表达（无 `pub status` 字段）。

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::ModelFailure;

/// 模型生命周期六态，稳定串与 IMPL-04 §12 表格逐字一致。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModelStatus {
    /// 草稿：内容可继续编辑，尚未进入验证。
    Draft,
    /// 正在验证：已提交验证，结果未回。
    Validating,
    /// 验证通过：**针对某一具体 Revision** 的验证结果符合发布条件（§12 说明）。
    Valid,
    /// 已发布：正式版本已发布。
    Published,
    /// 已弃用：不再推荐使用，但仍可追溯。
    Deprecated,
    /// 已归档：停止日常使用，历史资产仍然保留。
    Archived,
}

impl ModelStatus {
    /// 稳定标识串（契约与持久化列值）。
    pub fn as_str(self) -> &'static str {
        match self {
            ModelStatus::Draft => "DRAFT",
            ModelStatus::Validating => "VALIDATING",
            ModelStatus::Valid => "VALID",
            ModelStatus::Published => "PUBLISHED",
            ModelStatus::Deprecated => "DEPRECATED",
            ModelStatus::Archived => "ARCHIVED",
        }
    }

    /// 六态词表，顺序与 §12 表格一致。
    pub const ALL: [ModelStatus; 6] = [
        ModelStatus::Draft,
        ModelStatus::Validating,
        ModelStatus::Valid,
        ModelStatus::Published,
        ModelStatus::Deprecated,
        ModelStatus::Archived,
    ];

    /// 新建模型的起始状态。
    pub fn initial() -> Self {
        ModelStatus::Draft
    }

    /// 从持久化列值还原（与 [`ModelStatus::as_str`] 严格互逆）。
    ///
    /// 未知取值返回 `None` 而不是静默归入 `Draft`：仓储读回时 `None` 必须成为
    /// 完整性错误，否则「库里写着没定义过的状态」会被掩盖（MLT-IMPL-06 §9.2）。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|status| status.as_str() == text)
    }

    /// 从本状态可以进入的目标状态集合（转换表**集中在此定义**，与 §12 状态转换图逐边一致）。
    ///
    /// 图中未出现的两条边在此显式说明处置：
    /// - `VALID -> DRAFT`：**保留**，理由见 [`ModelStatus::is_editable`]（新修订使
    ///   「已验证」结论对当前内容失效，必须回到草稿重新验证）；
    /// - `PUBLISHED -> DRAFT`：**不保留**（§12 图无此边）。已发布资产的再演进在阶段 1
    ///   通过创建新 Baseline / 新发布版本表达，不留「静默取消已发布」通道；该缺口已登记在
    ///   `docs/implementation/F3-evidence.md`。
    pub fn allowed_targets(self) -> &'static [ModelStatus] {
        match self {
            ModelStatus::Draft => &[ModelStatus::Validating],
            ModelStatus::Validating => &[ModelStatus::Draft, ModelStatus::Valid],
            ModelStatus::Valid => &[ModelStatus::Published, ModelStatus::Draft],
            ModelStatus::Published => &[ModelStatus::Deprecated, ModelStatus::Archived],
            ModelStatus::Deprecated => &[ModelStatus::Archived],
            ModelStatus::Archived => &[],
        }
    }

    /// 是否允许该转换。
    pub fn can_transition_to(self, target: Self) -> bool {
        self.allowed_targets().contains(&target)
    }

    /// 受控转换：非法转换返回 `Conflict / INVALID_STATE`（IMPL-04 §12 要求）。
    pub fn transition_to(self, target: Self) -> DomainResult<Self> {
        if self.can_transition_to(target) {
            Ok(target)
        } else {
            Err(ModelFailure::InvalidState.error(
                "ModelStatus",
                format!(
                    "{} 不允许直接进入 {}，允许的目标为 [{}]",
                    self.as_str(),
                    target.as_str(),
                    self.allowed_targets()
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ))
        }
    }

    /// 是否允许创建新修订。
    ///
    /// DRAFT / VALID 可继续演进；VALIDATING 正在验证，改内容会让进行中的验证结果失去
    /// 对应对象；PUBLISHED 及之后属于已冻结或已退役资产（§12「历史资产仍然保留」不等于
    /// 仍可改写）。
    pub fn is_editable(self) -> bool {
        matches!(self, ModelStatus::Draft | ModelStatus::Valid)
    }

    /// 是否处于终态（无出边）。
    pub fn is_terminal(self) -> bool {
        self.allowed_targets().is_empty()
    }
}

impl std::fmt::Display for ModelStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    #[test]
    fn status_vocabulary_is_six_and_stable() {
        let rendered: Vec<&str> = ModelStatus::ALL
            .iter()
            .copied()
            .map(ModelStatus::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec![
                "DRAFT",
                "VALIDATING",
                "VALID",
                "PUBLISHED",
                "DEPRECATED",
                "ARCHIVED"
            ]
        );
        assert_eq!(ModelStatus::initial(), ModelStatus::Draft);
        assert_eq!(ModelStatus::Archived.to_string(), "ARCHIVED");
    }

    #[test]
    fn transition_table_covers_every_pair_exactly_once() {
        // 六态 36 组合：6 个自环 + 允许的 8 条边 + 拒绝的 22 条。
        let mut allowed = 0usize;
        let mut rejected = 0usize;
        for from in ModelStatus::ALL {
            for to in ModelStatus::ALL {
                let ok = from.can_transition_to(to);
                // 自环不是转换：状态改写必须经领域操作，不得自我重置。
                if from == to {
                    assert!(!ok, "{from} 不应允许进入自身");
                    continue;
                }
                assert_eq!(
                    ok,
                    from.transition_to(to).is_ok(),
                    "{from} -> {to} 的判定与执行不一致"
                );
                if ok {
                    allowed += 1;
                    assert_eq!(from.transition_to(to).unwrap(), to);
                } else {
                    rejected += 1;
                }
            }
        }
        assert_eq!(allowed, 8, "§12 转换图的边数已变化");
        assert_eq!(rejected, 22);
        assert_eq!(allowed + rejected + 6, 36);
    }

    #[test]
    fn illegal_transition_reports_the_documented_pair() {
        // 「不允许直接修改状态字段绕过规则」的可执行体现：非法转换有确定契约对。
        let error = ModelStatus::Draft
            .transition_to(ModelStatus::Published)
            .unwrap_err();
        assert_eq!(error.category, ErrorCategory::Conflict);
        assert_eq!(error.code, code::INVALID_STATE);
        assert!(error.message.contains("DRAFT"));
        assert!(error.message.contains("VALIDATING"));
    }

    #[test]
    fn archived_is_terminal_and_editability_is_explicit() {
        assert!(ModelStatus::Archived.is_terminal());
        assert!(!ModelStatus::Archived.is_editable());
        assert!(ModelStatus::Draft.is_editable());
        assert!(ModelStatus::Valid.is_editable());
        assert!(!ModelStatus::Validating.is_editable());
        assert!(!ModelStatus::Published.is_editable());
        assert!(!ModelStatus::Deprecated.is_editable());
    }

    #[test]
    fn status_serde_uses_the_stable_column_text() {
        let value = serde_json::to_value(ModelStatus::Deprecated).unwrap();
        assert_eq!(value, serde_json::json!("DEPRECATED"));
        let back: ModelStatus = serde_json::from_value(value).unwrap();
        assert_eq!(back, ModelStatus::Deprecated);
        // 宽松写法（小写、别名）必须被拒，避免持久化列值出现两套拼写。
        assert!(serde_json::from_value::<ModelStatus>(serde_json::json!("deprecated")).is_err());
    }

    #[test]
    fn parse_is_inverse_of_as_str_and_rejects_unknown() {
        // 仓储读回路径的唯一入口：与 as_str 互逆，且未知值不得静默归类。
        for status in ModelStatus::ALL {
            assert_eq!(ModelStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(ModelStatus::parse("VALIDATED"), None);
        assert_eq!(ModelStatus::parse("draft"), None);
        assert_eq!(ModelStatus::parse(""), None);
    }
}
