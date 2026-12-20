//! 结构校验引擎可替换性（MLT-ADR-003 + MLT-IMPL-05 §12）。
//!
//! ADR-003 的裁决是「以 `SchemaValidator` trait 抽象结构校验，不冻结引擎」。
//! 光有 trait 定义不算证据——本文件现场写**第二个实现**注入引擎，并证明：
//! 1. 结论与产出引擎标识都随注入实现变化（说明引擎没有把 `jsonschema` 钉进领域模型）；
//! 2. 领域层词汇里没有 `jsonschema::ValidationError` 的踪影（泄漏检查）；
//! 3. 换引擎不影响其它三层的判定，分层是引擎无关的；
//! 4. B05／ADR-024 §Decision 3：`ExtendedType` 全集的判定归属领域引擎（`TypeResolver`），
//!    既不在载体里也不在运行时粗筛里，因此**不随结构引擎替换而漂**。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::sync::Arc;

use common::{model_id, revision_id, stamp, task_definition, valid_instance};
use modlattice_kernel::error::code;
use modlattice_schema::{
    FieldDefinition, JSON_SCHEMA_DIALECT, JsonSchemaValidator, PrimitiveType, SchemaDefinition,
    SchemaFailure, SchemaResult, SchemaValidator, StructuralFailure, TypeDefinition, TypeKey,
    TypeRef, ValidationEngine, ValidationLayer, ValidationRequest, ValidationResult,
    ValidationStatus,
};

/// 第二个引擎实现：只认「title 必须是非空字符串」这一条，用于证明可替换。
///
/// 它刻意**不是** JSON Schema 的等价实现——如果引擎里藏着对 `jsonschema` 的
/// 硬编码依赖，注入这样一个实现就会编译不过或行为不变。
struct TitleOnlyValidator;

impl SchemaValidator for TitleOnlyValidator {
    fn collect(
        &self,
        carrier: &serde_json::Value,
        instance: &serde_json::Value,
    ) -> Vec<StructuralFailure> {
        // 仍然按载体判定「有没有声明 title」，证明载体是端口的一部分。
        if carrier
            .get("properties")
            .and_then(|p| p.get("title"))
            .is_none()
        {
            return Vec::new();
        }
        let ok = instance
            .get("title")
            .and_then(|value| value.as_str())
            .is_some_and(|text| !text.is_empty());
        if ok {
            Vec::new()
        } else {
            vec![StructuralFailure {
                instance_path: "/title".to_string(),
                schema_path: Some("/properties/title".to_string()),
                message: "标题缺失或为空（第二引擎口径）".to_string(),
                kind: Some("required".to_string()),
            }]
        }
    }

    fn engine(&self) -> &'static str {
        "stand-in-second-engine"
    }
}

/// 一个「编译期就坏掉」的引擎，用于验证 prepare 的显式失败通道。
struct BrokenValidator;

impl SchemaValidator for BrokenValidator {
    fn collect(
        &self,
        _carrier: &serde_json::Value,
        _instance: &serde_json::Value,
    ) -> Vec<StructuralFailure> {
        Vec::new()
    }

    fn engine(&self) -> &'static str {
        "broken-engine"
    }

    fn prepare(&self, _carrier: &serde_json::Value) -> SchemaResult<()> {
        Err(SchemaFailure::EngineFailure.error("BrokenValidator", "载体不可编译"))
    }
}

fn request_of<'a>(
    definition: &'a modlattice_schema::SchemaDefinition,
    instance: &'a serde_json::Value,
) -> ValidationRequest<'a> {
    ValidationRequest::new(model_id(1), revision_id(1), definition, instance, stamp(0))
        .with_root_type(TypeKey::new("taskflow.task").unwrap())
}

#[test]
fn a_second_implementation_can_be_injected_without_touching_the_crate() {
    let definition = task_definition();
    let engine = ValidationEngine::new(Arc::new(TitleOnlyValidator));
    assert_eq!(engine.engine_id(), "stand-in-second-engine");
    assert_ne!(engine.engine_id(), JsonSchemaValidator::new().engine());

    // 第二引擎的口径生效：title 为空即结构失败。
    let mut blank = valid_instance();
    blank["title"] = serde_json::json!("");
    let result = engine.validate(&request_of(&definition, &blank)).unwrap();
    let structural = result.layer(ValidationLayer::Structural).unwrap();
    assert_eq!(structural.status, ValidationStatus::Failed);
    let issue = structural
        .issues
        .iter()
        .find(|i| i.severity == modlattice_schema::Severity::Error)
        .expect("第二引擎必须产出问题");
    // 引擎标识进消息，F6 的 Evidence 才能归因到具体引擎。
    assert!(
        issue.message.starts_with("[stand-in-second-engine]"),
        "{}",
        issue.message
    );
    // 引擎侧的 `/title` 被归一成契约词表里的 `$.title`（定位口径与实现无关）。
    assert_eq!(issue.location.instance_path, "$.title");
    assert_eq!(issue.code, code::SCHEMA_VALIDATION_FAILED);
}

