//! 规范来源：MLT-FV-010 §6.4（语义指纹 `SF(M)=H(CanonicalSemanticRepresentation(M))`）+
//! MLT-ADR-017（唯一摘要口径）+ 计划 D6/C5「语义指纹」。
//!
//! 证明 [`modlattice_formal::fingerprint::SemanticFingerprint`] 的两向可证伪性：
//! - **同语义重排不变**：字段插入顺序不同、源文本空白格式不同的等价 JSON，规范化后指纹相等
//!   （§6.4:329「基于规范化语义表示，而非源文件字节」——直接对源字节取摘要会假阴，本测试反向证之）；
//! - **无关语义改动必变**：任一语义分量变化必致指纹变化（变异翻转，杜绝「恒等/漏字段」装饰实现）；
//! - **口径同源**：`of_semantic_value` 结果逐字节等于 `of_canonical(canonical::serialize(v))`。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_formal::fingerprint::SemanticFingerprint;
use modlattice_kernel::{ContentDigest, canonical};
use serde_json::{Value, json};

/// 用同一逻辑对象、不同键插入顺序构造两个 `Value`（`Map` 保持插入序，规范化后方收敛）。
fn reordered_equivalents() -> (Value, Value) {
    let a = json!({"obligation_id": "ob-1", "logic": "QF_BV", "body": "(assert a)"});
    let mut b = serde_json::Map::new();
    b.insert("body".into(), json!("(assert a)"));
    b.insert("logic".into(), json!("QF_BV"));
    b.insert("obligation_id".into(), json!("ob-1"));
    (a, Value::Object(b))
}

// ─────────────── 正向①：同语义重排 → 指纹不变 ───────────────

#[test]
fn key_reorder_does_not_change_fingerprint() {
    let (a, b) = reordered_equivalents();
    let fa = SemanticFingerprint::of_semantic_value(&a).expect("规范化应成功");
    let fb = SemanticFingerprint::of_semantic_value(&b).expect("规范化应成功");
    assert_eq!(
        fa, fb,
        "键插入顺序不同经规范化后应得同一语义指纹（§6.4:329）"
    );
}

#[test]
fn whitespace_formatted_source_shares_fingerprint() {
    // 同一 JSON 的两种源文本（缩进/空白不同）解析为同一 Value → 同一指纹。
    let dense: Value = serde_json::from_str(r#"{"k":1,"z":[1,2,3]}"#).unwrap();
    let pretty: Value = serde_json::from_str("{ \"k\" : 1,\n  \"z\" : [ 1, 2, 3 ]\n}").unwrap();
    assert_eq!(dense, pretty, "两份源文本应解析为同一语义值");
    assert_eq!(
        SemanticFingerprint::of_semantic_value(&dense).unwrap(),
        SemanticFingerprint::of_semantic_value(&pretty).unwrap(),
        "源字节格式差异不得污染语义指纹"
    );
    // 反向证据：若违 §6.4 直接对源字节取摘要，二者会假性不等——正是本口径要杜绝的。
    let raw_dense = r#"{"k":1,"z":[1,2,3]}"#;
    let raw_pretty = "{ \"k\" : 1,\n  \"z\" : [ 1, 2, 3 ]\n}";
    assert_ne!(
        ContentDigest::of_bytes(raw_dense.as_bytes()),
        ContentDigest::of_bytes(raw_pretty.as_bytes()),
        "证明规范化必要：源字节口径会把格式差异误判为语义差异"
    );
}

// ─────────────── 正向②：口径同源（of_semantic_value == of_canonical(serialize)） ───────────────

#[test]
fn fingerprint_matches_canonical_serialize_pipeline() {
    let v = reordered_equivalents().0;
    let via_value = SemanticFingerprint::of_semantic_value(&v).unwrap();
    let via_text = SemanticFingerprint::of_canonical(&canonical::serialize(&v).unwrap());
    assert_eq!(
        via_value, via_text,
        "of_semantic_value 必须等价于 canonical::serialize → of_canonical（D6 唯一口径）"
    );
    assert_eq!(
        via_value.to_hex(),
        ContentDigest::of_canonical(&canonical::serialize(&v).unwrap()).to_hex(),
        "文本口径与内层 ContentDigest 严格同源"
    );
}

// ─────────────── 负向/变异：任一语义分量变化 → 指纹必变 ───────────────

#[test]
fn any_semantic_component_change_flips_fingerprint() {
    let base = json!({"obligation_id": "ob-1", "logic": "QF_BV", "body": "(assert a)"});
    let base_fp = SemanticFingerprint::of_semantic_value(&base).unwrap();
    // 逐字段变异（翻转任一值），断言指纹必变——杜绝「只哈希部分字段 / 恒返回同一值」的装饰实现。
    let mutants = [
        json!({"obligation_id": "ob-2", "logic": "QF_BV", "body": "(assert a)"}),
        json!({"obligation_id": "ob-1", "logic": "QF_LRA", "body": "(assert a)"}),
        json!({"obligation_id": "ob-1", "logic": "QF_BV", "body": "(assert b)"}),
        // 增删字段亦属语义变化。
        json!({"obligation_id": "ob-1", "logic": "QF_BV"}),
        json!({"obligation_id": "ob-1", "logic": "QF_BV", "body": "(assert a)", "extra": 1}),
    ];
    for (i, mutant) in mutants.iter().enumerate() {
        let fp = SemanticFingerprint::of_semantic_value(mutant).unwrap();
        assert_ne!(
            base_fp, fp,
            "变异 #{i} 必致语义指纹变化（否则为漏哈希的假实现）"
        );
    }
}

#[test]
fn array_order_is_semantically_significant() {
    // 数组有序是领域语义（canonical 规则 1）：顺序不同 → 指纹不同（不被排序折叠）。
    let x = json!({"clauses": [1, 2, 3]});
    let y = json!({"clauses": [3, 2, 1]});
    assert_ne!(
        SemanticFingerprint::of_semantic_value(&x).unwrap(),
        SemanticFingerprint::of_semantic_value(&y).unwrap(),
        "数组顺序承载语义，不得被规范化排序"
    );
}

// ─────────────── 边界：§6.4:331 只识别一致性，不推断等价 ───────────────

#[test]
fn fingerprint_equality_is_content_identity_not_equivalence_proof() {
    // 仅证「相等 ⟺ 规范化表示相同」；`!=` 只表示表示不同，不代表语义必不同（不做等价推断）。
    let a = json!({"digest": "d"});
    let b = json!({"digest": "d"});
    let fa = SemanticFingerprint::of_semantic_value(&a).unwrap();
    let fb = SemanticFingerprint::of_semantic_value(&b).unwrap();
    assert_eq!(fa, fb);
    // 冗余表示（外层再包一层键）规范化后不同——证明指纹只反映规范化输入一致，不承诺语义等价。
    let wrapped = json!({"wrapped": {"digest": "d"}});
    assert_ne!(
        fa,
        SemanticFingerprint::of_semantic_value(&wrapped).unwrap(),
        "语义指纹只识别规范化输入一致性，不做等价归一（§6.4:331）"
    );
}
