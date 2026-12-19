//! 四层验证引擎（MLT-IMPL-05 §9.1 分层 + §9.2 结论词表 + §9.3 规则六要素）。
//!
//! 出口要证明的是**结论的可信度**而非「跑通了」：
//! - 四层必须各有执行状态，缺信息的那层记 `NOT_EXECUTED` 而不是 `PASSED`（§9.2 末句）；
//! - 整体状态由层状态聚合，失败优先于未执行（不得因为「还有层没跑」把 FAILED 洗成 PARTIAL）；
//! - 每条问题都带 Rule ID / Version / Severity / 定位（§9.3 六要素）；
//! - 结果绑定具体 Revision，不接受「最新版本」。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::sync::Arc;

use common::{model_id, revision_id, stamp, task_definition, valid_instance};
use modlattice_kernel::error::code;
use modlattice_schema::{
    ConstraintDefinition, ConstraintKind, ConstraintTarget, DirectoryEntry,
    DirectoryReferenceResolver, EvaluationStrategy, JsonSchemaValidator, MachineCheckable,
    ModelParser, ParseBinding, ParsedReference, RuleType, SchemaValidator, Severity, TypeKey,
    ValidationEngine, ValidationLayer, ValidationRequest, ValidationResult, ValidationRule,
    ValidationRuleSet, ValidationStatus, parse_reference, rule_fn,
};

/// 只带结构载体的引擎（无引用解析器 → Reference 层必然信息不足）。
fn engine() -> ValidationEngine {
    ValidationEngine::new(Arc::new(JsonSchemaValidator::new()))
}

fn request<'a>(
    definition: &'a modlattice_schema::SchemaDefinition,
    instance: &'a serde_json::Value,
) -> ValidationRequest<'a> {
    ValidationRequest::new(model_id(1), revision_id(1), definition, instance, stamp(0))
        .with_root_type(TypeKey::new("taskflow.task").unwrap())
}

#[test]
fn all_four_layers_are_always_reported_and_each_has_an_explicit_status() {
    // §9.1：四层是相互独立的事实，一次调用给出完整清单。
    let definition = task_definition();
    let result = engine()
        .validate(&request(&definition, &valid_instance()))
        .unwrap();
    let reported: Vec<(&str, ValidationStatus)> = result
        .layer_results
        .iter()
        .map(|layer| (layer.layer.as_str(), layer.status))
        .collect();
    assert_eq!(reported.len(), 4);
    assert_eq!(
        reported.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        vec!["SYNTAX", "STRUCTURAL", "SEMANTIC", "REFERENCE"]
    );
    // 结构完整的正例：前三层执行过，Reference 层因无解析器而未执行。
    assert_eq!(
        result.layer(ValidationLayer::Syntax).unwrap().status,
        ValidationStatus::Passed
    );
    assert_eq!(
        result.layer(ValidationLayer::Structural).unwrap().status,
        ValidationStatus::Passed
    );
    assert_eq!(
        result.layer(ValidationLayer::Reference).unwrap().status,
        ValidationStatus::NotExecuted
    );
    assert!(result.has_unexecuted_layer());
}

