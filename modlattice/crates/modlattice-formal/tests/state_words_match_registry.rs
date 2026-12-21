//! 状态机 states ↔ state-registry namespace 集合相等（三处单一真源）。
//!
//! 规范来源：MLT-PLAN-FV-001 §5 FVP2-04「states 逐字 = state-registry 对应 namespace」+
//! §1.3「只用三套划域状态词」；权威登记 docs/fv/registries/state-registry.yaml（FVP2-07 补齐
//! fv_formal_property / fv_proof_obligation / fv_proof_evidence 三 namespace）。
//! 变异（§12③）：向某台混入平台执行态 `TIMED_OUT` → 集合不再相等，必须被测为红。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::BTreeSet;

use modlattice_formal::contracts;
use serde_json::Value;
use support::yaml_value;

/// 状态机叶子名 → state-registry namespace 键（权威 keying，逐台锁定）。
const MACHINE_TO_NAMESPACE: &[(&str, &str)] = &[
    ("formal-property", "fv_formal_property"),
    ("proof-obligation", "fv_proof_obligation"),
    ("verification-task", "fv_verification_task"),
    ("verification-attempt", "fv_verification_attempt"),
    ("proof-evidence", "fv_proof_evidence"),
];

fn state_registry() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../docs/fv/registries/state-registry.yaml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读 state-registry 失败 {}: {e}", path.display()));
    yaml_value(&text, "state-registry")
}

fn namespace_values(reg: &Value, ns: &str) -> BTreeSet<String> {
    reg["namespaces"]
        .get(ns)
        .unwrap_or_else(|| panic!("state-registry 缺 namespace {ns}"))
        .get("values")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("namespace {ns} 缺 values"))
        .iter()
        .map(|v| {
            v.as_str()
                .unwrap_or_else(|| panic!("{ns} 值非字符串"))
                .to_string()
        })
        .collect()
}

fn sm_states(v: &Value) -> BTreeSet<String> {
    v["state_machine"]["states"]
        .as_array()
        .unwrap_or_else(|| panic!("SM 缺 states 数组"))
        .iter()
        .map(|s| {
            s.as_str()
                .unwrap_or_else(|| panic!("SM state 非字符串"))
                .to_string()
        })
        .collect()
}

#[test]
fn state_machine_states_equal_registry_namespace() {
    let reg = state_registry();
    let sms = contracts::state_machines();
    assert_eq!(sms.len(), 5);
    for (name, ns) in MACHINE_TO_NAMESPACE {
        let sm = sms
            .iter()
            .find(|s| s.name == *name)
            .unwrap_or_else(|| panic!("缺 SM {name}"));
        let v = yaml_value(sm.content, sm.name);
        let got = sm_states(&v);
        let want = namespace_values(&reg, ns);
        assert_eq!(got, want, "{name}.states != state-registry.{ns}.values");
    }
}

#[test]
fn mutation_platform_state_leak_is_caught() {
    // 变异：往 formal-property 的 states 混入平台执行态 TIMED_OUT（fv 词表内不存在）→ 必红。
    let reg = state_registry();
    let sm = contracts::state_machines()
        .into_iter()
        .find(|s| s.name == "formal-property")
        .expect("formal-property 存在");
    let mut v = yaml_value(sm.content, sm.name);
    v["state_machine"]["states"]
        .as_array_mut()
        .expect("states 是数组")
        .push(Value::String("TIMED_OUT".to_string()));
    let got = sm_states(&v);
    let want = namespace_values(&reg, "fv_formal_property");
    assert_ne!(
        got, want,
        "混入平台态 TIMED_OUT 后仍与 registry 相等——检查未真正比对集合"
    );
}
