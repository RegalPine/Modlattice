//! 类型全集语义（B05／ADR-024：R-4 收口）。
//!
//! 计划 §F8 第 4~7 条把话说死了：`ExtendedType` 八类与 MLT-04-03 §5/§6 的组合类型
//! 必须是**可验证语义**，不是枚举名。因此本文件的每一条负例都对应一个「以前会被
//! 放过去」的具体形态——运行时粗筛曾只看开头字符、只看是否含冒号、只看文本非空。
//!
//! 验收口径（计划 §F8 出口）：
//! - 每类类型至少合法／非法／嵌套／边界例；
//! - 引用不存在、循环、Set 重复、Map 值错、Optional 必填混淆、Union 无匹配都要有**定位**；
//! - 旧 `Base`/`Array`/`Named` 线形态与内容摘要金标不变（另见 `canonical_serialization.rs`）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::error::code;
use modlattice_schema::{
    ExtendedType, FieldDefinition, FieldKey, IdentifierRule, NumberBound, PrimitiveType,
    RecordField, SchemaId, TypeDefinition, TypeKey, TypeRef, TypeRegistry, TypeResolver,
    UnknownFieldPolicy, ValidationIssue,
};
use serde_json::{Value, json};

fn sid(index: u32) -> SchemaId {
    SchemaId::parse(&format!("{index:08}-0000-4000-8000-000000000000")).unwrap()
}

fn field(
    owner: &str,
    key: &str,
    type_ref: TypeRef,
    required: bool,
) -> modlattice_schema::FieldDefinition {
    FieldDefinition::new(sid(1), owner, key, key, type_ref, required, "", Vec::new()).unwrap()
}

fn object_type(key: &str, fields: Vec<FieldDefinition>) -> TypeDefinition {
    TypeDefinition::new(
        key,
        PrimitiveType::Object,
        key,
        "",
        fields,
        Vec::new(),
        None,
        None,
        Vec::new(),
    )
    .unwrap()
}

fn enum_type(key: &str, values: &[&str]) -> TypeDefinition {
    TypeDefinition::new(
        key,
        PrimitiveType::Enum,
        key,
        "",
        Vec::new(),
        values.iter().map(|v| (*v).to_string()).collect(),
        None,
        None,
        Vec::new(),
    )
    .unwrap()
}

fn record_field(key: &str, type_ref: TypeRef, required: bool) -> RecordField {
    RecordField {
        key: FieldKey::new(key).unwrap(),
        type_ref,
        required,
    }
}

fn bound(value: f64) -> NumberBound {
    NumberBound::new(value).unwrap()
}

fn issues_of(
    type_ref: &TypeRef,
    value: &Value,
    definitions: Vec<TypeDefinition>,
) -> Vec<ValidationIssue> {
    let registry = TypeRegistry::from_definitions(definitions).unwrap();
    let resolver = TypeResolver::new(&registry, &[]).unwrap();
    resolver.check(type_ref, value, "$")
}

fn paths(issues: &[ValidationIssue]) -> Vec<&str> {
    issues
        .iter()
        .map(|issue| issue.location.instance_path.as_str())
        .collect()
}

fn rules(issues: &[ValidationIssue]) -> Vec<&str> {
    issues
        .iter()
        .map(|issue| {
            issue
                .rule_reference
                .as_ref()
                .map(|rule| rule.rule_id.as_str())
                .unwrap_or("<无规则锚点>")
        })
        .collect()
}

// ───────────────────────────── 兼容性（B05 第 9 条） ─────────────────────────────

#[test]
fn legacy_type_ref_shapes_keep_their_wire_form() {
    // 新增变体只新增外层键；旧三形态的字节必须逐字不变，否则已落盘契约的摘要会漂。
    for legacy in [
        json!({"base": {"base": "string"}}),
        json!({"base": {"base": "datetime"}}),
        json!({"array": {"of": {"base": {"base": "integer"}}}}),
        json!({"named": {"key": "taskflow.state"}}),
        json!({"array": {"of": {"named": {"key": "taskflow.task"}}}}),
    ] {
        let parsed: TypeRef = serde_json::from_value(legacy.clone()).unwrap();
        assert_eq!(serde_json::to_value(&parsed).unwrap(), legacy, "{legacy}");
    }
    // 未知字段与未知外层键仍被关闭（`deny_unknown_fields`）。
    assert!(
        serde_json::from_value::<TypeRef>(json!({"base": {"base": "string", "x": 1}})).is_err()
    );
    assert!(serde_json::from_value::<TypeRef>(json!({"numberx": {}})).is_err());
}

#[test]
fn new_variants_use_camel_case_outer_keys() {
    let parsed: TypeRef = serde_json::from_value(json!({
        "optional": {"of": {"base": {"base": "string"}}, "nullable": true, "absentAllowed": false}
    }))
    .unwrap();
    assert_eq!(
        parsed,
        TypeRef::Optional {
            of: Box::new(TypeRef::base(PrimitiveType::String)),
            nullable: true,
            absent_allowed: false,
        }
    );
}