#[test]
fn the_same_instance_can_pass_one_engine_and_fail_another() {
    // 这是「领域模型没被钉进某个引擎」最直接的证据：结论随注入实现变化。
    let definition = task_definition();
    let instance = serde_json::json!({
        "title": "",
        "state": "OPEN",
        "estimate": 3,
        "blocked": false,
        "dueDate": "2026-03-31",
        "labels": [],
    });
    let strict = ValidationEngine::new(Arc::new(JsonSchemaValidator::new()));
    let lenient = ValidationEngine::new(Arc::new(TitleOnlyValidator));
    // 内置引擎按载体判定：空标题在 `type: string` 下是**结构合法**的。
    let built_in = strict
        .validate(&request_of(&definition, &instance))
        .unwrap();
    let stand_in = lenient
        .validate(&request_of(&definition, &instance))
        .unwrap();
    assert_eq!(
        built_in.layer(ValidationLayer::Structural).unwrap().status,
        ValidationStatus::Passed
    );
    assert_eq!(
        stand_in.layer(ValidationLayer::Structural).unwrap().status,
        ValidationStatus::Failed
    );
    // 但两者的 Syntax 层结论一致——那一层由引擎无关的形态检查负责。
    assert_eq!(
        built_in.layer(ValidationLayer::Syntax).unwrap().status,
        stand_in.layer(ValidationLayer::Syntax).unwrap().status
    );
}

#[test]
fn other_layers_keep_running_when_the_structural_engine_is_swapped() {
    // 分层是引擎无关的：换结构引擎不影响 Reference 层的判定。
    let definition = task_definition();
    let instance = serde_json::json!({
        "title": "接线门禁",
        "state": "OPEN",
        "project": "model://00000000-0000-4000-8000-0000000000ff?revision=00000000-0000-4000-8000-0000000000ee",
    });
    let engine = ValidationEngine::new(Arc::new(TitleOnlyValidator)).with_reference_resolver(
        Arc::new(modlattice_schema::DirectoryReferenceResolver::new()),
    );
    let result = engine
        .validate(&request_of(&definition, &instance))
        .unwrap();
    assert_eq!(
        result.layer(ValidationLayer::Reference).unwrap().status,
        ValidationStatus::Failed,
        "换引擎不得让引用层失明"
    );
    assert_eq!(
        result.layer(ValidationLayer::Structural).unwrap().status,
        ValidationStatus::Passed
    );
}

#[test]
fn an_unusable_carrier_degrades_to_not_executed_through_the_prepare_channel() {
    // 引擎说「载体不可用」时，结构层记 NOT_EXECUTED，而不是把实例判死。
    let definition = task_definition();
    let engine = ValidationEngine::new(Arc::new(BrokenValidator));
    let result = engine
        .validate(&request_of(&definition, &valid_instance()))
        .unwrap();
    let structural = result.layer(ValidationLayer::Structural).unwrap();
    assert_eq!(structural.status, ValidationStatus::NotExecuted);
    assert_eq!(structural.executed_checks, 0);
    assert_ne!(result.status, ValidationStatus::Passed);
    assert!(!result.is_passed());
}

