//! Schema 解析纪律（MLT-IMPL-05 §6.2）。
//!
//! 规范要求「解析必须确定性，禁止自动选最新、禁止版本缺失静默回退」。这三条都是
//! **否定式**要求，只能靠负例证明：给出一个存在 1.0.0/2.0.0 两个版本的 Schema，
//! 解析 1.5.0 必须失败，且失败信息里不得出现「已回退到 1.0.0」这类语义。
//! 兼容性判定不属于 Resolver（§11 由 compatibility 负责），本文件同时锁住这条边界。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::task_definition;
use modlattice_kernel::error::{ErrorCategory, code};
use modlattice_model::SchemaReference;
use modlattice_schema::{
    FORBIDDEN_LATEST, InMemorySchemaResolver, SchemaDefinition, SchemaResolver, SchemaStatus,
};

/// 同一身份下发布 1.0.0 与 2.0.0 两个版本。
///
/// 第二版必须经 `revise` 得到——直接 `draft()` 会分配新身份，那是两件资产。
fn two_versions() -> (InMemorySchemaResolver, SchemaDefinition) {
    let mut first = task_definition();
    first.begin_validation().unwrap();
    first.publish(true).unwrap();
    let mut second = first.revise("2.0.0", first.clone()).unwrap();
    second.begin_validation().unwrap();
    second.publish(true).unwrap();

    let mut resolver = InMemorySchemaResolver::new();
    resolver.register(first.clone()).unwrap();
    resolver.register(second).unwrap();
    (resolver, first)
}

fn reference(id: modlattice_kernel::SchemaId, version: &str) -> SchemaReference {
    SchemaReference::parse(id, version).unwrap()
}

#[test]
fn resolution_is_a_pure_function_of_the_pinned_coordinate() {
    let (resolver, first) = two_versions();
    let id = first.schema_id();
    // 同一坐标重复解析得到内容一致的定义（确定性），且不随登记顺序变化。
    let a = resolver.resolve(&reference(id, "1.0.0")).unwrap();
    let b = resolver.resolve(&reference(id, "1.0.0")).unwrap();
    assert_eq!(a, b);

    // 反向验证：把两个版本倒过来登记，解析结果不变。
    let mut reversed = InMemorySchemaResolver::new();
    let second = resolver.resolve(&reference(id, "2.0.0")).unwrap();
    reversed.register(second.clone()).unwrap();
    reversed.register(a.clone()).unwrap();
    assert_eq!(reversed.resolve(&reference(id, "1.0.0")).unwrap(), a);
    assert_eq!(reversed.resolve(&reference(id, "2.0.0")).unwrap(), second);
}

#[test]
fn a_missing_version_fails_loudly_instead_of_falling_back() {
    let (resolver, first) = two_versions();
    let id = first.schema_id();
    // 1.5.0 不存在，且存在更低的 1.0.0 与更高的 2.0.0 —— 静默回退会「成功」。
    let error = resolver
        .resolve(&reference(id, "1.5.0"))
        .expect_err("缺失版本必须报错，不得回退");
    assert_eq!(error.category, ErrorCategory::NotFound);
    assert_eq!(error.code, code::RESOURCE_NOT_FOUND);
    // 消息必须给出完整坐标并声明未回退，否则调用方无法区分「没这个版本」与「解析器坏了」。
    assert!(error.message.contains("1.5.0"), "{}", error.message);
    assert!(error.message.contains(&id.to_text()), "{}", error.message);
    assert!(error.message.contains("不做版本回退"), "{}", error.message);
    assert_eq!(error.path.as_deref(), Some("$.schemaReference"));
    // 邻近版本仍然可解析，说明失败是「这一版不可用」而非整体不可用。
    assert!(resolver.resolve(&reference(id, "1.0.0")).is_ok());
    assert!(resolver.resolve(&reference(id, "2.0.0")).is_ok());
}

#[test]
fn latest_is_not_a_version_label_and_never_selects_the_newest() {
    let (resolver, first) = two_versions();
    let id = first.schema_id();
    // §6.2 的「禁止自动选最新」在词表层面也被挡住：`latest` 不是合法版本标签。
    assert_eq!(FORBIDDEN_LATEST, "latest");
    let error = resolver
        .resolve(&reference(id, FORBIDDEN_LATEST))
        .expect_err("`latest` 不得被接受");
    assert_eq!(error.category, ErrorCategory::NotFound);
    // 若实现偷偷「选最新」，这里就会返回 2.0.0 —— 必须仍然是失败。
    assert_ne!(
        error.code,
        code::INVALID_STATE,
        "`latest` 不得被翻译成状态错误后再放行"
    );
    assert!(!resolver.contains(&reference(id, FORBIDDEN_LATEST)));
    // 存在更新的版本这件事本身不构成解析成功的理由。
    assert_eq!(
        resolver.versions(id),
        vec!["1.0.0".to_string(), "2.0.0".to_string()]
    );
}