// ───────────────────────────── Number（第 6 条） ─────────────────────────────

#[test]
fn number_checks_value_domain_and_declared_bounds() {
    let declared = TypeRef::Number {
        min: Some(bound(0.0)),
        max: Some(bound(10.0)),
        integer_only: false,
    };
    for valid in [json!(0), json!(10), json!(3.5), json!(-0.0)] {
        assert!(
            issues_of(&declared, &valid, Vec::new()).is_empty(),
            "{valid} 应在 [0,10] 内通过"
        );
    }
    // 边界外：定位到本层，码走 SCHEMA_VALIDATION_FAILED。
    let issues = issues_of(&declared, &json!(-1), Vec::new());
    assert_eq!(paths(&issues), vec!["$"]);
    assert!(rules(&issues).contains(&"rule.schema.number.bounds"));
    assert!(issues[0].message.contains("下界"));
    assert!(
        issues_of(&declared, &json!(10.5), Vec::new())[0]
            .message
            .contains("上界")
    );
    // 非数值形态：字符串数字不是 JSON number（第 6 条「有效数值」）。
    assert!(
        rules(&issues_of(&declared, &json!("3"), Vec::new()))
            .contains(&"rule.schema.type.mismatch")
    );
    // integerOnly 边界：整数值通过，含小数部分拒。
    let integral = TypeRef::Number {
        min: None,
        max: None,
        integer_only: true,
    };
    assert!(issues_of(&integral, &json!(4), Vec::new()).is_empty());
    assert!(
        issues_of(&integral, &json!(4.5), Vec::new())[0]
            .message
            .contains("仅整数")
    );
    // 嵌套：list<number> 的越界元素必须落到下标。
    let nested = TypeRef::List {
        of: Box::new(declared.clone()),
        min_items: None,
        max_items: None,
    };
    let issues = issues_of(&nested, &json!([5, 11]), Vec::new());
    assert!(
        paths(&issues).contains(&"$.list[1]") || paths(&issues).contains(&"$[1]"),
        "{:?}",
        paths(&issues)
    );
}

// ───────────────────────────── Duration（第 6 条） ─────────────────────────────

#[test]
fn duration_requires_the_full_iso8601_spelling() {
    let duration = TypeRef::Duration;
    for valid in [
        "P1Y2M3DT4H5M6S",
        "P3D",
        "P2W",
        "PT90S",
        "PT1.5S",
        "P1Y",
        "PT1H30M",
    ] {
        assert!(
            issues_of(&duration, &json!(valid), Vec::new()).is_empty(),
            "`{valid}` 是合法 ISO-8601 时段"
        );
    }
    // 粗筛口径「以 P 开头」放行的文本，这里必须逐个拒。
    for invalid in [
        "P", "PT", "P1D2H", "PX", "1D", "P1M2Y", "P1.5D", "P1W2D", "-P1D", "",
    ] {
        let issues = issues_of(&duration, &json!(invalid), Vec::new());
        assert!(
            rules(&issues).contains(&"rule.schema.text.format"),
            "`{invalid}` 不该被当成时段：{:?}",
            issues
        );
    }
    // 非文本形态。
    assert!(
        rules(&issues_of(&duration, &json!(3600), Vec::new()))
            .contains(&"rule.schema.type.mismatch")
    );
}

// ───────────────────────────── Identifier（第 6 条） ─────────────────────────────

#[test]
fn identifier_follows_the_declared_rule_not_mere_non_empty_text() {
    let uuid = TypeRef::Identifier {
        rule: IdentifierRule::Uuid,
    };
    assert!(
        issues_of(
            &uuid,
            &json!("550e8400-e29b-41d4-a716-446655440000"),
            Vec::new()
        )
        .is_empty()
    );
    // 非空文本冒充标识符：正是粗筛放行的那一类。
    for bad in [
        "REQ-001",
        "550e8400e29b41d4a716446655440000",
        "550e8400-e29b-41d4-a716-44665544000",
        "",
    ] {
        assert!(
            !issues_of(&uuid, &json!(bad), Vec::new()).is_empty(),
            "`{bad}` 不是规范 UUID 文本"
        );
    }

    let ulid = TypeRef::Identifier {
        rule: IdentifierRule::Ulid,
    };
    assert!(issues_of(&ulid, &json!("01ARZ3NDEKTSV4RRFFQ69G5FAV"), Vec::new()).is_empty());
    for bad in [
        "01ARZ3NDEKTSV4RRFFQ69G5FA",
        "81ARZ3NDEKTSV4RRFFQ69G5FAV",
        "01ARZ3NDEKTSV4RRFFQ69G5FAI",
        "01ARZ3NDEKTSV4RRFFQ69G5FAU", // U 不在 Crockford 字母表内
    ] {
        assert!(
            !issues_of(&ulid, &json!(bad), Vec::new()).is_empty(),
            "`{bad}` 不是合法 ULID 文本"
        );
    }

    let business = TypeRef::Identifier {
        rule: IdentifierRule::BusinessCode {
            prefix: Some("TASK".to_string()),
            min_len: Some(5),
            max_len: Some(12),
        },
    };
    assert!(issues_of(&business, &json!("TASK-1"), Vec::new()).is_empty());
    assert!(issues_of(&business, &json!("TASK-"), Vec::new()).is_empty()); // 长度下界含
    assert!(
        issues_of(&business, &json!("TASK-123456789012"), Vec::new())[0]
            .message
            .contains("上界")
    );
    assert!(
        issues_of(&business, &json!("REQ-001"), Vec::new())[0]
            .message
            .contains("前缀")
    );
    assert!(!issues_of(&business, &json!("TASK 1"), Vec::new()).is_empty());
    assert!(!issues_of(&business, &json!(""), Vec::new()).is_empty());
}

