//! Schema 定义的结构与生命周期（MLT-IMPL-05 §4 / §4.1 / §4.3）。
//!
//! 三条主线各自要拿出可观察事实，而不是「类型存在」：
//! 1. §4.1 的身份与名称/版本分离 —— 改名、升版都必须不动 `SchemaId`；
//! 2. §4 的八段结构缺一即不可构造 —— 空壳载体必须在定义层被拒（而不是等到验证）；
//! 3. §4.3 的状态机 —— 五态转换表唯一，已发布内容不可原地改，改动只能经 `revise`
//!    产生新版本，且「未通过完整验证不得发布」必须真的挡住。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{carrier, task_definition, type_of, valid_instance};
use modlattice_kernel::error::{ErrorCategory, code};
use modlattice_schema::{
    JSON_SCHEMA_DIALECT, PrimitiveType, SchemaDefinition, SchemaMetadata, SchemaName, SchemaStatus,
    TypeDefinition,
};

/// 五态词表（顺序即生命周期前进方向）。
const WORDS: [&str; 5] = ["DRAFT", "VALIDATING", "PUBLISHED", "DEPRECATED", "ARCHIVED"];

/// 以给定载体重建同一身份的定义（`check_invariants` 在构造期运行，因此负例
/// 必须走构造入口而不是事后改字段）。
fn rebuild(
    base: &SchemaDefinition,
    carrier: serde_json::Value,
) -> modlattice_schema::SchemaResult<SchemaDefinition> {
    SchemaDefinition::new(
        base.identity,
        base.metadata.clone(),
        base.model_type().to_string().as_str(),
        base.type_definitions.clone(),
        base.relationship_definitions.clone(),
        base.constraint_definitions.clone(),
        base.extension_definitions.clone(),
        carrier,
    )
}

#[test]
fn the_status_vocabulary_is_exactly_the_five_documented_states() {
    // §4.3 五态；多一个少一个都说明实现与规范分叉了。
    assert_eq!(
        SchemaStatus::ALL
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>(),
        WORDS
    );
    // Model 生命周期是六态（计划 F3/F4 要求两者不得混用）。关键差异：
    // 「模型已验证 VALID」是资产事实，不是 Schema 定义状态——Schema 词表里
    // 必须没有它，否则定义发布与模型有效会被当成同一件事。
    assert_eq!(modlattice_model::ModelStatus::ALL.len(), 6);
    assert!(!WORDS.contains(&modlattice_model::ModelStatus::Valid.as_str()));
    // 验证结论四值与 Schema 生命周期五值也不得重叠（同一个字段不能既说
    // 「定义已发布」又说「本次验证通过」）。
    for conclusion in [
        modlattice_schema::ValidationStatus::Passed,
        modlattice_schema::ValidationStatus::Failed,
        modlattice_schema::ValidationStatus::Partial,
        modlattice_schema::ValidationStatus::NotExecuted,
    ] {
        assert!(
            !WORDS.contains(&conclusion.as_str()),
            "验证结论 {} 泄漏进了 Schema 生命周期词表",
            conclusion.as_str()
        );
    }
}

#[test]
fn renaming_and_version_bump_never_change_the_schema_identity() {
    // §4.1：Name / Version 不得替代 SchemaId。
    let base = task_definition();
    let id = base.schema_id();

    let mut renamed = base.clone();
    renamed.metadata = SchemaMetadata::draft("任务结构（改名）", "改名验证", "1.0.0").unwrap();
    assert_eq!(renamed.identity, base.identity);
    assert_eq!(renamed.schema_id(), id);
    assert_ne!(renamed.metadata.name(), base.metadata.name());

    let bumped = base.revise("1.1.0", base.clone()).unwrap();
    assert_eq!(bumped.identity, base.identity);
    assert_eq!(bumped.schema_id(), id);
    assert_eq!(bumped.version(), "1.1.0");
    // 升版后必须回到 DRAFT：已发布状态不能随克隆一起带进新版本。
    assert_eq!(bumped.status(), SchemaStatus::Draft);
}

#[test]
fn name_length_and_shape_are_enforced_at_construction() {
    assert!(SchemaName::new("").is_err());
    assert!(SchemaName::new(" 前后空白 ").is_err());
    assert!(SchemaName::new(&"长".repeat(SchemaName::MAX_CHARS + 1)).is_err());
    assert!(SchemaName::new("任务 Schema").is_ok());
}

#[test]
fn an_empty_carrier_is_refused_as_a_definition_not_as_a_validation_issue() {
    // §4：载体必须声明结构。空壳若等到验证阶段才失败，「定义有效」与「实例有效」
    // 就会被混成同一件事。
    let error = SchemaDefinition::new(
        task_definition().identity,
        SchemaMetadata::draft("空壳", "", "1.0.0").unwrap(),
        "taskflow.task",
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        serde_json::json!({}),
    )
    .expect_err("空壳定义必须被拒");
    assert_eq!(error.category, ErrorCategory::Validation);
    assert_eq!(error.code, code::INVALID_ARGUMENT);
}

