//! A01 身份稳定性可证伪测试（MLT-MODEL-IMPL-04 §4.3 / 计划 §MDP3-01、Test Plan「身份稳定性」/ §14-1）。
//!
//! ## 证伪主张（任一不成立即判红）
//!
//! A01 注入场景要求「改文件名 / `ModelName` / `display_name` 后 `ModelId` / `ElementId` 与
//! 摘要不变；跨修订身份可追溯」。本文件用可执行断言锁死四条：
//!
//! 1. **元素身份与显示名解耦**：同一原生标识（`xmi:id` 等）→ 同一 [`ElementId`]，与其 `name`
//!    无关；就地改名（display_name 变化）**不**产生新身份。
//! 2. **元素身份与文件名/资产名解耦**：改 [`ModelName`] / [`Slug`]（可读标签，近似"文件名"）
//!    不改变归属模型的 `ModelId`，也不改变元素派生出的 `ElementId`（派生输入不含名称/路径）。
//! 3. **无稳定原生标识不伪造**：空/纯空白原生标识落 [`IdentityOrigin::Uncertain`]，绝不塌缩或
//!    伪造稳定号（宁可标不确定）。
//! 4. **跨修订可追溯**：`ElementId` 由 `(model, kind, native_id)` 派生，与修订序号无关——同一
//!    模型在不同修订下按同一原生标识重派生必得同一身份，故可跨修订对齐。
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::*;
use modlattice_model::{
    ElementId, ElementKind, IdentityOrigin, ModelElement, ModelId, ModelName,
    NativeElementIdentity, Slug,
};

fn model() -> ModelId {
    model_id(7)
}

fn kind() -> ElementKind {
    ElementKind::new("entity").unwrap()
}

#[test]
fn element_identity_is_independent_of_display_name() {
    // 同一原生标识：无论显示名怎么写，派生身份恒等（IMPL-04 §4.3 禁名称作永久身份）。
    let a = NativeElementIdentity::from_native(model(), &kind(), "xmi-id-42").unwrap();
    let b = NativeElementIdentity::from_native(model(), &kind(), "xmi-id-42").unwrap();
    assert_eq!(
        a.element_id(),
        b.element_id(),
        "§14-1：同一原生标识两次解析必须得同一身份"
    );
    assert_eq!(a.origin(), IdentityOrigin::Native);

    // 就地改名（display_name 变化）不产生新元素身份。
    let mut element = ModelElement::from_semantic_key(
        model(),
        kind(),
        "xmi-id-42",
        "订单",
        serde_json::json!({}),
    )
    .unwrap();
    let id_before = element.id();
    element.rename("订单（重写名称）").unwrap();
    assert_eq!(element.id(), id_before, "改名不得换身份");
    assert_eq!(
        element.id(),
        a.element_id(),
        "改名后的身份仍等于按原生标识派生的身份"
    );
}

#[test]
fn renaming_the_asset_neither_moves_model_id_element_id_nor_the_digest() {
    let mut model = draft_model();
    let model_id_before = model.model_id();
    let digest_before = model.digest().unwrap();
    // 以当前资产身份派生一个元素身份，改名后应完全不受影响。
    let element_id =
        NativeElementIdentity::from_native(model_id_before, &kind(), "stable-key").unwrap();

    model
        .rename(ModelName::new("订单领域模型 重命名").unwrap(), stamp(20))
        .unwrap();
    model
        .edit_documentation(
            None,
            Some(Slug::new("renamed-file-label").unwrap()),
            stamp(21),
        )
        .unwrap();

    assert_eq!(
        model.model_id(),
        model_id_before,
        "§4.1：改资产名/slug 不改身份"
    );
    assert_eq!(
        model.digest().unwrap(),
        digest_before,
        "名称/标签属管理属性，不进内容摘要"
    );
    // 元素身份由 (model, kind, native_id) 派生，与资产显示名无关，故恒等。
    assert_eq!(element_id.element_id(), a_stable_identity(model_id_before));
}

#[test]
fn missing_native_id_is_marked_uncertain_not_fabricated() {
    // 无稳定原生标识：标不确定，且不得因空标识把多个元素塌缩到同一号。
    let first = NativeElementIdentity::from_native(model(), &kind(), "   ").unwrap();
    let second = NativeElementIdentity::from_native(model(), &kind(), "").unwrap();
    assert_eq!(first.origin(), IdentityOrigin::Uncertain);
    assert_eq!(second.origin(), IdentityOrigin::Uncertain);
    assert_ne!(
        first.element_id(),
        second.element_id(),
        "不确定元素各自分配身份，不得因原生标识同为空而互相覆盖"
    );
    assert_eq!(first.native_id(), None);
}

#[test]
fn element_identity_is_traceable_across_revisions() {
    // 修订序号变化不改归属模型身份 → 同一原生标识跨修订重派生得同一身份（可追溯）。
    let mut model = draft_model();
    let base = model.model_id();
    let before = ElementId::from_semantic_key(base, "entity", "xmi-id-7").unwrap();

    // 制造一次真实修订（内容替换会推进修订并留痕）。
    let revision = first_revision(&model);
    assert_eq!(revision.model_id(), base);
    model
        .replace_content(
            content_with("1.0.0", serde_json::json!({ "elements": ["xmi-id-7"] })),
            stamp(22),
        )
        .unwrap();

    let after = ElementId::from_semantic_key(model.model_id(), "entity", "xmi-id-7").unwrap();
    assert_eq!(
        before, after,
        "§14-1：身份由语义键派生、与修订无关，故跨修订可对齐"
    );
}

/// 参照实现：直接用 kernel 语义键入口，验证 [`NativeElementIdentity`] 走的正是同一口径。
fn a_stable_identity(model: ModelId) -> ElementId {
    ElementId::from_semantic_key(model, "entity", "stable-key").unwrap()
}
