//! 类型声明 → JSON Schema 投影保真（B05／ADR-024 §Decision 5）。
//!
//! MLT-IMPL-05 §2.4 说「JSON Schema ≠ Modlattice Schema」，但项目里此前**没有**投影代码，
//! 于是「结构层能表达类型全集」只是文档主张。本文件把它变成可测事实，并同时锁死
//! 计划 §F8 第 8 条的三条话：
//!
//! 1. 输出保留 `$defs`、组合分支与格式策略（不是把类型压成 `type: string` 了事）；
//! 2. **禁止网络／任意文件外部 `$ref`**——外部载体在定义阶段即拒；
//! 3. 同一输入产出同一字节（Evidence 里的结构约束必须可复现，否则摘要无从比对）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_schema::{
    ExtendedType, FieldDefinition, FieldKey, IdentifierRule, JSON_SCHEMA_DIALECT, NumberBound,
    PROJECTION_ENGINE, PROJECTION_VERSION, PrimitiveType, RecordField, SchemaDefinition, SchemaId,
    SchemaIdentity, SchemaMetadata, TypeDefinition, TypeKey, TypeRef, TypeRegistry,
    UnknownFieldPolicy, assert_internal_refs_only, extended_hint,
};
use serde_json::{Value, json};

fn sid(index: u32) -> SchemaId {
    SchemaId::parse(&format!("{index:08}-0000-4000-8000-000000000000")).unwrap()
}

