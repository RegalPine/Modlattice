//! 类型系统 P0 口径（MLT-IMPL-05 §5.1 十类 + §5.2 字段 + §7.2 六类识别）。
//!
//! 计划 §F4 第 3 条把话说死了：**只有** §5.1 的十类是 P0。ARCH-004 §5.2/§5.4/§5.6
//! 与 MLT-04-03 的其余类型口径必须在代码里可被证明「未实现」，而不是靠文档声明
//! ——因此本文件既要证明十类都能用，也要证明表外类型名一律被拒。
//! 未裁决缺口登记在 MLT-ADR-018 §Decision 3 与 RISK-LEDGER R-4。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{schema_id, task_definition, type_of};
use modlattice_kernel::error::{ErrorCategory, code};
// 注意：本文件的夹具一律不用 `ext.` 前缀。`ext.` 是保留命名空间——首段为
// `ext` 的具名类型必须同时在 `extensionDefinitions` 里同名登记（见
// `type_extensibility.rs`），拿它当普通领域类型会让用例跑错分支。
use modlattice_schema::{
    FieldDefinition, PrimitiveType, TypeDefinition, TypeKey, TypeRef, TypeRegistry, TypeResolver,
};

/// 十类稳定标识串（顺序即词表顺序）。
const TEN: [&str; 10] = [
    "string",
    "integer",
    "decimal",
    "boolean",
    "date",
    "datetime",
    "object",
    "array",
    "enum",
    "reference",
];

#[test]
fn the_vocabulary_is_exactly_the_ten_p0_types() {
    assert_eq!(
        PrimitiveType::ALL
            .iter()
            .map(|kind| kind.as_str())
            .collect::<Vec<_>>(),
        TEN
    );
    // 词表闭合：文本 ↔ 枚举 双向一致，不存在「能解析但不在词表里」的类型。
    for text in TEN {
        let parsed = PrimitiveType::parse(text).unwrap();
        assert_eq!(parsed.as_str(), text);
    }
}

#[test]
fn the_uncovered_type_vocabularies_are_rejected_not_approximated() {
    // 这些名字分别来自 ARCH-004 §5.2（Number/Duration/Identifier/URI）、
    // §5.4（List/Set/Map）、§5.6（Domain Type）、MLT-04-03（Record/Union/Optional）。
    // 阶段 1 一律不实现，因此**必须**报错——静默退化成 `string`/`object` 才是事故。
    for outside in [
        "number",
        "duration",
        "identifier",
        "uri",
        "list",
        "set",
        "map",
        "domain",
        "record",
        "union",
        "optional",
        // 大小写与近似写法也不给通过。
        "String",
        "int",
        "str",
    ] {
        let error = PrimitiveType::parse(outside).expect_err("`{outside}` 不得被接受");
        assert_eq!(error.category, ErrorCategory::Compatibility, "{outside}");
        assert_eq!(error.code, code::INCOMPATIBLE_ASSET, "{outside}");
        // 缺口在错误消息里被点名到 ADR，而不是留成「未知类型」。
        assert!(
            error.message.contains("ADR-018"),
            "{outside} 的失败原因必须指向未裁决口径：{}",
            error.message
        );
    }
}

#[test]
fn every_primitive_type_declares_its_own_shape_rule() {
    // `requires_declaration` 的四类是 §7.2「集合元素类型错误」等判定的前提。
    for kind in PrimitiveType::ALL {
        let needs = kind.requires_declaration();
        let documented = matches!(
            kind,
            PrimitiveType::Array
                | PrimitiveType::Enum
                | PrimitiveType::Object
                | PrimitiveType::Reference
        );
        assert_eq!(needs, documented, "{kind} 的声明要求与规范不一致");
    }
}

