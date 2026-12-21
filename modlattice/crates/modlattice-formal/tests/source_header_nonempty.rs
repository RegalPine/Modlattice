//! 溯源头非空断言：30 份契约（19 schema + 5 SM + 5 rule + 1 registry）均带非空来源。
//!
//! 规范来源：MLT-PLAN-FV-001 §5 FVP2-06 + §14 溯源纪律。JSON Schema 用保留自定义键
//! `x-source-spec` / `x-source-clause`；YAML 用顶层 `source_spec` / `source_clause`。
//! 「条款号原文真实」属执行期 spot-check（贴 FVP2-evidence.md），本自动化仅锁「全非空」，
//! 不建第二门禁脚本（避免误伤全仓 grep 判据）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use modlattice_formal::contracts;
use serde_json::Value;
use support::{schemas, yaml_value};

fn nonempty(v: &Value, key: &str, label: &str) {
    let s = v
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("{label}: 缺 {key}"));
    assert!(!s.trim().is_empty(), "{label}: {key} 为空");
}

#[test]
fn schemas_carry_nonempty_source_header() {
    for s in schemas() {
        nonempty(&s.value, "x-source-spec", s.name);
        nonempty(&s.value, "x-source-clause", s.name);
    }
}

#[test]
fn yaml_assets_carry_nonempty_source_header() {
    for sm in contracts::state_machines() {
        let v = yaml_value(sm.content, sm.name);
        nonempty(&v, "source_spec", sm.name);
        nonempty(&v, "source_clause", sm.name);
    }
    for r in contracts::rules() {
        let v = yaml_value(r.content, r.name);
        nonempty(&v, "source_spec", r.name);
        nonempty(&v, "source_clause", r.name);
    }
    let reg = yaml_value(contracts::registry(), "registry");
    nonempty(&reg, "source_spec", "registry");
    nonempty(&reg, "source_clause", "registry");
}
