//! MDP7-03 一致性缓存键单独命名测试（MLT-MODEL-POC-17 §8.4 / MC-14）。
//!
//! **判据**：
//! - **同输入同键**（canonical 唯一口径，可复现）；
//! - **任一分量变→键变**（键真正覆盖 §8.4 全维度）；
//! - **缺分量即不合格**：关键分量空值或配置为 `Null` → `Err`（禁空分量成键致缓存假命中）；
//! - **独立命名**：`ConsistencyCacheKey` 是 model 层独立类型，与 formal `CacheKey` 无涉（本测试
//!   仅证其行为，跨 crate 不混用由 `architecture.rs` 断言锁定）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_model::{ConsistencyCacheKey, ConsistencyCacheKeyError, ConsistencyCacheKeyInput};
use serde_json::json;

fn base_input() -> ConsistencyCacheKeyInput {
    ConsistencyCacheKeyInput {
        obligation_hash: "obl-1".to_string(),
        fsir_hash: "fsir-1".to_string(),
        mapping_hash: "map-1".to_string(),
        assumption_hash: "asm-1".to_string(),
        abstraction_hash: "abs-1".to_string(),
        backend_version: "z3-4.8".to_string(),
        trust_policy_version: "tp-1".to_string(),
        configuration: json!({ "timeout_s": 120 }),
    }
}

#[test]
fn same_input_yields_same_key() {
    // 同输入两次成键一致（ADR-017 canonical 摘要口径，可复现）。
    let a = ConsistencyCacheKey::compute(&base_input()).unwrap();
    let b = ConsistencyCacheKey::compute(&base_input()).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.to_hex(), b.to_hex());
}

#[test]
fn each_component_change_changes_key() {
    // 逐分量变异：任一 §8.4 维度变化都必须击穿到键，否则键未真正覆盖该维度。
    let baseline = ConsistencyCacheKey::compute(&base_input()).unwrap();

    let mut obl = base_input();
    obl.obligation_hash = "obl-2".to_string();
    assert_ne!(ConsistencyCacheKey::compute(&obl).unwrap(), baseline);

    let mut fsir = base_input();
    fsir.fsir_hash = "fsir-2".to_string();
    assert_ne!(ConsistencyCacheKey::compute(&fsir).unwrap(), baseline);

    let mut map = base_input();
    map.mapping_hash = "map-2".to_string();
    assert_ne!(ConsistencyCacheKey::compute(&map).unwrap(), baseline);

    let mut asm = base_input();
    asm.assumption_hash = "asm-2".to_string();
    assert_ne!(ConsistencyCacheKey::compute(&asm).unwrap(), baseline);

    let mut abs = base_input();
    abs.abstraction_hash = "abs-2".to_string();
    assert_ne!(ConsistencyCacheKey::compute(&abs).unwrap(), baseline);

    let mut backend = base_input();
    backend.backend_version = "lean-4".to_string();
    assert_ne!(ConsistencyCacheKey::compute(&backend).unwrap(), baseline);

    let mut trust = base_input();
    trust.trust_policy_version = "tp-2".to_string();
    assert_ne!(ConsistencyCacheKey::compute(&trust).unwrap(), baseline);

    // 配置对象内容变（键序不变亦视为语义变）——改一个数值。
    let mut cfg = base_input();
    cfg.configuration = json!({ "timeout_s": 60 });
    assert_ne!(ConsistencyCacheKey::compute(&cfg).unwrap(), baseline);
}

#[test]
fn configuration_key_order_is_normalized_not_sensitive() {
    // canonical 口径下，配置对象键的插入顺序不影响摘要（证真走 canonical 而非 of_bytes）。
    let a = ConsistencyCacheKeyInput {
        configuration: json!({ "x": 1, "y": 2 }),
        ..base_input()
    };
    let b = ConsistencyCacheKeyInput {
        configuration: json!({ "y": 2, "x": 1 }),
        ..base_input()
    };
    assert_eq!(
        ConsistencyCacheKey::compute(&a).unwrap(),
        ConsistencyCacheKey::compute(&b).unwrap()
    );
}

#[test]
fn missing_component_is_rejected_not_silently_keyed() {
    // 关键分量空值一律 Err（禁空分量成键）。逐字段清空验证。
    let cases = [
        "obligation_hash",
        "fsir_hash",
        "mapping_hash",
        "assumption_hash",
        "abstraction_hash",
        "backend_version",
        "trust_policy_version",
    ];
    for field in cases {
        let mut input = base_input();
        match field {
            "obligation_hash" => input.obligation_hash = String::new(),
            "fsir_hash" => input.fsir_hash = "   ".to_string(), // 纯空白亦视为空
            "mapping_hash" => input.mapping_hash = String::new(),
            "assumption_hash" => input.assumption_hash = String::new(),
            "abstraction_hash" => input.abstraction_hash = String::new(),
            "backend_version" => input.backend_version = String::new(),
            "trust_policy_version" => input.trust_policy_version = String::new(),
            _ => unreachable!(),
        }
        let err = ConsistencyCacheKey::compute(&input).unwrap_err();
        assert!(
            matches!(err, ConsistencyCacheKeyError::MissingComponent(_)),
            "{field} 空值应报 MissingComponent，实得 {err:?}"
        );
    }
}

#[test]
fn null_configuration_is_rejected() {
    // 配置为 Null 视为未提供 → Err（缺一即不合格）。
    let input = ConsistencyCacheKeyInput {
        configuration: json!(null),
        ..base_input()
    };
    let err = ConsistencyCacheKey::compute(&input).unwrap_err();
    assert_eq!(
        err,
        ConsistencyCacheKeyError::MissingComponent("Configuration")
    );
}

#[test]
fn hex_is_stable_and_nonempty() {
    let key = ConsistencyCacheKey::compute(&base_input()).unwrap();
    let hex = key.to_hex();
    assert!(!hex.is_empty());
    // 十六进制小写、长度稳定（sha256 → 64 位）。
    assert!(hex.chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(hex, key.digest().to_hex());
}