#[test]
fn shape_matching_respects_the_ten_types_without_judging_content() {
    // Date/DateTime/Enum/Reference 形态都是字符串，内容合法性另由格式校验与
    // 引用解析负责——本层越权判定会让「格式不对」被误报成「类型不对」。
    let text = serde_json::json!("2026-03-31");
    assert!(PrimitiveType::Date.matches_shape(&text));
    assert!(PrimitiveType::DateTime.matches_shape(&text));
    assert!(PrimitiveType::String.matches_shape(&text));
    assert!(!PrimitiveType::Date.matches_shape(&serde_json::json!(20260331)));

    assert!(PrimitiveType::Integer.matches_shape(&serde_json::json!(3)));
    assert!(!PrimitiveType::Integer.matches_shape(&serde_json::json!(3.5)));
    assert!(PrimitiveType::Decimal.matches_shape(&serde_json::json!(3.5)));
    // Integer 与 Decimal 的区分是十类内部的真实差异，不得合并。
    assert_ne!(PrimitiveType::Integer, PrimitiveType::Decimal);

    assert!(PrimitiveType::Boolean.matches_shape(&serde_json::json!(true)));
    assert!(PrimitiveType::Array.matches_shape(&serde_json::json!([])));
    assert!(PrimitiveType::Object.matches_shape(&serde_json::json!({})));
    // null 不属于任何一类（缺值由「必填」判定处理，不由类型系统兜底）。
    for kind in PrimitiveType::ALL {
        assert!(
            !kind.matches_shape(&serde_json::Value::Null),
            "{kind} 不得接受 null"
        );
    }
}

#[test]
fn a_named_type_must_carry_the_declaration_its_base_requires() {
    // Array 忘 element_type、Enum 忘候选值，都在构造期被拒（§7.2 的前提）。
    let error = TypeDefinition::new(
        "probe.forgotten",
        PrimitiveType::Array,
        "忘元素类型",
        "",
        Vec::new(),
        Vec::new(),
        None,
        None,
        Vec::new(),
    )
    .expect_err("Array 缺元素类型必须被拒");
    assert_eq!(error.code, code::INVALID_ARGUMENT);

    let error = TypeDefinition::new(
        "probe.empty.enum",
        PrimitiveType::Enum,
        "空枚举",
        "",
        Vec::new(),
        Vec::new(),
        None,
        None,
        Vec::new(),
    )
    .expect_err("Enum 缺候选值必须被拒");
    assert_eq!(error.code, code::INVALID_ARGUMENT);

    // 补齐声明即可构造。
    assert!(
        TypeDefinition::new(
            "probe.forgotten",
            PrimitiveType::Array,
            "忘元素类型",
            "",
            Vec::new(),
            Vec::new(),
            Some(TypeRef::base(PrimitiveType::String)),
            None,
            Vec::new(),
        )
        .is_ok()
    );
}

#[test]
fn a_registry_key_never_collides_with_a_primitive_type_name() {
    // 否则 `TypeRef::Named("string")` 会有两种解释。
    let mut registry = TypeRegistry::new();
    let error = registry
        .register(TypeDefinition::scalar("string", PrimitiveType::String, "撞名").unwrap())
        .expect_err("与基础类型撞名必须被拒");
    assert_eq!(error.category, ErrorCategory::Validation);
    assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);

    // 同键重复登记同样被拒（静默覆盖会漂移已发布 Schema 的语义）。
    let definition =
        TypeDefinition::scalar("probe.batch", PrimitiveType::String, "批次号").unwrap();
    registry.register(definition.clone()).unwrap();
    let error = registry.register(definition).expect_err("重复登记必须被拒");
    assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
}