// ───────────────────────────── Uri（第 6 条） ─────────────────────────────

#[test]
fn uri_uses_rfc3986_reference_not_a_colon_prefix_probe() {
    let uri = TypeRef::Uri {
        schemes: Vec::new(),
    };
    for valid in [
        "https://example.com/a?b=1#c",
        "relative/path/only",
        "urn:isbn:0451450523",
        "#fragment-only",
        "mailto:a@b.example",
    ] {
        assert!(
            issues_of(&uri, &json!(valid), Vec::new()).is_empty(),
            "`{valid}` 是合法 URI-reference"
        );
    }
    // 含冒号但不是 URI：粗筛（`contains(':')`）会放行。
    for invalid in ["http://exa mple/x", "http://[::1", "%%%:x", "a b:c"] {
        assert!(
            rules(&issues_of(&uri, &json!(invalid), Vec::new()))
                .contains(&"rule.schema.text.format"),
            "`{invalid}` 不满足 RFC 3986"
        );
    }
    assert!(!issues_of(&uri, &json!(42), Vec::new()).is_empty());

    // 声明允许集后：越界 scheme 与相对引用都必须报。
    let https_only = TypeRef::Uri {
        schemes: vec!["https".to_string()],
    };
    assert!(issues_of(&https_only, &json!("https://a.example"), Vec::new()).is_empty());
    assert!(
        issues_of(&https_only, &json!("http://a.example"), Vec::new())[0]
            .message
            .contains("允许集")
    );
    assert!(
        issues_of(&https_only, &json!("relative"), Vec::new())[0]
            .message
            .contains("相对引用")
    );
}

// ───────────────────────────── List / Set（第 5 条） ─────────────────────────────

#[test]
fn list_is_ordered_repeatable_and_bounded() {
    let list = TypeRef::List {
        of: Box::new(TypeRef::base(PrimitiveType::String)),
        min_items: Some(1),
        max_items: Some(3),
    };
    // 可重复：List 的去重口径属于 Set，不属于这里。
    assert!(issues_of(&list, &json!(["a", "a", "a"]), Vec::new()).is_empty());
    let issues = issues_of(&list, &json!([]), Vec::new());
    assert!(rules(&issues).contains(&"rule.schema.collection.cardinality"));
    // 上界越界同样报基数问题而不是默默截断。
    let issues = issues_of(&list, &json!(["a", "b", "c", "d"]), Vec::new());
    assert!(
        issues.iter().any(|issue| issue.message.contains("过多")),
        "{:?}",
        issues
    );
    // 元素类型错误落到下标。
    let issues = issues_of(&list, &json!(["a", 1]), Vec::new());
    assert!(paths(&issues).contains(&"$[1]"), "{:?}", paths(&issues));
}

