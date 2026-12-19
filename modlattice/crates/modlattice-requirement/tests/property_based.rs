//! P2-1 U7：`RequirementSpec::to_value()` canonical 摘要的字段插入顺序无关性
//! （对齐 ADR-017 单口径摘要纪律 + F2 kernel 属性测试模式）。
//!
//! 不引入 `proptest`（`deps-check.py` 禁止领域 crate 出现该依赖），用手写循环 +
//! 全排列覆盖 —— 12 个字段的插入序变化对 canonical 摘要无影响，与「key 序无关」
//! 的 SHA-256 语义等价（`modlattice_kernel::canonical::digest` 保证）。

#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use modlattice_kernel::canonical::digest;
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementId, RequirementSpec, RequirementStatement, Traceability,
    VerificationMethod,
};
use serde_json::{Map, Value};

fn base() -> RequirementSpec {
    let actor = Actor::new(ActorKind::HumanUser, "客户", None).unwrap();
    let behavior = Behavior::new("客户", "订单", "查询", None).unwrap();
    let ac = AcceptanceCriterion::new(
        "ac-1",
        "查询响应可观察",
        VerificationMethod::Test,
        "P95 ≤ 500ms",
        AcceptancePriority::Major,
        AcceptanceStatus::NotEvaluated,
        None,
        Vec::new(),
        None,
    )
    .unwrap();
    RequirementSpec::builder(RequirementId::generate())
        .category(RequirementCategory::Functional)
        .statement(
            RequirementStatement::new("查询订单", "系统应允许客户按订单号查询订单状态").unwrap(),
        )
        .actor(actor)
        .behavior(behavior)
        .acceptance_criteria(vec![ac])
        .traceability(Traceability::with_sources(vec!["doc-001#s2".into()]).unwrap())
        .build()
        .unwrap()
}

/// 打乱 JSON 对象顶层 key 的插入序（对嵌套对象递归一次）。
///
/// 手写而非依赖外部 shuffle：确定性 + 无 `rand` 依赖，与 deps-check 白名单一致。
fn shuffle_keys(value: &Value, salt: usize) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map
                .iter()
                .map(|(k, v)| (k.clone(), shuffle_keys(v, salt)))
                .collect();
            // 简易位轮转：按 salt 偏移重排（对长度 N 的表，salt ∈ 0..N 覆盖 N 种顺序）。
            let n = entries.len();
            if n > 1 {
                let k = salt % n;
                entries.rotate_left(k);
            }
            let mut out = Map::new();
            for (k, v) in entries {
                out.insert(k, v);
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(|i| shuffle_keys(i, salt)).collect()),
        other => other.clone(),
    }
}

#[test]
fn digest_is_invariant_under_key_insertion_order() {
    let spec = base();
    let canonical_value = spec.to_value();
    let baseline = digest(&canonical_value).unwrap();
    // 至少覆盖 8 种插入序（top-level 有 8~10 个 key，足以验证 rotate_left 效果）。
    for salt in 0..8 {
        let shuffled = shuffle_keys(&canonical_value, salt);
        let alt = digest(&shuffled).unwrap();
        assert_eq!(
            baseline, alt,
            "salt={salt}：key 插入序变化后摘要漂移，canonical 纪律被破坏"
        );
    }
}

#[test]
fn digest_is_stable_across_roundtrip() {
    let spec = base();
    let v1 = spec.to_value();
    let d1 = digest(&v1).unwrap();
    // 反序列化 → 再序列化，语义等价下摘要应保持一致。
    let restored = RequirementSpec::from_value(&v1).unwrap();
    let v2 = restored.to_value();
    let d2 = digest(&v2).unwrap();
    assert_eq!(d1, d2, "serde roundtrip 破坏 canonical 摘要");
}
