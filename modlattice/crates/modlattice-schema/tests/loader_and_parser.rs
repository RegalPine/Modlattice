//! Loader 与 Parser（MLT-IMPL-05 §6.1 加载 + §7.1 解析五阶段）。
//!
//! 两个出口各自要拿事实：
//! - §6.1 加载必须留下「来源摘要 + 字节数」，且外部输入**无法**声明自己已发布；
//! - §7.1 解析五阶段必须逐阶段留痕（恒定五条），且「解析成功 ≠ 验证通过」——
//!   停在哪一阶段由记录说明，而不是由一个 bool 概括。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{carrier, task_definition, valid_instance};
use modlattice_kernel::canonical;
use modlattice_kernel::error::{ErrorCategory, code};
use modlattice_schema::{
    JSON_SCHEMA_DIALECT, LoadedSchema, MAX_SOURCE_BYTES, ModelParser, ParseBinding, ParseStage,
    SchemaContract, SchemaDefinition, SchemaLoader, SchemaResult, SchemaStatus, StageOutcome,
    TypeKey,
};

/// 把定义投影成契约文本（Loader 的合法输入形态）。
fn contract_text(definition: &SchemaDefinition) -> String {
    SchemaContract::of(definition).canonical_text().unwrap()
}

/// 以给定载体重建定义，用于构造「方言不对」的负例。
fn rebuild(base: &SchemaDefinition, carrier: serde_json::Value) -> SchemaResult<SchemaDefinition> {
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
fn loading_keeps_the_digest_and_byte_count_of_the_exact_input() {
    // §6.1：来源可追溯 —— 摘要与字节数是对**实际输入**的陈述，
    // 取自规范化口径（ADR-017），因此与键序无关。
    let definition = task_definition();
    let text = contract_text(&definition);
    let loaded = SchemaLoader::new().load_json_text(&text).unwrap();
    let LoadedSchema {
        definition: parsed,
        source_digest,
        byte_len,
    } = &loaded;

    assert_eq!(parsed.identity, definition.identity);
    assert_eq!(parsed.type_definitions.len(), 3);

    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(*source_digest, canonical::digest(&value).unwrap());
    assert_eq!(*byte_len, canonical::serialize(&value).unwrap().len());
    assert!(*byte_len > 0);

    // 键序被打乱后重新加载：摘要与字节数都不变（规范化口径生效）。
    let shuffled = serde_json::Value::Object(
        value
            .as_object()
            .unwrap()
            .iter()
            .rev()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    );
    let again = SchemaLoader::new().load_value(&shuffled).unwrap();
    assert_eq!(again.source_digest, *source_digest);
    assert_eq!(again.byte_len, *byte_len);
}

#[test]
fn external_input_cannot_claim_a_published_status() {
    // 加载产出一律 DRAFT：契约里没有 status 字段，注入只会因
    // `deny_unknown_fields` 而整体失败（§4.3 发布门槛不可被输入绕过）。
    let definition = task_definition();
    let mut value: serde_json::Value = serde_json::from_str(&contract_text(&definition)).unwrap();
    value
        .as_object_mut()
        .unwrap()
        .insert("status".to_string(), serde_json::json!("PUBLISHED"));
    let error = SchemaLoader::new()
        .load_value(&value)
        .expect_err("外部声明的 status 必须被拒");
    assert_eq!(error.category, ErrorCategory::Validation);
    assert_eq!(error.code, code::INVALID_ARGUMENT);

    // 去掉注入项后确实落在 DRAFT。
    value.as_object_mut().unwrap().remove("status");
    let loaded = SchemaLoader::new().load_value(&value).unwrap();
    assert_eq!(loaded.definition.status(), SchemaStatus::Draft);
}

#[test]
fn malformed_sources_are_all_reported_as_definition_problems() {
    let loader = SchemaLoader::new();
    // 空文本 / 语法错误 / 非对象根 / 超限，四类都必须是可定位的定义级失败。
    let oversized = "x".repeat(MAX_SOURCE_BYTES + 1);
    for text in [
        String::new(),
        "{".to_string(),
        "[1,2]".to_string(),
        oversized,
    ] {
        let error = loader.load_json_text(&text).expect_err("非法输入必须被拒");
        assert_eq!(error.category, ErrorCategory::Validation, "{text:?}");
        assert_eq!(error.code, code::INVALID_ARGUMENT, "{text:?}");
    }
}

#[test]
fn a_carrier_of_the_wrong_dialect_cannot_be_constructed_let_alone_loaded() {
    // §2.4 + §6.1：方言在定义构造期就被锁死，Loader 因此无从放行异端载体。
    let base = task_definition();
    let error = rebuild(
        &base,
        serde_json::json!({
            "$schema": "http://json-schema.org/draft-07/schema#",
            "type": "object",
            "properties": {"title": {"type": "string"}},
        }),
    )
    .expect_err("非 2020-12 载体必须被拒");
    assert_eq!(error.category, ErrorCategory::Validation);
    // 同形但方言正确 → 通过，说明拒的是方言而不是载体结构。
    assert!(
        rebuild(
            &base,
            serde_json::json!({
                "$schema": JSON_SCHEMA_DIALECT,
                "type": "object",
                "properties": {"title": {"type": "string"}},
            })
        )
        .is_ok()
    );
}

#[test]
fn the_five_parse_stages_are_recorded_in_order_each_with_an_outcome() {
    // §7.1 五阶段：正向路径全部完成，留痕恒定五条。
    let definition = task_definition();
    let root = TypeKey::new("taskflow.task").unwrap();
    let binding = ParseBinding::new(&definition).with_root_type(&root);
    let parsed = ModelParser::new().parse_bound(&valid_instance(), &binding);

    assert_eq!(
        parsed
            .stages()
            .iter()
            .map(|r| r.stage.as_str())
            .collect::<Vec<_>>(),
        ParseStage::ALL
            .iter()
            .map(|stage| stage.as_str())
            .collect::<Vec<_>>()
    );
    assert!(
        parsed
            .stages()
            .iter()
            .all(|r| r.outcome == StageOutcome::Completed),
        "{:?}",
        parsed.stages()
    );
    assert!(parsed.is_parsed());
    assert_eq!(
        parsed.schema_reference().unwrap().schema_id(),
        definition.schema_id()
    );
    // 结构化摘要把「已解析」与「已验证」分成两个字段，不合并。
    let summary = parsed.to_value();
    assert_eq!(summary["validated"], serde_json::json!(false));
    assert_eq!(summary["stages"].as_array().unwrap().len(), 5);
}

#[test]
fn parsing_success_is_never_validation_success() {
    // §7.1 末句：`is_validated()` 恒为 false，即使是完全有效的实例。
    let definition = task_definition();
    let root = TypeKey::new("taskflow.task").unwrap();
    let binding = ParseBinding::new(&definition).with_root_type(&root);
    let parsed = ModelParser::new().parse_bound(&valid_instance(), &binding);
    assert!(parsed.is_parsed());
    assert!(
        !parsed.is_validated(),
        "解析产物不得被当作「模型有效」（§7.1）"
    );

    // 类型不符的实例：前五阶段照样走完（收集问题不等于失败），
    // 但问题清单非空 —— 有效性由验证引擎判定，不由解析器判定。
    let bad = serde_json::json!({"title": 1, "state": "NOPE", "extra": true});
    let parsed = ModelParser::new().parse_bound(&bad, &binding);
    assert_eq!(
        parsed.stage(ParseStage::TypeResolution).unwrap().outcome,
        StageOutcome::Completed
    );
    assert!(!parsed.type_issues().is_empty());
    assert!(!parsed.is_validated());
}

#[test]
fn a_broken_document_halts_at_syntax_and_the_rest_are_marked_not_executed() {
    // 停在语法阶段时，后续四个阶段必须显式记为未执行，而不是缺记录。
    let parsed = ModelParser::new().parse_text("{");
    assert!(!parsed.is_parsed());
    assert_eq!(parsed.stages().len(), 5, "留痕必须恒定五条");
    let halted = parsed.halted_at().expect("必须记录停在哪一阶段");
    assert_eq!(halted.stage, ParseStage::JsonSyntax);
    assert_eq!(halted.outcome, StageOutcome::Failed);
    for stage in ParseStage::ALL[1..].iter().copied() {
        assert_eq!(
            parsed.stage(stage).unwrap().outcome,
            StageOutcome::NotExecuted,
            "{} 不得被记为已完成",
            stage.as_str()
        );
    }
    assert!(parsed.instance().is_null());
    assert!(parsed.schema_reference().is_none());
}

#[test]
fn a_non_object_root_fails_the_basic_structure_stage() {
    // 阶段 2 的判定独立于语法：`[1,2]` 是合法 JSON，但不是可绑定的模型内容。
    let parsed = ModelParser::new().parse_text("[1,2]");
    assert_eq!(
        parsed.stage(ParseStage::JsonSyntax).unwrap().outcome,
        StageOutcome::Completed
    );
    assert_eq!(
        parsed.stage(ParseStage::BasicStructure).unwrap().outcome,
        StageOutcome::Failed
    );
    assert!(parsed.schema_reference().is_none());
}

#[test]
fn without_a_binding_the_later_stages_are_not_executed_rather_than_passed() {
    // 只给实例不给 Schema 绑定时，绑定/类型/引用三阶段必须是「未执行」。
    let parsed = ModelParser::new().parse_value(&valid_instance());
    assert_eq!(parsed.stages().len(), 5);
    for stage in [
        ParseStage::SchemaBinding,
        ParseStage::TypeResolution,
        ParseStage::ReferencePreparation,
    ] {
        assert_eq!(
            parsed.stage(stage).unwrap().outcome,
            StageOutcome::NotExecuted,
            "{}",
            stage.as_str()
        );
    }
    assert!(!parsed.is_parsed());
    assert_eq!(parsed.type_issues().len(), 0);
}

#[test]
fn reference_candidates_are_collected_without_being_resolved() {
    // §7.1 阶段 5 只「发现候选」；可达性属于 §8 的 Reference 验证层。
    // 混在一起会让「解析失败」与「解析未执行」无法区分。
    let instance = serde_json::json!({
        "title": "接线门禁",
        "state": "OPEN",
        "project": "model://00000007-0000-4000-8000-000000000000?revision=00000008-0000-4000-8000-000000000000",
        "schema": "schema://00000001-0000-4000-8000-000000000000?version=1.0.0",
    });
    let definition = task_definition();
    let parsed = ModelParser::new().parse_bound(&instance, &ParseBinding::new(&definition));
    let candidates = parsed.reference_candidates();
    assert_eq!(candidates.len(), 2, "{candidates:?}");
    assert!(
        candidates
            .iter()
            .all(|(_, text)| text.starts_with("model://") || text.starts_with("schema://"))
    );
    // 候选带实例路径，供 §8 失败时定位。
    assert!(candidates.iter().all(|(path, _)| path.starts_with("$.")));
    // 即便未绑定根类型（类型解析未执行），引用阶段仍完成——候选是可诊断事实。
    assert_eq!(
        parsed.stage(ParseStage::TypeResolution).unwrap().outcome,
        StageOutcome::NotExecuted
    );
    assert_eq!(
        parsed
            .stage(ParseStage::ReferencePreparation)
            .unwrap()
            .outcome,
        StageOutcome::Completed
    );
}

#[test]
fn the_loaded_contract_round_trips_to_the_same_wire_shape() {
    // 加载 → 再投影必须得到同一份契约与同一摘要，否则「已发布定义」
    // 无法在 F5 落库后被逐字节复现。
    let definition = task_definition();
    let text = contract_text(&definition);
    let loaded = SchemaLoader::new().load_json_text(&text).unwrap();
    let again = SchemaContract::of(&loaded.definition);
    assert_eq!(again.canonical_text().unwrap(), text);
    assert_eq!(again.digest().unwrap(), loaded.source_digest);
    assert_eq!(loaded.definition.json_schema, carrier());
    assert_eq!(
        loaded.definition.json_schema["$schema"].as_str(),
        Some(JSON_SCHEMA_DIALECT)
    );
}
