//! 规范化序列化与摘要（MLT-IMPL-05 §10 + MLT-ADR-017）。
//!
//! §10 要的是「同一 Schema 定义在任何时刻、任何键序下产出同一摘要」。口径全部
//! 走 `modlattice-kernel::canonical`（ADR-017 唯一入口），本文件因此既测契约文本，
//! 也测口径本身在 Schema 语料上的表现：键序、Unicode、数值、空值四类最容易漂。
//! 数值一类特别注意：ADR-017 规则 2 **明确不做数值等价归一**（`1` 与 `1.0` 摘要
//! 不同），因此本文件断的是“不归一”而非“归一”。规模用例给 F4 的
//! 「阶段 1 统一走全量 DOM」决策提供可重复的量级证据。
//!
//! B05／ADR-024 §Decision 6 在三条旧线形态上追加了**绝对值金标**：扩展词表从「只有
//! 类型形状、判定被拒」推进到领域引擎可判定（并新增 `TypeRef::Duration`）后，旧文档的
//! 规范化文本与摘要必须一格没动；金标值按 ADR-017 规则在本仓实现之外独立算出，
//! 因此它锁的是口径而不是当前代码的自我一致性。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{carrier, task_definition};
use modlattice_kernel::canonical;
use modlattice_schema::{
    SchemaContract, SchemaDefinition, TypeRef, contract_digest, contract_of, instance_digest,
};
use serde_json::json;

/// 打乱一个 JSON 对象的键序（递归一层即可，测试关注的是顶层与载体两层）。
fn shuffled(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut entries: Vec<_> = map.iter().map(|(k, v)| (k.clone(), shuffled(v))).collect();
            entries.reverse();
            serde_json::Value::Object(entries.into_iter().collect())
        }
        other => other.clone(),
    }
}

#[test]
fn key_order_does_not_change_the_canonical_text_or_digest() {
    // ADR-017：键序稳定。这是 F5 内容寻址与 F7 Evidence 摘要复现的前提。
    let definition = task_definition();
    let text = contract_digest(&definition).unwrap();
    let mut contract = contract_of(&definition);
    contract.json_schema = shuffled(&carrier());
    assert_eq!(contract.digest().unwrap(), text, "载体键序不应改变摘要");

    // 逐层再验一次 kernel 口径本身。
    let left = serde_json::json!({"b": 1, "a": {"d": 2, "c": [3, {"z": 1, "y": 2}]}});
    let right = serde_json::json!({"a": {"c": [3, {"y": 2, "z": 1}], "d": 2}, "b": 1});
    assert_eq!(
        canonical::serialize(&left).unwrap(),
        canonical::serialize(&right).unwrap()
    );
    assert_eq!(
        canonical::digest(&left).unwrap(),
        canonical::digest(&right).unwrap()
    );
}

#[test]
fn the_canonical_text_is_stable_json_that_reads_back_identically() {
    // 规范化文本必须是可解析的 JSON，且解析回来的值与原值相等——
    // 否则「按文本比对」会比出一个不存在的文档。
    let definition = task_definition();
    let text = contract_of(&definition).canonical_text().unwrap();
    let reparsed: serde_json::Value = serde_json::from_str(&text).unwrap();
    let again = SchemaContract::parse(&reparsed).unwrap();
    assert_eq!(
        again.digest().unwrap(),
        contract_digest(&definition).unwrap()
    );
    assert_eq!(again, contract_of(&definition));
    // 规范化文本里没有「键后跟空白」的松散写法（排序 + 紧凑分隔）。
    assert!(!text.contains(": "), "{text}");
}

#[test]
fn unicode_and_escapes_survive_the_digest_without_normalization_drift() {
    // ADR-017 的 Unicode 口径：同一字符的不同转写必须给出同一摘要。
    let definition = task_definition();
    let mut renamed = definition.clone();
    renamed.metadata =
        modlattice_schema::SchemaMetadata::draft("任务\u{30}構造", "", "1.0.0").unwrap();
    let escaped = SchemaContract::of(&renamed).canonical_text().unwrap();
    let reparsed: serde_json::Value = serde_json::from_str(&escaped).unwrap();
    assert_eq!(
        SchemaContract::parse(&reparsed).unwrap().digest().unwrap(),
        contract_digest(&renamed).unwrap()
    );

    // 非 ASCII 与 ASCII 转义写法表达同一字符串 → 同一摘要。
    let plain = serde_json::json!({"标题": "值"});
    let escaped_form = serde_json::json!({"\u{6807}\u{9898}": "\u{503c}"});
    assert_eq!(
        canonical::digest(&plain).unwrap(),
        canonical::digest(&escaped_form).unwrap()
    );
}

