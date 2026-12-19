//! 验证规则六要素（MLT-IMPL-05 §9.3）。
//!
//! §9.3 要求「规则带 Rule ID / Rule Type / Severity / Description / Evaluation Strategy /
//! Version」且「规则执行结果应可追踪」。因此：
//!
//! - [`ValidationRule`] 是**声明**（可进契约文本、可被摘要锁定）；
//! - [`ValidationRuleImplementation`] 是**执行单元**（同步 trait，阶段 1 无 async 需求）；
//! - 每条 [`crate::ValidationIssue`] 携带 `rule_reference`，把结论钉回具体规则的**具体版本**。
//!
//! 最后一条是 §11 兼容性分析与「同一 Revision 复现同一结论」的前提：只记规则名而版本可漂移，
//! 历史结论就无法复现。

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{SchemaFailure, SchemaResult};
use crate::text::{LONG_TEXT_MAX_CHARS, validate_multiline_text};
use crate::types::RuleIdentity;
use crate::validation::{Severity, ValidationIssue};

/// 验证层（§9.1 四层）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValidationLayer {
    /// 文档形态。
    Syntax,
    /// 结构与类型。
    Structural,
    /// 语义约束与领域规则。
    Semantic,
    /// 引用可解析性。
    Reference,
}

impl ValidationLayer {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ValidationLayer::Syntax => "SYNTAX",
            ValidationLayer::Structural => "STRUCTURAL",
            ValidationLayer::Semantic => "SEMANTIC",
            ValidationLayer::Reference => "REFERENCE",
        }
    }

    /// 四层词表（执行顺序即数组顺序）。
    pub const ALL: [ValidationLayer; 4] = [
        ValidationLayer::Syntax,
        ValidationLayer::Structural,
        ValidationLayer::Semantic,
        ValidationLayer::Reference,
    ];
}

impl std::fmt::Display for ValidationLayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 规则类型（§9.3 Rule Type）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RuleType {
    /// 文档形态规则。
    Syntax,
    /// 字段必填/类型形态规则。
    TypeShape,
    /// 取值范围与模式规则。
    ValueConstraint,
    /// 关系与基数规则。
    Relationship,
    /// 跨字段/跨元素的领域不变式。
    DomainInvariant,
    /// 引用可解析性规则。
    Reference,
}

impl RuleType {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            RuleType::Syntax => "SYNTAX",
            RuleType::TypeShape => "TYPE_SHAPE",
            RuleType::ValueConstraint => "VALUE_CONSTRAINT",
            RuleType::Relationship => "RELATIONSHIP",
            RuleType::DomainInvariant => "DOMAIN_INVARIANT",
            RuleType::Reference => "REFERENCE",
        }
    }

    /// 六类词表。
    pub const ALL: [RuleType; 6] = [
        RuleType::Syntax,
        RuleType::TypeShape,
        RuleType::ValueConstraint,
        RuleType::Relationship,
        RuleType::DomainInvariant,
        RuleType::Reference,
    ];

    /// 该类型规则默认归属的验证层（引擎据此分派）。
    pub fn layer(self) -> ValidationLayer {
        match self {
            RuleType::Syntax => ValidationLayer::Syntax,
            RuleType::TypeShape => ValidationLayer::Structural,
            RuleType::ValueConstraint | RuleType::DomainInvariant | RuleType::Relationship => {
                ValidationLayer::Semantic
            }
            RuleType::Reference => ValidationLayer::Reference,
        }
    }
}

/// 判定策略（§9.3 Evaluation Strategy）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvaluationStrategy {
    /// 命中即停：本层后续规则不再执行（结果按 `PARTIAL` 聚合，不得记 `PASSED`）。
    FailFast,
    /// 收集全部问题后返回。
    CollectAll,
}

impl EvaluationStrategy {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            EvaluationStrategy::FailFast => "FAIL_FAST",
            EvaluationStrategy::CollectAll => "COLLECT_ALL",
        }
    }

    /// 两值词表。
    pub const ALL: [EvaluationStrategy; 2] =
        [EvaluationStrategy::FailFast, EvaluationStrategy::CollectAll];
}

/// 规则声明（六要素齐备）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ValidationRule {
    /// Rule ID + Version。
    pub identity: RuleIdentity,
    /// Rule Type。
    pub rule_type: RuleType,
    /// Severity。
    pub severity: Severity,
    /// Description。
    pub description: String,
    /// Evaluation Strategy。
    pub evaluation: EvaluationStrategy,
}

