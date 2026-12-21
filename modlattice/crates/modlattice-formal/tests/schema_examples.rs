//! 正负例夹具真断言：每份 schema 的 valid 件必须通过、invalid 件必须被拒。
//!
//! 规范来源：MLT-PLAN-FV-001 §5 FVP2-05 + §12②「双向对照」；违规类型对齐
//! MLT-FV-CORE-IMPL-001 §7 与 MLT-FV-CORE-IMPL-002 :843-872 / IMPL-005 :815-834。
//! 判定用权威引擎 jsonschema 0.49（`default-features=false`：pattern 生效、format 不生效，
//! 故时间/哈希负例靠显式 pattern 真正被拒，非注解假通过）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::{compile, example_files, load_json, registry_for, schemas};

#[test]
fn valid_examples_are_accepted() {
    let loaded = schemas();
    let registry = registry_for(&loaded);
    let mut checked = 0usize;
    for s in &loaded {
        let validator =
            compile(&registry, &s.value).unwrap_or_else(|e| panic!("{}: 编译失败: {e}", s.name));
        for path in example_files(s.name, "valid") {
            let instance = load_json(&path);
            assert!(
                validator.is_valid(&instance),
                "{}: 合法夹具被误拒 {} -> {:?}",
                s.name,
                path.display(),
                validator
                    .iter_errors(&instance)
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
            );
            checked += 1;
        }
    }
    assert_eq!(
        checked,
        loaded.len(),
        "每份 schema 至少应有 1 份 valid 夹具"
    );
}

#[test]
fn invalid_examples_are_rejected() {
    let loaded = schemas();
    let registry = registry_for(&loaded);
    let mut checked = 0usize;
    for s in &loaded {
        let validator =
            compile(&registry, &s.value).unwrap_or_else(|e| panic!("{}: 编译失败: {e}", s.name));
        for path in example_files(s.name, "invalid") {
            let instance = load_json(&path);
            let errors: Vec<String> = validator
                .iter_errors(&instance)
                .map(|e| e.to_string())
                .collect();
            assert!(
                !errors.is_empty(),
                "{}: 非法夹具未被拒（假通过）{}",
                s.name,
                path.display()
            );
            checked += 1;
        }
    }
    assert_eq!(
        checked,
        loaded.len(),
        "每份 schema 至少应有 1 份 invalid 夹具"
    );
}

#[test]
fn each_schema_has_both_directions() {
    // §12②：双向对照——每份必须同时存在 valid 与 invalid 夹具（缺一即反装饰性不达标）。
    for s in schemas() {
        assert!(
            !example_files(s.name, "valid").is_empty(),
            "{}: 缺 valid 夹具",
            s.name
        );
        assert!(
            !example_files(s.name, "invalid").is_empty(),
            "{}: 缺 invalid 夹具",
            s.name
        );
    }
}
