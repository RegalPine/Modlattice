//! FVP3-01 Registry + Schema Validator 的真断言测试。
//!
//! 规范来源：MLT-PLAN-FV-001 §6 FVP3-01「加载 FVP2 全部契约；未知契约 ID 报错；
//! 负例带字段路径」；哈希自证口径对齐 MLT-FV-CORE-IMPL-005 §8.3 + §12⑤；
//! 双向对照对齐 §12②。判定用权威引擎 jsonschema 0.49（`default-features=false`）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::BTreeSet;

use modlattice_formal::contracts;
use modlattice_formal::registry::RegistryError;
use modlattice_formal::registry::{ContractKind, ContractRegistry};
use modlattice_formal::validation::CompiledContracts;
use serde_json::Value;
use support::{example_files, load_json};

#[test]
fn registry_loads_all_contracts_and_kinds_split() {
    // 加载 29 条；自述 contract_count == 实际条目数（防「空/漏登记假通过」）。
    let reg = ContractRegistry::load().expect("registry 应可加载");
    assert_eq!(reg.len(), 29, "registry 条目数应为 29");
    assert_eq!(
        reg.declared_count(),
        reg.len(),
        "contract_count 自述与实际条目数漂移"
    );
    assert_eq!(reg.entries_of_kind(ContractKind::Schema).len(), 19);
    assert_eq!(reg.entries_of_kind(ContractKind::StateMachine).len(), 5);
    assert_eq!(reg.entries_of_kind(ContractKind::Rule).len(), 5);
    // contract_id 唯一。
    let ids: BTreeSet<&str> = reg
        .entries()
        .iter()
        .map(|e| e.contract_id.as_str())
        .collect();
    assert_eq!(ids.len(), 29, "contract_id 存在重复");
}

#[test]
fn registry_hashes_recompute_from_embedded_bytes() {
    // §12⑤ 哈希不自证：全部 29 条 schema_hash 须与嵌入字节重算的 SHA-256 一致。
    let reg = ContractRegistry::load().expect("registry 应可加载");
    let verified = reg.verify_hashes().expect("全部哈希应可重算且相符");
    assert_eq!(verified, 29, "应核验 29 条哈希");
    for entry in reg.entries() {
        assert_eq!(
            entry.hash_algorithm, "SHA-256",
            "{}: 算法非 SHA-256",
            entry.contract_id
        );
    }
}

#[test]
fn compiled_contracts_covers_all_schemas() {
    let cc = CompiledContracts::compile().expect("19 份 Schema 应可编译");
    assert_eq!(cc.len(), 19, "应编译 19 份 Schema");
    // 每个 schema 叶子名都应有校验器。
    for cf in contracts::schemas() {
        assert!(cc.contains(cf.name), "{}: 缺预编译 Validator", cf.name);
    }
}

#[test]
fn unknown_contract_id_is_rejected() {
    // 变异/负例：未知契约 ID 必须报错（§12③ 反「恒通过」）。
    let cc = CompiledContracts::compile().expect("编译应成功");
    let bogus = Value::Object(Default::default());
    let err = cc
        .validate("no-such-contract", &bogus)
        .expect_err("未知契约 ID 必须报错");
    assert!(
        matches!(err, RegistryError::UnknownContractId(ref id) if id == "no-such-contract"),
        "应返回 UnknownContractId，实际: {err:?}"
    );
    // 状态机契约 ID 不是 Schema，也应被拒。
    assert!(
        cc.validator("formal-property-state-machine").is_err(),
        "状态机 ID 不应有 Schema Validator"
    );
}

#[test]
fn valid_examples_pass_via_compiled_contracts() {
    let cc = CompiledContracts::compile().expect("编译应成功");
    let mut checked = 0usize;
    for cf in contracts::schemas() {
        for path in example_files(cf.name, "valid") {
            let instance = load_json(&path);
            let report = cc
                .validate(cf.name, &instance)
                .expect("schema 契约 ID 应有效");
            assert!(
                report.ok,
                "{}: 合法夹具被误拒 {} -> {:?}",
                cf.name,
                path.display(),
                report
                    .diagnostics
                    .iter()
                    .map(|d| d.message.clone())
                    .collect::<Vec<_>>()
            );
            checked += 1;
        }
    }
    assert_eq!(
        checked, 19,
        "每份 schema 至少 1 份 valid 夹具经 CompiledContracts 通过"
    );
}

#[test]
fn invalid_examples_are_rejected_with_field_path() {
    // 双向对照 + 负例带字段路径（FVP3-01）。
    let cc = CompiledContracts::compile().expect("编译应成功");
    let mut checked = 0usize;
    let mut any_nonempty_path = false;
    for cf in contracts::schemas() {
        for path in example_files(cf.name, "invalid") {
            let instance = load_json(&path);
            let report = cc
                .validate(cf.name, &instance)
                .expect("schema 契约 ID 应有效");
            assert!(
                !report.ok,
                "{}: 非法夹具未被拒（假通过）{}",
                cf.name,
                path.display()
            );
            assert!(
                !report.diagnostics.is_empty(),
                "{}: 负例应产出诊断",
                cf.name
            );
            for d in &report.diagnostics {
                assert!(!d.message.is_empty(), "{}: 诊断消息不应为空", cf.name);
                if !d.field_path.is_empty() {
                    any_nonempty_path = true;
                }
            }
            checked += 1;
        }
    }
    assert_eq!(
        checked, 19,
        "每份 schema 至少 1 份 invalid 夹具经 CompiledContracts 被拒"
    );
    assert!(
        any_nonempty_path,
        "至少一条负例诊断应带非空 JSON-Pointer 字段路径（FVP3-01 判据）"
    );
}