#[test]
fn unresolved_named_references_are_closed_out_at_the_registry() {
    let definition = TypeDefinition::new(
        "probe.dangling",
        PrimitiveType::Object,
        "悬空引用",
        "",
        Vec::new(),
        Vec::new(),
        None,
        Some(TypeKey::new("probe.missing").unwrap()),
        Vec::new(),
    )
    .unwrap();
    let registry = TypeRegistry::from_definitions([definition]).unwrap();
    let error = registry
        .assert_references_closed()
        .expect_err("引用目标缺失必须被发现");
    assert_eq!(error.category, ErrorCategory::NotFound);
    assert_eq!(error.code, code::RESOURCE_NOT_FOUND);

    // 目标补齐后闭合。
    let mut registry = TypeRegistry::new();
    registry
        .register(TypeDefinition::scalar("probe.missing", PrimitiveType::String, "目标").unwrap())
        .unwrap();
    registry
        .register(
            TypeDefinition::new(
                "probe.dangling",
                PrimitiveType::Object,
                "悬空引用",
                "",
                Vec::new(),
                Vec::new(),
                None,
                Some(TypeKey::new("probe.missing").unwrap()),
                Vec::new(),
            )
            .unwrap(),
        )
        .unwrap();
    registry.assert_references_closed().unwrap();
}

/// 单类型具名定义：Array / Enum 需要附带声明，其余走标量入口。
fn definition_for(kind: PrimitiveType) -> TypeDefinition {
    match kind {
        PrimitiveType::Enum => TypeDefinition::new(
            "probe.subject",
            kind,
            "枚举",
            "",
            Vec::new(),
            vec!["OPEN".into(), "DONE".into()],
            None,
            None,
            Vec::new(),
        )
        .unwrap(),
        PrimitiveType::Array => TypeDefinition::new(
            "probe.subject",
            kind,
            "数组",
            "",
            Vec::new(),
            Vec::new(),
            Some(TypeRef::base(PrimitiveType::String)),
            None,
            Vec::new(),
        )
        .unwrap(),
        other => TypeDefinition::scalar("probe.subject", other, "主体").unwrap(),
    }
}

/// 具名类型走 `Named`，其余走 `Base`：两条分支都要跑到，
/// 否则「具名类型能否解析」这件事就没被证明过。
fn reference_for(kind: PrimitiveType) -> TypeRef {
    match kind {
        PrimitiveType::Enum | PrimitiveType::Array | PrimitiveType::Object => {
            TypeRef::named(TypeKey::new("probe.subject").unwrap())
        }
        other => TypeRef::base(other),
    }
}

#[test]
fn all_ten_types_resolve_a_matching_instance_without_issues() {
    let cases: Vec<(PrimitiveType, serde_json::Value)> = vec![
        (PrimitiveType::String, serde_json::json!("文本")),
        (PrimitiveType::Integer, serde_json::json!(7)),
        (PrimitiveType::Decimal, serde_json::json!(7.5)),
        (PrimitiveType::Boolean, serde_json::json!(false)),
        (PrimitiveType::Date, serde_json::json!("2026-03-31")),
        (
            PrimitiveType::DateTime,
            serde_json::json!("2026-03-31T08:00:00Z"),
        ),
        (PrimitiveType::Object, serde_json::json!({"a": 1})),
        (PrimitiveType::Array, serde_json::json!(["x", "y"])),
        (PrimitiveType::Enum, serde_json::json!("OPEN")),
        (
            PrimitiveType::Reference,
            serde_json::json!(
                "model://00000007-0000-4000-8000-000000000000?revision=00000008-0000-4000-8000-000000000000"
            ),
        ),
    ];
    assert_eq!(cases.len(), PrimitiveType::ALL.len());
    for (kind, value) in cases {
        let registry = TypeRegistry::from_definitions([definition_for(kind)]).unwrap();
        let resolver = TypeResolver::new(&registry, &[]).unwrap();
        let issues = resolver.check(&reference_for(kind), &value, "$");
        assert!(
            issues.is_empty(),
            "{kind} 的正例被拒：{:?}",
            describe(&issues)
        );
    }
}

fn describe(issues: &[modlattice_schema::ValidationIssue]) -> Vec<String> {
    issues.iter().map(|i| i.describe()).collect()
}