#[test]
fn the_engine_type_never_leaks_into_the_domain_vocabulary() {
    // 泄漏检查：src 里除 `validator.rs` 外不得出现第三方引擎类型名。
    // 否则「可替换」只是文档说法。
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut offenders = Vec::new();
    let mut scanned = 0usize;
    for entry in walk(&root) {
        // `validation/validator.rs` 是唯一允许直接持有引擎类型的地方（端口适配器）。
        if entry.ends_with("validation/validator.rs") || entry.ends_with("validation/mod.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&entry).unwrap();
        scanned += 1;
        for needle in ["jsonschema::", "JSONSchema", "ValidatorError", "compiled_"] {
            if text.contains(needle) {
                offenders.push(format!(
                    "{} 含 {needle}",
                    entry.replace(&*root.to_string_lossy(), "")
                ));
            }
        }
    }
    assert!(scanned > 20, "扫描文件数异常：{scanned}");
    assert!(offenders.is_empty(), "{offenders:?}");
}

/// B05 语料：带 `Duration` 与 `Set` 字段的定义——两者都是结构载体看不出问题的形态。
fn extended_definition() -> SchemaDefinition {
    let id = common::schema_id(1);
    let declared = |key: &str, type_ref: TypeRef, required: bool| {
        FieldDefinition::new(
            id,
            "taskflow.task",
            key,
            key,
            type_ref,
            required,
            "",
            Vec::new(),
        )
        .unwrap()
    };
    let task = TypeDefinition::new(
        "taskflow.task",
        PrimitiveType::Object,
        "任务",
        "",
        vec![
            declared("title", TypeRef::base(PrimitiveType::String), true),
            declared("sla", TypeRef::Duration, false),
            declared(
                "tags",
                TypeRef::Set {
                    of: Box::new(TypeRef::base(PrimitiveType::String)),
                    min_items: None,
                    max_items: None,
                },
                false,
            ),
        ],
        Vec::new(),
        None,
        None,
        Vec::new(),
    )
    .unwrap();
    let mut definition = SchemaDefinition::draft("taskflow.task", "扩展类型语料", "1.0.0").unwrap();
    definition.type_definitions = vec![task];
    // 载体只声明「string / array of string」：Duration 的完整 ISO-8601 语法与 Set 的
    // 按值去重都不是 JSON Schema 该判的事。若判定其实长在载体或引擎上，下面两条
    // 用例就会退化成「换引擎后没结论」，而这正是 ADR-024 §Decision 3 要禁的粗筛回潮。
    definition.json_schema = serde_json::json!({
        "$schema": JSON_SCHEMA_DIALECT,
        "type": "object",
        "properties": {
            "title": {"type": "string"},
            "sla": {"type": "string"},
            "tags": {"type": "array", "items": {"type": "string"}},
        },
        "required": ["title"],
    });
    definition
}

/// 领域引擎给出的判定（规则锚点 ＠ 实例路径），载体侧的问题不带规则锚点因此被排除。
fn domain_verdicts(result: &ValidationResult) -> Vec<String> {
    let structural = result
        .layer(ValidationLayer::Structural)
        .expect("结构层必然有结论");
    let mut verdicts: Vec<String> = structural
        .issues
        .iter()
        .filter_map(|issue| {
            issue
                .rule_reference
                .as_ref()
                .map(|rule| format!("{}@{}", rule.rule_id.as_str(), issue.location.instance_path))
        })
        .collect();
    verdicts.sort();
    verdicts
}

#[test]
fn extended_type_verdicts_survive_swapping_the_structural_engine() {
    let definition = extended_definition();
    // `PT7D` 是 Duration 最典型的错拼（天不能跟在 `T` 后面，应为 `P7D`），但载体只说
    // 「这是个字符串」；`tags` 的重复元素也一样。两者都只能由领域引擎判出来。
    let instance = serde_json::json!({
        "title": "换引擎不影响判定",
        "sla": "PT7D",
        "tags": ["cli", "cli"],
    });
    let stand_in = ValidationEngine::new(Arc::new(TitleOnlyValidator))
        .validate(&request_of(&definition, &instance))
        .unwrap();
    // 第二引擎对 Set 与 Duration 完全失明，结构层仍须失败（判定来自领域引擎）。
    assert_eq!(
        stand_in.layer(ValidationLayer::Structural).unwrap().status,
        ValidationStatus::Failed
    );
    let verdicts = domain_verdicts(&stand_in);
    assert_eq!(
        verdicts,
        vec![
            "rule.schema.collection.cardinality@$.tags[1]",
            "rule.schema.text.format@$.sla",
        ],
        "判定必须逐条定位到出问题的字段路径（ADR-024 §Decision 4）"
    );
    // 换回内置引擎：领域判定逐条相同——差异只允许出现在载体那一侧。
    let built_in = ValidationEngine::new(Arc::new(JsonSchemaValidator::new()))
        .validate(&request_of(&definition, &instance))
        .unwrap();
    assert_eq!(
        domain_verdicts(&built_in),
        verdicts,
        "同一实例的类型判定必须与注入的结构引擎无关"
    );
}

#[test]
fn a_legal_extended_instance_gets_no_domain_verdict_under_either_engine() {
    // 正例控制：上一条的失败若来自夹具本身写坏（而非去重判定），它会「因为别的
    // 原因」通过。这里要求合法形态在两个引擎下都拿不到领域判定。
    let definition = extended_definition();
    let instance = serde_json::json!({
        "title": "合法形态",
        // 周形与分数秒都是完整语法的一部分（ADR-024 §Decision 4）。
        "sla": "P1W",
        "tags": ["cli", "gate"],
    });
    for engine in [
        ValidationEngine::new(Arc::new(TitleOnlyValidator)),
        ValidationEngine::new(Arc::new(JsonSchemaValidator::new())),
    ] {
        let result = engine
            .validate(&request_of(&definition, &instance))
            .unwrap();
        assert!(
            domain_verdicts(&result).is_empty(),
            "{:?}",
            domain_verdicts(&result)
        );
    }
}

/// 递归收集 `.rs` 文件路径。
fn walk(root: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).expect("目录可读");
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path.to_string_lossy().to_string());
            }
        }
    }
    out
}
