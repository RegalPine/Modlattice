//! MDP6-01 FSIR 核心类型测试（MLT-MODEL-POC-13 §3、§3.2）。
//!
//! **判据**：
//! - 摘要口径唯一且稳定：同输入两次 `canonical::digest` 相同（ADR-017，承接 §14）；
//! - 身份不依赖名称：源引用只用 `ModelId`/`RevisionId`（无「从名称构造身份」入口）；
//! - 缺口显式登记：空描述缺口构造失败（禁静默补全）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::canonical;
use modlattice_model::{
    EntityId, FormalSemanticModel, ModelId, RevisionId, SemanticEntity, SemanticGap, SemanticType,
    SemanticTypeKind, SourceModelReference,
};

fn entity_id(index: u32) -> EntityId {
    EntityId::parse(&format!("{index:08x}-0000-4000-8000-000000000f00")).unwrap()
}

fn model_id(index: u32) -> ModelId {
    ModelId::parse(&format!("{index:08x}-0000-4000-8000-000000000000")).unwrap()
}

fn revision_id(index: u32) -> RevisionId {
    RevisionId::parse(&format!("{index:08x}-0000-4000-8000-000000000e00")).unwrap()
}

/// 构造两份逐字段相同、身份确定的模型（`now_v7` 会引入随机 id，故手工覆写为定值）。
fn deterministic_model() -> FormalSemanticModel {
    let mut model = FormalSemanticModel::new(
        vec![SourceModelReference {
            model_id: model_id(1),
            revision_id: revision_id(7),
        }],
        "1.0.0",
    );
    model.formal_model_id = entity_id(1);
    model.type_definitions = vec![SemanticType {
        type_id: entity_id(10),
        kind: SemanticTypeKind::Record,
        name: "Order".to_string(),
        native_type_ref: Some("uml.class".to_string()),
    }];
    model.entities = vec![
        SemanticEntity::new(
            entity_id(20),
            entity_id(10),
            serde_json::json!({ "total": 100 }),
            vec!["element-a".to_string()],
        )
        .unwrap(),
    ];
    model
}

#[test]
fn canonical_digest_is_stable_for_identical_input() {
    let model = deterministic_model();
    let value = model.to_value().unwrap();
    let left = canonical::digest(&value).unwrap();
    let right = canonical::digest(&value).unwrap();
    assert_eq!(left, right, "同一 FSIR 两次摘要必须一致（ADR-017）");
}

#[test]
fn semantic_entity_rejects_non_object_properties() {
    // 属性必须是 JSON 对象（与 ModelElement 同纪律）。
    assert!(
        SemanticEntity::new(
            entity_id(1),
            entity_id(2),
            serde_json::json!(42),
            Vec::new()
        )
        .is_err(),
        "标量属性必须被拒"
    );
    assert!(
        SemanticEntity::new(
            entity_id(1),
            entity_id(2),
            serde_json::json!([]),
            Vec::new()
        )
        .is_err(),
        "数组属性必须被拒"
    );
}

#[test]
fn gap_requires_non_empty_description() {
    use modlattice_model::GapCause;
    // 空/空白描述不得冒充登记（零静默丢弃闸）。
    assert!(
        SemanticGap::new("behavior", GapCause::SemanticAmbiguity, "", Vec::new()).is_none(),
        "空描述缺口应构造失败"
    );
    assert!(
        SemanticGap::new("behavior", GapCause::SemanticAmbiguity, "   ", Vec::new()).is_none(),
        "空白描述等同缺失"
    );
    assert!(
        SemanticGap::new(
            "behavior",
            GapCause::SemanticAmbiguity,
            "并行 Token 未表达",
            Vec::new()
        )
        .is_some()
    );
}

#[test]
fn model_has_gaps_reflects_registered_gaps() {
    use modlattice_model::GapCause;
    let mut model = deterministic_model();
    assert!(!model.has_gaps(), "初始无缺口");
    let gap = SemanticGap::new(
        "behavior",
        GapCause::BackendLimitation,
        "缺 tlc",
        Vec::new(),
    )
    .expect("合法缺口");
    model.gaps.push(gap);
    assert!(model.has_gaps(), "登记缺口后应为真");
}
