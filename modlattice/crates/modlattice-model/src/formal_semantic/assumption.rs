//! 形式化假设与抽象定义（MLT-MODEL-POC-13 §3.1、§3.7 / MDP6-01）。
//!
//! [`Assumption`] 表达「在此假设成立的前提下结论才有效」的形式化前提；Agent 生成的假设
//! 默认 [`Proposed`](AssumptionStatus::Proposed)，未经校验批准不得进入正式形式化。
//! [`Abstraction`] 表达有意的语义近似（五要素齐备才可登记）。

use modlattice_kernel::EntityId;
use serde::{Deserialize, Serialize};

/// 假设状态（MLT-MODEL-POC-13 §3.1；与执行态词表隔离，取值带 `ASSUMPTION_` 前缀避让）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum AssumptionStatus {
    /// 已提出（Agent 默认态，未经校验）。
    Proposed,
    /// 已校验（人工或工具确认成立）。
    Confirmed,
    /// 已被否决。
    Declined,
    /// 已撤回。
    Withdrawn,
}

impl AssumptionStatus {
    /// 全部取值。
    pub const ALL: [AssumptionStatus; 4] = [
        AssumptionStatus::Proposed,
        AssumptionStatus::Confirmed,
        AssumptionStatus::Declined,
        AssumptionStatus::Withdrawn,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            AssumptionStatus::Proposed => "ASSUMPTION_PROPOSED",
            AssumptionStatus::Confirmed => "ASSUMPTION_CONFIRMED",
            AssumptionStatus::Declined => "ASSUMPTION_DECLINED",
            AssumptionStatus::Withdrawn => "ASSUMPTION_WITHDRAWN",
        }
    }
}

/// 形式化假设（§3.1）。默认 `Proposed`，非经确认不得作为正式前提。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Assumption {
    /// 假设身份。
    pub assumption_id: EntityId,
    /// 假设陈述（非空）。
    pub statement: String,
    /// 假设状态（默认 [`Proposed`](AssumptionStatus::Proposed)）。
    pub status: AssumptionStatus,
    /// 影响的义务/映射引用。
    pub scope_refs: Vec<EntityId>,
}

impl Assumption {
    /// 新建一条假设（默认状态 `Proposed`）。空陈述无效。
    #[must_use]
    pub fn new(statement: impl Into<String>, scope_refs: Vec<EntityId>) -> Option<Self> {
        let statement = statement.into();
        if statement.trim().is_empty() {
            return None;
        }
        Some(Self {
            assumption_id: EntityId::now_v7(),
            statement,
            status: AssumptionStatus::Proposed,
            scope_refs,
        })
    }

    /// 是否为已确认假设（义务产出可信度判断用）。
    #[must_use]
    pub fn is_confirmed(&self) -> bool {
        self.status == AssumptionStatus::Confirmed
    }
}

/// 抽象定义（§3.1）。有意的语义近似，五要素齐备才可登记。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Abstraction {
    /// 抽象身份。
    pub abstraction_id: EntityId,
    /// 被抽象的源语义类别。
    pub concrete_category: String,
    /// 抽象后的目标语义类别。
    pub abstract_category: String,
    /// 抽象关系（如「保序」「保结构」）。
    pub relation: String,
    /// 成立条件（非空）。
    pub validity_condition: String,
    /// 引入的假设引用。
    pub assumption_refs: Vec<EntityId>,
}

impl Abstraction {
    /// 新建抽象定义。校验五要素中的关键非空项：具体/抽象类别、成立条件。
    #[must_use]
    pub fn new(
        concrete_category: impl Into<String>,
        abstract_category: impl Into<String>,
        relation: impl Into<String>,
        validity_condition: impl Into<String>,
        assumption_refs: Vec<EntityId>,
    ) -> Option<Self> {
        let concrete_category = concrete_category.into();
        let abstract_category = abstract_category.into();
        let validity_condition = validity_condition.into();
        if concrete_category.trim().is_empty()
            || abstract_category.trim().is_empty()
            || validity_condition.trim().is_empty()
        {
            return None;
        }
        Some(Self {
            abstraction_id: EntityId::now_v7(),
            concrete_category,
            abstract_category,
            relation: relation.into(),
            validity_condition,
            assumption_refs,
        })
    }
}
