//! 约束定义（MLT-IMPL-05 §4 `ConstraintDefinitions` / §9.3 规则要素）。
//!
//! ## 为什么约束带 Rule 标识
//!
//! §9.3 要求每条验证规则具备 Rule ID / Rule Type / Severity / Description /
//! Evaluation Strategy / Version 六要素。约束是**声明**、规则是**执行单元**，
//! 两者一一挂钩后，`ValidationIssue.rule_reference` 才能追溯到具体约束的版本，
//! 从而支撑「同一 Revision 复现同一结论」。没有 `rule` 的约束无法产出可追溯结果，
//! 因此在本阶段被拒。
//!
//! ## 与 P1 的边界
//!
//! §14 把「语义约束引擎」列为 P1。本模块因此只做两件 P0 的事：
//! ① 让约束**可声明、形态可校验**；② 让 [`crate::ValidationEngine`] 的 Semantic 层
//! 对 [`ConstraintKind::MachineCheckable`] 给出确定结论。
//! 表达式型/跨字段推理型约束以 [`ConstraintKind::Delegated`] 承载，由上层注册的
//! 语义规则执行——**未执行的检查记 `NOT_EXECUTED` 而不是通过**（§9.2）。

use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};
use crate::text::{
    LONG_TEXT_MAX_CHARS, validate_display_text, validate_dotted_key, validate_multiline_text,
};
use crate::validation::{EvaluationStrategy, Severity};

/// 约束的稳定键。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ConstraintKey(String);

impl ConstraintKey {
    /// 受控构造（点分小写键）。
    pub fn new(text: &str) -> SchemaResult<Self> {
        Ok(Self(validate_dotted_key(
            "ConstraintKey",
            "key",
            text,
            5,
            128,
        )?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ConstraintKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// 规则标识（§9.3 的 Rule ID + Version 两项）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuleIdentity {
    /// 规则稳定键。
    pub rule_id: String,
    /// 规则版本（参与结论可追溯性）。
    pub version: u32,
}

impl RuleIdentity {
    /// 受控构造。
    pub fn new(rule_id: &str, version: u32) -> SchemaResult<Self> {
        Ok(Self {
            rule_id: validate_dotted_key("RuleIdentity", "ruleId", rule_id, 5, 128)?,
            version,
        })
    }
}

/// 约束适用的结构位置。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum ConstraintTarget {
    /// 作用于某个具名类型。
    Type {
        /// 类型键。
        key: String,
    },
    /// 作用于某个类型下的某个字段。
    Field {
        /// 所属类型键。
        type_key: String,
        /// 字段属性键。
        field_key: String,
    },
    /// 作用于某个关系定义。
    Relationship {
        /// 关系键。
        key: String,
    },
}

/// 机器可判定的约束形态（Semantic 层直接执行）。
///
/// 刻意只derive `PartialEq` 不derive `Eq`：`NumericRange` 携带 `f64` 端点，
/// 而 `f64` 不满足 `Eq`（NaN 不等于自身）。强行加 `Eq` 需要把端点改存字符串，
/// 那会让每次判定都多一次解析，得不偿失。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum MachineCheckable {
    /// 文本长度区间（含端点，按字符计）。
    TextLength {
        /// 下界。
        min: usize,
        /// 上界。
        max: usize,
    },
    /// 数值区间（整数与十进制共用，按 JSON number 比较）。
    NumericRange {
        /// 下界。
        min: f64,
        /// 上界。
        max: f64,
    },
    /// 日期时间必须可解析且落在区间内（ISO 文本字典序即时间序）。
    DateTimeRange {
        /// 下界文本，空串表示无下界。
        min: String,
        /// 上界文本，空串表示无上界。
        max: String,
    },
    /// 取值白名单（与 `Enum` 的差别：这是对已声明类型的额外限制）。
    AllowedValues {
        /// 允许值。
        values: Vec<String>,
    },
    /// 文本模式（`regex` 语法）。
    Pattern {
        /// 模式串。
        regex: String,
    },
}

/// 约束形态。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum ConstraintKind {
    /// 本阶段可由引擎直接判定。
    MachineCheckable(MachineCheckable),
    /// 交由上层注册的语义规则判定（阶段 1 不内置表达式引擎）。
    Delegated {
        /// 委托的规则标识。
        rule: RuleIdentity,
        /// 规则参数（原样传给规则实现）。
        params: serde_json::Value,
    },
}