#[test]
fn numeric_forms_keep_their_representation_and_only_the_sign_bit_of_zero_is_normalized() {
    // ADR-017 规则 2 的**实际**口径：不做数值等价归一。
    // `1` 与 `1.0` 是两种不同表示 → 不同摘要，这是写进 ADR 的明确后果，
    // 而不是缺陷；把它当成不变式锁住，才能防止后来人“顺手加一个归一”。
    let distinct = [
        serde_json::json!(1),
        serde_json::json!(1.0),
        serde_json::json!(1e1),
        serde_json::json!(10),
    ];
    for (left_index, left) in distinct.iter().enumerate() {
        for (right_index, right) in distinct.iter().enumerate() {
            if left_index == right_index {
                assert_eq!(
                    canonical::serialize(left).unwrap(),
                    canonical::serialize(right).unwrap()
                );
                continue;
            }
            assert_ne!(
                canonical::serialize(left).unwrap(),
                canonical::serialize(right).unwrap(),
                "{left} 与 {right} 不应被归一"
            );
        }
    }
    // 但符号位必须归一：`-0.0` 与 `0.0` 语义无区别，不归一会让同一逻辑值拿到两个身份。
    assert_eq!(
        canonical::serialize(&serde_json::json!(-0.0)).unwrap(),
        canonical::serialize(&serde_json::json!(0.0)).unwrap()
    );
    // 非有限值不进入 canonical 层（ADR-017 规则 2：验证层即拒）。
    // serde_json 在构造期就排除 NaN/Infinity，因此这里验证「造不出来」这一前提。
    assert!(serde_json::Number::from_f64(f64::NAN).is_none());
    assert!(serde_json::Number::from_f64(f64::INFINITY).is_none());
    // Decimal 以字符串承载并保留精确标度：`1.50` 与 `1.5` 是不同内容。
    assert_ne!(
        instance_digest(&serde_json::json!({"amount": "1.50"})).unwrap(),
        instance_digest(&serde_json::json!({"amount": "1.5"})).unwrap()
    );
    // ADR-017 把「整数语义禁止用 f64 表达」交付给 Schema 类型约束——这里验证该约束真的存在，
    // 否则口径的最后一环是空的。
    assert!(modlattice_schema::PrimitiveType::Integer.matches_shape(&serde_json::json!(7)));
    assert!(
        !modlattice_schema::PrimitiveType::Integer.matches_shape(&serde_json::json!(7.0)),
        "f64 形式的整数不得被当成 Integer"
    );
    assert!(modlattice_schema::PrimitiveType::Decimal.matches_shape(&serde_json::json!(7.0)));
}

#[test]
fn null_is_kept_as_an_explicit_value_rather_than_dropped() {
    // 空值口径：显式 null 与「键不存在」是两件事。摘要必须区分二者，
    // 否则一次「把可选字段置空」会被算成内容未变。
    let with_null = serde_json::json!({"title": "x", "note": null});
    let without = serde_json::json!({"title": "x"});
    assert_ne!(
        instance_digest(&with_null).unwrap(),
        instance_digest(&without).unwrap()
    );
    assert!(canonical::serialize(&with_null).unwrap().contains("null"));

    // 模型实例摘要与 Schema 契约摘要是两类不同的输入，各自稳定。
    let instance = common::valid_instance();
    let definition = task_definition();
    assert_ne!(
        instance_digest(&instance).unwrap(),
        contract_digest(&definition).unwrap()
    );
    assert_eq!(
        instance_digest(&instance).unwrap(),
        instance_digest(&common::valid_instance()).unwrap()
    );
}

#[test]
fn the_contract_projects_and_reads_back_without_losing_a_section() {
    // §10 的往返不变式：定义 → 契约 → 定义，八段都在。
    let mut definition = task_definition();
    definition.constraint_definitions.push(
        modlattice_schema::ConstraintDefinition::new(
            "estimate.range",
            "估工区间",
            modlattice_schema::ConstraintTarget::Field {
                type_key: "taskflow.task".to_string(),
                field_key: "estimate".to_string(),
            },
            modlattice_schema::ConstraintKind::MachineCheckable(
                modlattice_schema::MachineCheckable::NumericRange { min: 1.0, max: 8.0 },
            ),
            "1 到 8",
            modlattice_schema::Severity::Warning,
            modlattice_schema::EvaluationStrategy::CollectAll,
            "rule.taskflow.estimate.range",
            1,
        )
        .unwrap(),
    );
    let round_tripped = contract_of(&definition).into_definition().unwrap();
    assert_eq!(round_tripped.identity, definition.identity);
    assert_eq!(round_tripped.schema_id(), definition.schema_id());
    assert_eq!(round_tripped.type_definitions, definition.type_definitions);
    assert_eq!(
        round_tripped.constraint_definitions,
        definition.constraint_definitions
    );
    assert_eq!(round_tripped.json_schema, definition.json_schema);
    assert_eq!(
        contract_digest(&round_tripped).unwrap(),
        contract_digest(&definition).unwrap()
    );
}

