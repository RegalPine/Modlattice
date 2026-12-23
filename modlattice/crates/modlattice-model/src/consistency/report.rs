//! 一致性检查报告（MLT-MODEL-07 §6、§11 / MLT-MODEL-POC-07 §8.4）。
//!
//! [`ConsistencyReport`] 是一次一致性检查的完整输出；[`ConsistencyFinding`] 是单条
//! 发现，必须携带 `involved_elements`（ElementId 列表）以满足「定位到元素身份」判据。

use serde::{Deserialize, Serialize};

use crate::consistency::layer::ConsistencyLayer;
use crate::consistency::rule::{ConsistencyRuleKind, ConsistencySeverity};

/// 一致性检查结论状态（MLT-MODEL-POC-07 §8.4 六态精简为 P0 可用的 4 态）。
///
/// INCONSISTENT 仅在确定性违规产出时标记；工具异常/超时/后端故障返回 BLOCKED，
/// 不假报 INCONSISTENT（POC-07 §9 尾条：不得以 UNKNOWN 冒充能力）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConsistencyStatus {
    /// 一致：该层检查通过，未发现违规。
    Consistent,
    /// 不一致：发现确定性违规。
    Inconsistent,
    /// 被阻塞：超时/资源不足/后端不可用。
    Blocked,
    /// 未执行：C4 占位（P0 不执行形式化检查，属 P6）。
    ///
    /// 稳定文本取 `NOT_EXECUTED` 而非 `PENDING`，避免与 `ExecutionStatus::Pending`
    /// 的模型/执行词表越界（architecture.rs `lifecycle_and_execution_vocabularies_stay_disjoint`）。
    NotExecuted,
}

impl ConsistencyStatus {
    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            ConsistencyStatus::Consistent => "CONSISTENT",
            ConsistencyStatus::Inconsistent => "INCONSISTENT",
            ConsistencyStatus::Blocked => "BLOCKED",
            ConsistencyStatus::NotExecuted => "NOT_EXECUTED",
        }
    }
}

/// 单条一致性发现。
///
/// `involved_elements` 非空（判据：注入冲突 100% 检出且定位到元素身份）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsistencyFinding {
    /// 违规的规则类型。
    pub rule_kind: ConsistencyRuleKind,
    /// 严重程度。
    pub severity: ConsistencySeverity,
    /// 涉及的元素身份列表（至少一个，满足定位判据）。
    pub involved_elements: Vec<String>,
    /// 人类可读描述。
    pub message: String,
}

/// 一次一致性检查的完整报告。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsistencyReport {
    /// 检查层次。
    pub layer: ConsistencyLayer,
    /// 检查结论。
    pub status: ConsistencyStatus,
    /// 发现列表（status=Consistent 时为空）。
    pub findings: Vec<ConsistencyFinding>,
    /// 本次检查覆盖的元素总数。
    pub checked_element_count: usize,
    /// 本次检查覆盖的关系总数。
    pub checked_relation_count: usize,
}

impl ConsistencyReport {
    /// 构造一致报告（快捷）。
    pub fn consistent(layer: ConsistencyLayer, elements: usize, relations: usize) -> Self {
        Self {
            layer,
            status: ConsistencyStatus::Consistent,
            findings: Vec::new(),
            checked_element_count: elements,
            checked_relation_count: relations,
        }
    }

    /// 构造不一致报告。
    pub fn inconsistent(
        layer: ConsistencyLayer,
        findings: Vec<ConsistencyFinding>,
        elements: usize,
        relations: usize,
    ) -> Self {
        Self {
            layer,
            status: ConsistencyStatus::Inconsistent,
            findings,
            checked_element_count: elements,
            checked_relation_count: relations,
        }
    }

    /// 构造阻塞报告。
    pub fn blocked(layer: ConsistencyLayer, reason: impl Into<String>) -> Self {
        Self {
            layer,
            status: ConsistencyStatus::Blocked,
            findings: vec![ConsistencyFinding {
                rule_kind: ConsistencyRuleKind::ConstraintConsistency,
                severity: ConsistencySeverity::Warning,
                involved_elements: Vec::new(),
                message: reason.into(),
            }],
            checked_element_count: 0,
            checked_relation_count: 0,
        }
    }
}
