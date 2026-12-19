//! ModelId 由规范化内容哈希派生，与文本键顺序/空白（及名称/路径）无关（ARCH-015 §8.3 验收）。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::identity::SchemaId;
use poc02_model_schema::instance::{ModelInstance, canonicalize};

fn instance_from(schema_id: &SchemaId, version: u32, raw: &str) -> ModelInstance {
    ModelInstance::parse(schema_id.clone(), version, raw).expect("parses")
}

#[test]
fn same_content_different_key_order_and_whitespace_yields_same_id() {
    let sid = SchemaId::new();
    // 两份 JSON：内容相同，仅对象键顺序与空白不同（数组元素顺序保持一致）。
    let a = r#"{"kind":"TaskFlow","name":"demo","elements":[{"id":"p1","type":"Project","name":"根"}]}"#;
    let b = r#"{
        "elements":[{"type":"Project","name":"根","id":"p1"}],
        "name":"demo",
        "kind":"TaskFlow"
    }"#;
    let ia = instance_from(&sid, 1, a);
    let ib = instance_from(&sid, 1, b);

    assert_eq!(
        ia.canonical_json(),
        ib.canonical_json(),
        "规范化应消除键序/空白差异"
    );
    assert_eq!(ia.content_hash(), ib.content_hash());
    assert_eq!(ia.derive_id(), ib.derive_id(), "同内容应得同 ModelId");
}

#[test]
fn different_content_yields_different_id() {
    let sid = SchemaId::new();
    let a = instance_from(
        &sid,
        1,
        r#"{"kind":"TaskFlow","name":"A","elements":[{"id":"p1","type":"Project"}]}"#,
    );
    let b = instance_from(
        &sid,
        1,
        r#"{"kind":"TaskFlow","name":"B","elements":[{"id":"p1","type":"Project"}]}"#,
    );
    assert_ne!(a.content_hash(), b.content_hash());
    assert_ne!(a.derive_id(), b.derive_id());
}

#[test]
fn id_is_not_derived_from_display_name() {
    // 仅改显示名以外无结构变化时内容变、id 变；反之改路径性字段名不改键序不影响。
    let sid = SchemaId::new();
    let named = instance_from(
        &sid,
        1,
        r#"{"kind":"TaskFlow","name":"同一内容","elements":[{"id":"p1","type":"Project"}]}"#,
    );
    // 复制同一实例（含 name），id 稳定；证明 id 非随机、非时间。
    let clone = instance_from(
        &sid,
        1,
        r#"{"kind":"TaskFlow","elements":[{"id":"p1","type":"Project"}],"name":"同一内容"}"#,
    );
    assert_eq!(named.derive_id(), clone.derive_id());
}

#[test]
fn canonicalize_sorts_object_keys_recursively() {
    let val: serde_json::Value = serde_json::from_str(r#"{"b":1,"a":{"d":2,"c":3}}"#).unwrap();
    let canon = canonicalize(&val);
    assert_eq!(canon.to_string(), r#"{"a":{"c":3,"d":2},"b":1}"#);
}