#[test]
fn the_contract_deliberately_omits_the_lifecycle_status() {
    // 契约是内容，状态是事实：把 status 写进契约会让「发布」变成可自报的字段。
    let mut published = task_definition();
    published.begin_validation().unwrap();
    published.publish(true).unwrap();
    let value = contract_of(&published).to_value().unwrap();
    assert!(value.get("status").is_none(), "{value}");
    assert!(!serde_json::to_string(&value).unwrap().contains("PUBLISHED"));
    // 因此读回来一定是 DRAFT。
    assert_eq!(
        SchemaContract::parse(&value)
            .unwrap()
            .into_definition()
            .unwrap()
            .status(),
        modlattice_schema::SchemaStatus::Draft
    );
}

#[test]
fn digesting_a_fifty_thousand_element_document_stays_well_inside_the_budget() {
    // 阶段 1 不落地流式校验（ADR-003 §Consequences 要求先给出跨元素扫描与回退机制），
    // 走全量 DOM。本用例把「规模余量」变成可重复的数字，而不是 POC 报告里的一句结论。
    let elements = 50_000usize;
    let mut instance = serde_json::Map::new();
    for index in 0..elements {
        instance.insert(
            format!("field{index:06}"),
            serde_json::json!({
                "title": format!("任务 {index}"),
                "state": "OPEN",
                "estimate": (index % 9) + 1,
                "labels": ["a", "b"],
            }),
        );
    }
    let document = serde_json::Value::Object(instance);
    let started = std::time::Instant::now();
    let digest = instance_digest(&document).unwrap();
    let took = started.elapsed();
    assert_eq!(digest.to_hex().len(), 64, "SHA-256 十六进制长度");
    // 只做量级上界断言（宽松到足以避免 CI 抖动误报），真正的答案写在证据日志里。
    assert!(
        took.as_millis() < 5_000,
        "50k 元素摘要耗时 {took:?}，超出阶段 1 的全量 DOM 预算"
    );
    // 同一文档再算一次必须完全相同（可复现性优先于性能）。
    assert_eq!(digest, instance_digest(&document).unwrap());
}

#[test]
fn an_unserializable_input_is_reported_instead_of_panicking() {
    // 生产路径不得 panic：契约转换失败要上抛成可诊断错误。
    // 这里用「身份文本非法」触发解析链的失败面。
    let mut contract = serde_json::json!({
        "modelType": "taskflow.task",
        "name": "任务结构",
        "version": "1.0.0",
        "jsonSchema": carrier(),
    });
    contract["identity"] = serde_json::json!("不是 UUID");
    let error = SchemaContract::parse(&contract)
        .and_then(SchemaContract::into_definition)
        .expect_err("非法身份必须被拒");
    assert_eq!(error.code, modlattice_kernel::error::code::INVALID_ARGUMENT);
    // 缺失 identity 则走「由加载方新分配」，不报错。
    contract.as_object_mut().unwrap().remove("identity");
    let fresh: SchemaDefinition = SchemaContract::parse(&contract)
        .unwrap()
        .into_definition()
        .unwrap();
    assert!(!fresh.identity().to_text().is_empty());
}

// ─────────── B05／ADR-024 §Decision 6：旧线形态的摘要金标 ───────────

/// 阶段 1 唯一可达的三种 `TypeRef` 形态（`Base`/`Array`/`Named`）的整组规范化文本。
/// 字面量是**手写**的：一旦线形态漂了（外层键、内部键或大小写口径），本行立刻失败——
/// 「新变体不得改动旧文档字节」只能这样锁，不能靠 round-trip 自洽自证。
const LEGACY_FORMS_CANONICAL_TEXT: &str = "[{\"base\":{\"base\":\"string\"}},{\"base\":{\"base\":\"datetime\"}},{\"array\":{\"of\":{\"base\":{\"base\":\"integer\"}}}},{\"named\":{\"key\":\"taskflow.state\"}},{\"array\":{\"of\":{\"named\":{\"key\":\"taskflow.task\"}}}}]";

