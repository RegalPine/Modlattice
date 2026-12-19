//! 兼容性判定与迁移（MLT-IMPL-05 §11）。
//!
//! §11 的四个结论必须各有一个真实场景，尤其 UNKNOWN：**不得视为兼容**。
//! 迁移的五要素（源 Schema / 目标 Schema / Migration Rule / Migration Version /
//! Migration Result）必须完整落地，且迁移**产出新修订、不覆盖原修订**——
//! 后者是 §11 末句的硬要求，也是 F5 两阶段写入能复用同一条修订链的前提。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{actor_id, model_id, stamp, task_definition};
use modlattice_kernel::ContentDigest;
use modlattice_model::{AuditStamp, ModelContent, ModelRevision};
use modlattice_schema::{
    ChangeAspect, ChangeEffect, CompatibilityAssessment, CompatibilityLevel, MigrationOutcome,
    MigrationPlan, PrimitiveType, SchemaDefinition, SchemaReference, TypeRef, assess,
};

fn reference(definition: &SchemaDefinition, version: &str) -> SchemaReference {
    SchemaReference::parse(definition.schema_id(), version).unwrap()
}

/// 由 v1 定义经 `revise` 得到 v2（同身份，不同版本）——跨身份的「迁移」不是迁移。
fn successor(base: &SchemaDefinition, version: &str) -> SchemaDefinition {
    base.revise(version, base.clone()).unwrap()
}

/// 造一条绑定了指定 Schema 引用的模型修订。
fn revision_bound_to(reference: &SchemaReference, payload: serde_json::Value) -> ModelRevision {
    ModelRevision::draft(
        model_id(1),
        None,
        ModelContent::new(reference.clone(), payload).unwrap(),
        "迁移前内容",
        AuditStamp::new(actor_id(1), stamp(0)),
    )
    .unwrap()
}

#[test]
fn the_level_vocabulary_is_exactly_the_four_documented_values() {
    assert_eq!(
        CompatibilityLevel::ALL
            .iter()
            .map(|level| level.as_str())
            .collect::<Vec<_>>(),
        vec!["BACKWARD", "FORWARD", "BREAKING", "UNKNOWN"]
    );
    // §11：UNKNOWN 与 BREAKING 都不算兼容。
    assert!(CompatibilityLevel::Backward.is_compatible());
    assert!(CompatibilityLevel::Forward.is_compatible());
    assert!(!CompatibilityLevel::Breaking.is_compatible());
    assert!(
        !CompatibilityLevel::Unknown.is_compatible(),
        "UNKNOWN 被当成兼容是 §11 明令禁止的"
    );
}

#[test]
fn identical_definitions_are_compatible_and_produce_no_changes() {
    let base = task_definition();
    let assessment = assess(&base, &base.clone());
    assert_eq!(assessment.level, CompatibilityLevel::Backward);
    assert!(assessment.changes.is_empty(), "{:?}", assessment.changes);
    assert!(assessment.is_bidirectional());
    assert!(assessment.breaking_changes().is_empty());
}

#[test]
fn adding_an_optional_property_is_backward_compatible() {
    let base = task_definition();
    let mut target = successor(&base, "2.0.0");
    // 类型侧加可选字段。
    let task = target
        .type_definitions
        .iter_mut()
        .find(|d| d.key().as_str() == "taskflow.task")
        .unwrap();
    task.fields.push(
        modlattice_schema::FieldDefinition::new(
            base.schema_id(),
            "taskflow.task",
            "note",
            "备注",
            TypeRef::base(PrimitiveType::String),
            false,
            "",
            Vec::new(),
        )
        .unwrap(),
    );
    // 载体侧同步放开属性（否则 §2.4 的两处声明会互相矛盾）。
    target.json_schema["properties"]["note"] = serde_json::json!({"type": "string"});

    let assessment = assess(&base, &target);
    assert_eq!(
        assessment.level,
        CompatibilityLevel::Backward,
        "{:?}",
        assessment.changes
    );
    assert!(assessment.is_compatible());
    assert!(
        assessment
            .changes
            .iter()
            .any(|c| c.aspect == ChangeAspect::Field
                && c.subject.ends_with(".note")
                && c.effect == ChangeEffect::Additive),
        "{:?}",
        assessment.changes
    );
    // 单向兼容：新契约产出更多内容，旧 Schema 不认识它。
    assert!(!assessment.is_bidirectional());
}

