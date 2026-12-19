//! TaskFlow 业务身份（MLT-IMPL-08 §4.2）。
//!
//! ## 这里为什么需要一个自己的 `TaskId`
//!
//! §4.2 明写「Task ID 标识业务任务，Model ID 标识 Modlattice 中的模型资产，二者不得
//! 混淆」。若示例直接把 `ModelId` 当任务标识用，闭环就退化成「模型仓库的一次 CRUD
//! 演示」——业务实体的变更会连带换掉资产身份，§4.2 的约束也就无从验证。
//!
//! 而 `TaskId` 也**不能**加进 `modlattice-kernel`：§12 末段禁止把 TaskFlow 业务类型
//! 混入核心 crate，且 kernel 的身份词表由 ADR-002 锁定。所以这里以 kernel 的
//! `EntityId` 为基础在示例侧自建 newtype——它同时验证了「新增业务身份不需要改核心」
//! 这条可扩展性主张。
//!
//! ## 与 `ProjectId` 的取舍
//!
//! 项目业务身份复用 kernel 已有的 `ProjectId`：该类型的语义（一个工程项目）与
//! TaskFlow 的 Project 一致，且 `ExecutionContext.project_id` 本来就是它，复用能让
//! Execution Record 的项目维度直接对上业务对象，不必再造同义类型。

use std::fmt;

use modlattice_kernel::{DomainResult, EntityId};

/// 业务任务身份：标识「哪一件事」，不标识「哪个模型资产」。
///
/// 与 `ModelId` 是两个独立类型，编译器层面就不能互相赋值（IMPL-03 §12 的 ID 不可
/// 混用纪律在示例侧的延续）。
#[derive(
    Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(transparent)]
pub struct TaskId(EntityId);

impl TaskId {
    /// 分配一个新的任务身份（UUIDv7，时间有序）。
    #[must_use]
    pub fn assign() -> Self {
        Self(EntityId::now_v7())
    }

    /// 严格解析外部输入（非法 UUID 直接失败，不静默兜底）。
    pub fn parse(input: &str) -> DomainResult<Self> {
        EntityId::parse(input).map(Self)
    }

    /// 包装既有基础身份（读路径）。
    #[must_use]
    pub fn new(id: EntityId) -> Self {
        Self(id)
    }

    /// 取回底层基础身份。
    #[must_use]
    pub fn as_entity_id(&self) -> EntityId {
        self.0
    }

    /// 稳定文本表示（小写连字符 UUID，进 payload 与 Evidence 的就是它）。
    #[must_use]
    pub fn to_text(&self) -> String {
        self.0.to_text()
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Debug for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TaskId({})", self.0)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::ModelId;

    /// 文本形态稳定且可回读：`to_text` → `parse` 必须是同一身份。
    #[test]
    fn text_round_trip_is_stable() {
        let id = TaskId::assign();
        let parsed = TaskId::parse(&id.to_text()).expect("文本形态必须可回读");
        assert_eq!(parsed, id);
        assert_eq!(parsed.to_text(), id.to_text());
    }

    /// 非 UUID 输入必须被拒，不接受「看起来像 id」的兜底。
    #[test]
    fn malformed_input_is_rejected() {
        for bad in ["", "task-1", "0180f000-not-a-uuid"] {
            assert!(
                TaskId::parse(bad).is_err(),
                "输入 `{bad}` 不是合法身份文本，必须被拒"
            );
        }
    }

    /// §4.2 的类型面证据：业务身份与资产身份是两个类型，文本相同也不等价。
    #[test]
    fn business_identity_is_not_asset_identity() {
        let base = EntityId::now_v7();
        let task = TaskId::new(base);
        let model = ModelId::new(base);
        // 同一个底层 UUID，类型域不同：编译期不可互换，这里只核对文本同源这一事实。
        assert_eq!(task.to_text(), model.to_text());
        assert_ne!(
            std::any::TypeId::of::<TaskId>(),
            std::any::TypeId::of::<ModelId>(),
            "业务身份与资产身份若是同一类型，§4.2 的区分就只是注释"
        );
    }
}