#[test]
fn a_carrier_declaring_the_wrong_dialect_is_refused() {
    // §2.4：JSON Schema 只是承载结构约束的载体，但方言必须是我们承诺的那一个，
    // 否则「已发布定义」的可复现解析无从谈起。
    let base = task_definition();
    let wrong_dialect = serde_json::json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "type": "object",
        "properties": {"title": {"type": "string"}},
    });
    let error = rebuild(&base, wrong_dialect.clone()).expect_err("非 2020-12 载体必须被拒");
    assert_eq!(error.category, ErrorCategory::Validation);
    // 换回承诺的方言就能构造，说明拒的是方言而不是载体形态。
    let ok = serde_json::json!({
        "$schema": JSON_SCHEMA_DIALECT,
        "type": "object",
        "properties": {"title": {"type": "string"}},
    });
    assert!(rebuild(&base, ok.clone()).is_ok());
    assert_eq!(
        base.json_schema["$schema"].as_str(),
        Some(JSON_SCHEMA_DIALECT)
    );
}

#[test]
fn duplicate_keys_across_the_four_sections_are_refused() {
    let base = task_definition();
    let mut types = base.type_definitions.clone();
    types.push(type_of(&base, "taskflow.state").clone());
    let error = SchemaDefinition::new(
        base.identity,
        base.metadata.clone(),
        base.model_type().to_string().as_str(),
        types,
        base.relationship_definitions.clone(),
        base.constraint_definitions.clone(),
        base.extension_definitions.clone(),
        base.json_schema.clone(),
    )
    .expect_err("同名类型必须被拒");
    assert_eq!(error.code, code::INVALID_ARGUMENT);
    assert_eq!(error.path.as_deref(), Some("$.typeDefinitions"));
}

#[test]
fn published_definitions_are_reachable_only_through_the_documented_path() {
    let mut definition = task_definition();
    // DRAFT 直接发布被拒。
    let error = definition.publish(true).expect_err("DRAFT 不得直接发布");
    assert_eq!(error.category, ErrorCategory::Conflict);
    assert_eq!(error.code, code::INVALID_STATE);

    // VALIDATING 但未通过验证同样被拒（§9.1 在发布门槛上的体现）。
    definition.begin_validation().unwrap();
    assert!(definition.publish(false).is_err());
    definition.publish(true).unwrap();
    assert_eq!(definition.status(), SchemaStatus::Published);
}

#[test]
fn every_illegal_transition_is_refused_and_leaves_the_state_untouched() {
    // 全量转换矩阵：5×5 = 25 对，逐个判定与转换表一致。
    for from in SchemaStatus::ALL {
        for target in SchemaStatus::ALL {
            let allowed = from.can_transition_to(target);
            let outcome = from.transition(target);
            assert_eq!(outcome.is_ok(), allowed, "{from} → {target} 与转换表不一致");
            if !allowed {
                assert_eq!(
                    outcome.expect_err("非法转换必须报错").code,
                    code::INVALID_STATE,
                    "{from} → {target}"
                );
            }
        }
    }
    // 状态由转换表决定，不存在「跳过 VALIDATING 直达 ARCHIVED」这类捷径。
    assert!(!SchemaStatus::Draft.can_transition_to(SchemaStatus::Archived));
    assert!(SchemaStatus::Deprecated.can_transition_to(SchemaStatus::Archived));
}

#[test]
fn publishing_guards_mutation_and_revise_keeps_the_old_version_resolvable() {
    let mut published = task_definition();
    published.begin_validation().unwrap();
    published.publish(true).unwrap();
    assert!(published.status().guards_mutation());

    // 改动以「新版本」形式产出，原发布版本对象不受影响。
    let mut updated = published.clone();
    updated
        .type_definitions
        .push(TypeDefinition::scalar("taskflow.note", PrimitiveType::String, "备注").unwrap());
    let next = published.revise("2.0.0", updated).unwrap();
    assert_eq!(
        next.type_definitions.len(),
        published.type_definitions.len() + 1
    );
    assert_eq!(published.status(), SchemaStatus::Published);
    assert_eq!(next.status(), SchemaStatus::Draft);
    assert_eq!(next.identity, published.identity);

    // 同版本标签的「修订」等价于静默覆盖，必须被拒。
    let same = published
        .revise("1.0.0", published.clone())
        .expect_err("同版本覆盖必须被拒");
    assert_eq!(same.code, code::BUSINESS_RULE_VIOLATION);
}

#[test]
fn a_published_definition_still_validates_the_same_instance_after_revise() {
    // 历史可复现性：升版不改旧版本内容，因此旧实例对旧版本的判定结果不变。
    let mut published = task_definition();
    published.begin_validation().unwrap();
    published.publish(true).unwrap();
    let before = carrier();
    assert!(before["properties"]["title"].is_object());
    assert!(valid_instance()["title"].is_string());
    assert_eq!(published.json_schema, before);

    let next = published.revise("1.0.1", published.clone()).unwrap();
    assert_eq!(published.json_schema, next.json_schema);
    assert_eq!(published.schema_id(), next.schema_id());
    assert_ne!(published.version(), next.version());
}