#[test]
fn set_dedupes_on_canonical_element_value() {
    let set = TypeRef::Set {
        of: Box::new(TypeRef::Number {
            min: None,
            max: None,
            integer_only: false,
        }),
        min_items: None,
        max_items: None,
    };
    assert!(issues_of(&set, &json!([1, 2, 3]), Vec::new()).is_empty());
    // 判等口径 = ADR-017 canonical v1 字节串（与内容摘要同一等价关系）。
    let issues = issues_of(&set, &json!([1, 1]), Vec::new());
    assert!(rules(&issues).contains(&"rule.schema.collection.cardinality"));
    assert!(paths(&issues).contains(&"$[1]"), "{:?}", paths(&issues));
    // 显式记录边界：canonical v1 把 `1` 与 `1.0` 当两个不同值（number_text 分别输出
    // "1" 与 "1.0"），因此 set<number> 不去重它们。判等必须与摘要同源，
    // 不能为了「看起来更像数学集合」另立一套等价关系（ADR-024 §Decision 4）。
    assert!(issues_of(&set, &json!([1, 1.0]), Vec::new()).is_empty());
    // 对象元素：键顺序不影响判等。
    let tag_set = TypeRef::Set {
        of: Box::new(TypeRef::Record {
            fields: vec![
                record_field("k", TypeRef::base(PrimitiveType::String), true),
                record_field("v", TypeRef::base(PrimitiveType::Integer), true),
            ],
            unknown_fields: UnknownFieldPolicy::Reject,
        }),
        min_items: None,
        max_items: None,
    };
    let issues = issues_of(
        &tag_set,
        &json!([{"k": "a", "v": 1}, {"v": 1, "k": "a"}]),
        Vec::new(),
    );
    assert!(
        rules(&issues).contains(&"rule.schema.collection.cardinality"),
        "{:?}",
        issues
    );
}

// ───────────────────────────── Map（第 5 条） ─────────────────────────────

