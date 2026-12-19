//! Schema 生命周期（MLT-IMPL-05 §4.3）。
//!
//! ## 五态，不是 Model 的六态
//!
//! §4.3 给出的状态集合是 `DRAFT / VALIDATING / PUBLISHED / DEPRECATED / ARCHIVED`——
//! **没有 `VALID`**。`MLT-IMPL-04` §12 的 Model 生命周期多一个 `VALID`，因为 Model 有
//! 「已通过验证但尚未发布」这一稳定事实，而 Schema 的验证结果不改变其状态词表：
//! 校验一个 Schema 只是让它进入 `VALIDATING` 再回到可发布路径。两个词表**不是同一对象**，
//! 不得合并，也不得被执行状态词表（`MLT-ARCH-014` §8.1 十一态）替代——
//! 该纪律由 `modlattice-runtime/tests/architecture.rs` 的跨词表断言强制。
//!
//! ## 「已发布不可静默覆盖」的落点
//!
//! §4.3 的这句要求在本模块被拆成两条可测性质：
//!
//! 1. 状态转换表里**不存在** `Published → Draft` 之类的回退边（要改内容只能产生新版本，
//!    见 [`crate::compatibility`] 与 `SchemaDefinition::revise`）。
//! 2. 已发布状态下的定义级改写由 [`SchemaStatus::guards_mutation`] 判定，
//!    `SchemaDefinition` 的内容修改入口据此返回 `IllegalState`。

use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};

/// Schema 生命周期状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SchemaStatus {
    /// 起草中，可自由修改。
    Draft,
    /// 正在被校验（ Loader/Parser/Validation 进行态）。
    Validating,
    /// 已发布，可被正式模型引用；内容不可再原地改。
    Published,
    /// 已弃用，仍可读但不应用于新模型。
    Deprecated,
    /// 已归档，仅用于历史 Revision 的可复现解析。
    Archived,
}

impl SchemaStatus {
    /// 稳定标识串（进持久化列值与契约文本）。
    pub fn as_str(self) -> &'static str {
        match self {
            SchemaStatus::Draft => "DRAFT",
            SchemaStatus::Validating => "VALIDATING",
            SchemaStatus::Published => "PUBLISHED",
            SchemaStatus::Deprecated => "DEPRECATED",
            SchemaStatus::Archived => "ARCHIVED",
        }
    }

    /// 词表（供测试断言未增删，且不含 `VALID`）。
    pub const ALL: [SchemaStatus; 5] = [
        SchemaStatus::Draft,
        SchemaStatus::Validating,
        SchemaStatus::Published,
        SchemaStatus::Deprecated,
        SchemaStatus::Archived,
    ];

    /// 反向解析列值（`as_str` 的唯一逆运算，适配器读回时使用）。
    ///
    /// 不提供静默默认值：无法识别的状态串必须让调用方看见，否则「库里写着
    /// `PUBLISH`」会被读成一个合法但错误的状态，绕过 §4.3 的发布约束。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|status| status.as_str() == text)
    }

    /// 合法的后继状态。转换表集中在本函数，别处不得自行判定。
    pub fn successors(self) -> &'static [SchemaStatus] {
        match self {
            SchemaStatus::Draft => &[SchemaStatus::Validating],
            // 校验失败回到 Draft 继续改；成功直接发布（§4.3 无 VALID 中间态）。
            SchemaStatus::Validating => &[SchemaStatus::Draft, SchemaStatus::Published],
            // 注意没有 → Draft：已发布版本不可原地改（§4.3）。
            SchemaStatus::Published => &[SchemaStatus::Deprecated, SchemaStatus::Archived],
            SchemaStatus::Deprecated => &[SchemaStatus::Archived],
            SchemaStatus::Archived => &[],
        }
    }

    /// 是否可以转换到 `target`。
    pub fn can_transition_to(self, target: SchemaStatus) -> bool {
        self.successors().contains(&target)
    }

    /// 该状态是否允许修改定义内容。
    pub fn guards_mutation(self) -> bool {
        !matches!(self, SchemaStatus::Draft | SchemaStatus::Validating)
    }

    /// 该状态是否可作为**正式模型验证**的依据（§4.3「正式模型验证应优先使用已发布的 Schema」）。
    ///
    /// `Archived` 不在其列：它只为历史 Revision 的解析保留，不接受新模型引用。
    pub fn can_back_official_validation(self) -> bool {
        matches!(self, SchemaStatus::Published)
    }

    /// 执行状态转换；非法转换返回 `Conflict / INVALID_STATE`。
    pub fn transition(self, target: SchemaStatus) -> SchemaResult<SchemaStatus> {
        if self.can_transition_to(target) {
            Ok(target)
        } else {
            Err(SchemaFailure::IllegalState.error(
                "SchemaStatus",
                format!("{} 不能转换到 {}", self.as_str(), target.as_str()),
            ))
        }
    }
}

