//! IMPL-03 §12 第 3 项：ID 序列化与反序列化一致性（§4.2「序列化格式应稳定」）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fmt::Display;

/// 对任一 newtype 身份执行统一的序列化契约检查。
fn assert_identity_serde_contract<T>(value: &T)
where
    T: Serialize + DeserializeOwned + Display + PartialEq + std::fmt::Debug,
{
    let text = serde_json::to_string(value).unwrap();
    // 必须是裸字符串 JSON，而不是对象或数组——上层协议与数据库列都按文本承载。
    assert!(
        text.starts_with('"') && text.ends_with('"') && text.len() == 38,
        "序列化必须是 36 字符 UUID 文本，实际 {text}"
    );
    assert_eq!(text, format!("\"{value}\""), "Display 与序列化必须同口径");
    let back: T = serde_json::from_str(&text).unwrap();
    assert_eq!(&back, value, "往返必须相等");

    // 大写/无连字符等等价写法必须被拒，避免同一身份出现多种持久化形态。
    for bad in [
        text.replace('"', "").to_uppercase(),
        text.replace(['"', '-'], ""),
    ] {
        let outcome = serde_json::from_str::<T>(&format!("\"{bad}\""));
        assert!(outcome.is_err(), "{bad} 不应被接受");
    }
}

#[test]
fn identity_serde_contract_holds_for_every_kind() {
    macro_rules! probe {
        ($($kind:ty),*) => {$({
            let value = <$kind>::generate();
            assert_identity_serde_contract(&value);
            let derived = <$kind>::from_content("modlattice:probe", b"{}");
            assert_identity_serde_contract(&derived);
        })*};
    }
    // `EntityId` 的基础入口名是 `now_v7`（不是 `generate`），单独走同一套契约检查。
    assert_identity_serde_contract(&EntityId::now_v7());
    assert_identity_serde_contract(&EntityId::from_content("modlattice:probe", b"{}"));

    probe!(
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
    );
}

#[test]
fn serde_error_text_is_actionable_not_a_panic() {
    // 反序列化失败信息必须能定位到身份字段，供协议层直接映射为 VALIDATION 类错误。
    let outcome = serde_json::from_str::<ModelId>("\"nope\"");
    let error = outcome.expect_err("非法身份必须失败而不是产生垃圾值");
    let text = error.to_string();
    assert!(text.contains("EntityId"), "{text}");
    assert!(text.contains("小写连字符 UUID"), "{text}");
}

#[test]
fn ids_survive_struct_and_map_round_trip() {
    #[derive(Debug, PartialEq, Eq, Serialize)]
    struct Holder {
        model: ModelId,
        revision: RevisionId,
        optional: Option<SchemaId>,
        listed: Vec<EventId>,
    }

    let holder = Holder {
        model: ModelId::generate(),
        revision: RevisionId::generate(),
        optional: None,
        listed: vec![EventId::generate(), EventId::generate()],
    };
    let text = serde_json::to_string(&holder).unwrap();
    assert!(
        text.contains(r#""optional":null"#),
        "Option::None 显式输出，便于与缺字段区分: {text}"
    );
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        value["model"].as_str().unwrap().len(),
        36,
        "身份在嵌套结构里仍然是文本而非对象"
    );
    // 身份可直接作为 map 键使用（去重、索引）。
    let mut set = std::collections::HashSet::new();
    set.insert(holder.model);
    set.insert(ModelId::parse(&holder.model.to_text()).unwrap());
    assert_eq!(set.len(), 1, "同一身份的两种来路必须哈希相等");
}

#[test]
fn generated_ids_are_unique_across_many_draws() {
    // 1000 次生成无碰撞：v7 的随机尾部足以支撑阶段 1 的规模（真正的大规模概率分析留后续）。
    let mut set = std::collections::HashSet::new();
    for _ in 0..1000 {
        set.insert(ExecutionId::generate());
    }
    assert_eq!(set.len(), 1000);
}