impl ValidationRule {
    /// 构造并校验。
    pub fn new(
        rule_id: &str,
        version: u32,
        rule_type: RuleType,
        severity: Severity,
        description: &str,
        evaluation: EvaluationStrategy,
    ) -> SchemaResult<Self> {
        if version == 0 {
            return Err(SchemaFailure::InvalidDefinition.error_at(
                "ValidationRule",
                "规则版本必须 ≥ 1（版本 0 无法参与结论追溯）",
                "$.rule.version",
            ));
        }
        Ok(Self {
            identity: RuleIdentity::new(rule_id, version)?,
            rule_type,
            severity,
            description: validate_multiline_text(
                "ValidationRule",
                "description",
                description,
                LONG_TEXT_MAX_CHARS,
            )?,
            evaluation,
        })
    }

    /// 规则键。
    pub fn rule_id(&self) -> &str {
        &self.identity.rule_id
    }

    /// 规则版本。
    pub fn version(&self) -> u32 {
        self.identity.version
    }

    /// 归属层。
    pub fn layer(&self) -> ValidationLayer {
        self.rule_type.layer()
    }

    /// 产出一条定位到本规则的问题。
    pub fn issue(&self, message: impl Into<String>, instance_path: &str) -> ValidationIssue {
        ValidationIssue::new(
            self.rule_id().to_string(),
            self.severity,
            message,
            crate::validation::IssueLocation::instance(instance_path),
            Some(self.identity.clone()),
        )
    }
}

/// 规则执行单元（同步，ADR-016）。
///
/// `path` 是本次校验根路径前缀（引擎按实例位置传入，规则内部的问题定位以此为基）。
pub trait ValidationRuleImplementation: Send + Sync {
    /// 规则声明。
    fn definition(&self) -> &ValidationRule;

    /// 执行判定，产出问题列表（空列表 = 本规则通过）。
    fn evaluate(&self, instance: &Value, path: &str) -> Vec<ValidationIssue>;

    /// 是否具备执行条件（缺依赖时返回 `false`，引擎据此记 `NOT_EXECUTED` 而不是通过）。
    fn is_executable(&self) -> bool {
        true
    }
}

/// 已登记规则的集合。
#[derive(Clone, Default)]
pub struct ValidationRuleSet {
    rules: Vec<Arc<dyn ValidationRuleImplementation>>,
}

impl std::fmt::Debug for ValidationRuleSet {
    /// 手写而非 derive：trait 对象不实现 `Debug`，但规则 ID 清单正是诊断需要的信息。
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ids: Vec<&str> = self
            .rules
            .iter()
            .map(|r| r.definition().rule_id())
            .collect();
        f.debug_struct("ValidationRuleSet")
            .field("rules", &ids)
            .finish()
    }
}

impl ValidationRuleSet {
    /// 空集合。
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记规则；同 ID 重复登记被拒（两条同 ID 规则会让结论不可追溯）。
    pub fn register(&mut self, rule: Arc<dyn ValidationRuleImplementation>) -> SchemaResult<()> {
        let id = rule.definition().rule_id();
        if self.rules.iter().any(|r| r.definition().rule_id() == id) {
            return Err(SchemaFailure::InvariantViolation.error_at(
                "ValidationRuleSet",
                format!("规则 `{id}` 已登记，不得重复或覆盖"),
                "$.rules",
            ));
        }
        self.rules.push(rule);
        Ok(())
    }

    /// 按层取出规则（保持登记顺序，保证结果可复现）。
    pub fn for_layer(&self, layer: ValidationLayer) -> Vec<Arc<dyn ValidationRuleImplementation>> {
        self.rules
            .iter()
            .filter(|r| r.definition().layer() == layer)
            .cloned()
            .collect()
    }

    /// 查找规则声明。
    pub fn find(&self, rule_id: &str) -> Option<Arc<dyn ValidationRuleImplementation>> {
        self.rules
            .iter()
            .find(|r| r.definition().rule_id() == rule_id)
            .cloned()
    }

    /// 已登记数量。
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }
}

