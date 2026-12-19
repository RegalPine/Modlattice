//! IMPL-03 §12 第 10 项：公共 API 可用性。
//!
//! 「可用性」在本测试里取三个可证伪的含义：
//!
//! 1. **路径可达**：§11 与计划 F2 承诺的每个公共项都能从 crate 根路径解析到（编译期即证）；
//! 2. **形状一致**：17 个身份 newtype 由同一宏产出，API 集合完全相同，不存在某个类型缺入口；
//! 3. **不外泄内部实现**：公共面只暴露值语义类型，不携带基础设施句柄，也不携带无真实
//!    调用场景的抽象（§11 约束 4）。
//!
//! 文档可见性由 `scripts/check.sh` 的 `cargo doc --workspace --no-deps` 门禁保证，
//! 该门禁会拒绝坏文档链接与私有项外泄。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::*;
use std::collections::HashSet;

/// 逐项走一遍统一形状：任何一个 newtype 缺入口都会在本测试编译期失败。
macro_rules! assert_identity_api {
    ($kind:ty) => {{
        let generated: $kind = <$kind>::generate();
        assert_eq!(<$kind>::TYPE_NAME, stringify!($kind));
        // 四个受控入口。
        assert_eq!(<$kind>::new(generated.as_entity_id()), generated);
        assert_eq!(<$kind>::from_uuid(generated.as_uuid()), generated);
        assert_eq!(<$kind>::parse(&generated.to_text()).unwrap(), generated);
        assert_eq!(<$kind>::try_from(generated.to_text()).unwrap(), generated);
        assert_eq!(
            <$kind>::from_content("modlattice:probe", b"{}"),
            <$kind>::from_content("modlattice:probe", b"{}")
        );
        // 向上取基础身份的通道唯一，且往返无损。
        let base: EntityId = EntityId::from(generated);
        assert_eq!(base, generated.as_entity_id());
        assert_eq!(<$kind>::new(base), generated);
        // 文本 / 序列化 / 诊断口径。
        assert_eq!(generated.to_string(), generated.to_text());
        assert_eq!(
            generated.as_uuid(),
            uuid::Uuid::parse_str(&generated.to_text()).unwrap()
        );
        assert_eq!(
            format!("{generated:?}"),
            format!("{}({})", <$kind>::TYPE_NAME, generated.to_text())
        );
        let round: $kind =
            serde_json::from_str(&serde_json::to_string(&generated).unwrap()).unwrap();
        assert_eq!(round, generated);
        assert!(!generated.is_nil());
        generated.to_text()
    }};
}

#[test]
fn all_identity_newtypes_expose_the_same_api() {
    let texts = [
        assert_identity_api!(ModelId),
        assert_identity_api!(SchemaId),
        assert_identity_api!(PrototypeId),
        assert_identity_api!(ProjectId),
        assert_identity_api!(RequirementId),
        assert_identity_api!(ExecutionId),
        assert_identity_api!(ArtifactId),
        assert_identity_api!(AssetId),
        assert_identity_api!(WorkspaceId),
        assert_identity_api!(ActorId),
        assert_identity_api!(CorrelationId),
        assert_identity_api!(RevisionId),
        assert_identity_api!(VersionId),
        assert_identity_api!(BaselineId),
        assert_identity_api!(EventId),
        assert_identity_api!(WorkflowId),
        assert_identity_api!(ValidationId),
    ];
    assert_eq!(texts.len(), 17);
    assert_eq!(
        texts
            .iter()
            .map(String::as_str)
            .collect::<HashSet<&str>>()
            .len(),
        17,
        "身份值出现碰撞，说明某个 newtype 未真正独立"
    );
}

#[test]
fn value_objects_expose_the_documented_operations() {
    // §5 表格的三项值对象 + canonical 模块：承诺过的方法都要能用且语义自洽。
    let stamp = Timestamp::parse_rfc3339("2026-12-19T02:30:00.000000Z").unwrap();
    assert_eq!(stamp.to_canonical_text(), "2026-12-19T02:30:00.000000Z");
    assert_eq!(
        Timestamp::from_offset_date_time(*stamp.as_offset_date_time()),
        stamp
    );
    assert_eq!(
        Timestamp::from_unix_nanos(stamp.unix_nanos()).unwrap(),
        stamp
    );
    assert_eq!(
        Timestamp::parse_canonical(&stamp.to_canonical_text()).unwrap(),
        stamp
    );
    assert!(Timestamp::now_utc() >= Timestamp::parse_rfc3339("2020-01-01T00:00:00Z").unwrap());

    let digest = ContentDigest::of_canonical("{}");
    assert_eq!(ContentDigest::of_bytes(b"{}"), digest);
    assert_eq!(digest.as_bytes().len(), 32);
    assert_eq!(ContentDigest::HEX_LEN, 64);
    assert_eq!(ContentDigest::from_hex(&digest.to_hex()).unwrap(), digest);
    assert_eq!(digest.to_string(), digest.to_hex());

    let first = RevisionNumber::initial();
    assert!(first.is_initial());
    assert_eq!(first.get(), RevisionNumber::INITIAL);
    assert_eq!(first.next().unwrap().get(), 2);
    assert_eq!(RevisionNumber::new(7).unwrap().get(), 7);
    assert!(RevisionNumber::new(0).is_err());
    assert!(RevisionNumber::new(u64::MAX).unwrap().next().is_err());

    // canonical 是唯一入口：两条 API 必须给出同一结论。
    let value = serde_json::json!({"b": 2, "a": 1});
    assert_eq!(
        canonical::digest(&value).unwrap(),
        ContentDigest::of_canonical(&canonical::serialize(&value).unwrap())
    );
    assert_eq!(canonical::CANONICAL_VERSION, 1);
}

