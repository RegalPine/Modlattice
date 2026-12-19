//! 生命周期转换矩阵（MLT-IMPL-04 §12、§16 第 10~12 条）。
//!
//! 覆盖计划 F3 测试项「生命周期全合法/非法转换矩阵」。词表与执行状态词表的隔离
//! 由 `crates/modlattice-runtime/tests/architecture.rs` 的跨词表断言负责。
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use modlattice_kernel::error::{ErrorCategory, code};
use modlattice_model::{ModelName, ModelStatus};

/// §12 状态转换图的允许边（与 `ModelStatus::allowed_targets` 逐边对照）。
const ALLOWED: [(&str, &str); 8] = [
    ("DRAFT", "VALIDATING"),
    ("VALIDATING", "DRAFT"),
    ("VALIDATING", "VALID"),
    ("VALID", "PUBLISHED"),
    ("VALID", "DRAFT"),
    ("PUBLISHED", "DEPRECATED"),
    ("PUBLISHED", "ARCHIVED"),
    ("DEPRECATED", "ARCHIVED"),
];

fn status_of(text: &str) -> ModelStatus {
    ModelStatus::ALL
        .iter()
        .copied()
        .find(|status| status.as_str() == text)
        .unwrap()
}

#[test]
fn the_vocabulary_is_exactly_the_six_documented_states() {
    let names: Vec<&str> = ModelStatus::ALL
        .iter()
        .copied()
        .map(ModelStatus::as_str)
        .collect();
    assert_eq!(
        names,
        vec![
            "DRAFT",
            "VALIDATING",
            "VALID",
            "PUBLISHED",
            "DEPRECATED",
            "ARCHIVED"
        ]
    );
    assert_eq!(ModelStatus::initial(), ModelStatus::Draft);
    assert_eq!(status_of("ARCHIVED"), ModelStatus::Archived);
    assert_eq!(ModelStatus::Archived.to_string(), "ARCHIVED");
}

#[test]
fn every_pair_is_either_allowed_or_refused_with_one_voice() {
    let mut allowed_edges = 0usize;
    for from in ModelStatus::ALL {
        for target in ModelStatus::ALL {
            let listed = from.allowed_targets().contains(&target);
            let decided = from.can_transition_to(target);
            let typed = from.transition_to(target).is_ok();
            assert_eq!(listed, decided, "{from}→{target} 两处判定不一致");
            assert_eq!(decided, typed, "{from}→{target} 表与入口不一致");

            if from == target {
                // 自环一律视为非法：状态转换必须由领域操作执行，不存在「原地转换」。
                assert!(!decided, "{from} 不得转换到自身");
                continue;
            }
            if decided {
                allowed_edges += 1;
            } else {
                let error = from.transition_to(target).unwrap_err();
                assert_eq!(error.category, ErrorCategory::Conflict);
                assert_eq!(error.code, code::INVALID_STATE);
                assert!(
                    error.message.contains(from.as_str())
                        && error.message.contains(target.as_str()),
                    "拒绝理由必须同时点出两个状态：{}",
                    error.message
                );
            }
        }
    }
    assert_eq!(allowed_edges, ALLOWED.len(), "允许边数与 §12 图不符");
}

#[test]
fn the_allowed_edge_set_matches_the_documented_diagram() {
    let observed: Vec<(String, String)> = ModelStatus::ALL
        .iter()
        .flat_map(|from| {
            from.allowed_targets()
                .iter()
                .map(move |target| (from.as_str().to_string(), target.as_str().to_string()))
        })
        .collect();
    let expected: Vec<(String, String)> = ALLOWED
        .iter()
        .map(|(from, target)| ((*from).to_string(), (*target).to_string()))
        .collect();
    assert_eq!(observed, expected);

    // §12 图里没有 PUBLISHED→DRAFT：已发布资产不留「静默取消发布」通道。
    assert!(!ModelStatus::Published.can_transition_to(ModelStatus::Draft));
    // 归档是唯一的终态。
    assert!(ModelStatus::Archived.is_terminal());
    for status in ModelStatus::ALL {
        assert_eq!(
            status.is_terminal(),
            status.allowed_targets().is_empty(),
            "{status} 的终态判定与出边不符"
        );
    }
}

