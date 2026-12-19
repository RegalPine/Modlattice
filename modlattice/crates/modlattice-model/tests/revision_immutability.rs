//! 修订不可原地改（MLT-IMPL-04 §8、§8.1、§16 第 5 条）。
//!
//! 覆盖计划 F3 测试项「Revision 不可原地改」。类型层的「无 `&mut self` 入口」由
//! `ModelRevision` 文档结构中的 `compile_fail` 文档测试给出编译期证据，本文件补齐
//! **快照语义**与**序号/基线配对不变量**的运行时证据。
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use modlattice_model::{
    AuditStamp, Model, ModelName, ModelRevision, ModelStatus, ModelTypeKey, RevisionNumber,
    RevisionRestore, Slug,
};

#[test]
fn a_revision_is_a_snapshot_that_later_edits_cannot_reach() {
    let mut model = draft_model();
    let frozen = first_revision(&model);
    let digest_before = frozen.content_digest();
    let summary_before = frozen.change_summary().to_string();

    // 模型继续演进：修订记录必须停留在发布时刻的内容状态。
    model
        .replace_content(
            content_with(
                "1.0.0",
                serde_json::json!({ "elements": [{ "name": "新元素" }] }),
            ),
            stamp(10),
        )
        .unwrap();

    assert_eq!(
        frozen.content_digest(),
        digest_before,
        "§8：修订创建后不可修改"
    );
    assert_eq!(frozen.change_summary(), summary_before);
    frozen.verify_digest().unwrap();
    assert_ne!(
        model.digest().unwrap(),
        digest_before,
        "当前内容已前进，与历史修订分道"
    );
}

#[test]
fn successors_number_up_and_keep_the_base_chain() {
    let model = draft_model();
    let first = first_revision(&model);
    assert_eq!(first.revision_number(), RevisionNumber::initial());
    assert_eq!(first.base_revision(), None, "§8：首条修订没有基线");

    let second = model.revise(Some(&first), "补充字段", stamp(10)).unwrap();
    assert_eq!(second.revision_number().get(), 2);
    assert_eq!(second.base_revision(), Some(first.revision_id()));
    assert!(first.is_base_of(&second));
    assert!(!second.is_base_of(&first), "链向不可逆");

    let third = model.revise(Some(&second), "改名", stamp(11)).unwrap();
    assert_eq!(third.revision_number().get(), 3);
    assert_eq!(third.base_revision(), Some(second.revision_id()));
}

#[test]
fn the_audit_clock_is_recorded_as_given_and_the_model_timeline_is_guarded() {
    let model = draft_model();
    let first = first_revision(&model);
    // 修订只记录调用方给定的审计时刻（不同修订可能来自不同请求），不做隐式归一。
    assert_eq!(first.created_at(), stamp(9).at());
    assert_eq!(first.created_by(), actor());

    // 但管理属性的时间线不得倒退：拿旧时刻去改名会被拒。
    let mut moved = draft_model();
    let error = moved
        .rename(ModelName::new("回到过去").unwrap(), stamp(7))
        .unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");
    assert_eq!(error.path.as_deref(), Some("$.name"));
    assert_eq!(
        moved.metadata().name().as_str(),
        "订单模型",
        "被拒的改名不得留下部分修改"
    );
}

#[test]
fn frozen_states_cannot_produce_new_revisions() {
    let mut model = draft_model();
    model
        .transition_to(ModelStatus::Validating, stamp(10))
        .unwrap();
    model.transition_to(ModelStatus::Valid, stamp(11)).unwrap();
    assert!(model.revise(None, "验证后仍可再修订", stamp(12)).is_ok());

    model
        .transition_to(ModelStatus::Published, stamp(13))
        .unwrap();
    let error = model.revise(None, "已发布再修订", stamp(14)).unwrap_err();
    assert_eq!(error.code, "INVALID_STATE");
    assert_eq!(error.path.as_deref(), Some("$.metadata.status"));
}

#[test]
fn a_base_revision_from_another_model_is_refused() {
    let mine = draft_model();
    let foreign_revision = {
        let mut other = Model::establish(
            identity_of(model_id(8)),
            ModelName::new("另一个模型").unwrap(),
            ModelTypeKey::new("domain.entity").unwrap(),
            mine.content().clone(),
            stamp(8),
        )
        .unwrap();
        other
            .edit_documentation(Some("说明".into()), None, stamp(9))
            .unwrap();
        first_revision_of(&other)
    };

    let error = mine
        .revise(Some(&foreign_revision), "借用他人基线", stamp(10))
        .unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");
    assert_eq!(error.path.as_deref(), Some("$.base_revision"));
    assert!(!mine.owns_revision(&foreign_revision));
}

