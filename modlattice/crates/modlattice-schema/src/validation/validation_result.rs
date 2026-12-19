//! 验证结果（MLT-IMPL-05 §9.2）。
//!
//! §9.2 的八个字段全部在此：`ValidationId / ModelId / RevisionId / SchemaReference /
//! Status / Issues[] / StartedAt / CompletedAt`，另加 §9.1 强制的**逐层执行状态**
//! `layer_results`（恒定四条）。
//!
//! ## 两条不变式
//!
//! 1. **结果必须绑定具体 Revision**（§9.2 + IMPL-01 §7.4 第 2 条）：`revision_id` 是必填项，
//!    不存在「针对整个模型」的模糊结论——同一模型的两个 Revision 可以有不同结论。
//! 2. **未执行的检查不得记为通过**（§9.2）：整体 `status` 由 [`ValidationResult::aggregate`]
//!    从四层状态推导，任一非 `PASSED` 都不会得到 `PASSED`；因此「跳过 Reference 层」的
//!    结果对外表述为 `PARTIAL`，不是「验证通过」。

use modlattice_kernel::{Timestamp, ValidationId};
use modlattice_model::{ModelId, RevisionId, SchemaReference};
use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};
use crate::validation::{
    IssueLocation, Severity, ValidationIssue, ValidationLayer, ValidationStatus,
};

/// 单层执行结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LayerResult {
    /// 层。
    pub layer: ValidationLayer,
    /// 该层状态。
    pub status: ValidationStatus,
    /// 该层实际执行的检查数（`NOT_EXECUTED` 时必为 0）。
    pub executed_checks: usize,
    /// 该层发现的问题。
    pub issues: Vec<ValidationIssue>,
}

impl LayerResult {
    /// 该层未执行（前置缺失、依赖不可用）。
    pub fn not_executed(layer: ValidationLayer, reason: &str) -> Self {
        Self {
            layer,
            status: ValidationStatus::NotExecuted,
            executed_checks: 0,
            issues: vec![ValidationIssue::from_failure(
                SchemaFailure::TargetNotFound,
                format!("{layer} 层未执行：{reason}"),
                IssueLocation::instance("$"),
                None,
            )],
        }
    }

    /// 该层执行完成，按问题严重度定状态。
    pub fn completed(
        layer: ValidationLayer,
        executed_checks: usize,
        issues: Vec<ValidationIssue>,
    ) -> Self {
        let status = if issues.iter().any(|i| i.severity == Severity::Error) {
            ValidationStatus::Failed
        } else if issues.is_empty() {
            ValidationStatus::Passed
        } else {
            // 只有 WARNING/INFO：检查执行了、没有阻断问题，视为通过但保留问题记录。
            ValidationStatus::Passed
        };
        Self {
            layer,
            status,
            executed_checks,
            issues,
        }
    }
}

/// 验证结果（§9.2 全字段）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ValidationResult {
    /// 本次验证的身份（可被 Evidence 引用，见 IMPL-08 §9）。
    pub validation_id: ValidationId,
    /// 被验证模型。
    pub model_id: ModelId,
    /// 被验证的**具体修订**（必填）。
    pub revision_id: RevisionId,
    /// 依据的 Schema 引用（版本必填）。
    pub schema_reference: SchemaReference,
    /// 整体状态。
    pub status: ValidationStatus,
    /// 全部问题（四层汇总，保持层顺序）。
    pub issues: Vec<ValidationIssue>,
    /// 开始时间。
    pub started_at: Timestamp,
    /// 结束时间。
    pub completed_at: Timestamp,
    /// 逐层执行状态（§9.1，恒定四条）。
    pub layer_results: Vec<LayerResult>,
}

impl ValidationResult {
    /// 进入构造器。
    pub fn builder(
        model_id: ModelId,
        revision_id: RevisionId,
        schema_reference: SchemaReference,
        started_at: Timestamp,
    ) -> ValidationResultBuilder {
        ValidationResultBuilder::new(model_id, revision_id, schema_reference, started_at)
    }

