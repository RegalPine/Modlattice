//! IMPL-03 §12 第 4 项：值对象相等性（§6.1 Entity 由身份判等、§6.2 值对象由值判等）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::*;

#[test]
fn value_objects_compare_by_value_not_by_provenance() {
    // 同一时刻经不同来路构造：文本口径归一后必须相等（时区写法差异不是值差异）。
    let a = Timestamp::parse_rfc3339("2026-12-19T02:30:00.000000Z").unwrap();
    let b = Timestamp::parse_rfc3339("2026-12-19T10:30:00.000000+08:00").unwrap();
    assert_eq!(a, b);
    assert_eq!(a.to_canonical_text(), b.to_canonical_text());
    assert_eq!(
        std::collections::HashSet::<Timestamp>::from_iter([a, b]).len(),
        1,
        "相等的值对象在集合中必须折叠"
    );

    // 摘要：同一 canonical 文本两次计算相等；不同文本必不相等。
    let digest_a = ContentDigest::of_canonical(r#"{"a":1}"#);
    let digest_b = ContentDigest::of_canonical(r#"{"a":1}"#);
    let digest_c = ContentDigest::of_canonical(r#"{"a":2}"#);
    assert_eq!(digest_a, digest_b);
    assert_ne!(digest_a, digest_c);
    assert_eq!(
        digest_a,
        ContentDigest::from_hex(&digest_a.to_hex()).unwrap()
    );
    assert_eq!(
        std::collections::HashSet::<ContentDigest>::from_iter([digest_a, digest_b]).len(),
        1
    );

    // 修订序号：有全序，可用于「谁更新」判定。
    let first = RevisionNumber::initial();
    let second = first.next().unwrap();
    assert!(first < second);
    assert_eq!(second, RevisionNumber::new(2).unwrap());
    assert_ne!(first, RevisionNumber::new(2).unwrap());
}

#[test]
fn entity_equality_is_identity_based_while_content_may_differ() {
    // §6.1「Entity 相等性原则上由身份决定」：同一 ModelId 挂不同内容仍是同一实体。
    let id = ModelId::generate();
    let content_v1 = serde_json::json!({"name": "任务", "status": "OPEN"});
    let content_v2 = serde_json::json!({"name": "任务", "status": "DONE"});

    let digest_v1 = canonical::digest(&content_v1).unwrap();
    let digest_v2 = canonical::digest(&content_v2).unwrap();
    assert_ne!(digest_v1, digest_v2, "内容变化必须体现在摘要上");
    // 而身份与摘要之间没有等值关系：内容变了，身份仍然是同一个。
    assert_eq!(id, id);
    assert_ne!(id.to_text(), digest_v1.to_hex());
}

#[test]
fn content_digest_and_identity_are_not_interchangeable() {
    // §9.2 四种标识分离：Identity（是谁）/ Digest（是什么）/ Revision（哪次）/ Version（发布）。
    let model = ModelId::generate();
    let revision = RevisionId::generate();
    let version = VersionId::generate();
    let digest = ContentDigest::of_canonical("{}");

    let texts = [
        model.to_text(),
        revision.to_text(),
        version.to_text(),
        digest.to_hex(),
    ];
    for text in &texts[..3] {
        assert_eq!(text.len(), 36, "身份文本必须 36 字符: {text}");
    }
    assert_eq!(texts[3].len(), ContentDigest::HEX_LEN, "摘要文本 64 字符");
    assert_ne!(model.to_text(), digest.to_hex());
    // 摘要不能被解析为身份，身份也不能被解析为摘要：类型边界即语义边界。
    assert!(ModelId::parse(&digest.to_hex()).is_err());
    assert!(ContentDigest::from_hex(&model.to_text()).is_err());
}

#[test]
fn namespace_participates_in_content_derived_identity() {
    // ADR-017 §Decision 6：域分隔固定为 namespace ‖ "v" ‖ CANONICAL_VERSION ‖ canonical_bytes。
    let content = serde_json::json!({"kind": "task", "name": "写测试"});
    let canonical_text = canonical::serialize(&content).unwrap();

    let model = ModelId::from_content("modlattice:model", canonical_text.as_bytes());
    let same = ModelId::from_content("modlattice:model", canonical_text.as_bytes());
    let schema = SchemaId::from_content("modlattice:schema", canonical_text.as_bytes());

    assert_eq!(model, same, "同一内容 + 同一域必须得到同一身份");
    assert_ne!(
        model.as_uuid(),
        schema.as_uuid(),
        "换域必须换身份，否则口径升级会静默撞既有身份空间"
    );
}

#[test]
fn identical_content_under_different_representation_differs_by_design() {
    // ADR-017 规则 2 的明确后果：不同数值表示产生不同摘要，不做数值等价归一。
    let exact = canonical::serialize(&serde_json::json!({"d": "1.50"})).unwrap();
    let short = canonical::serialize(&serde_json::json!({"d": "1.5"})).unwrap();
    assert_ne!(exact, short, "Decimal 以字符串承载，标度即语义");
    assert_ne!(
        ContentDigest::of_canonical(&exact),
        ContentDigest::of_canonical(&short)
    );

    // 整数字面量与浮点字面量也是不同表示：`1` 与 `1.0` 摘要不同（由 Schema 类型约束保证用法）。
    let int_form = canonical::serialize(&serde_json::json!(1)).unwrap();
    let float_form = canonical::serialize(&serde_json::json!(1.0)).unwrap();
    assert_eq!(int_form, "1");
    assert_eq!(float_form, "1.0");
}
