//! 规范来源：MLT-FV-010 §13.2（缓存键五元组）/ §13.3（元数据）/ §13.4（命中七检）/
//! §13.5（失效）+ :818（禁用文件名/PO ID/版本号作唯一键）+ 计划 D5/C6。
//!
//! 证明 [`modlattice_formal::cache`] 的纯判定层：
//! - **五分量逐一变动即变**（PO/Context/Semantic/Engine/Configuration 各改其一 → 键不同）；
//! - **场景 F 反向击穿**：仅改 `Engine_Version` → 键变（miss）+ `is_valid_on_hit` 报
//!   `Validity(ENGINE_VERSION_CHANGED)`；
//! - **:818 负例**：同 model/文件名/版本号但内容摘要不同 → 键必不同（缓存键不被降格）；
//! - **§13.4 七检各不满足** → 各返回对应 [`HitCheckFailure`]（命中≠自动有效）；
//! - **失效**：TTL 过期 / `invalidate` → 拒绝复用；缺一即不合格 → [`CacheKeyError`]。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_formal::cache::{
    CacheKey, CacheKeyError, CacheKeyInput, HitCheckFailure, HitProbe, InvalidationReason,
    ValidityStatus, VerificationCacheEntry,
};
use modlattice_kernel::Timestamp;
use serde_json::{Value, json};

fn base_input() -> CacheKeyInput {
    CacheKeyInput {
        po_fingerprint: "po-fp-content-A".to_string(),
        context_fingerprint: "ctx-fp-rev-1".to_string(),
        semantic_version: "sem-1".to_string(),
        engine_version: "z3-5.5.0".to_string(),
        configuration: json!({"timeout_ms": 1000, "logic": "QF_LIA"}),
        assumptions_hash: "asm-0".to_string(),
        dependencies_hash: "dep-0".to_string(),
        checker_version: "checker-1".to_string(),
    }
}

fn probe_of(entry: &VerificationCacheEntry) -> HitProbe<'static> {
    // 借用需静态，故克隆到泄漏的常量——仅测试用途，避免生命周期噪声。
    let cfg: &'static Value = Box::leak(Box::new(json!({"timeout_ms": 1000, "logic": "QF_LIA"})));
    HitProbe {
        po_fingerprint: Box::leak(entry.proof_obligation_fingerprint.clone().into_boxed_str()),
        context_fingerprint: Box::leak(entry.context_fingerprint.clone().into_boxed_str()),
        semantic_version: Box::leak(entry.semantic_version.clone().into_boxed_str()),
        engine_version: Box::leak(entry.engine_version.clone().into_boxed_str()),
        configuration: cfg,
        assumptions_hash: Box::leak(entry.assumptions_hash.clone().into_boxed_str()),
        dependencies_hash: Box::leak(entry.dependencies_hash.clone().into_boxed_str()),
        evidence_complete: true,
    }
}

fn entry(ttl: Option<i64>) -> VerificationCacheEntry {
    VerificationCacheEntry::record(
        &base_input(),
        json!({"logical_result": "PROVED"}),
        vec!["artifact-1".to_string()],
        "TRUSTED".to_string(),
        Timestamp::now_utc(),
        ttl,
    )
    .expect("有效输入应成功建键")
}

// ─────────────── 正向：确定性（同输入同键） ───────────────

#[test]
fn identical_inputs_yield_identical_key() {
    let a = CacheKey::compute(&base_input()).unwrap();
    let b = CacheKey::compute(&base_input()).unwrap();
    assert_eq!(a, b, "同 canonical 输入必得同键（缓存命中确定性）");
    assert_eq!(a.to_hex(), b.to_hex());
}

// ─────────────── 五分量逐一变动即变（5 条） ───────────────

