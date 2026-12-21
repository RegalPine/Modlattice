//! registry.yaml 索引完整性：条目数↔文件数一致、schema_uri 命中真实 $id、schema_hash 可重算。
//!
//! 规范来源：MLT-FV-CORE-IMPL-005 §8.3（ContractRegistryEntry 形制）+ §8.4（注册约束）；
//! MLT-PLAN-FV-001 §12⑤「哈希不自证」——schema_hash 为契约文件字节的 SHA-256，由
//! [`modlattice_kernel::ContentDigest`]（ADR-017 单一摘要口径，禁第二套实现）现场重算比对。
//! 反「空 registry 假通过」：断言非空 + schema 条目与真实 $id 双向对应。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use modlattice_formal::contracts;
use modlattice_kernel::ContentDigest;
use serde_json::Value;
use support::{schemas, yaml_value};

fn contracts_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(contracts::CONTRACTS_DIR)
}

fn registry_entries() -> Vec<Value> {
    let reg = yaml_value(contracts::registry(), "registry");
    reg["contracts"]
        .as_array()
        .cloned()
        .unwrap_or_else(|| panic!("registry.contracts 非数组"))
}

#[test]
fn entry_count_matches_delivered_files_and_field() {
    let entries = registry_entries();
    assert!(!entries.is_empty(), "registry 为空——假通过");
    let n_schema = schemas().len();
    let n_sm = contracts::state_machines().len();
    let n_rule = contracts::rules().len();
    // 19 schema + 5 SM + 5 rule = 29 条（registry 自身是索引，不作自指条目）。
    assert_eq!(
        entries.len(),
        n_schema + n_sm + n_rule,
        "条目数 != 交付契约文件数"
    );
    let reg = yaml_value(contracts::registry(), "registry");
    assert_eq!(
        reg["contract_count"].as_u64().unwrap_or(0) as usize,
        entries.len(),
        "contract_count 字段与实际条目数不符"
    );
    let by_kind = |kind: &str| {
        entries
            .iter()
            .filter(|e| e["kind"].as_str() == Some(kind))
            .count()
    };
    assert_eq!(by_kind("schema"), n_schema);
    assert_eq!(by_kind("state_machine"), n_sm);
    assert_eq!(by_kind("rule"), n_rule);
}

#[test]
fn schema_entries_map_bidirectionally_to_real_ids() {
    let real_ids: HashSet<String> = schemas().into_iter().map(|s| s.id).collect();
    let entries = registry_entries();
    let declared: HashSet<String> = entries
        .iter()
        .filter(|e| e["kind"].as_str() == Some("schema"))
        .map(|e| e["schema_uri"].as_str().unwrap_or_default().to_string())
        .collect();
    // 每条 schema 条目的 schema_uri 必须命中真实 $id（防空/幻影 registry）。
    for uri in &declared {
        assert!(
            real_ids.contains(uri),
            "registry schema_uri 无对应真实 $id: {uri}"
        );
    }
    // 反向：每份真实 $id 都必须被登记（防漏登记）。
    for id in &real_ids {
        assert!(declared.contains(id), "真实 $id 未登记进 registry: {id}");
    }
    assert_eq!(
        declared.len(),
        real_ids.len(),
        "schema 条目与真实 $id 数量不等"
    );
}

#[test]
fn every_entry_file_exists_and_hash_recomputes() {
    let root = contracts_root();
    for entry in registry_entries() {
        let rel = entry["file"].as_str().unwrap_or_default();
        let path = root.join(rel);
        assert!(path.is_file(), "registry file 不存在: {rel}");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("读 {rel} 失败: {e}"));
        let recomputed = ContentDigest::of_bytes(&bytes).to_hex();
        let recorded = entry["schema_hash"]["value"].as_str().unwrap_or_default();
        assert_eq!(
            recorded, recomputed,
            "schema_hash 与文件字节 SHA-256 不符（哈希须可重算，§12⑤）: {rel}"
        );
        assert_eq!(entry["schema_hash"]["algorithm"].as_str(), Some("SHA-256"));
    }
}

#[test]
fn logical_alias_records_plan_short_names() {
    // D2：真名 schema 记 §4 短名映射（identity→object-identity / hash→content-hash /
    // aggregation-result→aggregation-decision）。
    let entries = registry_entries();
    let alias_of = |id: &str| -> Option<String> {
        entries
            .iter()
            .find(|e| e["contract_id"].as_str() == Some(id))
            .and_then(|e| e["logical_alias"].as_str())
            .map(str::to_string)
    };
    assert_eq!(alias_of("object-identity").as_deref(), Some("identity"));
    assert_eq!(alias_of("content-hash").as_deref(), Some("hash"));
    assert_eq!(
        alias_of("aggregation-decision").as_deref(),
        Some("aggregation-result")
    );
}

#[test]
fn draft_skeletons_are_flagged() {
    // D1：8 份最小骨架须标 lifecycle_status=DRAFT + blocked_on_spec=true（不伪造领域字段）。
    let entries = registry_entries();
    let blocked: HashSet<&str> = entries
        .iter()
        .filter(|e| e["blocked_on_spec"].as_bool() == Some(true))
        .filter_map(|e| e["contract_id"].as_str())
        .collect();
    let skeletons = [
        "project",
        "model-set",
        "model",
        "semantic-definition",
        "semantic-context",
        "baseline",
        "coverage",
        "adequacy",
    ];
    for name in skeletons {
        assert!(
            blocked.contains(name),
            "{name}: 骨架未标 blocked_on_spec=true"
        );
    }
    assert_eq!(blocked.len(), 8, "blocked_on_spec 条目应恰为 8 份骨架");
}