#[test]
fn an_unregistered_schema_identity_is_distinct_from_an_unusable_version() {
    // §8：NotFound 与「存在但不可用」必须可区分，否则权限层无从判断。
    let (resolver, first) = two_versions();
    let other = common::schema_id(99);
    assert!(!resolver.contains(&reference(other, "1.0.0")));
    let unknown_identity = resolver.resolve(&reference(other, "1.0.0")).unwrap_err();
    let unusable_version = resolver
        .resolve(&reference(first.schema_id(), "1.5.0"))
        .unwrap_err();
    assert_eq!(unknown_identity.category, unusable_version.category);
    // 但消息必须指向各自的缺失坐标，不能是同一条泛化文案。
    assert!(unknown_identity.message.contains(&other.to_text()));
    assert!(
        unusable_version
            .message
            .contains(&first.schema_id().to_text())
    );
    assert_ne!(unknown_identity.message, unusable_version.message);
}

#[test]
fn republishing_over_an_existing_coordinate_is_refused() {
    // §4.3「已发布版本不可静默覆盖」在装配层的对应约束。
    let (mut resolver, first) = two_versions();
    let same_version = first.clone();
    let error = resolver
        .register(same_version)
        .expect_err("同坐标重复登记必须被拒");
    assert_eq!(error.category, ErrorCategory::Validation);
    assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
    assert_eq!(error.path.as_deref(), Some("$.schemas"));
    // 被拒的登记不得改变既有解析结果。
    assert_eq!(
        resolver
            .resolve(&reference(first.schema_id(), "1.0.0"))
            .unwrap(),
        first
    );
}

#[test]
fn a_draft_definition_can_be_resolved_but_is_flagged_as_not_publishable() {
    // Resolver 不做生命周期裁决（那是 §4.3 的事），但调用方必须能自行判出
    // 「解析到的定义还没发布」——否则 §4.3 的「正式模型验证应优先使用已发布 Schema」
    // 就只剩一句空话。
    let draft = task_definition();
    let mut resolver = InMemorySchemaResolver::new();
    resolver.register(draft.clone()).unwrap();
    let resolved = resolver
        .resolve(&reference(draft.schema_id(), draft.version()))
        .unwrap();
    assert_eq!(resolved.status(), SchemaStatus::Draft);
    assert!(!resolved.status().can_back_official_validation());
    let mut published = resolved.clone();
    published.begin_validation().unwrap();
    published.publish(true).unwrap();
    assert!(published.status().can_back_official_validation());
}

#[test]
fn the_resolver_never_makes_compatibility_claims() {
    // 边界锁：解析端口只有两个方法，不存在「顺带判定是否兼容」的入口。
    // 兼容性属于 §11，混进解析会让「能解析」被误读成「可以迁移」。
    let (resolver, first) = two_versions();
    let id = first.schema_id();
    let old = resolver.resolve(&reference(id, "1.0.0")).unwrap();
    let new = resolver.resolve(&reference(id, "2.0.0")).unwrap();
    // 两个版本内容相同（revise 克隆），因此「解析成功」完全没说明兼容性。
    assert_eq!(old.type_definitions, new.type_definitions);
    let assessment = modlattice_schema::assess(&old, &new);
    // 真正的兼容性判定要由 compatibility 给出，且同内容也必须得到明确结论。
    assert_eq!(
        assessment.level,
        modlattice_schema::CompatibilityLevel::Backward
    );
    assert!(assessment.is_compatible());
}

#[test]
fn an_empty_resolver_reports_the_same_shape_as_a_missing_version() {
    // 空目录与「有目录但缺这一版」必须走同一条失败语义，便于 F5 换实现时对齐。
    let resolver = InMemorySchemaResolver::new();
    let error = resolver
        .resolve(&reference(common::schema_id(7), "1.0.0"))
        .expect_err("空解析器必须报错");
    assert_eq!(error.code, code::RESOURCE_NOT_FOUND);
    assert!(resolver.is_empty());
    assert_eq!(resolver.len(), 0);
}
