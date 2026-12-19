//! 验证问题（MLT-IMPL-05 §9.2 `Issues[]`）。
//!
//! §9.2 要求每条问题带 `Code / Severity / Message / Location / RuleReference`，
//! 且 §16 第 6 条要求「ValidationResult 结构化定位」。因此定位不是裸字符串：
//! [`IssueLocation`] 区分**实例路径**（用户内容里的位置）与**定义路径**（Schema 里的位置），
//! 并可携带字段身份（[`crate::FieldIdentity`]）——改名之后仍能追到同一字段。

use serde::{Deserialize, Serialize};

use crate::types::{FieldIdentity, RuleIdentity};
use crate::validation::Severity;

/// 问题定位（§9.2 Location）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IssueLocation {
    /// 实例文档中的路径（`$` 起头）。
    pub instance_path: String,
    /// Schema 定义中的路径（可选，说明「依据哪条定义判定」）。
    pub schema_path: Option<String>,
    /// 命中的字段身份（可选；比属性名更稳定）。
    pub field_identity: Option<FieldIdentity>,
}

impl IssueLocation {
    /// 只有实例路径。
    pub fn instance(path: &str) -> Self {
        Self {
            instance_path: path.to_string(),
            schema_path: None,
            field_identity: None,
        }
    }

    /// 补上定义路径。
    pub fn with_schema_path(mut self, path: &str) -> Self {
        self.schema_path = Some(path.to_string());
        self
    }

    /// 补上字段身份。
    pub fn with_field(mut self, identity: FieldIdentity) -> Self {
        self.field_identity = Some(identity);
        self
    }
}

/// 单条验证问题。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ValidationIssue {
    /// 稳定码（取自 kernel 码表，见 `error::SchemaFailure`）。
    pub code: String,
    /// 严重度。
    pub severity: Severity,
    /// 人读消息。
    pub message: String,
    /// 定位。
    pub location: IssueLocation,
    /// 产出本问题的规则（§9.3 可追溯性；引擎内置检查也必须有规则锚点）。
    pub rule_reference: Option<RuleIdentity>,
}

impl ValidationIssue {
    /// 构造。
    pub fn new(
        code: String,
        severity: Severity,
        message: impl Into<String>,
        location: IssueLocation,
        rule_reference: Option<RuleIdentity>,
    ) -> Self {
        Self {
            code,
            severity,
            message: message.into(),
            location,
            rule_reference,
        }
    }

    /// 用 kernel 稳定码构造（引擎内置检查走这条，避免自造码）。
    pub fn from_failure(
        failure: crate::error::SchemaFailure,
        message: impl Into<String>,
        location: IssueLocation,
        rule_reference: Option<RuleIdentity>,
    ) -> Self {
        Self::new(
            failure.code().to_string(),
            severity_of(failure),
            message,
            location,
            rule_reference,
        )
    }

    /// 是否阻断（`ERROR` 级问题决定整体结论能否为 `PASSED`）。
    pub fn is_blocking(&self) -> bool {
        self.severity == Severity::Error
    }

    /// 补上命中的字段身份（不改动其它字段）。
    pub fn with_field(mut self, identity: FieldIdentity) -> Self {
        self.location.field_identity = Some(identity);
        self
    }

    /// 改写严重度（约束声明的 severity 覆盖引擎默认值时使用）。
    pub fn with_severity(mut self, severity: Severity) -> Self {
        self.severity = severity;
        self
    }

    /// 改写规则锚点（委托规则被约束声明复用时，结论要追到**这条约束**声明的规则）。
    pub fn with_rule_reference(mut self, rule: Option<RuleIdentity>) -> Self {
        self.rule_reference = rule;
        self
    }

    /// 定位文本（诊断输出用，不进契约）。
    pub fn describe(&self) -> String {
        format!(
            "[{}] {} @ {} ({})",
            self.severity_label(),
            self.code,
            self.location.instance_path,
            self.message
        )
    }

    fn severity_label(&self) -> &'static str {
        match self.severity {
            Severity::Error => "ERROR",
            Severity::Warning => "WARNING",
            Severity::Info => "INFO",
        }
    }
}

