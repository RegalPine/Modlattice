//! 追溯边端口（MLT-IMPL-06 §5 `traces` 表；MLT-ARCH-010 的 `TraceEdge` 边表模型）。
//!
//! ## 为什么是边表而不是内嵌数组
//!
//! ADR-010 选择「边表 + 查询展开」而非把追溯关系烧进模型内容：内嵌会让「给需求补一条追踪」
//! 变成一次内容修订（污染修订历史），也无法做双向索引。边表则让 §12 的
//! 「查询 Baseline / 查询 Revision 历史」之外的追溯查询保持独立演进。
//!
//! ## 端点为何是文本身份
//!
//! `RequirementId` / `ModelId` / `ArtifactId` 是不同的 newtype（ADR-002 的 ID 不可混用），
//! 端口不定义 union 领域类型——那会造出第九种身份。因此边端点用 `String` 承载身份文本，
//! 并由 [`TraceRepository::link`] 在写入时做 UUID 格式校验；查询侧同理返回文本，
//! 调用方按已知的边类型转回具体 newtype（`RequirementId::parse` 等）。

use modlattice_kernel::{EntityId, RequirementId, Timestamp};

use crate::error::{AssetKind, RepositoryError, RepositoryResult};
use crate::query::{Page, PageOf};
use crate::record::{TraceChain, TraceEdge, TraceKind, TraceOrigin, TraceRelationshipStatus};

/// 追溯关系端口（MLT-ARCH-011 §5 / §10 / §14）。
pub trait TraceRepository: Send + Sync {
    /// 登记一条边（同关系 ID 重复登记 → 幂等成功；端点身份格式非法 → `IntegrityViolation`）。
    fn link(&self, edge: &TraceEdge) -> RepositoryResult<()>;

    /// 从需求出发解析：满足该需求的模型 + 这些模型产出的工件（§12 查询能力）。
    ///
    /// 结果集合按身份升序去重，因此同一输入永远得到同一输出（可复现性）。
    fn trace_from_requirement(&self, requirement: RequirementId) -> RepositoryResult<TraceChain>;

