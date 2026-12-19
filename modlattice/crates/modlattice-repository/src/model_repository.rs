//! 模型仓库端口（MLT-IMPL-06 §3、§6、§9、§10；形状继承 `poc/poc03-repo-port` 并按 §3.3 收紧）。
//!
//! ## 端口形状纪律
//!
//! §3.3 禁止暴露 SQL 语句、SQLite Connection、事务对象、自增主键、数据库专用查询表达式。
//! 因此本 trait 的签名只出现领域 newtype / 值对象 / 端口侧记录：
//! 没有 `transaction()` 句柄，原子性由方法本身承诺（§9.1 的五类原子操作各对应一个方法）；
//! 没有 `rowid`，并发凭据是 [`ModelRecord::row_version`]（§10 建议的 `row_version`）。
//!
//! ## 全部方法取 `&self`
//!
//! 上层（应用服务、执行器）持有 `Arc<dyn ModelRepository>` 即可并发调用；
//! 适配器内部用锁串行化连接。写入方法的原子性由单事务保证，与 `&mut self` 无关
//! （ADR-016：端口同步、无 async）。
//!
//! ## 两条写入路径的区别
//!
//! - [`ModelRepository::insert`]：模型创建 + 首条修订，**一个事务**内完成（§9.1 第一条），
//!   内容先落地再进事务；适用于「新建资产」。
//! - [`ModelRepository::prepare`] → [`ModelRepository::write_content`] →
//!   [`ModelRepository::commit`]：ADR-004 §3 的三步入协议，适用于「既有模型追加修订」，
//!   并在 prepare 与 commit 之间留下可观测的崩溃窗口——§15 第 10 项（重启恢复）与
//!   第 11 项（损坏识别）正是对这个窗口的验证。

use modlattice_kernel::{EventId, ModelId, RevisionId};
use modlattice_model::{Model, ModelRevision};

use crate::error::RepositoryResult;
use crate::query::{HistorySort, ModelFilter, ModelSort, Page, PageOf};
use crate::record::{
    CommitReceipt, Inconsistency, ModelRecord, ModelSummary, ModelUpdate, OutboxEntry,
    PendingRevision, RecoveryReport, RevisionMeta,
};
use crate::state::RevisionState;

/// 模型与修订的权威持久化入口。
pub trait ModelRepository: Send + Sync {
    // ---------- 创建与读取（§3.1 前三项） ----------

    /// 原子创建模型及其首条修订（§9.1）。
    ///
    /// 约束：`first.model_id()` 必须等于 `model.model_id()`，`first.revision_number()`
    /// 必须是首号，且 `model.content()` 与 `first.content()` 一致——否则返回
    /// `IntegrityViolation` 而不是写出半完成资产（§9.2「事务失败不留下半完成资产」）。
    fn insert(&self, model: &Model, first: &ModelRevision) -> RepositoryResult<ModelRecord>;

    /// 按 ModelId 读取完整聚合（§12 第一项查询能力）。
    ///
    /// 读回的 [`Model`] 已经过 `Model::assemble` 的不变量复检：内容与摘要脱节、
    /// Metadata 与 Content 的 Schema 绑定不一致都会在读取时失败，而不是留到业务层。
    fn get(&self, model_id: ModelId) -> RepositoryResult<Option<ModelRecord>>;

    /// 按名称/类型/状态过滤 + 显式排序 + 分页（§12）。
    fn find(
        &self,
        filter: &ModelFilter,
        sort: ModelSort,
        page: Page,
    ) -> RepositoryResult<PageOf<ModelSummary>>;

    /// 受控更新元数据与生命周期（改名、改说明、状态转换）。
    ///
    /// 不改内容：内容演进只能经修订路径，避免「元数据变了但历史没有对应修订」。
    /// `expected_row_version` 不符 → `Conflict { kind: RowVersion }`（§10）。
    fn update_metadata(&self, update: &ModelUpdate) -> RepositoryResult<ModelRecord>;

    // ---------- 两阶段写入（ADR-004 §3） ----------

    /// 第 1 步：写入 `PREPARED` 修订并记录 `base_revision`（此时指针未动）。
    ///
    /// 同一 `revision_id` 重复 prepare 必须幂等（返回既有状态），不得产生第二行。
    fn prepare(&self, pending: &PendingRevision) -> RepositoryResult<RevisionState>;

    /// 第 2 步：把规范化内容落地到不可变位置（内容寻址 + tmp→rename）。
    ///
    /// 与数据库指针分离，因此本步骤失败只会留下孤儿 blob，不会让指针指向不存在修订。
    fn write_content(&self, pending: &PendingRevision) -> RepositoryResult<()>;

