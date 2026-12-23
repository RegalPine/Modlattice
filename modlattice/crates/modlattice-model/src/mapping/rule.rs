//! 映射规则定义（MLT-MODEL-04 §5）。
//!
//! 映射规则是转换行为的基本单元：声明「什么样的源元素应映射为什么样的目标元素」，
//! 并附带匹配条件、转换表达式、优先级与状态。
//!
//! P0 子集：`rule_id`、`source_type`、`target_type`、`match_expr`、`transform_expr`、
//! `priority`、`status`。`conditions: Vec<MappingConstraint>` 延后（IMPL-09 缺失）。

use serde::{Deserialize, Serialize};

/// 规则状态（生命周期控制）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RuleStatus {
    /// 活跃：参与执行。
    Active,
    /// 已弃用：保留向后引用，不参与新执行。
    Deprecated,
    /// 草稿：未激活，仅用于编辑预览。
    Draft,
}

/// 单条映射规则（MLT-MODEL-04 §5 P0 子集）。
///
/// 规则至少包含：源类型引用、目标类型引用、匹配表达式、转换表达式、优先级。
/// 当多条规则可匹配同一源元素时，优先级数值越大越优先。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MappingRule {
    /// 规则标识（映射定义内唯一）。
    pub rule_id: String,
    /// 源元素类型引用（语言限定的类型标识，如 `uml.Class`、`bpmn.Task`）。
    pub source_type: String,
    /// 目标元素类型引用。
    pub target_type: String,
    /// 匹配表达式（P0 为标签匹配字符串，后续扩展为结构化谓词）。
    pub match_expr: String,
    /// 转换表达式（P0 为字段映射描述，后续扩展为变换规则语言）。
    pub transform_expr: String,
    /// 优先级（越大越先应用；同优先级按 rule_id 字典序）。
    pub priority: i32,
    /// 规则状态。
    pub status: RuleStatus,
}

impl MappingRule {
    /// 构造一条活跃规则。
    pub fn new(
        rule_id: impl Into<String>,
        source_type: impl Into<String>,
        target_type: impl Into<String>,
        match_expr: impl Into<String>,
        transform_expr: impl Into<String>,
        priority: i32,
    ) -> Self {
        Self {
            rule_id: rule_id.into(),
            source_type: source_type.into(),
            target_type: target_type.into(),
            match_expr: match_expr.into(),
            transform_expr: transform_expr.into(),
            priority,
            status: RuleStatus::Active,
        }
    }

    /// 规则是否可参与执行（仅 Active 状态）。
    pub fn is_executable(&self) -> bool {
        self.status == RuleStatus::Active
    }
}
