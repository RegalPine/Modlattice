//! `$ref` 闭包与图无环断言。
//!
//! 规范来源：MLT-PLAN-FV-001 §5 FVP2-04「$id 建 Registry 后逐份 build 断言无未解析 $ref」；
//! 引用策略依计划 D4「跨文件引用一律绝对 $id」；jsonschema 0.49 `build` 期解析外部 $ref。
//!
//! 反装饰性：正向「全 registry 下每份可编译」+ 变异「$ref 指向不存在 $id 必编译失败」双向对照，
//! 证明 $ref 真被解析（否则闭包测试会恒绿假通过）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::Value;
use std::collections::{HashMap, HashSet};
use support::{compile, registry_for, schemas};

const BASE: &str = "https://schemas.modlattice.dev/formal-verification/";

/// 递归收集一个 schema 文档里指向外部（绝对 $id，非 `#/$defs`、非自身）的引用目标。
fn collect_external_refs(value: &Value, own_id: &str, out: &mut HashSet<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(r)) = map.get("$ref")
                && r.starts_with(BASE)
                && r != own_id
            {
                out.insert(r.clone());
            }
            for v in map.values() {
                collect_external_refs(v, own_id, out);
            }
        }
        Value::Array(items) => {
            for v in items {
                collect_external_refs(v, own_id, out);
            }
        }
        _ => {}
    }
}

/// 递归把外部 $ref 目标改写为 `new_id`（模拟悬空引用）。
fn rewrite_external_refs(value: &mut Value, own_id: &str, new_id: &str) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(r)) = map.get_mut("$ref")
                && r.starts_with(BASE)
                && r != own_id
            {
                *r = new_id.to_string();
            }
            for v in map.values_mut() {
                rewrite_external_refs(v, own_id, new_id);
            }
        }
        Value::Array(items) => {
            for v in items {
                rewrite_external_refs(v, own_id, new_id);
            }
        }
        _ => {}
    }
}

#[test]
fn every_schema_compiles_with_absorbed_registry() {
    // 计划 D4：绝对 $id 互引；全 registry 下 19 份顶层 schema 必须全部可编译（无未解析 $ref）。
    let loaded = schemas();
    let registry = registry_for(&loaded);
    for s in &loaded {
        let result = compile(&registry, &s.value);
        assert!(
            result.is_ok(),
            "{}: 编译失败（疑似悬空 $ref）: {:?}",
            s.name,
            result.err()
        );
    }
}

#[test]
fn ref_graph_is_acyclic() {
    // 外部 $ref 图必须无环：formal-property→common 单向，common 不回指业务对象。
    let loaded = schemas();
    let ids: HashSet<String> = loaded.iter().map(|s| s.id.clone()).collect();
    let mut edges: HashMap<String, Vec<String>> = HashMap::new();
    for s in &loaded {
        let mut refs = HashSet::new();
        collect_external_refs(&s.value, &s.id, &mut refs);
        // 外部引用必须命中已知 $id（否则闭包断裂）。
        for r in &refs {
            assert!(ids.contains(r), "{}: 悬空 $ref {r}", s.name);
        }
        let known: Vec<String> = refs.into_iter().filter(|r| ids.contains(r)).collect();
        edges.insert(s.id.clone(), known);
    }
    // DFS 三色判环。
    let mut color: HashMap<String, u8> = HashMap::new();
    for id in &ids {
        if color.get(id).copied().unwrap_or(0) == 0 {
            detect_cycle(id, &edges, &mut color);
        }
    }
}

fn detect_cycle(id: &str, edges: &HashMap<String, Vec<String>>, color: &mut HashMap<String, u8>) {
    color.insert(id.to_string(), 1); // 灰：访问中
    if let Some(nexts) = edges.get(id) {
        for n in nexts {
            match color.get(n.as_str()).copied().unwrap_or(0) {
                1 => panic!("$ref 图存在环: {id} -> {n}"),
                0 => detect_cycle(n.as_str(), edges, color),
                _ => {} // 黑：已完成
            }
        }
    }
    color.insert(id.to_string(), 2); // 黑
}

#[test]
fn dangling_ref_must_fail_compile() {
    // 变异用例（§12③）：把某份的外部 $ref 改指向不存在 $id → 编译必须失败（证明闭包真生效）。
    let loaded = schemas();
    let registry = registry_for(&loaded);
    let target = loaded
        .iter()
        .find(|s| s.name == "object-version")
        .expect("object-version 存在");
    let mut mutated = target.value.clone();
    let bogus = format!("{BASE}common/does-not-exist/1.0.0");
    rewrite_external_refs(&mut mutated, &target.id, &bogus);
    let result = compile(&registry, &mutated);
    assert!(
        result.is_err(),
        "悬空 $ref 竟然编译通过——$ref 未被真正解析，闭包测试会假通过"
    );
}