/// 另一模型的修订（避免把 `common` 里的 helper 绑死在单一模型上）。
fn first_revision_of(model: &Model) -> ModelRevision {
    model.revise(None, "建立初始内容", stamp(9)).unwrap()
}

#[test]
fn number_and_base_pairing_is_rechecked_on_the_load_path() {
    let model = draft_model();
    let first = first_revision(&model);

    // 首条却声称有基线：拒绝。
    let error = ModelRevision::restore(RevisionRestore {
        revision_id: first.revision_id(),
        model_id: model.model_id(),
        revision_number: RevisionNumber::initial(),
        base_revision: Some(first.revision_id()),
        content: model.content().clone(),
        content_digest: first.content_digest(),
        change_summary: first.change_summary().to_string(),
        created: AuditStamp::new(stamp(9).actor(), stamp(9).at()),
    })
    .unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");

    // 非首条却没有基线：同样拒绝。
    let error = ModelRevision::restore(RevisionRestore {
        revision_id: first.revision_id(),
        model_id: model.model_id(),
        revision_number: RevisionNumber::initial().next().unwrap(),
        base_revision: None,
        content: model.content().clone(),
        content_digest: first.content_digest(),
        change_summary: first.change_summary().to_string(),
        created: AuditStamp::new(stamp(9).actor(), stamp(9).at()),
    })
    .unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");

    // 原样恢复必须成功。
    let restored = ModelRevision::restore(RevisionRestore {
        revision_id: first.revision_id(),
        model_id: model.model_id(),
        revision_number: first.revision_number(),
        base_revision: first.base_revision(),
        content: model.content().clone(),
        content_digest: first.content_digest(),
        change_summary: first.change_summary().to_string(),
        created: AuditStamp::new(stamp(9).actor(), stamp(9).at()),
    })
    .unwrap();
    assert_eq!(restored, first);
}

#[test]
fn a_stale_digest_is_detected_before_the_row_is_used() {
    // `detect_inconsistency()` 的领域原语：列值摘要与内容实际摘要脱节即报错。
    let model = draft_model();
    let first = first_revision(&model);
    let mutated = RevisionRestore {
        content_digest: modlattice_model::ContentDigest::from_hex(
            "0000000000000000000000000000000000000000000000000000000000000000",
        )
        .unwrap(),
        revision_id: first.revision_id(),
        model_id: model.model_id(),
        revision_number: first.revision_number(),
        base_revision: first.base_revision(),
        content: model.content().clone(),
        change_summary: first.change_summary().to_string(),
        created: AuditStamp::new(stamp(9).actor(), stamp(9).at()),
    };
    let error = ModelRevision::restore(mutated).unwrap_err();
    assert_eq!(error.code, "BUSINESS_RULE_VIOLATION");
    assert_eq!(error.path.as_deref(), Some("$.content_digest"));
}

#[test]
fn revision_serde_round_trip_refuses_extra_columns_and_missing_summary() {
    let model = draft_model();
    let first = first_revision(&model);
    let value = serde_json::to_value(&first).unwrap();
    assert!(value.as_object().unwrap().contains_key("changeSummary"));
    let back: ModelRevision = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(back, first);

    let mut tampered = value.as_object().unwrap().clone();
    tampered.insert("write_state".into(), serde_json::json!("PREPARED"));
    assert!(
        serde_json::from_value::<ModelRevision>(serde_json::Value::Object(tampered)).is_err(),
        "两阶段写入的运行态列不得由序列化通道混进领域对象"
    );

    // 空变更说明与超长说明都不被接受（§8 要求摘要可读且可持久化）。
    assert!(model.revise(None, "", stamp(10)).is_err());
    assert!(model.revise(None, &"改".repeat(501), stamp(10)).is_err());
    // slug 之类管理属性不影响修订内容。
    let mut renamed = draft_model();
    renamed
        .edit_documentation(None, Some(Slug::new("order-model").unwrap()), stamp(10))
        .unwrap();
    assert_eq!(
        first_revision(&renamed).content_digest(),
        first.content_digest(),
        "管理属性不进内容摘要"
    );
}