    /// 整体是否可对外表述为「验证通过」。
    pub fn is_passed(&self) -> bool {
        self.status.is_passed()
    }

    /// 阻断性问题数量。
    pub fn error_count(&self) -> usize {
        self.issues.iter().filter(|i| i.is_blocking()).count()
    }

    /// 某一层的结果。
    pub fn layer(&self, layer: ValidationLayer) -> Option<&LayerResult> {
        self.layer_results.iter().find(|r| r.layer == layer)
    }

    /// 是否存在未执行的层（用于报告「结论不完整」而不是「结论失败」）。
    pub fn has_unexecuted_layer(&self) -> bool {
        self.layer_results
            .iter()
            .any(|r| r.status == ValidationStatus::NotExecuted)
    }

    /// 由四层状态聚合整体状态。
    ///
    /// 规则（§9.2 四值的唯一推导方式）：
    /// - 任一层 `FAILED` → `FAILED`；
    /// - 全部 `PASSED` → `PASSED`；
    /// - 全部 `NOT_EXECUTED` → `NOT_EXECUTED`；
    /// - 其余（含部分未执行）→ `PARTIAL`。
    pub fn aggregate(layers: &[LayerResult]) -> ValidationStatus {
        if layers.is_empty() {
            return ValidationStatus::NotExecuted;
        }
        let failed = layers.iter().any(|l| l.status == ValidationStatus::Failed);
        if failed {
            return ValidationStatus::Failed;
        }
        let passed = layers
            .iter()
            .filter(|l| l.status == ValidationStatus::Passed)
            .count();
        if passed == layers.len() {
            return ValidationStatus::Passed;
        }
        if layers
            .iter()
            .all(|l| l.status == ValidationStatus::NotExecuted)
        {
            return ValidationStatus::NotExecuted;
        }
        ValidationStatus::Partial
    }
}

/// 验证结果构造器：把「必填 Revision」和「四层齐备」做成构造期检查。
#[derive(Debug, Clone)]
pub struct ValidationResultBuilder {
    validation_id: ValidationId,
    model_id: ModelId,
    revision_id: RevisionId,
    schema_reference: SchemaReference,
    started_at: Timestamp,
    completed_at: Option<Timestamp>,
    layers: Vec<LayerResult>,
}

impl ValidationResultBuilder {
    /// 从必填三项开始。
    pub fn new(
        model_id: ModelId,
        revision_id: RevisionId,
        schema_reference: SchemaReference,
        started_at: Timestamp,
    ) -> Self {
        Self {
            validation_id: ValidationId::generate(),
            model_id,
            revision_id,
            schema_reference,
            started_at,
            completed_at: None,
            layers: Vec::new(),
        }
    }

    /// 指定验证身份（重放/幂等场景需要外部给定）。
    pub fn validation_id(mut self, id: ValidationId) -> Self {
        self.validation_id = id;
        self
    }

    /// 追加一层结果（同一层重复追加被拒，见 [`Self::finish`] 前的形态检查）。
    pub fn layer(mut self, result: LayerResult) -> Self {
        if !self.layers.iter().any(|r| r.layer == result.layer) {
            self.layers.push(result);
        }
        self
    }

    /// 设置结束时间。
    pub fn completed_at(mut self, timestamp: Timestamp) -> Self {
        self.completed_at = Some(timestamp);
        self
    }