#[test]
fn an_unexecuted_layer_is_never_reported_as_passed() {
    // §9.2 末句「未执行的检查不得记为通过」的正面证据。
    let definition = task_definition();
    let result = engine()
        .validate(&request(&definition, &valid_instance()))
        .unwrap();
    let reference = result.layer(ValidationLayer::Reference).unwrap();
    assert_eq!(reference.status, ValidationStatus::NotExecuted);
    assert_eq!(reference.executed_checks, 0, "未执行的层不得谎报检查数");
    // 整体因此是 PARTIAL，绝不能是 PASSED。
    assert_eq!(result.status, ValidationStatus::Partial);
    assert!(!result.is_passed());
    // 且留痕说明「为什么没跑」。
    assert!(
        reference
            .issues
            .iter()
            .any(|issue| issue.message.contains("未执行")),
        "{:?}",
        reference
            .issues
            .iter()
            .map(|i| i.message.clone())
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_missing_root_type_marks_the_declared_type_check_unexecuted_not_passed() {
    // 不带根类型时，§7.2 六类识别没跑；结构载体仍判定，但执行数只算载体那一次。
    let definition = task_definition();
    let instance = valid_instance();
    let bare = ValidationRequest::new(
        model_id(1),
        revision_id(1),
        &definition,
        &instance,
        stamp(0),
    );
    let result = engine().validate(&bare).unwrap();
    let structural = result.layer(ValidationLayer::Structural).unwrap();
    assert_eq!(structural.executed_checks, 1);
    assert!(
        structural
            .issues
            .iter()
            .any(|issue| issue.message.contains("六类识别未执行")),
        "跳过必须留痕"
    );
    assert_ne!(structural.status, ValidationStatus::Passed);
}

#[test]
fn structural_failure_wins_over_an_unexecuted_layer() {
    // 失败优先于未执行：不能因为「还有层没跑」把 FAILED 洗成 PARTIAL。
    let definition = task_definition();
    let bad = common::structurally_invalid_instance();
    let result = engine().validate(&request(&definition, &bad)).unwrap();
    assert_eq!(result.status, ValidationStatus::Failed);
    assert_eq!(
        result.layer(ValidationLayer::Structural).unwrap().status,
        ValidationStatus::Failed
    );
    // 未执行的 Reference 层依然存在且仍是 NOT_EXECUTED——两件事同时成立。
    assert_eq!(
        result.layer(ValidationLayer::Reference).unwrap().status,
        ValidationStatus::NotExecuted
    );
    assert!(result.error_count() > 0);
    // 每条结构问题都能定位到实例路径（§9.2 Location）。
    let structural = result.layer(ValidationLayer::Structural).unwrap();
    assert!(
        structural
            .issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .all(|i| i.location.instance_path.starts_with('$')),
        "{:?}",
        structural
            .issues
            .iter()
            .map(|i| i.location.instance_path.clone())
            .collect::<Vec<_>>()
    );
}

#[test]
fn every_issue_carries_the_six_documented_rule_elements() {
    // §9.3：Rule ID / Rule Type / Severity / Description / Evaluation Strategy / Version。
    let rule = ValidationRule::new(
        "rule.taskflow.title.nonempty",
        3,
        RuleType::DomainInvariant,
        Severity::Error,
        "标题不得为空白",
        EvaluationStrategy::CollectAll,
    )
    .unwrap();
    let definition = task_definition();
    let mut instance = valid_instance();
    instance["title"] = serde_json::json!("   ");

    let mut rules = ValidationRuleSet::new();
    let declaring = rule.clone();
    rules
        .register(rule_fn(rule.clone(), move |value, path| {
            let blank = value
                .get("title")
                .and_then(|t| t.as_str())
                .is_none_or(|text| text.trim().is_empty());
            if blank {
                vec![declaring.issue("标题不得为空白", path)]
            } else {
                Vec::new()
            }
        }))
        .unwrap();

    let engine = engine().with_rules(rules);
    let result = engine.validate(&request(&definition, &instance)).unwrap();
    let semantic = result.layer(ValidationLayer::Semantic).unwrap();
    let issue = semantic
        .issues
        .iter()
        .find(|i| i.code == code::BUSINESS_RULE_VIOLATION || i.severity == Severity::Error)
        .expect("注册的语义规则必须产出问题");
    let anchor = issue.rule_reference.clone().expect("问题必须带规则锚点");
    assert_eq!(anchor.rule_id, "rule.taskflow.title.nonempty");
    assert_eq!(anchor.version, 3, "规则版本必须进结论，否则无法复现判定");
    assert_eq!(issue.severity, Severity::Error);
    assert_eq!(rule.rule_type.layer(), ValidationLayer::Semantic);
    assert_eq!(rule.description, "标题不得为空白");
    assert_eq!(rule.evaluation, EvaluationStrategy::CollectAll);
    assert_eq!(result.status, ValidationStatus::Failed);
}

#[test]
fn fail_fast_stops_the_remaining_rules_and_records_them_as_skipped() {
    // 「命中即停」不得被实现成「后面的规则悄悄没跑」。
    let first = ValidationRule::new(
        "rule.taskflow.first",
        1,
        RuleType::DomainInvariant,
        Severity::Error,
        "先命中的一条",
        EvaluationStrategy::FailFast,
    )
    .unwrap();
    let second = ValidationRule::new(
        "rule.taskflow.second",
        1,
        RuleType::DomainInvariant,
        Severity::Error,
        "不该被执行的一条",
        EvaluationStrategy::CollectAll,
    )
    .unwrap();
    let mut rules = ValidationRuleSet::new();
    let stopping = first.clone();
    rules
        .register(rule_fn(first.clone(), move |_, path| {
            vec![stopping.issue("先命中", path)]
        }))
        .unwrap();
    let unreachable = second.clone();
    rules
        .register(rule_fn(second.clone(), move |_, path| {
            vec![unreachable.issue("这条不该出现", path)]
        }))
        .unwrap();

    let definition = task_definition();
    let result = engine()
        .with_rules(rules)
        .validate(&request(&definition, &valid_instance()))
        .unwrap();
    let semantic = result.layer(ValidationLayer::Semantic).unwrap();
    assert!(
        !semantic
            .issues
            .iter()
            .any(|i| i.message.contains("这条不该出现")),
        "FailFast 后仍执行了后续规则"
    );
    assert!(
        semantic
            .issues
            .iter()
            .any(|i| i.message.contains("FailFast")),
        "被跳过的规则必须显式留痕"
    );
    // 整体仍是 FAILED（失败优先），但 PARTIAL 的语义已由 skip 留痕承载。
    assert_eq!(result.status, ValidationStatus::Failed);
}

#[test]
fn machine_constraints_are_counted_as_executed_checks_and_located() {
    // 声明式约束走 Semantic 层，必须计入执行数并定位到具体字段路径。
    let constraint = ConstraintDefinition::new(
        "estimate.range",
        "估工区间",
        ConstraintTarget::Field {
            type_key: "taskflow.task".to_string(),
            field_key: "estimate".to_string(),
        },
        ConstraintKind::MachineCheckable(MachineCheckable::NumericRange { min: 1.0, max: 8.0 }),
        "估工必须在 1–8 之间",
        Severity::Error,
        EvaluationStrategy::CollectAll,
        "rule.taskflow.estimate.range",
        1,
    )
    .unwrap();
    let mut definition = task_definition();
    definition.constraint_definitions = vec![constraint];

    let mut out_of_range = valid_instance();
    out_of_range["estimate"] = serde_json::json!(30);
    let result = engine()
        .validate(&request(&definition, &out_of_range))
        .unwrap();
    let semantic = result.layer(ValidationLayer::Semantic).unwrap();
    assert_eq!(semantic.executed_checks, 1);
    assert_eq!(semantic.status, ValidationStatus::Failed);
    let issue = &semantic.issues[0];
    assert_eq!(issue.code, code::BUSINESS_RULE_VIOLATION);
    assert_eq!(issue.location.instance_path, "$.estimate");
    assert_eq!(
        issue.rule_reference.as_ref().unwrap().rule_id,
        "rule.taskflow.estimate.range"
    );

    // 落在区间内 → 该层通过，且检查数仍为 1（判定确实发生了，不是没跑）。
    let result = engine()
        .validate(&request(&definition, &valid_instance()))
        .unwrap();
    let semantic = result.layer(ValidationLayer::Semantic).unwrap();
    assert_eq!(semantic.status, ValidationStatus::Passed);
    assert_eq!(semantic.executed_checks, 1);
}

#[test]
fn pattern_constraints_are_declared_unexecutable_instead_of_passing() {
    // 阶段 1 不引正则依赖：不可判定的检查必须留痕，绝不能记成通过。
    let constraint = ConstraintDefinition::new(
        "title.pattern",
        "标题模式",
        ConstraintTarget::Field {
            type_key: "taskflow.task".to_string(),
            field_key: "title".to_string(),
        },
        ConstraintKind::MachineCheckable(MachineCheckable::Pattern {
            regex: r"^[A-Z].*$".to_string(),
        }),
        "标题须大写开头",
        Severity::Error,
        EvaluationStrategy::CollectAll,
        "rule.taskflow.title.pattern",
        1,
    )
    .unwrap();
    let mut definition = task_definition();
    definition.constraint_definitions = vec![constraint];
    let result = engine()
        .validate(&request(&definition, &valid_instance()))
        .unwrap();
    let semantic = result.layer(ValidationLayer::Semantic).unwrap();
    assert_eq!(semantic.executed_checks, 0, "不可判定的检查不得计为已执行");
    assert_eq!(semantic.status, ValidationStatus::NotExecuted);
    assert_eq!(result.status, ValidationStatus::Partial);
    assert!(
        semantic
            .issues
            .iter()
            .any(|i| i.message.contains("不可判定"))
    );
}

#[test]
fn the_reference_layer_executes_only_when_a_resolver_is_wired_in() {
    // §9.1 分层 + §8：引用可达性是 Reference 层的事实，注入解析器后才可判定。
    let definition = task_definition();
    let instance = serde_json::json!({
        "title": "接线门禁",
        "state": "OPEN",
        "project": "model://00000000-0000-4000-8000-0000000000a1?revision=00000000-0000-4000-8000-0000000000b2",
    });
    let present = parse_reference(
        "model://00000000-0000-4000-8000-0000000000a1?revision=00000000-0000-4000-8000-0000000000b2",
    )
    .unwrap();
    let resolver =
        DirectoryReferenceResolver::new().with_entry(&present, DirectoryEntry::available(None));
    let engine = engine().with_reference_resolver(Arc::new(resolver));
    let result = engine.validate(&request(&definition, &instance)).unwrap();
    let reference = result.layer(ValidationLayer::Reference).unwrap();
    assert_eq!(
        reference.status,
        ValidationStatus::Passed,
        "{:?}",
        reference.issues
    );
    assert!(reference.executed_checks >= 1);
    // 接线只解开 Reference 层。没登记规则的层仍必须是 NOT_EXECUTED，
    // 整体结论随之为 PARTIAL——「没做」不得被接线动作冒充成「做了并通过」。
    let unexecuted: Vec<&str> = result
        .layer_results
        .iter()
        .filter(|entry| entry.status == ValidationStatus::NotExecuted)
        .map(|entry| entry.layer.as_str())
        .collect();
    assert!(!unexecuted.contains(&"REFERENCE"), "{unexecuted:?}");
    assert!(result.has_unexecuted_layer(), "未登记的层必须留痕");
    // 整体不是 PASSED：载体 `additionalProperties: false` 会把未声明的 `project`
    // 判成结构问题——那是**另一层**的事实，不得反过来遮住引用层的判定。
    assert_ne!(result.status, ValidationStatus::Passed);

    // 换一个不存在的目标：同一引擎必须翻结论，且问题定位到引用所在路径。
    let absent = serde_json::json!({
        "title": "接线门禁",
        "state": "OPEN",
        "project": "model://00000000-0000-4000-8000-0000000000ff?revision=00000000-0000-4000-8000-0000000000ee",
    });
    let result = engine.validate(&request(&definition, &absent)).unwrap();
    let reference = result.layer(ValidationLayer::Reference).unwrap();
    assert_eq!(reference.status, ValidationStatus::Failed);
    assert!(
        reference
            .issues
            .iter()
            .any(|i| i.location.instance_path == "$.project"),
        "{:?}",
        reference
            .issues
            .iter()
            .map(|i| i.location.instance_path.clone())
            .collect::<Vec<_>>()
    );
    assert_eq!(result.status, ValidationStatus::Failed);
}

#[test]
fn the_result_is_bound_to_a_revision_and_keeps_timestamp_order() {
    // §9.2：ValidationResult 必须绑定具体 Revision（F7 的 GP-08 依赖这点）。
    let definition = task_definition();
    let result: ValidationResult = engine()
        .validate(&request(&definition, &valid_instance()))
        .unwrap();
    assert_eq!(result.model_id, model_id(1));
    assert_eq!(result.revision_id, revision_id(1));
    assert_eq!(result.schema_reference.schema_id(), definition.schema_id());
    assert_eq!(result.schema_reference.version().as_str(), "1.0.0");
    assert!(result.completed_at >= result.started_at);

    // 换一个修订就是另一份结论：修订身份参与结果标识，不允许「按模型查最新结论」。
    let baseline = valid_instance();
    let other = ValidationRequest::new(
        model_id(1),
        revision_id(2),
        &definition,
        &baseline,
        stamp(0),
    );
    let second = engine().validate(&other).unwrap();
    assert_eq!(second.revision_id, revision_id(2));
    assert_ne!(second.validation_id, result.validation_id);
}

#[test]
fn the_engine_records_which_engine_decided_the_structural_layer() {
    // 引擎标识进 Evidence（IMPL-05 §12 + ADR-003）：换引擎后结论可归因。
    assert_eq!(JsonSchemaValidator::new().engine(), "jsonschema-2020-12");
    assert_eq!(engine().engine_id(), JsonSchemaValidator::new().engine());
    let definition = task_definition();
    let result = engine()
        .validate(&request(
            &definition,
            &common::structurally_invalid_instance(),
        ))
        .unwrap();
    let structural = result.layer(ValidationLayer::Structural).unwrap();
    assert!(
        structural
            .issues
            .iter()
            .any(|i| i.message.starts_with("[jsonschema-2020-12]")),
        "结构问题必须标注产出引擎：{:?}",
        structural
            .issues
            .iter()
            .map(|i| i.message.clone())
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_bad_carrier_degrades_the_structural_layer_instead_of_falsifying_it() {
    // 载体不可用是「结论不完整」，不是「实例有问题」。
    let mut definition = task_definition();
    definition.json_schema = serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "properties": {"title": {"type": "no-such-type"}},
    });
    let result = engine().validate(&request(&definition, &valid_instance()));
    match result {
        Ok(outcome) => {
            let structural = outcome.layer(ValidationLayer::Structural).unwrap();
            assert_eq!(structural.status, ValidationStatus::NotExecuted);
            assert_eq!(structural.executed_checks, 0);
            assert_ne!(outcome.status, ValidationStatus::Passed);
        }
        Err(error) => {
            // 允许直接以引擎失败上抛，但不得把载体缺陷写成实例 VALID。
            assert_eq!(
                error.category,
                modlattice_kernel::error::ErrorCategory::Dependency
            );
        }
    }
}

#[test]
fn parsing_and_validation_stay_separate_concerns() {
    // §7.1 + §9.1：解析器不判有效性，验证引擎不代替解析——两条链分开跑。
    let definition = task_definition();
    let root = TypeKey::new("taskflow.task").unwrap();
    let parsed = ModelParser::new().parse_bound(
        &valid_instance(),
        &ParseBinding::new(&definition).with_root_type(&root),
    );
    assert!(parsed.is_parsed());
    assert!(!parsed.is_validated());

    let result = engine()
        .validate(&request(&definition, parsed.instance()))
        .unwrap();
    // 验证结论独立得出，且不因「解析过了」而被豁免。
    assert_eq!(result.revision_id, revision_id(1));
    assert!(matches!(
        result.status,
        ValidationStatus::Partial | ValidationStatus::Passed
    ));
    let _ = ParsedReference::Schema(definition.reference());
}