#[test]
fn map_rejects_non_string_representable_keys_at_declaration_time() {
    // B05 第 5 条：JSON object 承载的 Map，键不可表示为字符串就在**定义阶段**拒。
    let error = TypeDefinition::new(
        "taskflow.counter",
        PrimitiveType::Object,
        "计数",
        "",
        vec![field(
            "taskflow.counter",
            "counts",
            TypeRef::Map {
                key: Box::new(TypeRef::base(PrimitiveType::Integer)),
                value: Box::new(TypeRef::base(PrimitiveType::Integer)),
            },
            true,
        )],
        Vec::new(),
        None,
        None,
        Vec::new(),
    )
    .unwrap_err();
    assert!(
        error.message.contains("不可表示为字符串"),
        "{:?}",
        error.message
    );
    // 字符串可表示的键类型（Identifier）允许声明。
    assert!(
        TypeDefinition::new(
            "taskflow.counter",
            PrimitiveType::Object,
            "计数",
            "",
            vec![field(
                "taskflow.counter",
                "counts",
                TypeRef::Map {
                    key: Box::new(TypeRef::Identifier {
                        rule: IdentifierRule::Uuid
                    }),
                    value: Box::new(TypeRef::base(PrimitiveType::Integer)),
                },
                true,
            )],
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .is_ok()
    );
}

#[test]
fn map_validates_both_key_and_value_types() {
    let map = TypeRef::Map {
        key: Box::new(TypeRef::base(PrimitiveType::String)),
        value: Box::new(TypeRef::base(PrimitiveType::Integer)),
    };
    assert!(issues_of(&map, &json!({"a": 1, "b": 2}), Vec::new()).is_empty());
    // 值类型错：定位到键。
    let issues = issues_of(&map, &json!({"a": "一"}), Vec::new());
    assert!(paths(&issues).contains(&"$.a"), "{:?}", paths(&issues));
    // 承载形态错：非 object。
    assert!(
        rules(&issues_of(&map, &json!([1, 2]), Vec::new())).contains(&"rule.schema.type.mismatch")
    );
    // 键类型也要真跑：UUID 键位上放业务编码。
    let uuid_keyed = TypeRef::Map {
        key: Box::new(TypeRef::Identifier {
            rule: IdentifierRule::Uuid,
        }),
        value: Box::new(TypeRef::base(PrimitiveType::String)),
    };
    let issues = issues_of(
        &uuid_keyed,
        &json!({"550e8400-e29b-41d4-a716-446655440000": "ok", "TASK-1": "坏键"}),
        Vec::new(),
    );
    assert_eq!(issues.len(), 1, "{:?}", issues);
    assert_eq!(issues[0].location.instance_path, "$[#TASK-1]");
}

// ───────────────────────────── Record（第 4 条） ─────────────────────────────

#[test]
fn record_checks_declared_fields_and_unknown_field_policy() {
    let declared = vec![
        record_field("code", TypeRef::base(PrimitiveType::String), true),
        record_field("count", TypeRef::base(PrimitiveType::Integer), false),
    ];
    let record = TypeRef::Record {
        fields: declared.clone(),
        unknown_fields: UnknownFieldPolicy::Reject,
    };
    assert!(issues_of(&record, &json!({"code": "A"}), Vec::new()).is_empty());
    let issues = issues_of(&record, &json!({"code": "A", "extra": 1}), Vec::new());
    assert!(rules(&issues).contains(&"rule.schema.record.unknown_field"));
    assert_eq!(paths(&issues), vec!["$.extra"]);
    let issues = issues_of(&record, &json!({"count": 1}), Vec::new());
    assert!(rules(&issues).contains(&"rule.schema.field.required"));
    // 嵌套定位：list<record>。
    let nested = TypeRef::List {
        of: Box::new(record.clone()),
        min_items: None,
        max_items: None,
    };
    let issues = issues_of(
        &nested,
        &json!([{"code": "A"}, {"code": "B", "count": "零"}]),
        Vec::new(),
    );
    assert!(
        paths(&issues).contains(&"$[1].count"),
        "{:?}",
        paths(&issues)
    );

    // 未知字段策略为 allow 时不再报未声明属性。
    let lenient = TypeRef::Record {
        fields: declared,
        unknown_fields: UnknownFieldPolicy::Allow,
    };
    assert!(issues_of(&lenient, &json!({"code": "A", "extra": 1}), Vec::new()).is_empty());

    // 定义阶段：属性键重复、Union 单分支都要被拒。
    let duplicate = TypeRef::Record {
        fields: vec![
            record_field("code", TypeRef::base(PrimitiveType::String), true),
            record_field("code", TypeRef::base(PrimitiveType::Integer), true),
        ],
        unknown_fields: UnknownFieldPolicy::Reject,
    };
    assert!(duplicate.check_declaration().is_err());
    let single = TypeRef::Union {
        branches: vec![TypeRef::base(PrimitiveType::String)],
        discriminator: None,
    };
    let error = single.check_declaration().unwrap_err();
    assert!(error.message.contains("至少两个分支"), "{:?}", error);
}

// ───────────────────────────── Union（第 4 条） ─────────────────────────────

#[test]
fn union_reports_matched_branch_or_every_branch_failure() {
    let union = TypeRef::Union {
        branches: vec![
            TypeRef::base(PrimitiveType::String),
            TypeRef::base(PrimitiveType::Integer),
        ],
        discriminator: None,
    };
    assert!(issues_of(&union, &json!("文本"), Vec::new()).is_empty());
    assert!(issues_of(&union, &json!(7), Vec::new()).is_empty());
    // 无匹配：报「不匹配任何分支」并附各分支原因（MLT-04-03 §6.3）。
    let issues = issues_of(&union, &json!(true), Vec::new());
    let branch_rules: Vec<&str> = rules(&issues)
        .into_iter()
        .filter(|rule| *rule == "rule.schema.union.branch")
        .collect();
    assert!(
        branch_rules.len() >= 3,
        "需要一条总结 + 每分支原因：{:?}",
        issues
    );
    assert!(issues[0].message.contains("不匹配任何分支"));
    assert!(issues.iter().any(|issue| issue.message.contains("分支 #0")));
    assert!(
        issues
            .iter()
            .all(|issue| !issue.location.instance_path.is_empty())
    );

    // 两个分支结构相同时无法确定命中分支——必须要求判别器而不是任选其一。
    let ambiguous = TypeRef::Union {
        branches: vec![
            TypeRef::base(PrimitiveType::String),
            TypeRef::base(PrimitiveType::String),
        ],
        discriminator: None,
    };
    let issues = issues_of(&ambiguous, &json!("x"), Vec::new());
    assert!(
        issues[0].message.contains("无法确定实际采用的成员类型"),
        "{:?}",
        issues
    );
}

#[test]
fn union_discriminator_selects_the_branch_and_locates_inside_it() {
    let definitions = vec![
        object_type(
            "shape.card",
            vec![record_field_def(
                "shape.card",
                "code",
                PrimitiveType::String,
            )],
        ),
        object_type(
            "shape.note",
            vec![record_field_def(
                "shape.note",
                "text",
                PrimitiveType::String,
            )],
        ),
    ];
    let union = TypeRef::Union {
        branches: vec![
            TypeRef::named(TypeKey::new("shape.card").unwrap()),
            TypeRef::named(TypeKey::new("shape.note").unwrap()),
        ],
        discriminator: Some("kind".to_string()),
    };
    // 命中 card：note 的必填字段不得来干扰。
    assert!(
        issues_of(
            &union,
            &json!({"kind": "card", "code": "C-1"}),
            definitions.clone()
        )
        .is_empty()
    );
    let issues = issues_of(
        &union,
        &json!({"kind": "card", "text": "串了"}),
        definitions.clone(),
    );
    assert!(
        paths(&issues).contains(&"$[union:type:shape.card].code"),
        "{:?}",
        paths(&issues)
    );
    assert!(issues.iter().any(|issue| issue.message.contains("code")));
    // 判别器值没有对应分支。
    let issues = issues_of(
        &union,
        &json!({"kind": "square", "code": "C-1"}),
        definitions,
    );
    assert_eq!(issues.len(), 1, "{:?}", issues);
    assert!(issues[0].message.contains("没有对应分支"));
}

fn record_field_def(owner: &str, key: &str, kind: PrimitiveType) -> FieldDefinition {
    field(owner, key, TypeRef::base(kind), true)
}

// ───────────────────────────── Optional（第 4 条） ─────────────────────────────

#[test]
fn optional_keeps_null_and_absence_as_two_axes() {
    let registry = TypeRegistry::from_definitions(vec![object_type(
        "taskflow.slot",
        vec![
            field(
                "taskflow.slot",
                "note",
                TypeRef::Optional {
                    of: Box::new(TypeRef::base(PrimitiveType::String)),
                    nullable: false,
                    absent_allowed: true,
                },
                false,
            ),
            field(
                "taskflow.slot",
                "owner",
                TypeRef::Optional {
                    of: Box::new(TypeRef::base(PrimitiveType::String)),
                    nullable: true,
                    absent_allowed: false,
                },
                false,
            ),
            field(
                "taskflow.slot",
                "title",
                TypeRef::Optional {
                    of: Box::new(TypeRef::base(PrimitiveType::String)),
                    nullable: false,
                    absent_allowed: true,
                },
                true,
            ),
        ],
    )])
    .unwrap();
    let resolver = TypeResolver::new(&registry, &[]).unwrap();
    let slot = TypeKey::new("taskflow.slot").unwrap();
    let key = TypeRef::named(slot.clone());

    // 不提供 note（absentAllowed=true）合法；显式 null 不合法（nullable=false）。
    assert!(
        resolver
            .check(&key, &json!({"owner": null, "title": "t"}), "$")
            .is_empty()
    );
    let issues = resolver.check(
        &key,
        &json!({"owner": "a", "title": "t", "note": null}),
        "$",
    );
    assert!(
        rules(&issues).contains(&"rule.schema.optional.axis"),
        "{:?}",
        issues
    );
    assert!(paths(&issues).contains(&"$.note"));

    // 必填混淆：owner 声明了 absentAllowed=false，字段级 required=false 不豁免缺省。
    let issues = resolver.check(&key, &json!({"title": "t"}), "$");
    assert_eq!(paths(&issues), vec!["$.owner"], "{:?}", issues);
    assert!(issues[0].message.contains("不允许缺省"));

    // required=true 与 absentAllowed=true 同时出现时，必填仍然生效（不自动放宽）。
    let issues = resolver.check(&key, &json!({"owner": "a"}), "$");
    assert!(
        rules(&issues).contains(&"rule.schema.field.required"),
        "{:?}",
        issues
    );

    // 内层类型仍被校验：Optional<String> 放数字。
    let issues = resolver.check(&key, &json!({"title": "t", "owner": "a", "note": 5}), "$");
    assert!(
        rules(&issues).contains(&"rule.schema.type.mismatch"),
        "{:?}",
        issues
    );
}

// ───────────────────────────── 领域类型、引用与循环（第 6/7 条） ─────────────────────────────

#[test]
fn domain_type_reference_problems_are_located_at_the_path() {
    let registry =
        TypeRegistry::from_definitions(vec![enum_type("taskflow.state", &["OPEN"])]).unwrap();
    let resolver = TypeResolver::new(&registry, &[]).unwrap();

    // 引用不存在 → RESOURCE_NOT_FOUND + 定位。
    let missing = TypeRef::named(TypeKey::new("taskflow.nope").unwrap());
    let issues = resolver.check(&missing, &json!("OPEN"), "$.payload");
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].code, code::RESOURCE_NOT_FOUND);
    assert_eq!(issues[0].location.instance_path, "$.payload");

    // 已注册领域类型执行其自身约束（枚举候选值 + 字段必填）。
    let state = TypeRef::named(TypeKey::new("taskflow.state").unwrap());
    assert!(resolver.check(&state, &json!("OPEN"), "$").is_empty());
    let issues = resolver.check(&state, &json!("CLOSED"), "$");
    assert!(
        rules(&issues).contains(&"rule.schema.enum.value"),
        "{:?}",
        issues
    );

    // 组合形态里的引用同样要在注册表闭合阶段被抓到（不留到运行期）。
    let broken = TypeRegistry::from_definitions(vec![object_type(
        "taskflow.broken",
        vec![field(
            "taskflow.broken",
            "child",
            TypeRef::Record {
                fields: vec![record_field(
                    "ref",
                    TypeRef::named(TypeKey::new("taskflow.nope").unwrap()),
                    true,
                )],
                unknown_fields: UnknownFieldPolicy::Reject,
            },
            true,
        )],
    )])
    .unwrap();
    let error = broken.assert_references_closed().unwrap_err();
    assert!(error.message.contains("taskflow.nope"), "{:?}", error);
}