#[test]
fn an_illegal_transition_leaves_the_model_completely_untouched() {
    let mut model = draft_model();
    let before = (
        model.status(),
        model.metadata().updated_at(),
        model.metadata().updated_by(),
        model.digest().unwrap(),
    );

    let error = model
        .transition_to(ModelStatus::Published, stamp(10))
        .unwrap_err();
    assert_eq!(error.code, code::INVALID_STATE);
    assert_eq!(error.path.as_deref(), Some("$.metadata.status"));

    assert_eq!(
        (
            model.status(),
            model.metadata().updated_at(),
            model.metadata().updated_by(),
            model.digest().unwrap()
        ),
        before,
        "§12：非法转换不得留下任何部分修改"
    );
}

#[test]
fn the_only_way_to_move_state_is_a_domain_operation() {
    let mut model = draft_model();
    assert_eq!(model.status(), ModelStatus::Draft);
    assert!(model.is_editable());

    // 正向：沿 §12 的边逐步推进，每一步都由领域操作完成并推进审计时间线。
    model
        .transition_to(ModelStatus::Validating, stamp(9))
        .unwrap();
    assert_eq!(model.metadata().updated_at(), stamp(9).at());
    model.transition_to(ModelStatus::Valid, stamp(10)).unwrap();
    assert!(
        model.is_editable(),
        "VALID 仍可继续演进（新修订使验证结论失效）"
    );
    model
        .transition_to(ModelStatus::Published, stamp(11))
        .unwrap();
    model
        .transition_to(ModelStatus::Deprecated, stamp(12))
        .unwrap();
    model
        .transition_to(ModelStatus::Archived, stamp(13))
        .unwrap();
    assert!(!model.is_editable());
}

#[test]
fn frozen_states_refuse_every_content_bearing_operation() {
    let mut model = draft_model();
    model
        .transition_to(ModelStatus::Validating, stamp(9))
        .unwrap();
    // 验证进行中：改内容与改名都会让验证对象失配，一律拒绝。
    assert!(!model.is_editable());
    assert_eq!(
        model
            .rename(ModelName::new("验证中改名").unwrap(), stamp(10))
            .unwrap_err()
            .code,
        code::INVALID_STATE
    );
    assert!(
        model
            .replace_content(content_of("2.0.0"), stamp(10))
            .is_err()
    );
    assert!(model.revise(None, "验证中修订", stamp(10)).is_err());

    // 回到 DRAFT 后同样的操作全部可用（§12 的 VALID→DRAFT 边正是为此保留）。
    model.transition_to(ModelStatus::Draft, stamp(11)).unwrap();
    model
        .rename(ModelName::new("验证中改名").unwrap(), stamp(12))
        .unwrap();
    model
        .replace_content(content_of("2.0.0"), stamp(13))
        .unwrap();
    assert!(model.revise(None, "回到草稿后修订", stamp(14)).is_ok());
}

#[test]
fn state_is_persisted_and_reread_through_the_domain_operation_only() {
    let mut model = draft_model();
    model
        .transition_to(ModelStatus::Validating, stamp(9))
        .unwrap();
    model.transition_to(ModelStatus::Valid, stamp(10)).unwrap();

    let value = serde_json::to_value(&model).unwrap();
    assert_eq!(value["metadata"]["status"], serde_json::json!("VALID"));
    let back: modlattice_model::Model = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(back.status(), ModelStatus::Valid);
    assert_eq!(back.identity(), model.identity());

    // 序列化通道可以带回一个历史状态，但不能带回运行态字段。
    let mut tampered = value.as_object().unwrap().clone();
    tampered.insert(
        "validated_at".into(),
        serde_json::json!("2026-12-19T10:00:00.000000Z"),
    );
    assert!(
        serde_json::from_value::<modlattice_model::Model>(serde_json::Value::Object(tampered))
            .is_err()
    );
}