    /// 收敛为结果。缺层会被补齐为 `NOT_EXECUTED`——**而不是跳过**。
    pub fn finish(self) -> SchemaResult<ValidationResult> {
        let completed_at = self.completed_at.unwrap_or_else(Timestamp::now_utc);
        if completed_at < self.started_at {
            return Err(
                SchemaFailure::InvalidDefinition.error("ValidationResult", "结束时间早于开始时间")
            );
        }
        let mut layers = self.layers;
        for layer in ValidationLayer::ALL {
            if !layers.iter().any(|r| r.layer == layer) {
                layers.push(LayerResult::not_executed(layer, "引擎未分派该层"));
            }
        }
        // 按层顺序输出，保证同一输入得到同一结论（可复现性）。
        layers.sort_by_key(|r| r.layer);
        let issues: Vec<ValidationIssue> = layers.iter().flat_map(|r| r.issues.clone()).collect();
        let status = ValidationResult::aggregate(&layers);
        Ok(ValidationResult {
            validation_id: self.validation_id,
            model_id: self.model_id,
            revision_id: self.revision_id,
            schema_reference: self.schema_reference,
            status,
            issues,
            started_at: self.started_at,
            completed_at,
            layer_results: layers,
        })
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::validation::IssueLocation;

    fn ids() -> (ModelId, RevisionId, SchemaReference) {
        (
            ModelId::parse("00000001-0000-4000-8000-000000000000").unwrap(),
            RevisionId::parse("00000002-0000-4000-8000-000000000000").unwrap(),
            SchemaReference::parse(
                modlattice_kernel::SchemaId::parse("00000003-0000-4000-8000-000000000000").unwrap(),
                "1.0.0",
            )
            .unwrap(),
        )
    }

    fn passing(layer: ValidationLayer) -> LayerResult {
        LayerResult::completed(layer, 1, Vec::new())
    }

    fn failing(layer: ValidationLayer) -> LayerResult {
        LayerResult::completed(
            layer,
            1,
            vec![ValidationIssue::new(
                "SCHEMA_VALIDATION_FAILED".into(),
                Severity::Error,
                "结构不符",
                IssueLocation::instance("$.title"),
                None,
            )],
        )
    }

    #[test]
    fn all_four_layers_are_always_present() {
        let (model_id, revision_id, reference) = ids();
        let result = ValidationResult::builder(
            model_id,
            revision_id,
            reference.clone(),
            Timestamp::now_utc(),
        )
        .layer(passing(ValidationLayer::Syntax))
        .finish()
        .unwrap();
        assert_eq!(result.layer_results.len(), 4);
        for layer in ValidationLayer::ALL {
            assert!(result.layer(layer).is_some(), "{layer} 缺位");
        }
        // 只执行了 Syntax：其余三层未执行 → 整体不得是 PASSED。
        assert_eq!(result.status, ValidationStatus::Partial);
        assert!(result.has_unexecuted_layer());
        assert!(!result.is_passed());
    }

    #[test]
    fn aggregation_follows_the_documented_four_rules() {
        let passed: Vec<LayerResult> = ValidationLayer::ALL.iter().copied().map(passing).collect();
        assert_eq!(
            ValidationResult::aggregate(&passed),
            ValidationStatus::Passed
        );

        let mut one_failed = passed.clone();
        one_failed[2] = failing(ValidationLayer::Semantic);
        assert_eq!(
            ValidationResult::aggregate(&one_failed),
            ValidationStatus::Failed
        );
        // 失败优先于未执行：不得因为「还有层没跑」而把 FAILED 洗成 PARTIAL。
        one_failed[3] = LayerResult::not_executed(ValidationLayer::Reference, "无引用解析器");
        assert_eq!(
            ValidationResult::aggregate(&one_failed),
            ValidationStatus::Failed
        );

        let none: Vec<LayerResult> = ValidationLayer::ALL
            .iter()
            .map(|l| LayerResult::not_executed(*l, "整体跳过"))
            .collect();
        assert_eq!(
            ValidationResult::aggregate(&none),
            ValidationStatus::NotExecuted
        );
        assert_eq!(
            ValidationResult::aggregate(&[]),
            ValidationStatus::NotExecuted
        );

        let mut partial = passed.clone();
        partial[3] = LayerResult::not_executed(ValidationLayer::Reference, "无引用解析器");
        assert_eq!(
            ValidationResult::aggregate(&partial),
            ValidationStatus::Partial
        );
    }

    #[test]
    fn result_is_bound_to_a_revision_not_a_model() {
        let (model_id, revision_id, reference) = ids();
        let result = ValidationResult::builder(
            model_id,
            revision_id,
            reference.clone(),
            Timestamp::now_utc(),
        )
        .finish()
        .unwrap();
        assert_eq!(result.model_id, model_id);
        assert_eq!(result.revision_id, revision_id);
        assert_eq!(result.schema_reference, reference);
        assert!(!result.validation_id.is_nil());
        // 同一模型的另一条修订产生不同的验证身份。
        let other = RevisionId::generate();
        let second = ValidationResult::builder(
            model_id,
            other,
            result.schema_reference.clone(),
            Timestamp::now_utc(),
        )
        .finish()
        .unwrap();
        assert_ne!(second.revision_id, result.revision_id);
        assert_ne!(second.validation_id, result.validation_id);
    }

    #[test]
    fn explicit_validation_id_is_honoured_for_replay() {
        let (model_id, revision_id, reference) = ids();
        let id = ValidationId::parse("00000009-0000-4000-8000-000000000000").unwrap();
        let result =
            ValidationResult::builder(model_id, revision_id, reference, Timestamp::now_utc())
                .validation_id(id)
                .finish()
                .unwrap();
        assert_eq!(result.validation_id, id);
    }

    #[test]
    fn timestamps_are_ordered_and_issues_keep_layer_order() {
        let (model_id, revision_id, reference) = ids();
        let started = Timestamp::now_utc();
        let result = ValidationResult::builder(model_id, revision_id, reference, started)
            .layer(failing(ValidationLayer::Structural))
            .layer(failing(ValidationLayer::Syntax))
            .finish()
            .unwrap();
        assert!(result.completed_at >= started);
        // 追加顺序不影响输出顺序（可复现）。
        let codes: Vec<ValidationLayer> = result.layer_results.iter().map(|r| r.layer).collect();
        assert_eq!(
            codes,
            vec![
                ValidationLayer::Syntax,
                ValidationLayer::Structural,
                ValidationLayer::Semantic,
                ValidationLayer::Reference
            ]
        );
        // 显式给出的两层各 1 条 + 补位的两层各 1 条未执行留痕（§9.2 不得静默跳过）。
        assert_eq!(result.error_count(), 4);
        assert_eq!(result.issues.len(), 4);
        assert_eq!(
            result
                .issues
                .iter()
                .filter(|issue| issue.location.instance_path == "$.title")
                .count(),
            2
        );
    }

    #[test]
    fn backward_clock_is_refused() {
        let (model_id, revision_id, reference) = ids();
        let started = Timestamp::now_utc();
        let earlier = Timestamp::from_unix_nanos(started.unix_nanos() - 1_000_000_000).unwrap();
        let error = ValidationResult::builder(model_id, revision_id, reference, started)
            .completed_at(earlier)
            .finish()
            .expect_err("时钟倒退必须被拒");
        assert_eq!(error.code, "INVALID_ARGUMENT");
    }

    #[test]
    fn duplicate_layer_is_not_appended_twice() {
        let (model_id, revision_id, reference) = ids();
        let result =
            ValidationResult::builder(model_id, revision_id, reference, Timestamp::now_utc())
                .layer(passing(ValidationLayer::Syntax))
                .layer(failing(ValidationLayer::Syntax))
                .finish()
                .unwrap();
        assert_eq!(
            result.layer(ValidationLayer::Syntax).unwrap().status,
            ValidationStatus::Passed
        );
        assert_eq!(result.layer_results.len(), 4);
    }

    #[test]
    fn serde_round_trip_keeps_layer_results() {
        let (model_id, revision_id, reference) = ids();
        let result =
            ValidationResult::builder(model_id, revision_id, reference, Timestamp::now_utc())
                .layer(passing(ValidationLayer::Syntax))
                .finish()
                .unwrap();
        let value = serde_json::to_value(&result).unwrap();
        let back: ValidationResult = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(back, result);
        assert_eq!(value["layerResults"].as_array().unwrap().len(), 4);
        assert_eq!(value["status"], serde_json::json!("PARTIAL"));
    }
}