/// 约束定义。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConstraintDefinition {
    /// 稳定键。
    pub key: ConstraintKey,
    /// 显示名称。
    pub name: String,
    /// 适用位置。
    pub target: ConstraintTarget,
    /// 约束形态。
    pub kind: ConstraintKind,
    /// 描述（§9.3 Description）。
    pub description: String,
    /// 违反时的严重度（§9.3 Severity）。
    pub severity: Severity,
    /// 判定策略（§9.3 Evaluation Strategy）。
    pub evaluation: EvaluationStrategy,
    /// 关联规则（§9.3 Rule ID / Version，结论可追溯的锚点）。
    pub rule: RuleIdentity,
}

impl ConstraintDefinition {
    /// 构造并校验形态。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        key: &str,
        name: &str,
        target: ConstraintTarget,
        kind: ConstraintKind,
        description: &str,
        severity: Severity,
        evaluation: EvaluationStrategy,
        rule_id: &str,
        rule_version: u32,
    ) -> SchemaResult<Self> {
        let definition = Self {
            key: ConstraintKey::new(key)?,
            name: validate_display_text("ConstraintDefinition", "name", name, 200)?,
            target,
            kind,
            description: validate_multiline_text(
                "ConstraintDefinition",
                "description",
                description,
                LONG_TEXT_MAX_CHARS,
            )?,
            severity,
            evaluation,
            rule: RuleIdentity::new(rule_id, rule_version)?,
        };
        definition.check_shape()?;
        Ok(definition)
    }

    /// 约束键文本。
    pub fn key(&self) -> &ConstraintKey {
        &self.key
    }

    /// 是否由本阶段引擎直接判定。
    pub fn is_machine_checkable(&self) -> bool {
        matches!(self.kind, ConstraintKind::MachineCheckable(_))
    }

    /// 形态自洽性：区间上下界、白名单非空。
    fn check_shape(&self) -> SchemaResult<()> {
        let out_of_order = |min: f64, max: f64| {
            Err(SchemaFailure::InvalidDefinition.error(
                "ConstraintDefinition",
                format!("约束 `{}` 的区间下界 {min} 大于上界 {max}", self.key),
            ))
        };
        match &self.kind {
            ConstraintKind::MachineCheckable(MachineCheckable::TextLength { min, max }) => {
                if min > max {
                    return out_of_order(*min as f64, *max as f64);
                }
            }
            ConstraintKind::MachineCheckable(MachineCheckable::NumericRange { min, max }) => {
                if min > max {
                    return out_of_order(*min, *max);
                }
            }
            ConstraintKind::MachineCheckable(MachineCheckable::AllowedValues { values })
                if values.is_empty() =>
            {
                return Err(SchemaFailure::InvalidDefinition.error(
                    "ConstraintDefinition",
                    format!("约束 `{}` 的白名单为空", self.key),
                ));
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn text_length(min: usize, max: usize) -> SchemaResult<ConstraintDefinition> {
        ConstraintDefinition::new(
            "task.title.length",
            "标题长度",
            ConstraintTarget::Field {
                type_key: "taskflow.task".into(),
                field_key: "title".into(),
            },
            ConstraintKind::MachineCheckable(MachineCheckable::TextLength { min, max }),
            "标题长度落在声明区间内",
            Severity::Error,
            EvaluationStrategy::FailFast,
            "rule.task.title.length",
            1,
        )
    }

    #[test]
    fn six_rule_elements_are_present() {
        // Rule ID / Rule Type / Severity / Description / Evaluation Strategy / Version
        let definition = text_length(1, 100).unwrap();
        assert_eq!(definition.rule.rule_id, "rule.task.title.length");
        assert_eq!(definition.rule.version, 1);
        assert_eq!(definition.severity, Severity::Error);
        assert_eq!(definition.evaluation, EvaluationStrategy::FailFast);
        assert!(definition.is_machine_checkable());
        assert_eq!(definition.description, "标题长度落在声明区间内");
    }

    #[test]
    fn inconsistent_ranges_and_empty_allow_lists_are_refused() {
        let error = text_length(10, 1).expect_err("倒置区间必须被拒");
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::INVALID_ARGUMENT);
        assert!(error.message.contains("下界"), "{}", error.message);

        let error = ConstraintDefinition::new(
            "task.progress.range",
            "进度",
            ConstraintTarget::Type {
                key: "taskflow.task".into(),
            },
            ConstraintKind::MachineCheckable(MachineCheckable::NumericRange {
                min: 100.0,
                max: 0.0,
            }),
            "进度百分比",
            Severity::Warning,
            EvaluationStrategy::CollectAll,
            "rule.task.progress.range",
            1,
        )
        .expect_err("倒置数值区间必须被拒");
        assert_eq!(error.code, code::INVALID_ARGUMENT);

        assert!(
            ConstraintDefinition::new(
                "task.state.allowed",
                "状态白名单",
                ConstraintTarget::Type {
                    key: "taskflow.task".into()
                },
                ConstraintKind::MachineCheckable(MachineCheckable::AllowedValues {
                    values: Vec::new()
                }),
                "状态取值受限",
                Severity::Warning,
                EvaluationStrategy::CollectAll,
                "rule.task.state.allowed",
                1,
            )
            .is_err()
        );
        // 空串上界表示不设限，属合法形态。
        assert!(
            ConstraintDefinition::new(
                "task.dates.from",
                "起始日期",
                ConstraintTarget::Type {
                    key: "taskflow.task".into()
                },
                ConstraintKind::MachineCheckable(MachineCheckable::DateTimeRange {
                    min: "2026-01-01".into(),
                    max: String::new(),
                }),
                "只约束下界",
                Severity::Info,
                EvaluationStrategy::CollectAll,
                "rule.task.dates.from",
                1,
            )
            .is_ok()
        );
    }

    #[test]
    fn delegated_constraints_are_not_run_by_the_engine() {
        let definition = ConstraintDefinition::new(
            "task.dates.order",
            "日期顺序",
            ConstraintTarget::Type {
                key: "taskflow.task".into(),
            },
            ConstraintKind::Delegated {
                rule: RuleIdentity::new("rule.task.dates.order", 3).unwrap(),
                params: serde_json::json!({"start": "startDate", "end": "dueDate"}),
            },
            "开始日期不得晚于截止日期（跨字段规则）",
            Severity::Error,
            EvaluationStrategy::CollectAll,
            "rule.task.dates.order",
            3,
        )
        .unwrap();
        assert!(!definition.is_machine_checkable());
        assert_eq!(definition.rule.version, 3);
    }

    #[test]
    fn bad_text_and_unknown_rule_forms_are_caught() {
        // 空描述会被拒（描述是 §9.3 的必填要素）。
        assert!(
            ConstraintDefinition::new(
                "c.blank",
                "名",
                ConstraintTarget::Type { key: "t".into() },
                ConstraintKind::MachineCheckable(MachineCheckable::Pattern {
                    regex: "^[a-z]+$".into()
                }),
                "",
                Severity::Info,
                EvaluationStrategy::FailFast,
                "rule.c.blank",
                1,
            )
            .is_err()
        );
        // 规则 ID 必须是点分键。
        assert!(RuleIdentity::new("rule id!", 1).is_err());
        // 约束键也必须是点分键。
        assert!(ConstraintKey::new("Constraint Key").is_err());
        assert_eq!(ConstraintKey::new("a.b").unwrap().as_str(), "a.b");
    }

    #[test]
    fn serde_round_trip_keeps_the_target_discriminant() {
        let definition = text_length(1, 200).unwrap();
        let value = serde_json::to_value(&definition).unwrap();
        let back: ConstraintDefinition = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(back, definition);
        // 词表外的目标形态必须被拒，不得退化成「作用于整体」。
        assert!(
            serde_json::from_value::<ConstraintTarget>(serde_json::json!({ "whole": true }))
                .is_err()
        );
        assert!(
            serde_json::from_value::<ConstraintKind>(serde_json::json!({
                "machineCheckable": {"unknownShape": 1}
            }))
            .is_err()
        );
    }
}
