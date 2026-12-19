//! 结构校验引擎可替换性（MLT-ADR-003 + MLT-IMPL-05 §12）。
//!
//! ADR-003 的裁决是「以 `SchemaValidator` trait 抽象结构校验，不冻结引擎」。
//! 光有 trait 定义不算证据——本文件现场写**第二个实现**注入引擎，并证明：
//! 1. 结论与产出引擎标识都随注入实现变化（说明引擎没有把 `jsonschema` 钉进领域模型）；
//! 2. 领域层词汇里没有 `jsonschema::ValidationError` 的踪影（泄漏检查）；
//! 3. 换引擎不影响其它三层的判定，分层是引擎无关的。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::sync::Arc;

use common::{model_id, revision_id, stamp, task_definition, valid_instance};
use modlattice_kernel::error::code;
use modlattice_schema::{
    JsonSchemaValidator, SchemaFailure, SchemaResult, SchemaValidator, StructuralFailure, TypeKey,
    ValidationEngine, ValidationLayer, ValidationRequest, ValidationStatus,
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