impl std::fmt::Display for SchemaStatus {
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
    fn vocabulary_is_exactly_the_five_published_states() {
        let rendered: Vec<&str> = SchemaStatus::ALL
            .iter()
            .copied()
            .map(SchemaStatus::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec!["DRAFT", "VALIDATING", "PUBLISHED", "DEPRECATED", "ARCHIVED"]
        );
        // §4.3 无 VALID：不得把 Model 生命周期的 VALID 抄进 Schema 词表。
        assert!(!rendered.contains(&"VALID"));
    }

    #[test]
    fn published_state_has_no_way_back_to_draft() {
        // 「已发布 Schema 不允许静默覆盖」在状态机上的直接体现。
        assert!(!SchemaStatus::Published.can_transition_to(SchemaStatus::Draft));
        assert!(!SchemaStatus::Published.can_transition_to(SchemaStatus::Validating));
        assert!(SchemaStatus::Published.guards_mutation());
        for from in [
            SchemaStatus::Published,
            SchemaStatus::Deprecated,
            SchemaStatus::Archived,
        ] {
            assert!(from.guards_mutation(), "{from} 必须禁止原地改");
        }
        for from in [SchemaStatus::Draft, SchemaStatus::Validating] {
            assert!(!from.guards_mutation(), "{from} 应允许继续修改");
        }
    }

    #[test]
    fn every_transition_in_the_table_is_accepted_and_the_rest_are_illegal_state() {
        let mut legal = 0usize;
        let mut illegal = 0usize;
        for from in SchemaStatus::ALL {
            for to in SchemaStatus::ALL {
                let outcome = from.transition(to);
                if from.can_transition_to(to) {
                    assert_eq!(outcome.unwrap(), to, "{from} -> {to} 应合法");
                    legal += 1;
                } else {
                    let error = outcome.expect_err("{from} -> {to} 应被拒");
                    assert_eq!(error.category, ErrorCategory::Conflict);
                    assert_eq!(error.code, code::INVALID_STATE);
                    illegal += 1;
                }
            }
        }
        // 5 状态 × 5 目标 = 25；合法边 6 条（含自身也算非法，故无自环）。
        assert_eq!(legal, 6, "转换表边数变化必须同步修订文档");
        assert_eq!(illegal, 19);
    }

    #[test]
    fn archived_is_terminal_and_only_published_backs_official_validation() {
        assert!(SchemaStatus::Archived.successors().is_empty());
        for status in SchemaStatus::ALL {
            assert_eq!(
                status.can_back_official_validation(),
                status == SchemaStatus::Published,
                "{status} 的正式验证资格判定不符"
            );
        }
    }

    #[test]
    fn serde_uses_the_stable_uppercase_form() {
        let value = serde_json::to_value(SchemaStatus::Published).unwrap();
        assert_eq!(value, serde_json::json!("PUBLISHED"));
        let back: SchemaStatus = serde_json::from_value(value).unwrap();
        assert_eq!(back, SchemaStatus::Published);
        // VALID 不在词表内，反序列化必须失败（防止 Model 词表串台）。
        assert!(serde_json::from_value::<SchemaStatus>(serde_json::json!("VALID")).is_err());
    }
}