/// 同一组文档的摘要绝对值（ADR-017 canonical v1，SHA-256 十六进制）。
/// 两个常量都按 ADR-017 规则（键 NFC 归一后按 UTF-8 字节序排序 + 紧凑分隔符）
/// 在**本仓实现之外**独立算出来的，不是拿当前代码的输出回填——否则金标就只是自洽。
const LEGACY_FORMS_DIGEST: &str =
    "300042858f4e4f959faf8ae2ff3cf2fe4a31b25a3fe16987ee8d7378a8578c94";

#[test]
fn the_legacy_type_ref_forms_keep_their_absolute_canonical_golden() {
    let literals = vec![
        json!({"base": {"base": "string"}}),
        json!({"base": {"base": "datetime"}}),
        json!({"array": {"of": {"base": {"base": "integer"}}}}),
        json!({"named": {"key": "taskflow.state"}}),
        json!({"array": {"of": {"named": {"key": "taskflow.task"}}}}),
    ];
    // 逐字往返：解析→再序列化必须与旧文本逐字相等。
    for literal in &literals {
        let parsed: TypeRef = serde_json::from_value(literal.clone()).unwrap();
        assert_eq!(
            &serde_json::to_value(&parsed).unwrap(),
            literal,
            "{literal}"
        );
    }
    let document = serde_json::Value::Array(literals);
    assert_eq!(
        canonical::serialize(&document).unwrap(),
        LEGACY_FORMS_CANONICAL_TEXT,
        "旧形态的规范化文本发散了：需走 CANONICAL_VERSION 迁移，不得改金标掩盖（ADR-024 §Decision 6）"
    );
    assert_eq!(
        canonical::digest(&document).unwrap().to_hex(),
        LEGACY_FORMS_DIGEST
    );
}

#[test]
fn new_vocabulary_is_canonical_reproducible_and_key_order_insensitive() {
    // 新词表参与摘要时同样必须可复现：同一声明换个键序也得同一串摘要。
    let declared = json!({
        "record": {
            "fields": [
                {"key": "k", "type": {"base": {"base": "string"}}, "required": true},
                {"key": "v", "type": {"set": {"of": {"base": {"base": "integer"}}}}, "required": false}
            ],
            "unknownFields": "reject"
        }
    });
    let parsed: TypeRef = serde_json::from_value(declared.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(&parsed).unwrap(),
        declared,
        "新词表也得字节可复现"
    );
    let first = canonical::digest(&declared).unwrap();
    // 把两层对象的键序倒过来（值不变），摘要必须不动。
    let reordered = json!({
        "record": {
            "unknownFields": "reject",
            "fields": [
                {"required": true, "type": {"base": {"base": "string"}}, "key": "k"},
                {"required": false, "type": {"set": {"of": {"base": {"base": "integer"}}}}, "key": "v"}
            ]
        }
    });
    assert_eq!(
        canonical::digest(&reordered).unwrap(),
        first,
        "键序不得进入摘要"
    );
    // 但语义不同的声明必须不同摘要（否则去重与追溯会把两个类型当一个）。
    let distinct = json!({
        "record": {
            "fields": [
                {"key": "k", "type": {"base": {"base": "string"}}, "required": true},
                {"key": "v", "type": {"list": {"of": {"base": {"base": "integer"}}}}, "required": false}
            ],
            "unknownFields": "reject"
        }
    });
    assert_ne!(canonical::digest(&distinct).unwrap(), first);
}

#[test]
fn empty_optional_parameters_skip_serialization_without_breaking_old_text() {
    // B05 第 9 条「default ＋ 空值跳过」的**边界**：跳过只影响新生成的文本。
    // 旧文本里显式写 null 的形态仍必须能解析（`default` 守住入口），但重新序列化
    // 会得到 `{}`——所以摘要只能按存储文本算，绝不允许「读回→再序列化→重算」。
    let old_text = json!({"number": {"min": null, "max": null, "integerOnly": false}});
    let parsed: TypeRef = serde_json::from_value(old_text.clone()).unwrap();
    let rewritten = serde_json::to_value(&parsed).unwrap();
    assert_eq!(rewritten, json!({"number": {}}), "空可选参数不得再落键");
    assert_ne!(
        canonical::digest(&old_text).unwrap(),
        canonical::digest(&rewritten).unwrap(),
        "本用例同时刻意坐实这个差异：它就是「摘要不得从重序列化字节重算」的理由"
    );
}