#[test]
fn recursive_and_cyclic_declarations_stop_at_the_depth_limit() {
    // 自引用树（合法形态）+ 互引用 A↔B（合法形态）：判定不得挂死，必须带上限问题。
    let definitions = vec![
        TypeDefinition::new(
            "taskflow.node",
            PrimitiveType::Object,
            "节点",
            "",
            vec![field(
                "taskflow.node",
                "children",
                TypeRef::List {
                    of: Box::new(TypeRef::named(TypeKey::new("taskflow.node").unwrap())),
                    min_items: None,
                    max_items: None,
                },
                false,
            )],
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .unwrap(),
        object_type(
            "taskflow.left",
            vec![field(
                "taskflow.left",
                "right",
                TypeRef::named(TypeKey::new("taskflow.right").unwrap()),
                false,
            )],
        ),
        object_type(
            "taskflow.right",
            vec![field(
                "taskflow.right",
                "left",
                TypeRef::named(TypeKey::new("taskflow.left").unwrap()),
                false,
            )],
        ),
    ];
    let registry = TypeRegistry::from_definitions(definitions).unwrap();
    registry.assert_references_closed().unwrap();
    let resolver = TypeResolver::new(&registry, &[]).unwrap();
    assert_eq!(resolver.max_depth(), 64);
    assert_eq!(resolver.max_issues(), 1000);

    // 造一份 80 层嵌套的实例。
    let mut value = json!({});
    for _ in 0..80 {
        value = json!({"children": [value]});
    }
    let node = TypeRef::named(TypeKey::new("taskflow.node").unwrap());
    let issues = resolver.check(&node, &value, "$");
    assert!(
        rules(&issues).contains(&"rule.schema.type.depth"),
        "深度上限必须产出可见问题：{:?}",
        &issues[..issues.len().min(3)]
    );

    // 收紧上限后同样只报上限而不是无限递归。
    let tight = TypeResolver::new(&registry, &[])
        .unwrap()
        .with_limits(2, 100);
    let issues = tight.check(
        &node,
        &json!({"children": [{"children": [{"children": [{}]}]}]}),
        "$",
    );
    assert_eq!(issues.len(), 1, "{:?}", issues);
    assert!(
        issues[0].location.instance_path.contains("children"),
        "{:?}",
        issues[0].location.instance_path
    );
}

#[test]
fn issue_budget_truncates_rather_than_streaming() {
    let registry = TypeRegistry::from_definitions(Vec::new()).unwrap();
    let resolver = TypeResolver::new(&registry, &[])
        .unwrap()
        .with_limits(64, 3);
    let list = TypeRef::List {
        of: Box::new(TypeRef::base(PrimitiveType::String)),
        min_items: None,
        max_items: None,
    };
    let garbage: Vec<Value> = (0..500).map(|index| json!(index)).collect();
    let issues = resolver.check(&list, &json!(garbage), "$");
    assert_eq!(issues.len(), 3, "{:?}", paths(&issues));
}

// ───────────────────────────── ExtendedType 八类（第 3 条迁回入口） ─────────────────────────────

#[test]
fn every_extended_type_carries_a_real_rule() {
    let registry = TypeRegistry::from_definitions(Vec::new()).unwrap();
    let resolver = TypeResolver::new(&registry, &[]).unwrap();
    // 八类都必须对明显非法的值产出问题——枚举名不是判定。
    for extended in ExtendedType::ALL {
        let issues = resolver.check_extended(extended, &json!(true), "$.field");
        assert!(
            !issues.is_empty(),
            "{extended} 对布尔值必须产出问题（粗筛残留）"
        );
        assert_eq!(issues[0].location.instance_path, "$.field");
        assert!(
            issues.iter().all(|issue| issue.rule_reference.is_some()),
            "{extended} 的问题必须带规则锚点"
        );
    }
}

#[test]
fn extended_type_checks_reject_the_old_coarse_probe_passes() {
    let registry = TypeRegistry::from_definitions(Vec::new()).unwrap();
    let resolver = TypeResolver::new(&registry, &[]).unwrap();
    // Duration：以前只看 `starts_with('P')`。
    assert!(
        !resolver
            .check_extended(ExtendedType::Duration, &json!("PX"), "$.d")
            .is_empty()
    );
    assert!(
        resolver
            .check_extended(ExtendedType::Duration, &json!("P1D"), "$.d")
            .is_empty()
    );
    // Uri：以前只看 `contains(':')`。
    assert!(
        !resolver
            .check_extended(ExtendedType::Uri, &json!("http://a b"), "$.u")
            .is_empty()
    );
    assert!(
        resolver
            .check_extended(ExtendedType::Uri, &json!("https://a.example"), "$.u")
            .is_empty()
    );
    // Identifier：以前只看文本非空。
    assert!(
        !resolver
            .check_extended(ExtendedType::Identifier, &json!("REQ-001"), "$.i")
            .is_empty()
    );
    assert!(
        resolver
            .check_extended(
                ExtendedType::Identifier,
                &json!("550e8400-e29b-41d4-a716-446655440000"),
                "$.i"
            )
            .is_empty()
    );
    // Number：数值文本不等于 JSON number。
    assert!(
        !resolver
            .check_extended(ExtendedType::Number, &json!("12"), "$.n")
            .is_empty()
    );
    assert!(
        resolver
            .check_extended(ExtendedType::Number, &json!(12), "$.n")
            .is_empty()
    );
    // List/Set 要数组，Map 要 object。
    for extended in [ExtendedType::List, ExtendedType::Set] {
        assert!(
            resolver
                .check_extended(extended, &json!([]), "$.c")
                .is_empty()
        );
        assert!(
            !resolver
                .check_extended(extended, &json!({}), "$.c")
                .is_empty()
        );
    }
    assert!(
        resolver
            .check_extended(ExtendedType::Map, &json!({}), "$.m")
            .is_empty()
    );
    assert!(
        !resolver
            .check_extended(ExtendedType::Map, &json!([]), "$.m")
            .is_empty()
    );
    // DomainType 不给目标键时不得默许通过。
    let issues = resolver.check_extended(ExtendedType::DomainType, &json!("anything"), "$.d");
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].code, code::RESOURCE_NOT_FOUND);
}

