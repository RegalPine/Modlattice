//! 类型体系扩容的兼容性语料（B05 第 9/10 条／ADR-024 §Decision 6）。
//!
//! 计划把这条纪律说死了：**新增可选字段一律「缺省有默认、空值不落键」，旧文档的字节
//! 与 canonical 摘要必须保持不变**；做不到就停止兼容路线、走 canonical 版本迁移，
//! 而不是更新金标掩盖漂移。本文件因此不只测「新类型能不能用」，而是测
//! 「加了新类型之后，旧资产还是不是同一份资产」：
//!
//! - 只用旧 `Base`/`Array`/`Named` 形态的契约文档，其 canonical 文本与新形态无关；
//! - 新变体的可选参数输入可缺省、输出不落空键（parse→serialize 字节幂等）；
//! - 两轴（`nullable` / `absentAllowed`）与 `unknownFields` 是**必填声明**，
//!   不给「靠缺省推断语义」留口子；
//! - `deny_unknown_fields` 对新变体同样生效；
//! - 兼容性判定把「新增新词表字段」与「替换旧字段类型」区分开，UNKNOWN 不算兼容。
//!
//! 摘要金标本身由 `tests/canonical_serialization.rs` 逐条锁定，这里做 corpus 级复核。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_schema::{
    CompatibilityLevel, FieldDefinition, JSON_SCHEMA_DIALECT, PrimitiveType, SchemaContract,
    SchemaDefinition, SchemaId, TypeDefinition, TypeKey, TypeRef, TypeRegistry, UnknownFieldPolicy,
    ValidationResult, assess, canonical_contract_text, contract_digest, instance_digest,
};
use serde_json::json;

fn sid(index: u32) -> SchemaId {
    SchemaId::parse(&format!("{index:08}-0000-4000-8000-000000000000")).unwrap()
}