fn value_of() -> serde_json::Value {
    serde_json::json!({"kind": "taskflow.task", "name": "写测试"})
}

#[test]
fn context_event_and_error_api_composes_end_to_end() {
    // 一次「受理执行 → 产出事实 → 失败归因」的最小可组合链路，证明这些 API 能一起用。
    let context = ExecutionContext::start(
        ActorId::generate(),
        ActorType::User,
        WorkspaceId::generate(),
        CorrelationId::generate(),
    );
    let model = ModelId::generate();
    let event = EventEnvelope::new(
        "model.created",
        EntityId::from(model),
        context.timestamp(),
        serde_json::json!({"digest": canonical::digest(&value_of()).unwrap().to_hex()}),
    )
    .unwrap()
    .with_correlation(context.correlation_id())
    .with_execution(context.execution_id());

    assert_eq!(event.subject(), EntityId::from(model));
    assert_eq!(event.correlation_id(), Some(context.correlation_id()));
    assert_eq!(event.execution_id(), Some(context.execution_id()));
    assert_eq!(event.occurred_at(), context.timestamp());

    // 派生执行：关联保留、执行身份更换（IMPL-07 嵌套调用的上下文来源）。
    let derived = context.for_new_execution();
    assert_eq!(derived.correlation_id(), context.correlation_id());
    assert_ne!(derived.execution_id(), context.execution_id());
    assert_eq!(derived.trace_context(), context.trace_context());

    let failure = EntityId::parse("nope").unwrap_err();
    assert_eq!(
        failure.to_external(),
        (ErrorCategory::Validation, code::INVALID_ARGUMENT)
    );
    assert_eq!(failure.category, ErrorCategory::Validation);
    assert!(!failure.to_string().is_empty());
}

#[test]
fn public_surface_is_value_semantic_and_thread_safe() {
    // §11 约束 1「不暴露内部可变状态」的操作性定义：可复制、可跨线程、无 `&mut self` 面。
    fn assert_traits<T: Clone + Send + Sync + std::fmt::Debug + 'static>() {}
    // 身份与错误载体必须自带稳定文本口径（适配层不得自己拼接）。
    fn assert_display<T: std::fmt::Display + 'static>() {}
    // 无堆共享、无内部可变状态 → 可按位复制。
    fn assert_copy<T: Copy>() {}

    assert_traits::<EntityId>();
    assert_traits::<ModelId>();
    assert_traits::<SchemaId>();
    assert_traits::<RevisionId>();
    assert_traits::<Timestamp>();
    assert_traits::<ContentDigest>();
    assert_traits::<RevisionNumber>();
    assert_traits::<DomainError>();
    assert_traits::<KernelViolation>();
    assert_traits::<EventEnvelope>();
    assert_traits::<ExecutionContext>();
    assert_traits::<TraceContext>();
    assert_traits::<ActorType>();
    assert_traits::<ErrorCategory>();

    assert_display::<EntityId>();
    assert_display::<ModelId>();
    assert_display::<ErrorCategory>();
    assert_display::<KernelErrorKind>();
    assert_display::<Timestamp>();
    assert_display::<ContentDigest>();
    assert_display::<DomainError>();

    assert_copy::<EntityId>();
    assert_copy::<ModelId>();
    assert_copy::<Timestamp>();
    assert_copy::<ContentDigest>();
    assert_copy::<RevisionNumber>();
    assert_copy::<ActorType>();
    assert_copy::<ErrorCategory>();
    assert_copy::<KernelErrorKind>();

    // 公共类型必须实现 std::error::Error，否则上层需要第二种错误载体。
    let error = DomainError::new(ErrorCategory::Internal, code::INTERNAL_ERROR, "内部异常");
    let as_std: &dyn std::error::Error = &error;
    assert!(as_std.to_string().contains("INTERNAL_ERROR"));
}

#[test]
fn published_vocabulary_sizes_are_locked() {
    // 词表规模写进测试：任何增删都必须同时改本处，构成变更提醒（POC-06 纪律）。
    assert_eq!(ErrorCategory::ALL.len(), 11, "MLT-14-01 §9.3 十一类");
    assert_eq!(KernelErrorKind::ALL.len(), 6, "MLT-IMPL-03 §7 六类");
    assert_eq!(ActorType::ALL.len(), 6, "MLT-IMPL-03 §4.4 六类主体");
    assert_eq!(ModelId::TYPE_NAME, "ModelId");
    assert_eq!(CRATE_NAME, "modlattice-kernel");
    assert_eq!(TraceContext::TRACE_ID_LEN, 32);
    assert_eq!(TraceContext::SPAN_ID_LEN, 16);
}