#[test]
fn each_of_five_components_flips_key() {
    let base = CacheKey::compute(&base_input()).unwrap();
    let mut mutations: Vec<(&'static str, CacheKeyInput)> = Vec::new();

    let mut m = base_input();
    m.po_fingerprint = "po-fp-content-B".into();
    mutations.push(("PO_Fingerprint", m));

    let mut m = base_input();
    m.context_fingerprint = "ctx-fp-rev-2".into();
    mutations.push(("Context_Fingerprint", m));

    let mut m = base_input();
    m.semantic_version = "sem-2".into();
    mutations.push(("Semantic_Version", m));

    let mut m = base_input();
    m.engine_version = "z3-5.6.0".into();
    mutations.push(("Engine_Version", m));

    let mut m = base_input();
    m.configuration = json!({"timeout_ms": 2000, "logic": "QF_LIA"});
    mutations.push(("Configuration", m));

    for (name, mutant) in mutations {
        let key = CacheKey::compute(&mutant).unwrap();
        assert_ne!(
            base, key,
            "变动 {name} 必致缓存键变化（缺一即不合格的反向）"
        );
    }
}

// ─────────────── 场景 F 反向击穿：改 Engine_Version ───────────────

#[test]
fn scenario_f_engine_version_change_breaks_both_key_and_hit() {
    // 键层：engine_version 是五分量之一 → 改之必换键（缓存 miss）。
    let old_key = CacheKey::compute(&base_input()).unwrap();
    let mut bumped = base_input();
    bumped.engine_version = "z3-9.9.9".into();
    let new_key = CacheKey::compute(&bumped).unwrap();
    assert_ne!(
        old_key, new_key,
        "场景 F：引擎版本变 → 缓存键变，旧结果不可复用"
    );

    // 判定层：即便强行命中旧条目，七检第⑦项须报 ENGINE_VERSION_CHANGED。
    let stored = entry(None);
    let mut probe = probe_of(&stored);
    probe.engine_version = "z3-9.9.9";
    let err = stored
        .is_valid_on_hit(&probe, Timestamp::now_utc())
        .expect_err("引擎版本变应拒绝复用");
    assert_eq!(
        err,
        HitCheckFailure::Validity(InvalidationReason::EngineVersionChanged)
    );
}

// ─────────────── :818 禁令负例：不得仅用文件名/ID/版本号 ───────────────

#[test]
fn forbidden_818_same_name_but_different_content_yields_different_key() {
    // 同 model_id/文件名/版本号，但内容摘要（PO/Context 指纹承载）不同 → 键必不同。
    let mut a = base_input();
    a.po_fingerprint = "digest-of-content-v1".into();
    let mut b = base_input();
    b.po_fingerprint = "digest-of-content-v2".into();
    assert_ne!(
        CacheKey::compute(&a).unwrap(),
        CacheKey::compute(&b).unwrap(),
        "仅凭文件名/ID/版本相同不得命中缓存：内容摘要差异必须体现于键（:818）"
    );
}

// ─────────────── 缺一即不合格 ───────────────

#[test]
fn missing_any_required_component_is_rejected() {
    // 分量投毒器：把某一缓存键分量改写为空/Null，验证「缺一即不合格」。
    type Poison = fn(&mut CacheKeyInput);
    let empties: Vec<(&str, Poison)> = vec![
        ("PO_Fingerprint", |i| i.po_fingerprint = "".into()),
        ("Context_Fingerprint", |i| {
            i.context_fingerprint = "  ".into()
        }),
        ("Semantic_Version", |i| i.semantic_version = "".into()),
        ("Engine_Version", |i| i.engine_version = "".into()),
        ("Configuration", |i| i.configuration = Value::Null),
    ];
    for (name, poison) in empties {
        let mut input = base_input();
        poison(&mut input);
        let err = CacheKey::compute(&input).expect_err("{name} 空必被拒");
        assert_eq!(
            err,
            CacheKeyError::MissingComponent(name),
            "{name} 空应报缺分量"
        );
    }
}

// ─────────────── §13.4 七检：各不满足 ───────────────

#[test]
fn hit_seven_checks_each_independently_rejects() {
    let stored = entry(None);
    let now = Timestamp::now_utc();
    let ok = probe_of(&stored);
    assert_eq!(
        stored.is_valid_on_hit(&ok, now),
        Ok(()),
        "全齐应通过（正向控制）"
    );

    // ① 输入
    let mut p = probe_of(&stored);
    p.po_fingerprint = "tampered";
    assert_eq!(stored.is_valid_on_hit(&p, now), Err(HitCheckFailure::Input));
    // ② 语义
    let mut p = probe_of(&stored);
    p.semantic_version = "sem-X";
    assert_eq!(
        stored.is_valid_on_hit(&p, now),
        Err(HitCheckFailure::Semantic)
    );
    // ③ 假设
    let mut p = probe_of(&stored);
    p.assumptions_hash = "asm-X";
    assert_eq!(
        stored.is_valid_on_hit(&p, now),
        Err(HitCheckFailure::Assumptions)
    );
    // ④ 依赖
    let mut p = probe_of(&stored);
    p.dependencies_hash = "dep-X";
    assert_eq!(
        stored.is_valid_on_hit(&p, now),
        Err(HitCheckFailure::Dependencies)
    );
    // ⑤ 配置
    let mut p = probe_of(&stored);
    let cfg = json!({"timeout_ms": 999});
    p.configuration = &cfg;
    assert_eq!(
        stored.is_valid_on_hit(&p, now),
        Err(HitCheckFailure::Configuration)
    );
    // ⑥ 证据
    let mut p = probe_of(&stored);
    p.evidence_complete = false;
    assert_eq!(
        stored.is_valid_on_hit(&p, now),
        Err(HitCheckFailure::Evidence)
    );
}

#[test]
fn empty_artifact_refs_fails_evidence_check() {
    // 证据工件引用为空 → 即便探针声明完整，仍判 Evidence 不满足（§13.4「证据完整」）。
    let mut stored = entry(None);
    stored.artifact_refs.clear();
    let probe = probe_of(&stored);
    assert_eq!(
        stored.is_valid_on_hit(&probe, Timestamp::now_utc()),
        Err(HitCheckFailure::Evidence)
    );
}

// ─────────────── §13.5 失效：TTL + 主动失效 ───────────────

#[test]
fn ttl_expiry_invalidates_hit() {
    let mut stored = entry(Some(1)); // TTL 1 秒
    // 造一个已过期的创建时刻：把 created_at 往回拨 10 秒。
    let back = Timestamp::from_unix_nanos(Timestamp::now_utc().unix_nanos() - 10_000_000_000)
        .expect("回拨时刻应可解析");
    stored.created_at = back;
    let probe = probe_of(&stored);
    assert!(stored.is_ttl_expired(Timestamp::now_utc()), "TTL 应已过期");
    assert_eq!(
        stored.is_valid_on_hit(&probe, Timestamp::now_utc()),
        Err(HitCheckFailure::Validity(InvalidationReason::TtlExpired))
    );
}

#[test]
fn manual_invalidation_blocks_reuse() {
    let mut stored = entry(None);
    stored.invalidate(InvalidationReason::PolicyChanged);
    assert_eq!(stored.validity_status, ValidityStatus::Invalid);
    let probe = probe_of(&stored);
    assert_eq!(
        stored.is_valid_on_hit(&probe, Timestamp::now_utc()),
        Err(HitCheckFailure::Validity(InvalidationReason::PolicyChanged))
    );
}

#[test]
fn invalidation_reason_vocabulary_is_seven() {
    assert_eq!(InvalidationReason::ALL.len(), 7, "§13.5 失效原因七种");
    for r in InvalidationReason::ALL {
        assert!(!r.as_str().is_empty());
    }
}