// ───────────────────────────── 组合嵌套的定位（验收：嵌套／边界） ─────────────────────────────

#[test]
fn deeply_nested_combinations_keep_path_locality() {
    let definitions = vec![enum_type("taskflow.state", &["OPEN", "DONE"])];
    let registry = TypeRegistry::from_definitions(definitions).unwrap();
    let resolver = TypeResolver::new(&registry, &[]).unwrap();
    let type_ref = TypeRef::List {
        of: Box::new(TypeRef::Map {
            key: Box::new(TypeRef::base(PrimitiveType::String)),
            value: Box::new(TypeRef::Set {
                of: Box::new(TypeRef::Optional {
                    of: Box::new(TypeRef::named(TypeKey::new("taskflow.state").unwrap())),
                    nullable: true,
                    absent_allowed: true,
                }),
                min_items: None,
                max_items: None,
            }),
        }),
        min_items: None,
        max_items: None,
    };
    assert!(
        resolver
            .check(&type_ref, &json!([{"a": ["OPEN", null]}, {"b": []}]), "$")
            .is_empty()
    );
    let issues = resolver.check(&type_ref, &json!([{"a": ["OPEN", "OPEN"]}]), "$");
    assert!(
        paths(&issues).contains(&"$[0].a[1]"),
        "{:?}",
        paths(&issues)
    );
    let issues = resolver.check(&type_ref, &json!([{"a": ["OPEN", "MID"]}]), "$");
    assert!(
        paths(&issues).contains(&"$[0].a[1]"),
        "{:?}",
        paths(&issues)
    );
    assert!(
        rules(&issues).contains(&"rule.schema.enum.value"),
        "{:?}",
        issues
    );
}

