//! 验证结果（MLT-IMPL-05 §9.2）。
//!
//! §9.2 的八个字段全部在此：`ValidationId / ModelId / RevisionId / SchemaReference /
//! Status / Issues[] / StartedAt / CompletedAt`，另加 §9.1 强制的**逐层执行状态**
//! `layer_results`（恒定四条），以及 B05／ADR-024 新增的**判定来源戳** `engine`
//!（引擎名+版本、JSON Schema 方言、生效规则版本清单）。规范侧的同步登记在
//! MLT-IMPL-05 §9.2 与 MLT-IMPL-08。
//!
//! ## 三条不变式
//!
//! 1. **结果必须绑定具体 Revision**（§9.2 + IMPL-01 §7.4 第 2 条）：`revision_id` 是必填项，
//!    不存在「针对整个模型」的模糊结论——同一模型的两个 Revision 可以有不同结论 。
//! 2. **未执行的检查不得记为通过**（§9.2）：整体 `status` 由 [`ValidationResult::aggregate`]
//!    从四层状态推导，任一非 `PASSED` 都不会得到 `PASSED`；因此「跳过 Reference 层」的
//!    结果对外表述为 `PARTIAL`，不是「验证通过」。
//! 3. **结论必须可归因到具体版本**（B05 第 8 条）：新产生的结果自带 [`EngineStamp`]；
//!    B05 之前落库的历史行 `engine = None`，读方必须能区分「没记录」与「记录为通过」，
//!    所以上限是 `Option` 而不是给旧行编造一个当前版本。

use modlattice_kernel::{Timestamp, ValidationId};
use modlattice_model::{ModelId, RevisionId, SchemaReference};
use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};
use crate::resolver::TypeRules;
use crate::types::RuleIdentity;
use crate::validation::{
    IssueLocation, Severity, ValidationIssue, ValidationLayer, ValidationStatus,
};
use crate::{JSON_SCHEMA_DIALECT, PROJECTION_ENGINE, PROJECTION_VERSION, TYPE_RULE_ENGINE_VERSION};

/// 判定来源戳（B05 第 8 条）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EngineStamp {
    /// 结构层引擎标识（ADR-003：引擎可整体替换，结论必须自报是谁产的）。
    pub engine: String,
    /// 引擎版本。
    pub engine_version: String,
    /// JSON Schema 方言。
    pub dialect: String,
    /// 生效规则集（Rule ID + Version，§9.3）。
    pub rules: Vec<RuleIdentity>,
}

impl EngineStamp {
    /// 当前生效的戳（规则清单从 [`TypeRules`] 实取，不另写一份）。
    #[must_use]
    pub fn current() -> Self {
        let rules = TypeRules::new()
            .map(|rules| rules.identities())
            .unwrap_or_default();
        Self {
            engine: format!("{PROJECTION_ENGINE} + modlattice-schema/type-resolver"),
            engine_version: format!("{TYPE_RULE_ENGINE_VERSION}+{PROJECTION_VERSION}"),
            dialect: JSON_SCHEMA_DIALECT.to_string(),
            rules,
        }
    }
}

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
    /// 判定来源戳（B05 第 8 条）。`None` 只有一种合法含义：本次没有任何层真正执行，
    /// 因此没有引擎结论可归因；B05 之前落库的历史行同样读为 `None`。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<EngineStamp>,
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
    engine: Option<EngineStamp>,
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
            engine: None,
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

    /// 显式指定判定来源戳（外部注入，例如 runtime 传入自己实际使用的引擎版本）。
    /// 不调用时，[`Self::finish`] 在「至少一层真正执行」的情况下自动盖当前版本戳。
    pub fn engine(mut self, stamp: EngineStamp) -> Self {
        self.engine = Some(stamp);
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
        // 盖戳要在补位之前判断：补位出来的 NOT_EXECUTED 不是引擎结论。
        let executed = layers
            .iter()
            .any(|r| r.status != ValidationStatus::NotExecuted);
        let engine = self.engine.or_else(|| executed.then(EngineStamp::current));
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
            engine,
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

    // ─────────── 不变式 3：结论必须可归因到具体版本（B05 第 8 条） ───────────

    #[test]
    fn executed_layers_carry_an_engine_stamp() {
        let (model_id, revision_id, reference) = ids();
        let result =
            ValidationResult::builder(model_id, revision_id, reference, Timestamp::now_utc())
                .layer(passing(ValidationLayer::Semantic))
                .finish()
                .unwrap();
        let stamp = result.engine.clone().expect("已执行的层必须带来源戳");
        assert!(stamp.engine.contains("modlattice-schema"));
        assert_eq!(stamp.dialect, JSON_SCHEMA_DIALECT);
        assert!(!stamp.engine_version.is_empty());
        // 规则清单从 TypeRules 实取：13 条类型/文本/基数规则全部在案，不是随手填几个。
        assert_eq!(stamp.rules.len(), 13);
        assert!(
            stamp
                .rules
                .iter()
                .any(|rule| rule.rule_id.as_str() == "rule.schema.type.depth")
        );
        assert!(stamp.rules.iter().all(|rule| rule.version >= 1));
    }

    #[test]
    fn nothing_executed_leaves_no_stamp_rather_than_a_fabricated_one() {
        let (model_id, revision_id, reference) = ids();
        // 一层都没派发：只得到补位的 NOT_EXECUTED，不得伪造“当前版本跑过”。
        let result =
            ValidationResult::builder(model_id, revision_id, reference, Timestamp::now_utc())
                .finish()
                .unwrap();
        assert!(result.engine.is_none());
        assert_eq!(result.status, ValidationStatus::NotExecuted);
        // 只有未执行留痕的层同样不算引擎结论。
        let skipped = ValidationResult::builder(
            model_id,
            revision_id,
            result.schema_reference.clone(),
            Timestamp::now_utc(),
        )
        .layer(LayerResult::not_executed(
            ValidationLayer::Reference,
            "无引用解析器",
        ))
        .finish()
        .unwrap();
        assert!(skipped.engine.is_none());
    }

    #[test]
    fn explicit_stamp_overrides_the_default_and_legacy_payload_still_parses() {
        let (model_id, revision_id, reference) = ids();
        let custom = EngineStamp {
            engine: "external/validator".into(),
            engine_version: "9.9.9".into(),
            dialect: JSON_SCHEMA_DIALECT.into(),
            rules: Vec::new(),
        };
        let result =
            ValidationResult::builder(model_id, revision_id, reference, Timestamp::now_utc())
                .layer(passing(ValidationLayer::Syntax))
                .engine(custom.clone())
                .finish()
                .unwrap();
        assert_eq!(result.engine.as_ref(), Some(&custom));

        // B05 之前的落盘行没有 `engine` 键：必须能读回且读为 `None`（而不是拒解析）。
        let mut legacy = serde_json::to_value(&result).unwrap();
        legacy.as_object_mut().unwrap().remove("engine");
        let back: ValidationResult = serde_json::from_value(legacy.clone()).unwrap();
        assert!(back.engine.is_none());
        assert_eq!(back.status, result.status);
        assert_eq!(back.layer_results, result.layer_results);
        // 新结果没有未执行的层时 `engine` 键才存在，跳层行不落空键（旧字节不变）。
        assert!(legacy.get("engine").is_none());
        let stamped = serde_json::to_value(&result).unwrap();
        assert_eq!(
            stamped["engine"]["engineVersion"],
            serde_json::json!("9.9.9")
        );
    }
}
