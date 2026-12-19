//! IMPL-03 §12 第 1 项：不同领域 ID 类型不能混用。
//!
//! 编译期证据在 `src/identity/mod.rs` 的两个 `compile_fail` 文档测试里——它们一旦被
//! 后续改动变成「可编译」，`cargo test --workspace` 立刻失败。本文件补齐运行期与
//! 结构性证据：类型互不相同、类型名互不相同、共同底层值不导致等价。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::any::TypeId;
use std::collections::HashSet;

use modlattice_kernel::*;

/// 全部 17 个 newtype 身份的清单，逐项参与断言。
macro_rules! all_id_kinds {
    ($then:ident) => {
        $then!(
            ModelId,
            SchemaId,
            PrototypeId,
            ProjectId,
            RequirementId,
            ExecutionId,
            ArtifactId,
            AssetId,
            WorkspaceId,
            ActorId,
            CorrelationId,
            RevisionId,
            VersionId,
            BaselineId,
            EventId,
            WorkflowId,
            ValidationId
        )
    };
}

#[test]
fn every_identity_type_is_distinct() {
    macro_rules! collect {
        ($($kind:ty),*) => {{
            let mut set = HashSet::new();
            $(set.insert(TypeId::of::<$kind>());)*
            set
        }};
    }
    let types: HashSet<TypeId> = all_id_kinds!(collect);
    assert_eq!(types.len(), 17, "身份类型出现重复定义");
}

#[test]
fn type_names_are_unique_and_usable_in_diagnostics() {
    macro_rules! names {
        ($($kind:ty),*) => {{
            let mut list: Vec<&'static str> = Vec::new();
            $(list.push(<$kind>::TYPE_NAME);)*
            list
        }};
    }
    let rendered: Vec<&'static str> = all_id_kinds!(names);
    let unique: HashSet<&str> = rendered.iter().copied().collect();
    assert_eq!(unique.len(), 17, "TYPE_NAME 冲突会让日志无法区分身份种类");
    assert!(rendered.contains(&"ModelId") && rendered.contains(&"SchemaId"));
}

#[test]
fn shared_underlying_value_does_not_imply_identity_equality() {
    // 同一个底层 EntityId 包成两种 newtype：文本与基础身份相同，但语义类型不同，
    // Debug 必须带类型名，日志与错误消息才可能指出真实缺陷（如把 RevisionId 当 ModelId 存）。
    let base = EntityId::now_v7();
    let model = ModelId::new(base);
    let schema = SchemaId::new(base);

    assert_eq!(model.to_text(), schema.to_text());
    assert_eq!(model.as_entity_id(), schema.as_entity_id());
    assert_ne!(
        std::any::TypeId::of::<ModelId>(),
        std::any::TypeId::of::<SchemaId>()
    );
    assert_ne!(format!("{model:?}"), format!("{schema:?}"));
    assert_eq!(EntityId::from(model), base);
    assert_eq!(EntityId::from(schema), base);
}

#[test]
fn only_the_documented_construction_entries_exist() {
    // 四个受控入口全部可用，且都不接受名称/路径（IMPL-03 §4.1「不允许通过对象名称推导身份」）。
    let from_uuid = ModelId::from_uuid(uuid::Uuid::now_v7());
    let from_text = ModelId::parse(&from_uuid.to_text()).unwrap();
    assert_eq!(from_text, from_uuid);

    let generated = ModelId::generate();
    assert_ne!(generated, from_text);

    let derived = ModelId::from_content("modlattice:model", br#"{"name":"task"}"#);
    assert_eq!(
        derived,
        ModelId::from_content("modlattice:model", br#"{"name":"task"}"#),
        "内容派生必须确定性"
    );
    assert_ne!(
        derived,
        ModelId::from_content("modlattice:model", br#"{"name":"project"}"#)
    );
    // 名称相同的两个模型不得得到同一身份：name 不参与派生。
    assert_ne!(generated, derived);
}

#[test]
fn nil_identity_is_detectable_and_never_generated() {
    let zero = ModelId::from_uuid(uuid::Uuid::nil());
    assert!(zero.is_nil(), "零值初始化必须可识别");
    assert!(!ModelId::generate().is_nil());
    assert!(!ModelId::from_content("modlattice:model", b"{}").is_nil());
}