#[test]
fn declaration_invariants_are_enforced_when_a_type_is_built() {
    // 基数上下界颠倒：定义阶段就拒，不留到实例判定。
    let error = TypeDefinition::new(
        "taskflow.bad",
        PrimitiveType::Object,
        "反例",
        "",
        vec![field(
            "taskflow.bad",
            "items",
            TypeRef::List {
                of: Box::new(TypeRef::base(PrimitiveType::String)),
                min_items: Some(5),
                max_items: Some(2),
            },
            true,
        )],
        Vec::new(),
        None,
        None,
        Vec::new(),
    )
    .unwrap_err();
    assert!(error.message.contains("minItems"), "{:?}", error);
    // Uri 允许集里的非法 scheme。
    assert!(
        TypeRef::Uri {
            schemes: vec!["1http".to_string()],
        }
        .check_declaration()
        .is_err()
    );
    // 合法声明不受影响。
    assert!(
        TypeRef::Uri {
            schemes: vec!["https".to_string(), "urn".to_string()],
        }
        .check_declaration()
        .is_ok()
    );
    // Number 边界颠倒同样属「声明本身不成立」：留到实例层只会反复报「不满足下限/上限」，
    // 永远给不出「这个类型不可能有合法值」的结论（ADR-024 §Decision 2 的定义期约束）。
    let inverted = TypeRef::Number {
        min: Some(bound(10.0)),
        max: Some(bound(1.0)),
        integer_only: false,
    };
    let error = inverted.check_declaration().unwrap_err();
    assert!(error.message.contains("min 大于 max"), "{error:?}");
    // 相等的边界（单值类型）与开区间方向都是合法声明。
    assert!(
        TypeRef::Number {
            min: Some(bound(1.0)),
            max: Some(bound(1.0)),
            integer_only: true,
        }
        .check_declaration()
        .is_ok()
    );
    assert!(
        TypeRef::Number {
            min: None,
            max: Some(bound(1.0)),
            integer_only: false,
        }
        .check_declaration()
        .is_ok()
    );
}