fn field(owner: &str, key: &str, type_ref: TypeRef, required: bool) -> FieldDefinition {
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

fn named(key: &str) -> TypeRef {
    TypeRef::named(TypeKey::new(key).unwrap())
}

/// 只含旧三形态的任务契约（B05 之前的文档能长成什么样，这里就是什么样）。
fn legacy_definition() -> SchemaDefinition {
    let state = TypeDefinition::scalar("taskflow.state", PrimitiveType::String, "状态").unwrap();
    let task = object_type(
        "taskflow.task",
        vec![
            field(
                "taskflow.task",
                "title",
                TypeRef::base(PrimitiveType::String),
                true,
            ),
            field(
                "taskflow.task",
                "dueAt",
                TypeRef::base(PrimitiveType::DateTime),
                false,
            ),
            field("taskflow.task", "state", named("taskflow.state"), true),
            field(
                "taskflow.task",
                "tags",
                TypeRef::array(TypeRef::base(PrimitiveType::String)),
                false,
            ),
        ],
    );
    let mut definition = SchemaDefinition::draft("taskflow.task", "任务契约", "1.0.0").unwrap();
    definition.type_definitions = vec![state, task];
    definition.json_schema = json!({
        "$schema": JSON_SCHEMA_DIALECT,
        "type": "object",
        "properties": { "title": { "type": "string" } },
        "required": ["title"],
    });
    definition
}

/// 同一身份的后继版本（`revise` 保留 identity，因此可进兼容性判定）。
fn successor_with(
    base: &SchemaDefinition,
    version: &str,
    types: Vec<TypeDefinition>,
) -> SchemaDefinition {
    let mut target = base.clone();
    target.type_definitions = types;
    base.revise(version, target).unwrap()
}

// ─────────────── 旧文档字节与摘要不变（第 9 条的核心断言） ───────────────

#[test]
fn legacy_contract_text_never_mentions_the_new_outer_keys() {
    let definition = legacy_definition();
    let text = canonical_contract_text(&definition).unwrap();
    // 旧文档里没有新词表的外层键：新增变体不改变旧结构的产出。
    for marker in [
        r#""number""#,
        r#""duration""#,
        r#""identifier""#,
        r#""uri""#,
        r#""list""#,
        r#""set""#,
        r#""map""#,
        r#""record""#,
        r#""union""#,
        r#""optional""#,
    ] {
        assert!(
            !text.contains(marker),
            "旧契约文本出现了新形态键 {marker}：{text}"
        );
    }
    assert!(text.contains(r#""base":{"base":"string""#), "{text}");
    assert!(
        text.contains(r#""named":{"key":"taskflow.state""#),
        "{text}"
    );
}

#[test]
fn reparse_of_legacy_contract_keeps_text_and_digest_identical() {
    let definition = legacy_definition();
    let first_text = canonical_contract_text(&definition).unwrap();
    let first_digest = contract_digest(&definition).unwrap();
    // 走一遍「文档 → 契约 → 文档」：摘要必须不动，否则历史 Revision 的内容摘要
    // 会在读回时漂移，`validation_results` 的幂等比较也会假性冲突。
    let contract = SchemaContract::of(&definition);
    let value = contract.to_value().unwrap();
    let reloaded = SchemaContract::parse(&value)
        .and_then(SchemaContract::into_definition)
        .unwrap();
    assert_eq!(reloaded, definition, "契约回读必须得到同一份定义");
    assert_eq!(
        canonical_contract_text(&reloaded).unwrap(),
        first_text,
        "解析回写的 canonical 文本漂移"
    );
    assert_eq!(
        contract_digest(&reloaded).unwrap(),
        first_digest,
        "同一份旧定义的摘要必须可复现"
    );
    assert_eq!(
        contract_digest(&definition).unwrap(),
        first_digest,
        "摘要与调用次数无关"
    );
}

#[test]
fn instance_digest_is_order_insensitive_and_repeatable() {
    // 领域判等/摘要都走 ADR-017 canonical 口径；这里锁住「同一实例的摘要稳定」，
    // 因为 Set 去重与 Evidence 摘要共用这一个函数。
    let left = json!({"b": 2, "a": [1, {"z": true, "y": null}]});
    let right = json!({"a": [1, {"y": null, "z": true}], "b": 2});
    let first = instance_digest(&left).unwrap();
    assert_eq!(
        first,
        instance_digest(&right).unwrap(),
        "键顺序不得影响摘要"
    );
    assert_eq!(first, instance_digest(&left).unwrap(), "同一输入摘要可复现");
    // `1` 与 `1.0` 在 canonical v1 下是不同文本（`as_i64` 对 N64 返回 None），
    // 因此摘要不同——Set 的判等口径与此同源，不另立等价关系。
    assert_ne!(
        instance_digest(&json!(1)).unwrap(),
        instance_digest(&json!(1.0)).unwrap()
    );
}

// ─────────── 新变体：default ＋ 空值跳过（第 9 条的实现口径） ───────────

#[test]
fn optional_members_default_on_input_and_are_skipped_on_output() {
    let string_base = json!({"base": {"base": "string"}});
    let integer_base = json!({"base": {"base": "integer"}});
    for minimal in [
        json!("duration"),
        json!({"number": {}}),
        json!({"uri": {}}),
        json!({"list": {"of": string_base.clone()}}),
        json!({"set": {"of": string_base.clone()}}),
        json!({"map": {"key": string_base.clone(), "value": integer_base.clone()}}),
        json!({"union": {"branches": [string_base.clone(), integer_base.clone()]}}),
        json!({"number": {"min": 0, "integerOnly": false}}),
        json!({"uri": {"schemes": []}}),
        json!({"list": {"of": string_base.clone(), "maxItems": null}}),
    ] {
        let parsed: TypeRef = serde_json::from_value(minimal.clone())
            .unwrap_or_else(|error| panic!("{minimal} 应可解析：{error}"));
        let emitted = serde_json::to_value(&parsed).unwrap();
        // 幂等只要求「再次解析得到同一值」；字节层面则空值不落键。
        assert_eq!(
            serde_json::from_value::<TypeRef>(emitted.clone()).unwrap(),
            parsed,
            "{minimal} → {emitted} 不可回读"
        );
    }
    // 空值不落键：省略的参数在输出里也不得出现。`Duration` 是无参变体，
    // 外部标签枚举下它的线形态就是裸字符串 `"duration"`。
    assert_eq!(
        serde_json::to_value(TypeRef::Duration).unwrap(),
        json!("duration")
    );
    assert_eq!(
        serde_json::to_value(TypeRef::Number {
            min: None,
            max: None,
            integer_only: false,
        })
        .unwrap(),
        json!({"number": {}})
    );
    assert_eq!(
        serde_json::to_value(TypeRef::Uri {
            schemes: Vec::new()
        })
        .unwrap(),
        json!({"uri": {}})
    );
    assert_eq!(
        serde_json::to_value(TypeRef::Union {
            branches: vec![TypeRef::base(PrimitiveType::String)],
            discriminator: None,
        })
        .unwrap(),
        json!({"union": {"branches": [string_base]}})
    );
}

#[test]
fn both_optional_axes_and_record_policy_stay_mandatory_declarations() {
    // 可空与可缺省是两条轴，未知字段策略决定 Record 是否放宽——三者都不接受
    // 「靠缺省推断」，否则一份文档的语义会随解析器版本改变。
    let inner = json!({"base": {"base": "string"}});
    assert!(serde_json::from_value::<TypeRef>(json!({"optional": {"of": inner}})).is_err());
    assert!(
        serde_json::from_value::<TypeRef>(json!({"optional": {"of": inner, "nullable": true}}))
            .is_err()
    );
    let parsed: TypeRef = serde_json::from_value(json!({
        "optional": {"of": inner, "nullable": true, "absentAllowed": false}
    }))
    .unwrap();
    assert_eq!(
        serde_json::to_value(&parsed).unwrap(),
        json!({"optional": {"of": {"base": {"base": "string"}}, "nullable": true, "absentAllowed": false}}),
        "两轴必须显式落键"
    );
    assert!(
        serde_json::from_value::<TypeRef>(json!({"record": {"fields": []}})).is_err(),
        "Record 的未知字段策略不得靠缺省推断"
    );
    for policy in [
        json!({"record": {"fields": [], "unknownFields": "reject"}}),
        json!({"record": {"fields": [], "unknownFields": "allow"}}),
    ] {
        assert!(serde_json::from_value::<TypeRef>(policy).is_ok());
    }
}

#[test]
fn unknown_members_are_closed_on_the_new_variants_too() {
    for doc in [
        json!({"number": {"min": 0, "max": 1, "step": 0.1}}),
        json!({"identifier": {"rule": "uuid", "ruleKey": "x"}}),
        json!({"identifier": {"rule": {"uuid": {}}}}),
        json!({"list": {"of": {"base": {"base": "string"}}, "unique": true}}),
        json!({"map": {"key": {"base": {"base": "string"}}}}),
        json!({"record": {"fields": [], "unknownFields": "reject", "extra": 1}}),
        json!({"optional": {"of": {"base": {"base": "string"}}, "nullable": true}}),
    ] {
        assert!(
            serde_json::from_value::<TypeRef>(doc.clone()).is_err(),
            "{doc} 不该被当成合法类型声明"
        );
    }
    // Identifier 的规则也是词表化的：只接受已定义的规则写法，
    // 不给「未知规则名当作默认值」留口子。
    let parsed: TypeRef = serde_json::from_value(json!({"identifier": {"rule": "uuid"}})).unwrap();
    assert!(matches!(
        parsed,
        TypeRef::Identifier {
            rule: modlattice_schema::IdentifierRule::Uuid,
        }
    ));
    assert!(serde_json::from_value::<TypeRef>(json!({"identifier": {"rule": "nanoId"}})).is_err());
}

// ─────────────── 兼容性判定把新词表纳入同一口径（第 10 条） ───────────────

#[test]
fn adding_new_vocabulary_as_optional_field_is_backward_compatible() {
    let base = legacy_definition();
    let mut types = base.type_definitions.clone();
    let task = types
        .iter()
        .find(|d| d.key().as_str() == "taskflow.task")
        .unwrap()
        .clone();
    let mut fields: Vec<FieldDefinition> = task.fields().to_vec();
    fields.push(field(
        "taskflow.task",
        "estimate",
        TypeRef::Number {
            min: Some(modlattice_schema::NumberBound::new(0.0).unwrap()),
            max: None,
            integer_only: false,
        },
        false,
    ));
    fields.push(field(
        "taskflow.task",
        "owners",
        TypeRef::Set {
            of: Box::new(TypeRef::base(PrimitiveType::String)),
            min_items: None,
            max_items: None,
        },
        false,
    ));
    types = vec![
        TypeDefinition::scalar("taskflow.state", PrimitiveType::String, "状态").unwrap(),
        object_type("taskflow.task", fields),
    ];
    let target = successor_with(&base, "2.0.0", types);
    let assessment = assess(&base, &target);
    assert_eq!(
        assessment.level,
        CompatibilityLevel::Backward,
        "{:?}",
        assessment.changes
    );
    assert!(assessment.is_compatible());
    assert!(!assessment.is_bidirectional(), "新实例产出旧契约没有的属性");
    assert!(
        assessment
            .changes
            .iter()
            .any(|c| c.subject.ends_with(".estimate") && c.subject.starts_with("taskflow.task"))
    );
}

#[test]
fn replacing_a_field_with_new_vocabulary_is_breaking_in_both_directions() {
    let base = legacy_definition();
    let task = object_type(
        "taskflow.task",
        vec![
            field(
                "taskflow.task",
                "title",
                TypeRef::base(PrimitiveType::String),
                true,
            ),
            // 同位置把 string 换成 duration：旧文本值不再合法，新文本值旧契约不认识。
            field("taskflow.task", "dueAt", TypeRef::Duration, false),
            field("taskflow.task", "state", named("taskflow.state"), true),
            field(
                "taskflow.task",
                "tags",
                TypeRef::array(TypeRef::base(PrimitiveType::String)),
                false,
            ),
        ],
    );
    let target = successor_with(
        &base,
        "2.0.0",
        vec![
            TypeDefinition::scalar("taskflow.state", PrimitiveType::String, "状态").unwrap(),
            task,
        ],
    );
    let assessment = assess(&base, &target);
    assert_eq!(assessment.level, CompatibilityLevel::Breaking);
    assert!(!assessment.is_compatible());
    assert_eq!(assessment.breaking_changes().len(), 1);
    let detail = &assessment.breaking_changes()[0];
    // 明细必须能报出「从什么形态到什么形态」，否则迁移无法给出可执行说明。
    assert!(detail.detail.contains("datetime"), "{detail:?}");
    assert!(detail.detail.contains("duration"), "{detail:?}");
}

#[test]
fn tightening_an_optional_field_to_required_is_not_backward_compatible() {
    let base = legacy_definition();
    let task = object_type(
        "taskflow.task",
        vec![
            field(
                "taskflow.task",
                "title",
                TypeRef::base(PrimitiveType::String),
                true,
            ),
            // 同名同型，只把必填翻上来：旧实例可能缺该属性 → 向后不兼容。
            field(
                "taskflow.task",
                "dueAt",
                TypeRef::base(PrimitiveType::DateTime),
                true,
            ),
            field("taskflow.task", "state", named("taskflow.state"), true),
            field(
                "taskflow.task",
                "tags",
                TypeRef::array(TypeRef::base(PrimitiveType::String)),
                false,
            ),
        ],
    );
    let target = successor_with(
        &base,
        "2.0.0",
        vec![
            TypeDefinition::scalar("taskflow.state", PrimitiveType::String, "状态").unwrap(),
            task,
        ],
    );
    let assessment = assess(&base, &target);
    assert!(!assessment.is_bidirectional());
    assert!(
        !assessment
            .changes
            .iter()
            .any(|c| c.effect == modlattice_schema::ChangeEffect::Indeterminate),
        "明确的方向性变更不得被记成 UNKNOWN"
    );
    assert!(
        !assessment
            .changes
            .iter()
            .any(|c| c.subject.ends_with(".dueAt")
                && c.effect == modlattice_schema::ChangeEffect::Neutral),
        "必填性变化是契约变化，不是文档性改动"
    );
}

#[test]
fn registry_of_mixed_vocabulary_closes_its_references() {
    // 新形态里嵌的具名引用同样计入闭包检查：漏一个就会在投影阶段产出悬空 `$ref`。
    let registry = TypeRegistry::from_definitions(vec![
        TypeDefinition::scalar("taskflow.state", PrimitiveType::String, "状态").unwrap(),
        object_type(
            "taskflow.task",
            vec![field(
                "taskflow.task",
                "watchers",
                TypeRef::Map {
                    key: Box::new(TypeRef::base(PrimitiveType::String)),
                    value: Box::new(named("taskflow.state")),
                },
                false,
            )],
        ),
    ])
    .unwrap();
    registry.assert_references_closed().unwrap();

    let dangling = TypeRegistry::from_definitions(vec![object_type(
        "taskflow.task",
        vec![field(
            "taskflow.task",
            "union",
            TypeRef::Union {
                branches: vec![
                    named("taskflow.ghost"),
                    TypeRef::base(PrimitiveType::String),
                ],
                discriminator: None,
            },
            false,
        )],
    )])
    .unwrap();
    assert!(
        dangling.assert_references_closed().is_err(),
        "Union 分支里的悬空具名引用必须被注册表拦住"
    );
}

#[test]
fn record_field_declarations_keep_their_two_axes() {
    // Record 的字段声明与 TypeDefinition 的属性坐标是两套词表，
    // 但两轴口径必须一致：`required` 管缺省，类型里的 Optional 管可空。
    let parsed: TypeRef = serde_json::from_value(json!({
        "record": {
            "fields": [
                {"key": "id", "type": {"identifier": {"rule": "uuid"}}, "required": true},
                {"key": "note", "type": {"optional": {"of": {"base": {"base": "string"}}, "nullable": true, "absentAllowed": true}}, "required": false}
            ],
            "unknownFields": "reject"
        }
    }))
    .unwrap();
    let TypeRef::Record {
        fields,
        unknown_fields,
    } = &parsed
    else {
        panic!("应为 Record")
    };
    assert_eq!(fields.len(), 2);
    assert_eq!(*unknown_fields, UnknownFieldPolicy::Reject);
    assert!(fields[0].required);
    assert!(!fields[1].required);
    assert_eq!(fields[0].key.as_str(), "id");
    // 再序列化一次：结构不变（Record 的字段没有可省略的空值）。
    assert_eq!(serde_json::to_value(&parsed).unwrap(), {
        json!({
            "record": {
                "fields": [
                    {"key": "id", "type": {"identifier": {"rule": "uuid"}}, "required": true},
                    {"key": "note", "type": {"optional": {"of": {"base": {"base": "string"}}, "nullable": true, "absentAllowed": true}}, "required": false}
                ],
                "unknownFields": "reject"
            }
        })
    });
    // 属性键重复在定义阶段拒（同一 Record 不能有两个 `id`）：解析层充许构造，
    // 因此检查必须发生在 `check_declaration`。
    let duplicated: TypeRef = serde_json::from_value(json!({
        "record": {
            "fields": [
                {"key": "id", "type": {"base": {"base": "string"}}, "required": true},
                {"key": "id", "type": {"base": {"base": "integer"}}, "required": false}
            ],
            "unknownFields": "reject"
        }
    }))
    .unwrap();
    let error = duplicated
        .check_declaration()
        .expect_err("Record 内属性键重复必须被拒");
    assert_eq!(error.code, "INVALID_ARGUMENT");
    assert!(error.message.contains("重复"), "{error:?}");
    // 可表示为字符串的键才能上 Map：`map<datetime, string>` 在 JSON object 里无从承载。
    let bad_key: TypeRef = serde_json::from_value(json!({
        "map": {"key": {"base": {"base": "boolean"}}, "value": {"base": {"base": "string"}}}
    }))
    .unwrap();
    let error = bad_key
        .check_declaration()
        .expect_err("不可表示为字符串的 Map 键必须被拒");
    assert!(error.message.contains("Map 键类型"), "{error:?}");
}

#[test]
fn validation_rows_written_before_b05_still_deserialize() {
    // B05 之前落库的 `validation_results.payload` 没有 `engine` 键：
    // 读回必须是 `None`，而不是解析失败——否则历史证据不可读。
    let legacy = json!({
        "validationId": "00000001-0000-4000-8000-000000000000",
        "modelId": "00000002-0000-4000-8000-000000000000",
        "revisionId": "00000003-0000-4000-8000-000000000000",
        "schemaReference": {
            "schema_id": "00000004-0000-4000-8000-000000000000",
            "version": "1.0.0"
        },
        "status": "PARTIAL",
        "issues": [],
        "startedAt": "2026-01-01T00:00:00.000000Z",
        "completedAt": "2026-01-01T00:00:01.000000Z",
        "layerResults": []
    });
    let parsed: ValidationResult = serde_json::from_value(legacy.clone()).unwrap();
    assert!(parsed.engine.is_none());
    let emitted = serde_json::to_value(&parsed).unwrap();
    // 没有来源戳时不得凭空多出 `engine` 键：旧行重写的字节形状与读入一致。
    assert!(emitted.get("engine").is_none(), "{emitted}");
    assert_eq!(emitted, legacy, "除 `engine` 外不应有任何新增键");
    // 反向：带戳的新行仍能被同一类型读回（历史与新增共存于同一张表）。
    let mut stamped = emitted.clone();
    stamped["engine"] = json!({
        "engine": "modlattice-schema/type-ref-projection",
        "engineVersion": "1.1.0",
        "dialect": JSON_SCHEMA_DIALECT,
        "rules": []
    });
    let back: ValidationResult = serde_json::from_value(stamped).unwrap();
    let stamp = back.engine.expect("新行必须读得到来源戳");
    assert_eq!(stamp.engine_version, "1.1.0");
}