#[test]
fn the_six_recognitions_of_section_7_2_each_produce_a_located_issue() {
    let registry =
        TypeRegistry::from_definitions(task_definition().type_definitions.clone()).unwrap();
    let resolver = TypeResolver::new(&registry, &[]).unwrap();
    let state = TypeKey::new("taskflow.state").unwrap();

    // 1 类型不匹配。
    let issues = resolver.check(
        &TypeRef::base(PrimitiveType::Integer),
        &serde_json::json!("文"),
        "$.estimate",
    );
    assert_mismatch(&issues, "$.estimate");
    // 2 枚举取值越界。
    let issues = resolver.check(
        &TypeRef::named(state.clone()),
        &serde_json::json!("NOPE"),
        "$.state",
    );
    assert!(
        issues
            .iter()
            .any(|i| i.code == code::SCHEMA_VALIDATION_FAILED
                && i.location.instance_path == "$.state"),
        "{:?}",
        describe(&issues)
    );
    // 3 集合元素类型错误：下标必须出现在路径里（§7.2 末句）。
    let labels = TypeKey::new("taskflow.labels").unwrap();
    let issues = resolver.check(
        &TypeRef::named(labels),
        &serde_json::json!(["ok", 7]),
        "$.labels",
    );
    assert!(
        issues
            .iter()
            .any(|i| i.location.instance_path == "$.labels[1]"),
        "元素下标缺失：{:?}",
        describe(&issues)
    );
    // 4 必填属性缺失 + 5 日期/文本格式错误：走对象级入口。
    let issues = resolver.check_object(
        &TypeKey::new("taskflow.task").unwrap(),
        &serde_json::json!({"title": "无状态", "dueDate": "31/03/2026"}),
        "$",
    );
    assert!(
        issues.iter().any(|i| i.location.instance_path == "$.state"),
        "必填缺失未定位到 $.state：{:?}",
        describe(&issues)
    );
    assert!(
        issues
            .iter()
            .any(|i| i.location.instance_path == "$.dueDate"),
        "格式错误未定位到 $.dueDate：{:?}",
        describe(&issues)
    );
    // 6 未知具名类型：解析必须失败而不是静默放过。
    let issues = resolver.check(
        &TypeRef::named(TypeKey::new("probe.never.registered").unwrap()),
        &serde_json::json!(1),
        "$.ghost",
    );
    assert!(
        issues.iter().any(|i| i.code == code::RESOURCE_NOT_FOUND),
        "{:?}",
        describe(&issues)
    );
}

fn assert_mismatch(issues: &[modlattice_schema::ValidationIssue], path: &str) {
    assert_eq!(issues.len(), 1, "{:?}", describe(issues));
    let issue = &issues[0];
    assert_eq!(issue.code, code::SCHEMA_VALIDATION_FAILED);
    assert_eq!(issue.location.instance_path, path);
    assert_eq!(issue.severity, modlattice_schema::Severity::Error);
    // §9.3：引擎内置检查也必须带规则锚点。
    let rule = issue.rule_reference.clone().expect("问题必须带规则锚点");
    assert_eq!(rule.rule_id, "rule.schema.type.mismatch");
    assert_eq!(rule.version, 1);
}

#[test]
fn field_identity_survives_a_rename_inside_the_same_schema() {
    // §5.2：字段身份按 (schemaId, typeKey, fieldKey) 派生，改名不改身份。
    let id = schema_id(1);
    let before = FieldDefinition::new(
        id,
        "taskflow.task",
        "title",
        "标题",
        TypeRef::base(PrimitiveType::String),
        true,
        "",
        Vec::new(),
    )
    .unwrap();
    let after = FieldDefinition::new(
        id,
        "taskflow.task",
        "title",
        "任务标题（改名）",
        TypeRef::base(PrimitiveType::String),
        true,
        "",
        Vec::new(),
    )
    .unwrap();
    assert_eq!(before.identity(), after.identity());
    assert_eq!(before.key(), "title");

    // 语料里的字段声明与载体属性一一对应，两侧口径不得各说各话。
    let definition = task_definition();
    let task = type_of(&definition, "taskflow.task");
    let properties = definition.json_schema["properties"].as_object().unwrap();
    for field in task.fields() {
        assert!(
            properties.contains_key(field.key()),
            "字段 `{}` 未在载体中声明",
            field.key()
        );
    }
}
