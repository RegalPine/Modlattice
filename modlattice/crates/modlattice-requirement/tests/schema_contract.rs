//! Component 层：`requirement.schema.json` 契约文本可被 `modlattice-schema::SchemaLoader`
//! 完整加载、Type Registry 闭合、契约摘要可复现（IMPL-01 §8.1 六层测试的 Component 层）。
//!
//! 与 `examples/taskflow/src/schemas.rs::source_digest_is_reproducible` 同模式：
//! 断言只锁定「加载器读得进去 + 摘要稳定 + 契约锚点不漂移」三件事，不重做结构校验
//! （结构校验属 SchemaLoader 自身与 `requirement.schema.json` 的 `jsonSchema` 载体协作）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_requirement::REQUIREMENT_SCHEMA_TEXT;
use modlattice_schema::SchemaLoader;

#[test]
fn requirement_schema_loads_via_schema_loader() {
    let loader = SchemaLoader::new();
    let loaded = loader
        .load_json_text(REQUIREMENT_SCHEMA_TEXT)
        .expect("requirement.schema.json 必须能被 SchemaLoader 完整加载");
    assert_eq!(loaded.definition.model_type.as_str(), "requirement.spec");
    assert_eq!(loaded.definition.version(), "1.0.0");
}

#[test]
fn source_digest_is_reproducible() {
    let loader = SchemaLoader::new();
    let a = loader.load_json_text(REQUIREMENT_SCHEMA_TEXT).unwrap();
    let b = loader.load_json_text(REQUIREMENT_SCHEMA_TEXT).unwrap();
    assert_eq!(
        a.source_digest, b.source_digest,
        "ADR-017 canonical 摘要必须可复现"
    );
    assert_eq!(a.byte_len, b.byte_len);
}

#[test]
fn type_registry_covers_all_twelve_section_types() {
    let loader = SchemaLoader::new();
    let loaded = loader.load_json_text(REQUIREMENT_SCHEMA_TEXT).unwrap();
    // 顶层 + 12 段子结构 + 词表枚举（对齐 MLT-05-03 §2.1 与 §4/§5/§6/§7/§8/§11）。
    let keys: Vec<&str> = loaded
        .definition
        .type_definitions
        .iter()
        .map(|td| td.key.as_str())
        .collect();
    for expected in [
        "requirement.spec",
        "requirement.identity",
        "requirement.statement",
        "requirement.actor",
        "requirement.trigger",
        "requirement.condition.expression",
        "requirement.atomic.predicate",
        "requirement.behavior",
        "requirement.expected_outcome",
        "requirement.postcondition",
        "requirement.constraint",
        "requirement.numeric_constraint",
        "requirement.given_when_then",
        "requirement.waiver_record",
        "requirement.acceptance_criterion",
        "requirement.traceability",
        "requirement.status",
        "requirement.category",
        "requirement.assist.tag",
        "requirement.actor.kind",
        "requirement.condition.kind",
        "requirement.outcome.kind",
        "requirement.constraint.kind",
        "requirement.comparator",
        "requirement.verification.method",
        "requirement.acceptance.status",
        "requirement.acceptance.priority",
    ] {
        assert!(
            keys.contains(&expected),
            "契约缺少 typeDefinition key `{expected}`（现集：{keys:?}）"
        );
    }
}

#[test]
fn requirement_status_vocabulary_locks_seven_states() {
    // MLT-02-02 §5.1 权威七态：任何词表变化都会走 §12.4 变更治理，测试是最后一道防线。
    let loader = SchemaLoader::new();
    let loaded = loader.load_json_text(REQUIREMENT_SCHEMA_TEXT).unwrap();
    let status = loaded
        .definition
        .type_definitions
        .iter()
        .find(|td| td.key.as_str() == "requirement.status")
        .expect("requirement.status 必须存在于契约中");
    assert_eq!(
        status.enum_values,
        vec![
            "IMPORTED".to_string(),
            "ANALYZING".to_string(),
            "DRAFT".to_string(),
            "IN_REVIEW".to_string(),
            "CONFIRMED".to_string(),
            "SUPERSEDED".to_string(),
            "ARCHIVED".to_string(),
        ],
        "Requirement 生命周期七态必须与 MLT-02-02 §5.1 逐字对齐"
    );
}

#[test]
fn relationship_definitions_have_existing_endpoints() {
    let loader = SchemaLoader::new();
    let loaded = loader.load_json_text(REQUIREMENT_SCHEMA_TEXT).unwrap();
    let keys: std::collections::HashSet<&str> = loaded
        .definition
        .type_definitions
        .iter()
        .map(|td| td.key.as_str())
        .collect();
    for rel in &loaded.definition.relationship_definitions {
        let source = rel.source.as_str();
        let target = rel.target.as_str();
        assert!(
            keys.contains(source),
            "关系 `{}` 的 source `{}` 不在 typeDefinitions 中",
            rel.key,
            source
        );
        assert!(
            keys.contains(target),
            "关系 `{}` 的 target `{}` 不在 typeDefinitions 中",
            rel.key,
            target
        );
    }
    // 至少包含 §10 硬约束：has_acceptance 端点 min=1。
    let has_acceptance = loaded
        .definition
        .relationship_definitions
        .iter()
        .find(|r| r.key.as_str() == "requirement.spec.has_acceptance")
        .expect("MLT-05-03 §10 要求 has_acceptance 关系存在");
    assert_eq!(has_acceptance.target_cardinality.min, 1);
}

#[test]
fn schema_identity_is_uuidv7_and_avoids_taskflow_range() {
    // taskflow 已用 0180f100-0000-7000-8000-000000000001 / 0002；本契约起始 1000。
    let loader = SchemaLoader::new();
    let loaded = loader.load_json_text(REQUIREMENT_SCHEMA_TEXT).unwrap();
    let identity = loaded.definition.identity.to_string();
    assert!(
        identity.ends_with("1000"),
        "requirement.spec 契约身份必须以 1000 段起始，实际：{identity}"
    );
}