#[test]
fn making_an_optional_field_required_breaks_backward_readers_only() {
    // 词表口径（ADR-018 记录）：`BACKWARD`/`FORWARD` 描述的是「哪个方向仍然成立」，
    // 而不是「哪个方向被破坏」。可选转必填使**旧实例**不再合法（旧数据读不了），
    // 但新实例在旧契约下仍然合法——因此结论是 FORWARD，不是 BREAKING。
    let base = task_definition();
    let mut target = successor(&base, "2.0.0");
    // 把 estimate 从可选变必填，并在载体的 required 里同步收紧。
    let task = target
        .type_definitions
        .iter_mut()
        .find(|d| d.key().as_str() == "taskflow.task")
        .unwrap();
    task.fields
        .iter_mut()
        .find(|f| f.key() == "estimate")
        .unwrap()
        .required = true;
    target.json_schema["required"] = serde_json::json!(["title", "state", "estimate"]);

    let assessment = assess(&base, &target);
    assert_eq!(
        assessment.level,
        CompatibilityLevel::Forward,
        "{:?}",
        assessment.changes
    );
    // 单向成立≠双向安全：旧数据必须迁移，不得当成「什么都没变」。
    assert!(!assessment.is_bidirectional());
    assert!(
        assessment
            .changes
            .iter()
            .any(|c| c.effect == ChangeEffect::Tightening),
        "{:?}",
        assessment.changes
    );
    // 收紧同时体现在类型与载体两处（§2.4 的两处声明必须同步）。
    assert!(
        assessment
            .changes
            .iter()
            .any(|c| c.aspect == ChangeAspect::Carrier),
        "{:?}",
        assessment.changes
    );
}

#[test]
fn dropping_an_enum_candidate_is_a_tightening_not_a_neutral_edit() {
    // 旧实例里可能已经存着被删掉的取值，这不是「纯文档性改动」。
    let base = task_definition();
    let mut target = successor(&base, "2.0.0");
    let state = target
        .type_definitions
        .iter_mut()
        .find(|d| d.key().as_str() == "taskflow.state")
        .unwrap();
    state.enum_values.retain(|v| v != "IN_PROGRESS");
    target.json_schema["properties"]["state"]["enum"] = serde_json::json!(["OPEN", "DONE"]);

    let assessment = assess(&base, &target);
    // 载体侧的枚举表达式与类型侧同时变了： carrier 一处不可静态推断方向 →
    // 累积成 UNKNOWN，而 UNKNOWN **不算兼容**（§11）。“删候选”因此
    // 不会被降级成一个可以静默发布的改动。
    assert_eq!(
        assessment.level,
        CompatibilityLevel::Unknown,
        "{:?}",
        assessment.changes
    );
    assert!(!assessment.is_compatible());
    assert!(!assessment.is_bidirectional());
    assert!(!assessment.unknown_reasons.is_empty());
    assert!(
        assessment
            .changes
            .iter()
            .any(|c| c.aspect == ChangeAspect::EnumValue
                && c.effect == ChangeEffect::Tightening
                && c.detail.contains("移除")),
        "{:?}",
        assessment.changes
    );
}

#[test]
fn an_unjudgeable_change_accumulates_into_unknown() {
    // 属性子 Schema 里的约束表达式变化（此处是 format）方向不可静态推断，
    // 必须累积成 UNKNOWN，而不是退化成 BACKWARD。
    let base = task_definition();
    let mut target = successor(&base, "2.0.0");
    target.json_schema["properties"]["dueDate"]["format"] = serde_json::json!("date-time");

    let assessment = assess(&base, &target);
    assert_eq!(
        assessment.level,
        CompatibilityLevel::Unknown,
        "{:?}",
        assessment.changes
    );
    assert!(!assessment.is_compatible());
    assert!(!assessment.unknown_reasons.is_empty());
    assert!(
        assessment
            .changes
            .iter()
            .any(|c| c.effect == ChangeEffect::Indeterminate)
    );
    // 摘要里带得上原因，供 F6 的 Evidence 说明「为什么没判」。
    let value = assessment.to_value();
    assert_eq!(value["level"], serde_json::json!("UNKNOWN"));
    assert!(!value["unknownReasons"].as_array().unwrap().is_empty());
}

#[test]
fn definitions_of_different_identity_are_never_judged_compatible() {
    // 跨 Schema 的字段相似不代表契约演进关系；判成兼容会掩盖「换了一份定义」。
    let first = task_definition();
    let second = common::task_definition();
    assert_ne!(first.schema_id(), second.schema_id());
    let assessment = assess(&first, &second);
    assert_eq!(assessment.level, CompatibilityLevel::Unknown);
    assert!(assessment.changes.is_empty(), "不同身份不得产出变更明细");
    assert!(assessment.unknown_reasons[0].contains("不是同一 Schema"));
}