fn field(key: &str, type_ref: TypeRef, required: bool) -> FieldDefinition {
    FieldDefinition::new(
        sid(1),
        "taskflow.task",
        key,
        key,
        type_ref,
        required,
        "",
        Vec::new(),
    )
    .unwrap()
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

fn registry_of(definitions: Vec<TypeDefinition>) -> TypeRegistry {
    TypeRegistry::from_definitions(definitions).unwrap()
}

/// 用注册表投影一个根类型（测试里最常见的入口）。
fn project(root: &TypeDefinition, registry: &TypeRegistry) -> Value {
    modlattice_schema::JsonSchemaProjector::new(registry)
        .project(root)
        .unwrap()
}

fn bound(value: f64) -> NumberBound {
    NumberBound::new(value).unwrap()
}

/// 具名类型引用（`TypeRef::named` 收 `TypeKey`，测试里写字符串更省事）。
fn named(key: &str) -> TypeRef {
    TypeRef::named(TypeKey::new(key).unwrap())
}

// ─────────────────────── $defs 与内部引用（第 8 条前半） ───────────────────────

#[test]
fn named_types_become_defs_and_nested_names_become_internal_refs() {
    let state = TypeDefinition::scalar("taskflow.state", PrimitiveType::String, "状态").unwrap();
    let priority =
        TypeDefinition::scalar("taskflow.priority", PrimitiveType::Integer, "优先级").unwrap();
    let task = object_type(
        "taskflow.task",
        vec![
            field("state", named("taskflow.state"), true),
            // 嵌套在 list / map / union 里的具名类型同样走 `$defs`，不得悬空。
            field(
                "watchers",
                TypeRef::List {
                    of: Box::new(named("taskflow.priority")),
                    min_items: None,
                    max_items: None,
                },
                false,
            ),
            field(
                "labels",
                TypeRef::Map {
                    key: Box::new(TypeRef::base(PrimitiveType::String)),
                    value: Box::new(named("taskflow.state")),
                },
                false,
            ),
            field(
                "owner",
                TypeRef::Union {
                    branches: vec![
                        TypeRef::base(PrimitiveType::String),
                        named("taskflow.state"),
                    ],
                    discriminator: None,
                },
                false,
            ),
        ],
    );
    let registry = registry_of(vec![state, priority, task.clone()]);
    let document = project(&task, &registry);

    assert_eq!(document["$schema"], json!(JSON_SCHEMA_DIALECT));
    let defs = document["$defs"].as_object().unwrap();
    assert_eq!(defs.keys().collect::<Vec<_>>().len(), 3);
    assert!(defs.contains_key("taskflow.state"));
    assert_eq!(
        document["properties"]["state"]["$ref"],
        json!("#/$defs/taskflow.state")
    );
    assert_eq!(
        document["properties"]["watchers"]["items"]["$ref"],
        json!("#/$defs/taskflow.priority")
    );
    assert_eq!(
        document["properties"]["labels"]["additionalProperties"]["$ref"],
        json!("#/$defs/taskflow.state")
    );
    assert_eq!(
        document["properties"]["owner"]["anyOf"][1]["$ref"],
        json!("#/$defs/taskflow.state")
    );
    // 自产物同样过闸门：这条断言是回归锁，防止以后有人往投影里塞外部引用。
    assert_internal_refs_only(&document).unwrap();
}

#[test]
fn projection_is_byte_reproducible() {
    let state = TypeDefinition::scalar("taskflow.state", PrimitiveType::String, "状态").unwrap();
    let task = object_type(
        "taskflow.task",
        vec![
            field("title", TypeRef::base(PrimitiveType::String), true),
            field("state", named("taskflow.state"), true),
        ],
    );
    let registry = registry_of(vec![state, task.clone()]);
    let first = serde_json::to_string(&project(&task, &registry)).unwrap();
    let second = serde_json::to_string(&project(&task, &registry)).unwrap();
    assert_eq!(first, second, "同一输入的投影字节必须一致");
    // `required` 排序稳定，不受字段声明顺序影响。
    let reordered = object_type(
        "taskflow.task",
        vec![
            field("state", named("taskflow.state"), true),
            field("title", TypeRef::base(PrimitiveType::String), true),
        ],
    );
    let registry2 = registry_of(vec![
        TypeDefinition::scalar("taskflow.state", PrimitiveType::String, "状态").unwrap(),
        reordered.clone(),
    ]);
    let document = project(&reordered, &registry2);
    assert_eq!(document["required"], json!(["state", "title"]));
}

#[test]
fn dangling_named_type_is_refused_instead_of_projected_as_a_dangling_ref() {
    // 注册表里没有 `taskflow.ghost`：产 `#/$defs/taskflow.ghost` 就是一份悬空契约。
    let task = object_type(
        "taskflow.task",
        vec![field("ghost", named("taskflow.ghost"), true)],
    );
    let registry = registry_of(Vec::new());
    let error = modlattice_schema::JsonSchemaProjector::new(&registry)
        .project(&task)
        .expect_err("悬空具名引用不得静默投影");
    assert_eq!(error.code, "INVALID_ARGUMENT");
    assert!(error.message.contains("悬空"), "{error:?}");
}

// ─────────────── 标量与格式策略（第 6 条的类型全集映射） ───────────────

#[test]
fn scalar_extended_types_keep_their_format_strategy() {
    let registry = registry_of(Vec::new());
    let projector = modlattice_schema::JsonSchemaProjector::new(&registry);

    let number = TypeRef::Number {
        min: Some(bound(0.0)),
        max: Some(bound(10.5)),
        integer_only: false,
    };
    let value = projector.project_type(&number).unwrap();
    assert_eq!(
        value,
        json!({ "type": "number", "minimum": 0.0, "maximum": 10.5 })
    );
    let integral = TypeRef::Number {
        min: None,
        max: Some(bound(3.0)),
        integer_only: true,
    };
    // 边界值取自 `NumberBound::get()`（f64），因此整数上界也按 `3.0` 写出：
    // JSON Schema 里两者语义等价，但字节形式必须固定，否则摘要会漂。
    assert_eq!(
        projector.project_type(&integral).unwrap(),
        json!({ "type": "integer", "maximum": 3.0 })
    );

    assert_eq!(
        projector.project_type(&TypeRef::Duration).unwrap(),
        json!({ "type": "string", "format": "duration" })
    );
    assert_eq!(
        projector
            .project_type(&TypeRef::Identifier {
                rule: IdentifierRule::Uuid
            })
            .unwrap(),
        json!({ "type": "string", "format": "uuid" })
    );
    let ulid = projector
        .project_type(&TypeRef::Identifier {
            rule: IdentifierRule::Ulid,
        })
        .unwrap();
    // ULID 没有 JSON Schema 官方 `format`，只能给 Crockford 正则，且首字符受限。
    assert_eq!(
        ulid["pattern"],
        json!("^[0-7][0-9A-HJKMNP-TV-Z]{25}$"),
        "{ulid}"
    );
    let business = projector
        .project_type(&TypeRef::Identifier {
            rule: IdentifierRule::BusinessCode {
                prefix: Some("TASK-1.0".to_string()),
                min_len: Some(5),
                max_len: Some(12),
            },
        })
        .unwrap();
    // 前缀里的正则元字符必须转义，否则 `.` 会放宽匹配集。
    assert_eq!(
        business["pattern"],
        json!("^TASK\\-1\\.0[A-Za-z0-9._-]{5,12}$"),
        "{business}"
    );
    let uri = TypeRef::Uri {
        schemes: vec!["https".to_string(), "urn".to_string()],
    };
    assert_eq!(
        projector.project_type(&uri).unwrap(),
        json!({
            "type": "string",
            "format": "uri-reference",
            "pattern": "^(https|urn):"
        })
    );
    assert_eq!(
        projector
            .project_type(&TypeRef::Uri {
                schemes: Vec::new()
            })
            .unwrap(),
        json!({ "type": "string", "format": "uri-reference" })
    );
}

#[test]
fn base_types_keep_the_documented_ten_class_mapping() {
    let registry = registry_of(Vec::new());
    let projector = modlattice_schema::JsonSchemaProjector::new(&registry);
    for (base, expected) in [
        (PrimitiveType::String, json!({ "type": "string" })),
        (PrimitiveType::Integer, json!({ "type": "integer" })),
        (PrimitiveType::Decimal, json!({ "type": "number" })),
        (PrimitiveType::Boolean, json!({ "type": "boolean" })),
        (
            PrimitiveType::Date,
            json!({ "type": "string", "format": "date" }),
        ),
        (
            PrimitiveType::DateTime,
            json!({ "type": "string", "format": "date-time" }),
        ),
        (PrimitiveType::Object, json!({ "type": "object" })),
        (PrimitiveType::Array, json!({ "type": "array" })),
        // 裸 enum/reference 没有候选值/目标：结构层只表达文本，不虚报约束。
        (PrimitiveType::Enum, json!({ "type": "string" })),
        (PrimitiveType::Reference, json!({ "type": "string" })),
    ] {
        assert_eq!(
            projector.project_type(&TypeRef::base(base)).unwrap(),
            expected,
            "{base:?}"
        );
    }
}

#[test]
fn collections_keep_cardinality_and_the_honest_uniqueness_note() {
    let registry = registry_of(Vec::new());
    let projector = modlattice_schema::JsonSchemaProjector::new(&registry);
    let list = TypeRef::List {
        of: Box::new(TypeRef::base(PrimitiveType::String)),
        min_items: Some(1),
        max_items: Some(5),
    };
    assert_eq!(
        projector.project_type(&list).unwrap(),
        json!({
            "type": "array",
            "items": { "type": "string" },
            "minItems": 1,
            "maxItems": 5
        }),
        "list 有序可重复：不得出现 uniqueItems"
    );
    let set = TypeRef::Set {
        of: Box::new(TypeRef::base(PrimitiveType::String)),
        min_items: None,
        max_items: Some(3),
    };
    let value = projector.project_type(&set).unwrap();
    assert_eq!(value["uniqueItems"], json!(true));
    assert_eq!(value["maxItems"], json!(3));
    // 判等口径的权威在领域层（ADR-017 canonical 值），结构层只是近似——注记必须留下。
    assert_eq!(value["x-modlattice-unique-on"], json!("canonical-value"));
}

#[test]
fn record_and_union_and_optional_project_their_combinators() {
    let registry = registry_of(Vec::new());
    let projector = modlattice_schema::JsonSchemaProjector::new(&registry);
    let record = TypeRef::Record {
        fields: vec![
            RecordField {
                key: FieldKey::new("id").unwrap(),
                type_ref: TypeRef::Identifier {
                    rule: IdentifierRule::Uuid,
                },
                required: true,
            },
            RecordField {
                key: FieldKey::new("note").unwrap(),
                // 字段本身非必填，但类型声明「不允许缺省」→ 仍进 required（两轴口径）。
                type_ref: TypeRef::Optional {
                    of: Box::new(TypeRef::base(PrimitiveType::String)),
                    nullable: true,
                    absent_allowed: false,
                },
                required: false,
            },
            RecordField {
                key: FieldKey::new("tag").unwrap(),
                type_ref: TypeRef::Optional {
                    of: Box::new(TypeRef::base(PrimitiveType::String)),
                    nullable: false,
                    absent_allowed: true,
                },
                required: false,
            },
        ],
        unknown_fields: UnknownFieldPolicy::Reject,
    };
    let value = projector.project_type(&record).unwrap();
    assert_eq!(
        value["required"],
        json!(["id", "note"]),
        "必填字段与 absentAllowed=false 的字段都要进 required"
    );
    assert_eq!(value["additionalProperties"], json!(false));
    assert_eq!(
        value["properties"]["note"],
        json!({ "anyOf": [{ "type": "string" }, { "type": "null" }] }),
        "nullable=true 必须显式给出 null 分支"
    );
    assert_eq!(
        value["properties"]["tag"],
        json!({ "type": "string" }),
        "nullable=false 不得虚报 null 分支"
    );

    let allow = TypeRef::Record {
        fields: Vec::new(),
        unknown_fields: UnknownFieldPolicy::Allow,
    };
    assert_eq!(
        projector.project_type(&allow).unwrap()["additionalProperties"],
        json!(true)
    );

    let union = TypeRef::Union {
        branches: vec![
            TypeRef::base(PrimitiveType::String),
            TypeRef::base(PrimitiveType::Integer),
        ],
        discriminator: Some("kind".to_string()),
    };
    let value = projector.project_type(&union).unwrap();
    assert_eq!(value["anyOf"].as_array().unwrap().len(), 2);
    assert_eq!(value["x-modlattice-discriminator"], json!("kind"));
    // 空分支无法表达「至少命中一个」，宁可报错也不产出恒真的 anyOf: []。
    let empty = TypeRef::Union {
        branches: Vec::new(),
        discriminator: None,
    };
    let error = projector
        .project_type(&empty)
        .expect_err("空 Union 没有语义");
    assert_eq!(error.code, "INVALID_ARGUMENT");
}

#[test]
fn map_projects_key_constraint_separately_from_values() {
    let registry = registry_of(Vec::new());
    let projector = modlattice_schema::JsonSchemaProjector::new(&registry);
    let map = TypeRef::Map {
        key: Box::new(TypeRef::Identifier {
            rule: IdentifierRule::Uuid,
        }),
        value: Box::new(TypeRef::List {
            of: Box::new(TypeRef::base(PrimitiveType::Integer)),
            min_items: Some(1),
            max_items: None,
        }),
    };
    assert_eq!(
        projector.project_type(&map).unwrap(),
        json!({
            "type": "object",
            "propertyNames": { "type": "string", "format": "uuid" },
            "additionalProperties": {
                "type": "array",
                "items": { "type": "integer" },
                "minItems": 1
            }
        })
    );
}

#[test]
fn projection_identity_is_reported_for_evidence_attribution() {
    // 第 8 条要求记录「引擎版本 / Schema 版本 / 规则版本」，投影侧先给出可取用的常量。
    assert_eq!(PROJECTION_ENGINE, "modlattice-schema/type-ref-projection");
    assert_eq!(PROJECTION_VERSION, "1.1.0");
    assert!(!modlattice_schema::TYPE_RULE_ENGINE_VERSION.is_empty());
    let stamp = modlattice_schema::EngineStamp::current();
    assert!(stamp.engine.contains(PROJECTION_ENGINE));
    assert!(stamp.engine_version.contains(PROJECTION_VERSION));
    assert_eq!(stamp.dialect, JSON_SCHEMA_DIALECT);
    assert_eq!(stamp.rules.len(), 13, "规则清单必须与 TypeRules 同步");
}

#[test]
fn extended_hints_cover_all_eight_classes_without_claiming_authority() {
    for extended in ExtendedType::ALL {
        let hint = extended_hint(extended);
        assert!(hint["type"].is_string(), "{extended} 无类型提示");
    }
    assert_eq!(
        extended_hint(ExtendedType::Duration),
        json!({ "type": "string", "format": "duration" })
    );
    assert_eq!(
        extended_hint(ExtendedType::Uri),
        json!({ "type": "string", "format": "uri-reference" })
    );
    // Set 的提示与 List 同为 array：真实差异（判等）只在领域层，这里刻意不装。
    assert_eq!(
        extended_hint(ExtendedType::Set),
        extended_hint(ExtendedType::List)
    );
}

// ─────────────── 外部 $ref 闸门（第 8 条「禁止网络/任意文件」） ───────────────

#[test]
fn external_refs_are_refused_at_definition_stage() {
    for external in [
        "http://evil.example/schema.json",
        "https://example.org/x.json",
        "file:///etc/passwd",
        "../other-schema.json",
        "other-schema.json",
        "urn:remote:schema",
    ] {
        let carrier = json!({
            "$schema": JSON_SCHEMA_DIALECT,
            "type": "object",
            "properties": { "x": { "$ref": external } },
        });
        let error = SchemaDefinition::new(
            SchemaIdentity::assign(),
            SchemaMetadata::draft("外部引用 Schema", "", "1.0.0").unwrap(),
            "taskflow.task",
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            carrier,
        )
        .expect_err("`{external}` 是外部引用，定义阶段就该拒");
        assert_eq!(error.code, "INVALID_ARGUMENT", "{external} → {error:?}");
        assert!(
            error.message.contains("外部引用") || error.message.contains("$ref"),
            "{error:?}"
        );
    }
}

#[test]
fn internal_fragment_refs_are_accepted_in_the_carrier() {
    let carrier = json!({
        "$schema": JSON_SCHEMA_DIALECT,
        "type": "object",
        "properties": { "state": { "$ref": "#/$defs/state" } },
        "$defs": { "state": { "type": "string" } },
    });
    let definition = SchemaDefinition::new(
        SchemaIdentity::assign(),
        SchemaMetadata::draft("内部引用 Schema", "", "1.0.0").unwrap(),
        "taskflow.task",
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        carrier.clone(),
    )
    .unwrap();
    assert_eq!(definition.json_schema, carrier);
}

#[test]
fn malformed_and_overly_large_ref_carriers_are_reported_not_hung() {
    // `$ref` 不是字符串：不能当成「没有引用」放过去。
    let error = assert_internal_refs_only(&json!({ "$ref": 42 })).expect_err("非字符串 $ref");
    assert_eq!(error.code, "INVALID_ARGUMENT");
    // 大载体走宽度而不是深度：`serde_json` 解析器自身有递归深度限制（进不来极深文档），
    // 但扁平的大对象没有上限保护就会把节点预算吃光。
    let mut wide = serde_json::Map::new();
    for index in 0..10_001 {
        wide.insert(format!("k{index}"), json!({ "type": "string" }));
    }
    let carrier = json!({ "$schema": JSON_SCHEMA_DIALECT, "properties": wide });
    let error = assert_internal_refs_only(&carrier).expect_err("超大载体必须被上限拦住");
    assert!(error.message.contains("10000"), "{error:?}");
    // 上限以下的正常载体不受影响。
    assert_internal_refs_only(&json!({ "properties": { "a": { "$ref": "#/$defs/a" } } })).unwrap();
}