    /// 第 3 步：单事务内「仅 PREPARED 可提交」+ CAS 推进指针 + 写 Outbox。
    ///
    /// CAS 影响行数 ≠ 1 时：回滚、把该修订立即置 `FAILED`、返回
    /// `Conflict { kind: RevisionPointer }`（ADR-004 §3 难逆语义）。被拒修订不得被
    /// [`ModelRepository::recover`] 复活。
    fn commit(&self, pending: &PendingRevision) -> RepositoryResult<CommitReceipt>;

    // ---------- 修订状态与历史（§3.1、§12） ----------

    /// 当前修订指针。
    fn current_revision(&self, model_id: ModelId) -> RepositoryResult<Option<RevisionId>>;

    /// 某修订的写入状态（`PREPARED` / `COMMITTED` / `FAILED`）。
    fn revision_state(&self, revision_id: RevisionId) -> RepositoryResult<Option<RevisionState>>;

    /// 读取任意状态的修订（含 PREPARED/FAILED，供巡检与恢复诊断）。
    ///
    /// 内容从 [`crate::ContentStore`] 读回并与落库摘要比对，不符 → `IntegrityViolation`。
    fn load_revision(&self, revision_id: RevisionId) -> RepositoryResult<Option<ModelRevision>>;

    /// 只返回 `COMMITTED` 的当前修订；元数据 COMMITTED 而内容缺失 → 报错而非静默跳过。
    fn load_committed(&self, model_id: ModelId) -> RepositoryResult<Option<ModelRevision>>;

    /// 修订历史（§12「查询 Revision 历史」），显式排序 + 分页。
    fn history(
        &self,
        model_id: ModelId,
        sort: HistorySort,
        page: Page,
    ) -> RepositoryResult<PageOf<RevisionMeta>>;

    // ---------- 一致性与恢复（§9.2、ADR-004 §5） ----------

    /// 全库一致性巡检：列出内容缺失、摘要不符、指针悬空、孤立修订。
    ///
    /// 阶段 1 为全表扫描，规模开销已登记为待测项（计划 §范围外与风险）。
    fn detect_inconsistency(&self) -> RepositoryResult<Vec<Inconsistency>>;

    /// 崩溃恢复：对所有 `PREPARED` 修订按 ADR-004 §5 三分支处置。
    fn recover(&self) -> RepositoryResult<RecoveryReport>;

    // ---------- Outbox（ADR-005 事件投递） ----------

    /// 列出待投递事件（按创建时间升序，保证可复现的投递顺序）。
    fn outbox(&self, only_pending: bool, page: Page) -> RepositoryResult<PageOf<OutboxEntry>>;

    /// 标记事件已投递；返回受影响行数（0 表示事件不存在或已投递，调用方据此判定幂等）。
    fn mark_delivered(&self, event_id: EventId) -> RepositoryResult<usize>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::error::{AssetKind, ConflictKind, RepositoryError};
    use crate::query::{ModelSort, Page};
    use modlattice_kernel::{
        ActorId, ContentDigest, EntityId, ModelId as KernelModelId, SchemaId, Timestamp,
    };
    use modlattice_model::{
        AuditStamp, ModelContent, ModelIdentity, ModelName, ModelStatus, ModelTypeKey,
        SchemaReference, SchemaVersion,
    };

    /// 端口形状的可编译证明：一个纯内存实现（**仅用于证明 trait 可实现、对象安全，
    /// 不作为持久化正确性的证据**——§15 末段明令不得用 Mock 代替真实 SQLite 集成测试）。
    struct ShapeProbe {
        stored: std::sync::Mutex<Vec<RevisionId>>,
    }

    impl ModelRepository for ShapeProbe {
        fn insert(&self, _model: &Model, first: &ModelRevision) -> RepositoryResult<ModelRecord> {
            self.stored
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(first.revision_id());
            Err(RepositoryError::storage("shape probe does not persist"))
        }

        fn get(&self, _model_id: ModelId) -> RepositoryResult<Option<ModelRecord>> {
            Ok(None)
        }

        fn find(
            &self,
            _filter: &ModelFilter,
            _sort: ModelSort,
            page: Page,
        ) -> RepositoryResult<PageOf<ModelSummary>> {
            Ok(PageOf::empty(page))
        }

        fn update_metadata(&self, _update: &ModelUpdate) -> RepositoryResult<ModelRecord> {
            Err(RepositoryError::storage("shape probe"))
        }

        fn prepare(&self, _pending: &PendingRevision) -> RepositoryResult<RevisionState> {
            Ok(RevisionState::Prepared)
        }

        fn write_content(&self, _pending: &PendingRevision) -> RepositoryResult<()> {
            Ok(())
        }

        fn commit(&self, _pending: &PendingRevision) -> RepositoryResult<CommitReceipt> {
            Err(RepositoryError::conflict(
                KernelModelId::new(EntityId::now_v7()),
                None,
                None,
                ConflictKind::RevisionPointer,
            ))
        }