#[test]
fn a_migration_plan_carries_all_five_elements() {
    let base = task_definition();
    let target = successor(&base, "2.0.0");
    let plan = MigrationPlan::new(
        reference(&base, "1.0.0"),
        reference(&target, "2.0.0"),
        "rule.taskflow.migration.state",
        1,
    )
    .unwrap();
    let value = plan.to_value();
    // 五要素：源 / 目标 / 规则 / 版本 / 结果（执行前是 NOT_EXECUTED）。
    assert_eq!(value["sourceSchema"]["version"], serde_json::json!("1.0.0"));
    assert_eq!(value["targetSchema"]["version"], serde_json::json!("2.0.0"));
    assert_eq!(
        value["migrationRule"]["ruleId"],
        serde_json::json!("rule.taskflow.migration.state")
    );
    assert_eq!(value["migrationVersion"], serde_json::json!(1));
    assert_eq!(value["migrationResult"], serde_json::json!("NOT_EXECUTED"));
    assert_eq!(plan.rule().version, 1);
    assert_eq!(plan.source().version().as_str(), "1.0.0");
    assert_eq!(plan.target().version().as_str(), "2.0.0");
}

#[test]
fn a_plan_never_crosses_schema_identities_or_repeats_a_version() {
    // 跨身份的「迁移」其实是换契约，不得伪装成数据迁移。
    let base = task_definition();
    let other = common::task_definition();
    let error = MigrationPlan::new(
        reference(&base, "1.0.0"),
        reference(&other, "2.0.0"),
        "rule.taskflow.migration",
        1,
    )
    .expect_err("跨身份迁移必须被拒");
    assert_eq!(
        error.code,
        modlattice_kernel::error::code::INCOMPATIBLE_ASSET
    );
    assert_eq!(error.path.as_deref(), Some("$.migration.target"));

    // 同版本无需迁移。
    let error = MigrationPlan::new(
        reference(&base, "1.0.0"),
        reference(&base, "1.0.0"),
        "rule.taskflow.migration",
        1,
    )
    .expect_err("同版本迁移必须被拒");
    assert_eq!(
        error.code,
        modlattice_kernel::error::code::BUSINESS_RULE_VIOLATION
    );

    // 迁移版本 0 无法参与结论追溯。
    assert!(
        MigrationPlan::new(
            reference(&base, "1.0.0"),
            reference(&base, "1.0.1"),
            "rule.taskflow.migration",
            0,
        )
        .is_err()
    );
}

#[test]
fn migration_produces_a_new_revision_and_leaves_the_source_untouched() {
    // §11 末句：迁移产出新修订，不覆盖原修订。
    let base = task_definition();
    let mut target = successor(&base, "2.0.0");
    let task = target
        .type_definitions
        .iter_mut()
        .find(|d| d.key().as_str() == "taskflow.task")
        .unwrap();
    task.fields.push(
        modlattice_schema::FieldDefinition::new(
            base.schema_id(),
            "taskflow.task",
            "note",
            "备注",
            TypeRef::base(PrimitiveType::String),
            false,
            "",
            Vec::new(),
        )
        .unwrap(),
    );
    target.json_schema["properties"]["note"] = serde_json::json!({"type": "string"});

    let assessment = assess(&base, &target);
    assert!(assessment.is_compatible());
    let plan = MigrationPlan::new(
        reference(&base, "1.0.0"),
        reference(&target, "2.0.0"),
        "rule.taskflow.migration.note",
        1,
    )
    .unwrap();
    let payload = common::valid_instance();
    let source = revision_bound_to(&reference(&base, "1.0.0"), payload.clone());
    let source_digest: ContentDigest = source.content_digest();

    let outcome: MigrationOutcome = plan
        .apply(
            &assessment,
            &source,
            |value| {
                let mut migrated = value.clone();
                migrated["note"] = serde_json::json!("迁移补写");
                migrated
            },
            actor_id(1),
            stamp(10),
        )
        .unwrap();

    // 新修订：身份不同、编号前进、base 指回原修订、绑定目标 Schema。
    assert_ne!(outcome.produced.revision_id(), source.revision_id());
    assert_eq!(outcome.produced.base_revision(), Some(source.revision_id()));
    assert_eq!(outcome.produced.revision_number().get(), 2);
    assert_eq!(
        outcome.produced.schema_reference(),
        &reference(&target, "2.0.0")
    );
    assert_eq!(
        outcome.produced.content().payload()["note"],
        serde_json::json!("迁移补写")
    );
    // 原修订没被动过（同 revision_id + 同摘要 + 同绑定）。
    assert_eq!(source.revision_id(), outcome.source_revision_id);
    assert_eq!(source.content_digest(), source_digest);
    assert_eq!(source.schema_reference(), &reference(&base, "1.0.0"));
    assert_eq!(source.content().payload(), &payload);
    // 五要素的执行态落地。
    let value = outcome.to_value();
    assert_eq!(
        value["migrationResult"]["status"],
        serde_json::json!("COMPLETED")
    );
    assert_eq!(
        value["migrationResult"]["sourceDigest"],
        serde_json::json!(source_digest.to_hex())
    );
    assert_eq!(
        value["migrationResult"]["assessmentLevel"],
        serde_json::json!("BACKWARD")
    );
    // 摘要确实变了，说明这是内容层面的一次真实改写。
    assert_ne!(outcome.produced.content_digest(), source_digest);
    outcome.produced.verify_digest().unwrap();
}