/// 用闭包构建一条语义规则（供应用层注册领域不变式，避免为每条规则写一个 struct）。
pub fn rule_fn(
    definition: ValidationRule,
    evaluate: impl Fn(&Value, &str) -> Vec<ValidationIssue> + Send + Sync + 'static,
) -> Arc<dyn ValidationRuleImplementation> {
    struct FnRule<F> {
        definition: ValidationRule,
        evaluate: F,
    }
    impl<F> ValidationRuleImplementation for FnRule<F>
    where
        F: Fn(&Value, &str) -> Vec<ValidationIssue> + Send + Sync + 'static,
    {
        fn definition(&self) -> &ValidationRule {
            &self.definition
        }
        fn evaluate(&self, instance: &Value, path: &str) -> Vec<ValidationIssue> {
            (self.evaluate)(instance, path)
        }
    }
    Arc::new(FnRule {
        definition,
        evaluate,
    })
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::validation::IssueLocation;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn rule(rule_type: RuleType) -> ValidationRule {
        ValidationRule::new(
            "rule.task.dates.order",
            2,
            rule_type,
            Severity::Error,
            "开始日期不得晚于截止日期",
            EvaluationStrategy::CollectAll,
        )
        .unwrap()
    }

    #[test]
    fn six_elements_are_carried_and_traceable() {
        let definition = rule(RuleType::DomainInvariant);
        assert_eq!(definition.rule_id(), "rule.task.dates.order");
        assert_eq!(definition.version(), 2);
        assert_eq!(definition.rule_type, RuleType::DomainInvariant);
        assert_eq!(definition.severity, Severity::Error);
        assert_eq!(definition.description, "开始日期不得晚于截止日期");
        assert_eq!(definition.evaluation, EvaluationStrategy::CollectAll);
        // 归属层由规则类型决定，调用方无法自行声明「我是 Semantic」造成分派错乱。
        assert_eq!(definition.layer(), ValidationLayer::Semantic);

        let issue = definition.issue("顺序颠倒", "$.elements[0]");
        assert_eq!(issue.rule_reference.as_ref().unwrap().version, 2);
        assert_eq!(issue.severity, Severity::Error);
        assert_eq!(issue.location.instance_path, "$.elements[0]");
    }

    #[test]
    fn rule_types_map_onto_the_four_layers_only() {
        assert_eq!(ValidationLayer::ALL.len(), 4);
        let covered: Vec<ValidationLayer> = RuleType::ALL.iter().map(|t| t.layer()).collect();
        for layer in ValidationLayer::ALL {
            assert!(covered.contains(&layer), "{layer} 没有任何规则类型可落");
        }
        assert_eq!(RuleType::Syntax.layer(), ValidationLayer::Syntax);
        assert_eq!(RuleType::TypeShape.layer(), ValidationLayer::Structural);
        assert_eq!(RuleType::Reference.layer(), ValidationLayer::Reference);
        assert_eq!(RuleType::Relationship.layer(), ValidationLayer::Semantic);
    }

    #[test]
    fn zero_version_and_bad_id_are_refused() {
        let error = ValidationRule::new(
            "rule.x",
            0,
            RuleType::ValueConstraint,
            Severity::Info,
            "描述",
            EvaluationStrategy::FailFast,
        )
        .expect_err("版本 0 必须被拒");
        assert_eq!(error.code, code::INVALID_ARGUMENT);
        assert_eq!(error.path.as_deref(), Some("$.rule.version"));
        assert!(
            ValidationRule::new(
                "rule x",
                1,
                RuleType::ValueConstraint,
                Severity::Info,
                "描述",
                EvaluationStrategy::FailFast,
            )
            .is_err()
        );
        assert!(
            ValidationRule::new(
                "rule.x",
                1,
                RuleType::ValueConstraint,
                Severity::Info,
                "",
                EvaluationStrategy::FailFast,
            )
            .is_err()
        );
    }

    #[test]
    fn duplicate_rule_ids_are_not_silently_overwritten() {
        let first = rule_fn(rule(RuleType::DomainInvariant), |_, _| Vec::new());
        let second = rule_fn(
            ValidationRule::new(
                "rule.task.dates.order",
                3,
                RuleType::DomainInvariant,
                Severity::Warning,
                "同 ID 不同版本",
                EvaluationStrategy::CollectAll,
            )
            .unwrap(),
            |_, _| Vec::new(),
        );
        let mut set = ValidationRuleSet::new();
        set.register(first).unwrap();
        let error = set.register(second).expect_err("同 ID 重复登记必须被拒");
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(set.len(), 1);
        // 版本可以不同，ID 不行；已登记的规则声明不被改写。
        assert_eq!(
            set.find("rule.task.dates.order")
                .unwrap()
                .definition()
                .version(),
            2
        );
    }

    #[test]
    fn rule_set_dispatch_is_order_preserving() {
        let mut set = ValidationRuleSet::new();
        for (index, rule_type) in [
            RuleType::Syntax,
            RuleType::TypeShape,
            RuleType::ValueConstraint,
        ]
        .into_iter()
        .enumerate()
        {
            set.register(rule_fn(
                ValidationRule::new(
                    &format!("rule.demo.n{index}"),
                    1,
                    rule_type,
                    Severity::Warning,
                    "示例",
                    EvaluationStrategy::CollectAll,
                )
                .unwrap(),
                |_, _| Vec::new(),
            ))
            .unwrap();
        }
        let semantic = set.for_layer(ValidationLayer::Semantic);
        assert_eq!(semantic.len(), 1);
        assert_eq!(semantic[0].definition().rule_id(), "rule.demo.n2");
        assert_eq!(set.for_layer(ValidationLayer::Reference).len(), 0);
        assert_eq!(set.for_layer(ValidationLayer::Syntax).len(), 1);
        // 闭包规则默认可执行；不可执行的判定由 `is_executable` 提供。
        assert!(semantic[0].is_executable());
        let _ = IssueLocation::instance("$");
    }
}