        fn current_revision(&self, _model_id: ModelId) -> RepositoryResult<Option<RevisionId>> {
            Ok(None)
        }

        fn revision_state(
            &self,
            _revision_id: RevisionId,
        ) -> RepositoryResult<Option<RevisionState>> {
            Ok(None)
        }

        fn load_revision(
            &self,
            _revision_id: RevisionId,
        ) -> RepositoryResult<Option<ModelRevision>> {
            Ok(None)
        }

        fn load_committed(&self, _model_id: ModelId) -> RepositoryResult<Option<ModelRevision>> {
            Ok(None)
        }

        fn history(
            &self,
            _model_id: ModelId,
            _sort: HistorySort,
            page: Page,
        ) -> RepositoryResult<PageOf<RevisionMeta>> {
            Ok(PageOf::empty(page))
        }

        fn detect_inconsistency(&self) -> RepositoryResult<Vec<Inconsistency>> {
            Ok(Vec::new())
        }

        fn recover(&self) -> RepositoryResult<RecoveryReport> {
            Ok(RecoveryReport::default())
        }

        fn outbox(&self, _only_pending: bool, page: Page) -> RepositoryResult<PageOf<OutboxEntry>> {
            Ok(PageOf::empty(page))
        }

        fn mark_delivered(&self, _event_id: EventId) -> RepositoryResult<usize> {
            Ok(0)
        }
    }

    fn sample() -> (Model, ModelRevision) {
        let model_id = KernelModelId::new(EntityId::now_v7());
        let reference = SchemaReference::new(
            SchemaId::new(EntityId::now_v7()),
            SchemaVersion::new("1.0.0").unwrap(),
        );
        let content =
            ModelContent::new(reference, serde_json::json!({ "name": "shape probe" })).unwrap();
        let stamp = AuditStamp::new(ActorId::new(EntityId::now_v7()), Timestamp::now_utc());
        let model = Model::establish(
            ModelIdentity::from_model_id(model_id),
            ModelName::new("shape probe").unwrap(),
            ModelTypeKey::new("probe.type").unwrap(),
            content,
            stamp,
        )
        .unwrap();
        let first = model.revise(None, "首次修订", stamp).unwrap();
        (model, first)
    }

    #[test]
    fn port_is_object_safe() {
        // 装配层要能把实现塞进 Arc<dyn ModelRepository>；对象安全性是硬要求。
        let probe = ShapeProbe {
            stored: std::sync::Mutex::new(Vec::new()),
        };
        let repo: &dyn ModelRepository = &probe;
        let (model, first) = sample();
        let err = repo.insert(&model, &first).expect_err("probe 不落库");
        assert_eq!(err.as_str(), "StorageFailure");
        assert_eq!(err.category(), modlattice_kernel::ErrorCategory::Dependency);
        assert_eq!(repo.current_revision(model.model_id()).unwrap(), None);
        assert_eq!(repo.detect_inconsistency().unwrap().len(), 0);
    }

    #[test]
    fn port_never_returns_sql_shapes() {
        // 端口方法只返回领域/记录类型：本断言锁住「冲突信息带 ModelId」这条 §10 要求。
        let error = RepositoryError::conflict(
            KernelModelId::new(EntityId::now_v7()),
            None,
            Some(RevisionId::new(EntityId::now_v7())),
            ConflictKind::RevisionPointer,
        );
        let domain = error.to_domain_error();
        assert_eq!(domain.code, modlattice_kernel::code::REVISION_CONFLICT);
        assert!(!domain.message.contains("INSERT"), "{}", domain.message);
        assert!(!domain.message.contains("SELECT"), "{}", domain.message);
    }

    #[test]
    fn revision_state_and_status_vocabularies_do_not_merge() {
        // 写入状态三态 ≠ 生命周期六态：端口侧必须保持两个词表各自独立。
        assert_eq!(RevisionState::ALL.len(), 3);
        assert_eq!(ModelStatus::ALL.len(), 6);
        let state_texts: Vec<&str> = RevisionState::ALL
            .iter()
            .copied()
            .map(RevisionState::as_str)
            .collect();
        let status_texts: Vec<&str> = ModelStatus::ALL
            .iter()
            .copied()
            .map(ModelStatus::as_str)
            .collect();
        // 两个字表完全不相交：`FAILED` 属写入态（一次提交被拒），生命周期六态里没有它
        // （IMPL-04 §12 六态表逐字核对）。若将来任一侧重命名导致意外重合，本断言会拦住。
        let overlap: Vec<&&str> = state_texts
            .iter()
            .filter(|t| status_texts.contains(t))
            .collect();
        assert!(
            overlap.is_empty(),
            "写入态与生命周期词表不得有任何同名项：{overlap:?}"
        );
        let _ = AssetKind::Model;
        let _ = ContentDigest::of_bytes(b"x");
    }
}