#[test]
fn migration_refuses_to_run_on_breaking_or_unknown_assessments() {
    // 「不确定的兼容性」与「明确破坏」在这里同等阻断。
    let base = task_definition();
    let plan = MigrationPlan::new(
        reference(&base, "1.0.0"),
        reference(&successor(&base, "2.0.0"), "2.0.0"),
        "rule.taskflow.migration.blocked",
        1,
    )
    .unwrap();

    // 取一个**双向都不成立**的变更：同位置换类型 → 旧实例与新实例互不认账。
    let mut breaking = successor(&base, "2.0.0");
    let task = breaking
        .type_definitions
        .iter_mut()
        .find(|d| d.key().as_str() == "taskflow.task")
        .unwrap();
    task.fields
        .iter_mut()
        .find(|f| f.key() == "estimate")
        .unwrap()
        .type_ref = TypeRef::base(PrimitiveType::String);
    breaking.json_schema["properties"]["estimate"] = serde_json::json!({"type": "string"});
    let assessment = assess(&base, &breaking);
    assert_eq!(assessment.level, CompatibilityLevel::Breaking);
    let source = revision_bound_to(&reference(&base, "1.0.0"), common::valid_instance());
    let error = plan
        .apply(
            &assessment,
            &source,
            |value| value.clone(),
            actor_id(1),
            stamp(10),
        )
        .expect_err("破坏性变更不得放行迁移");
    assert_eq!(
        error.code,
        modlattice_kernel::error::code::INCOMPATIBLE_ASSET
    );
    assert!(error.message.contains("BREAKING"), "{}", error.message);

    // UNKNOWN 同样被阻断。
    let mut undecidable = successor(&base, "2.0.0");
    undecidable.json_schema["properties"]["dueDate"]["format"] = serde_json::json!("date-time");
    let assessment = assess(&base, &undecidable);
    assert_eq!(assessment.level, CompatibilityLevel::Unknown);
    let error = plan
        .apply(
            &assessment,
            &source,
            |value| value.clone(),
            actor_id(1),
            stamp(10),
        )
        .expect_err("UNKNOWN 不得被当成兼容放行");
    assert!(error.message.contains("UNKNOWN"), "{}", error.message);
    assert!(!assessment.is_compatible());
}

#[test]
fn migration_checks_that_the_revision_matches_the_planned_source() {
    // 计划钉的是 1.0.0，喂进绑定 1.0.1 的修订必须被拒（否则会静默迁错基线）。
    let base = task_definition();
    let target = successor(&base, "2.0.0");
    let plan = MigrationPlan::new(
        reference(&base, "1.0.0"),
        reference(&target, "2.0.0"),
        "rule.taskflow.migration.guard",
        1,
    )
    .unwrap();
    let mismatched = revision_bound_to(&reference(&base, "1.0.1"), common::valid_instance());
    let assessment = CompatibilityAssessment {
        level: CompatibilityLevel::Backward,
        changes: Vec::new(),
        unknown_reasons: Vec::new(),
    };
    let error = plan
        .apply(
            &assessment,
            &mismatched,
            |value| value.clone(),
            actor_id(1),
            stamp(10),
        )
        .expect_err("源不一致必须被拒");
    assert_eq!(
        error.code,
        modlattice_kernel::error::code::BUSINESS_RULE_VIOLATION
    );
    assert_eq!(error.path.as_deref(), Some("$.migration.source"));
}

#[test]
fn a_type_replacement_breaks_both_directions() {
    // 同位置换语义：旧实例与新实例互不认账。
    let base = task_definition();
    let mut target = successor(&base, "2.0.0");
    let task = target
        .type_definitions
        .iter_mut()
        .find(|d| d.key().as_str() == "taskflow.task")
        .unwrap();
    task.fields
        .iter_mut()
        .find(|f| f.key() == "estimate")
        .unwrap()
        .type_ref = TypeRef::base(PrimitiveType::String);
    target.json_schema["properties"]["estimate"] = serde_json::json!({"type": "string"});

    let assessment: CompatibilityAssessment = assess(&base, &target);
    assert_eq!(
        assessment.level,
        CompatibilityLevel::Breaking,
        "{:?}",
        assessment.changes
    );
    assert!(!assessment.is_bidirectional());
    assert!(
        assessment
            .breaking_changes()
            .iter()
            .any(|c| c.effect == ChangeEffect::Replacement)
    );
}
