//! 11 份 YAML（5 状态机 + 5 规则 + 1 registry）必须可被机器解析。
//!
//! 规范来源：MLT-FV-CORE-REVIEW-002 §5.1（状态机 YAML 形制）/ §6.2（mapping_rule 形制）/
//! §7（aggregation_policy 形制）；MLT-PLAN-FV-001 §5 FVP2-04「YAML 单一真源」。
//! 解析目标用 `serde_json::Value`（与 registry_index / state_words 测试同源）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use modlattice_formal::contracts;
use serde_json::Value;
use support::yaml_value;

#[test]
fn state_machines_parse() {
    let sms = contracts::state_machines();
    assert_eq!(sms.len(), 5, "应有 5 份状态机 YAML");
    for sm in sms {
        let v: Value = yaml_value(sm.content, sm.name);
        assert!(
            v.get("state_machine")
                .and_then(|m| m.get("states"))
                .is_some(),
            "{}: 缺 state_machine.states",
            sm.name
        );
    }
}

#[test]
fn rules_parse() {
    let rs = contracts::rules();
    assert_eq!(rs.len(), 5, "应有 5 份规则 YAML");
    for r in rs {
        let v: Value = yaml_value(r.content, r.name);
        // 规则文件按类别或含 mapping_rule_set（result-mapping）或含 aggregation_policy（aggregation）。
        assert!(
            v.get("mapping_rule_set").is_some() || v.get("aggregation_policy").is_some(),
            "{}: 既无 mapping_rule_set 也无 aggregation_policy",
            r.name
        );
    }
}

#[test]
fn registry_parses() {
    let v: Value = yaml_value(contracts::registry(), "registry");
    assert!(
        v.get("contracts").and_then(Value::as_array).is_some(),
        "registry 缺 contracts 数组"
    );
}
