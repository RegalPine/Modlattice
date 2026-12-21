//! 严格拒未知字段（`additionalProperties:false`）全量断言 + 变异对照。
//!
//! 规范来源：MLT-FV-CORE-REVIEW-002 §4.2「顶层 additionalProperties:false」+ MLT-PLAN-FV-001
//! §5 FVP2-03「严格拒未知字段」。变异（§12③）：删去某份的 `additionalProperties:false` →
//! 同一未知字段夹具转「被接受」，证明该关键字确为拒识的因（而非别处顺带拦下）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use support::{compile, example_files, load_json, registry_for, schemas};

const PROBE: &str = "__fvp2_unknown_probe__";

/// 取每份 schema 的首个 valid 夹具，注入未知顶层字段后编译校验，返回「是否被拒」。
fn rejects_unknown_field(
    schema_value: &Value,
    base_instance: &Value,
    registry: &jsonschema::Registry<'_>,
) -> bool {
    let validator = compile(registry, schema_value).unwrap_or_else(|e| panic!("编译失败: {e}"));
    let mut injected = base_instance.clone();
    if let Value::Object(map) = &mut injected {
        map.insert(PROBE.to_string(), json!(true));
    }
    !validator.is_valid(&injected)
}

#[test]
fn every_schema_rejects_unknown_top_level_field() {
    let loaded = schemas();
    let registry = registry_for(&loaded);
    for s in &loaded {
        let base = load_json(
            &example_files(s.name, "valid")
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("{}: 无 valid 夹具", s.name)),
        );
        assert!(
            rejects_unknown_field(&s.value, &base, &registry),
            "{}: 未知顶层字段未被拒（additionalProperties:false 缺效）",
            s.name
        );
    }
}

#[test]
fn mutation_removing_additional_properties_flips_result() {
    // 变异：把 object-identity 的顶层 additionalProperties:false 关掉，未知字段必须转为「被接受」。
    let loaded = schemas();
    let registry = registry_for(&loaded);
    let target = loaded
        .iter()
        .find(|s| s.name == "object-identity")
        .expect("object-identity 存在");
    let base = load_json(
        &example_files("object-identity", "valid")
            .into_iter()
            .next()
            .expect("valid"),
    );

    assert!(
        rejects_unknown_field(&target.value, &base, &registry),
        "前置：原 schema 应拒未知字段"
    );

    let mut loosened = target.value.clone();
    loosened
        .as_object_mut()
        .expect("object-identity 是对象")
        .insert("additionalProperties".to_string(), json!(true));
    assert!(
        !rejects_unknown_field(&loosened, &base, &registry),
        "变异未翻转：去掉 additionalProperties:false 后仍拒未知字段，说明拒识另有其因"
    );
}