/// 失败场景到严重度的映射：内容类问题默认 `ERROR`，提示类默认 `WARNING`。
fn severity_of(failure: crate::error::SchemaFailure) -> Severity {
    match failure {
        crate::error::SchemaFailure::Incompatible
        | crate::error::SchemaFailure::EngineFailure
        | crate::error::SchemaFailure::AccessDenied => Severity::Warning,
        _ => Severity::Error,
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::error::SchemaFailure;
    use crate::types::TypeKey;
    use modlattice_kernel::SchemaId;

    fn identity() -> FieldIdentity {
        FieldIdentity::derive(
            SchemaId::parse("00000001-0000-4000-8000-000000000000").unwrap(),
            TypeKey::new("taskflow.task").unwrap().as_str(),
            &crate::types::FieldKey::new("dueDate").unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn location_can_carry_all_three_coordinates() {
        let location = IssueLocation::instance("$.elements[3].dueDate")
            .with_schema_path("$.typeDefinitions[0].fields[2]")
            .with_field(identity());
        assert_eq!(location.instance_path, "$.elements[3].dueDate");
        assert_eq!(
            location.schema_path.as_deref(),
            Some("$.typeDefinitions[0].fields[2]")
        );
        assert_eq!(location.field_identity, Some(identity()));
    }

    #[test]
    fn only_error_severity_blocks() {
        for severity in [Severity::Error, Severity::Warning, Severity::Info] {
            let issue = ValidationIssue::new(
                "SCHEMA_VALIDATION_FAILED".into(),
                severity,
                "示例",
                IssueLocation::instance("$"),
                None,
            );
            assert_eq!(issue.is_blocking(), severity == Severity::Error);
        }
    }

    #[test]
    fn codes_come_from_the_kernel_table() {
        // 引擎内置检查的码不得自造：一律走 SchemaFailure → kernel 码表。
        let issue = ValidationIssue::from_failure(
            SchemaFailure::TypeMismatch,
            "类型不符",
            IssueLocation::instance("$.priority"),
            None,
        );
        assert_eq!(issue.code, "SCHEMA_VALIDATION_FAILED");
        assert_eq!(issue.severity, Severity::Error);
        let incompatible = ValidationIssue::from_failure(
            SchemaFailure::Incompatible,
            "不支持的类型扩展",
            IssueLocation::instance("$.type"),
            None,
        );
        assert_eq!(incompatible.code, "INCOMPATIBLE_ASSET");
        assert_eq!(incompatible.severity, Severity::Warning);
        assert_eq!(
            ValidationIssue::from_failure(
                SchemaFailure::TargetNotFound,
                "引用目标不存在",
                IssueLocation::instance("$.projectId"),
                None,
            )
            .code,
            "RESOURCE_NOT_FOUND"
        );
    }

    #[test]
    fn describe_is_human_readable_and_located() {
        let issue = ValidationIssue::new(
            "SCHEMA_VALIDATION_FAILED".into(),
            Severity::Error,
            "缺少必填字段",
            IssueLocation::instance("$.title"),
            Some(RuleIdentity::new("rule.task.title.required", 1).unwrap()),
        );
        assert_eq!(
            issue.describe(),
            "[ERROR] SCHEMA_VALIDATION_FAILED @ $.title (缺少必填字段)"
        );
        assert_eq!(
            issue.rule_reference.as_ref().unwrap().rule_id,
            "rule.task.title.required"
        );
    }

    #[test]
    fn serde_shape_is_stable() {
        let issue = ValidationIssue::new(
            "SCHEMA_VALIDATION_FAILED".into(),
            Severity::Warning,
            "提示",
            IssueLocation::instance("$"),
            None,
        );
        let value = serde_json::to_value(&issue).unwrap();
        assert_eq!(value["severity"], serde_json::json!("WARNING"));
        assert_eq!(value["location"]["instancePath"], serde_json::json!("$"));
        // 词表外严重度不得被接受。
        let mut object = value.as_object().unwrap().clone();
        object.insert("severity".into(), serde_json::json!("CRITICAL"));
        assert!(
            serde_json::from_value::<ValidationIssue>(serde_json::Value::Object(object)).is_err()
        );
    }
}