    /// 正向一跳：某起点出发的边（按 `kind` + `to_id` 升序，分页）。
    fn edges_from(
        &self,
        from_id: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>>;

    /// 反向一跳：指向某终点的边（按 `kind` + `from_id` 升序，分页）。
    fn edges_to(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>>;

    /// 删除一条边（阶段 1 仅供恢复工具使用；业务侧不得静默解绑，故无批量入口）。
    fn unlink(&self, edge: &TraceEdge) -> RepositoryResult<usize>;

    /// 按关系状态过滤的正向查询（ARCH-011 §5.4）。
    fn edges_from_with_status(
        &self,
        from_id: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>>;

    /// 按关系状态过滤的反向查询。
    fn edges_to_with_status(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>>;

    /// 失效一条关系（保留历史，状态置为 `Invalidated`，不物理删除）。
    fn invalidate_relationship(&self, relationship_id: &str) -> RepositoryResult<usize>;
}

/// 校验一个身份文本是否是可接受的 UUID（端口侧共用，避免各适配器各写一套）。
pub fn validate_identity_text(text: &str) -> RepositoryResult<()> {
    EntityId::parse(text)
        .map_err(|error| {
            RepositoryError::integrity(
                AssetKind::Trace,
                text.to_string(),
                format!("追溯端点身份不可解析：{}", error.message),
            )
        })
        .map(|_| ())
}

/// 构造一条追溯边（写入侧统一入口：先校验端点身份，再落元数据）。
///
/// 新字段使用默认值：`status = Active`、`origin = SystemGenerated`、
/// `relationship_id` 自动生成随机 UUID、`execution_id` / `version_ref` 为空。
pub fn edge(
    from_id: &str,
    to_id: &str,
    kind: TraceKind,
    created_at: Timestamp,
) -> RepositoryResult<TraceEdge> {
    validate_identity_text(from_id)?;
    validate_identity_text(to_id)?;
    Ok(TraceEdge {
        from_id: from_id.to_string(),
        to_id: to_id.to_string(),
        kind,
        created_at,
        relationship_id: EntityId::now_v7().to_text(),
        status: TraceRelationshipStatus::Active,
        origin: TraceOrigin::SystemGenerated,
        execution_id: None,
        version_ref: None,
    })
}

/// 构造一条携带完整元数据的追溯边（ARCH-011 §5.1 全部字段）。
#[allow(clippy::too_many_arguments)]
pub fn edge_full(
    from_id: &str,
    to_id: &str,
    kind: TraceKind,
    created_at: Timestamp,
    relationship_id: &str,
    status: TraceRelationshipStatus,
    origin: TraceOrigin,
    execution_id: Option<&str>,
    version_ref: Option<&str>,
) -> RepositoryResult<TraceEdge> {
    validate_identity_text(from_id)?;
    validate_identity_text(to_id)?;
    validate_identity_text(relationship_id)?;
    Ok(TraceEdge {
        from_id: from_id.to_string(),
        to_id: to_id.to_string(),
        kind,
        created_at,
        relationship_id: relationship_id.to_string(),
        status,
        origin,
        execution_id: execution_id.map(str::to_string),
        version_ref: version_ref.map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    struct Probe;

    impl TraceRepository for Probe {
        fn link(&self, edge: &TraceEdge) -> RepositoryResult<()> {
            let _ = edge;
            Ok(())
        }

        fn trace_from_requirement(
            &self,
            _requirement: RequirementId,
        ) -> RepositoryResult<TraceChain> {
            Ok(TraceChain::default())
        }

        fn edges_from(
            &self,
            _from_id: &str,
            _kind: Option<TraceKind>,
            page: Page,
        ) -> RepositoryResult<PageOf<TraceEdge>> {
            Ok(PageOf::empty(page))
        }

        fn edges_to(
            &self,
            _to_id: &str,
            _kind: Option<TraceKind>,
            page: Page,
        ) -> RepositoryResult<PageOf<TraceEdge>> {
            Ok(PageOf::empty(page))
        }

        fn unlink(&self, _edge: &TraceEdge) -> RepositoryResult<usize> {
            Ok(0)
        }

        fn edges_from_with_status(
            &self,
            _from_id: &str,
            _kind: Option<TraceKind>,
            _status: Option<TraceRelationshipStatus>,
            page: Page,
        ) -> RepositoryResult<PageOf<TraceEdge>> {
            Ok(PageOf::empty(page))
        }

        fn edges_to_with_status(
            &self,
            _to_id: &str,
            _kind: Option<TraceKind>,
            _status: Option<TraceRelationshipStatus>,
            page: Page,
        ) -> RepositoryResult<PageOf<TraceEdge>> {
            Ok(PageOf::empty(page))
        }

        fn invalidate_relationship(&self, _relationship_id: &str) -> RepositoryResult<usize> {
            Ok(0)
        }
    }

    #[test]
    fn port_is_object_safe() {
        let traces: &dyn TraceRepository = &Probe;
        let page = Page::first();
        assert!(traces.edges_from("x", None, page).unwrap().is_empty());
        assert!(
            traces
                .trace_from_requirement(RequirementId::new(EntityId::now_v7()))
                .unwrap()
                .models
                .is_empty()
        );
    }

    #[test]
    fn endpoint_identity_is_validated_before_write() {
        let now = Timestamp::now_utc();
        let model = EntityId::now_v7().to_text();
        let good = edge(
            &model,
            &EntityId::now_v7().to_text(),
            TraceKind::RefinedFrom,
            now,
        );
        assert!(good.is_ok(), "{good:?}");

        let bad = edge("requirement-1", &model, TraceKind::DerivedFrom, now)
            .expect_err("非 UUID 端点必须被拒");
        assert_eq!(bad.as_str(), "IntegrityViolation");
        assert_eq!(bad.code(), modlattice_kernel::code::RECOVERY_REQUIRED);
        assert!(bad.to_string().contains("requirement-1"), "{bad}");
    }

    #[test]
    fn edge_full_carries_all_metadata() {
        let now = Timestamp::now_utc();
        let a = EntityId::now_v7().to_text();
        let b = EntityId::now_v7().to_text();
        let rel = EntityId::now_v7().to_text();
        let full = edge_full(
            &a,
            &b,
            TraceKind::GeneratedBy,
            now,
            &rel,
            TraceRelationshipStatus::Proposed,
            TraceOrigin::AgentProposed,
            Some(&EntityId::now_v7().to_text()),
            Some("v1.0.0"),
        )
        .unwrap();
        assert_eq!(full.kind, TraceKind::GeneratedBy);
        assert_eq!(full.status, TraceRelationshipStatus::Proposed);
        assert_eq!(full.origin, TraceOrigin::AgentProposed);
        assert!(full.execution_id.is_some());
        assert_eq!(full.version_ref.as_deref(), Some("v1.0.0"));
        assert_eq!(full.relationship_id, rel);
    }
}
