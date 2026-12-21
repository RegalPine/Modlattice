//! 执行记录与证据端口（MLT-IMPL-06 §4 表、§5；MLT-IMPL-07 §11；MLT-IMPL-08 §10）。
//!
//! ## 状态词表只引用、不复制
//!
//! 执行状态是 MLT-ARCH-014 §8.1 的十一态，唯一定义处在 `modlattice-capability`（F1 已落地，
//! RISK-LEDGER R-1 禁止引入第四套）。本端口直接复用该类型，因此 `executions.status`
//! 的取值集合与执行器完全一致，不存在「库里写着 RUNNING、执行器认为不存在」的漂移。
//!
//! ## 终态锁定在端口里可见
//!
//! ADR-010 要求终态记录不得改写。端口不提供「任意字段 update」，只提供了
//! [`ExecutionRepository::update_status`]（受状态机约束）与
//! [`ExecutionRepository::attach_output`]（仅非终态补齐摘要）和
//! [`ExecutionRepository::commit_finalization`]（原子提交终态／产物／证据），
//! 且实现方在非法迁移时必须返回 `Conflict`（稳定码 `EXECUTION_TERMINAL_LOCKED`，
//! 由 `capability::ensure_transition` 给出）。
//!
//! ## 幂等键
//!
//! IMPL-07 §9.1 的 `idempotency_key` 唯一约束由 `executions` 表的部分唯一索引承担，
//! 端口暴露 [`ExecutionRepository::find_by_idempotency_key`] 供执行器做「同键复用既有结果」
//! 判定；同键不同输入不得静默复用（由调用方比对 `input_digest`）。

use modlattice_capability::{ExecutionFinalization, ExecutionStatus};
use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, ExecutionId, ProjectId, TenantId, Timestamp,
    WorkspaceId,
};
use modlattice_model::{ModelId, RevisionId};

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};
use crate::record::ExecutionType;

/// 一次能力执行的权威记录（MLT-IMPL-07 §11.1 列出的全部字段，共 16 项）。
///
/// 计划文档写的是「十五字段」，而 §11.1 实际逐条列出 16 项（含 `trace_context`）；
/// 本类型按规范原文取 16 项，差异已记录在 `docs/implementation/F5-evidence.md`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionRecord {
    /// 执行身份（唯一）。
    pub execution_id: ExecutionId,
    /// 能力标识。
    pub capability_id: String,
    /// 能力契约版本。
    pub capability_version: String,
    /// 执行主体。
    pub actor_id: ActorId,
    /// 主体类型（六值，取自 kernel）。
    pub actor_type: ActorType,
    /// 所属工作区。
    pub workspace_id: WorkspaceId,
    /// 所属项目（可空）。
    pub project_id: Option<ProjectId>,
    /// 归属租户（§十一 A3）。
    ///
    /// `None` 只有一种合法来源：`0015_tenant_scope` 之前落库的历史行。存储已收敛为
    /// SQLite 单库、数据库层 RLS 兜底随 B10 作废移除（计划 §一 明确接受的缺口），
    /// 租户归属是跨租户隔离的唯一防线，因此这类「无主遗留行」在作用域读里一律**不可见**
    /// ——不猜归属、不因「本机只有一个租户」而放行。新受理必须写真实租户
    /// （`AcceptCommand::tenant_id` 权威，顺带闭合 B03 §6 的「租户未落库」遗留）。
    pub tenant_id: Option<TenantId>,
    /// 跨操作关联标识。
    pub correlation_id: CorrelationId,
    /// 受理时间。
    pub started_at: Timestamp,
    /// 结束时间（未结束为 `None`）。
    pub completed_at: Option<Timestamp>,
    /// 当前状态（十一态）。
    pub status: ExecutionStatus,
    /// 失败/拒绝的稳定错误码（终态且非成功时必须有值）。
    pub error_code: Option<String>,
    /// 输入摘要。
    pub input_digest: Option<ContentDigest>,
    /// 输出摘要。
    pub output_digest: Option<ContentDigest>,
    /// 幂等键（可空）。
    pub idempotency_key: Option<String>,
    /// W3C traceparent 文本。
    pub trace_context: Option<String>,
    /// 执行类型（阶段 6 新增，ARCH-011 §7.2 十种活动分类）。
    pub execution_type: ExecutionType,
    /// 父执行身份（支持执行树/子执行查询）。
    pub parent_execution_id: Option<ExecutionId>,
    /// 实际执行的 Handler（历史记录可空，不能用当前注册实现冒充）。
    pub handler_id: Option<String>,
}

impl ExecutionRecord {
    /// 是否已进入终态。
    pub fn is_terminal(&self) -> bool {
        self.status.is_terminal()
    }

    /// 终态是否留下了可诊断的失败码（§11.1 与 IMPL-07 §7.1「拒绝须记录原因」）。
    pub fn terminal_without_reason(&self) -> bool {
        self.is_terminal() && self.status != ExecutionStatus::Succeeded && self.error_code.is_none()
    }
}

/// 执行记录端口（§5 `executions` 表）。
pub trait ExecutionRepository: Send + Sync {
    /// 插入执行记录。`execution_id` 重复 → `AlreadyExists`（§11.1 身份唯一）。
    fn insert(&self, record: &ExecutionRecord) -> RepositoryResult<()>;

    /// 受状态机约束的状态推进。
    ///
    /// 非法迁移（含终态改写）必须由实现方经 `capability::ensure_transition` 拒绝，
    /// 返回 `Conflict`，稳定码 `EXECUTION_TERMINAL_LOCKED`（ADR-010）。
    /// 终态写入必须同时给出 `completed_at`，否则返回 `IntegrityViolation`。
    fn update_status(
        &self,
        execution_id: ExecutionId,
        status: ExecutionStatus,
        error_code: Option<&str>,
        completed_at: Option<Timestamp>,
    ) -> RepositoryResult<()>;

    /// 贯通调用者 expected_from 的中间态 CAS；适配器必须原子核对。
    fn advance_status(
        &self,
        execution_id: ExecutionId,
        expected_from: ExecutionStatus,
        status: ExecutionStatus,
    ) -> RepositoryResult<()>;

    /// 内容先可回读，再在同一事务内提交终态、输出、Handler 和全部证据。
    ///
    /// 任一证据失败应回滚全部数据库变更；孤立内容不等于已成功执行。
    fn commit_finalization(
        &self,
        update: &ExecutionFinalization,
        output: Option<&serde_json::Value>,
        evidence: &[EvidenceRecord],
    ) -> RepositoryResult<()>;

    /// 仅非终态允许补齐输出摘要；终态的任何字段都不可普通更新。
    fn attach_output(
        &self,
        execution_id: ExecutionId,
        output_digest: ContentDigest,
    ) -> RepositoryResult<()>;

    /// 按身份读取。
    fn get(&self, execution_id: ExecutionId) -> RepositoryResult<Option<ExecutionRecord>>;

    /// 按幂等键读取未清理的记录（IMPL-07 §9.1 幂等检查入口）。
    fn find_by_idempotency_key(&self, key: &str) -> RepositoryResult<Option<ExecutionRecord>>;

    /// 按关联标识列出执行（升序按 `started_at`，用于一次用户意图的全链审计）。
    fn list_by_correlation(
        &self,
        correlation_id: CorrelationId,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>>;

    /// 按能力列出执行（降序按 `started_at`、同值按 `execution_id`）。
    fn list_by_capability(
        &self,
        capability_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>>;

    /// 未进入终态的执行清单（升序按 `started_at`）：崩溃后需恢复检查的对象。
    fn list_unfinished(&self, page: Page) -> RepositoryResult<PageOf<ExecutionRecord>>;

    /// 按父执行身份列出子执行（升序按 `started_at`）。
    fn list_children(
        &self,
        parent: ExecutionId,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>>;

    /// 按执行类型列出执行（降序按 `started_at`）。
    fn list_by_type(
        &self,
        exec_type: ExecutionType,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>>;

    /// 条件分页列表（B11 剩余 §1：`GET /executions` 的真实读侧）。
    ///
    /// 约束必须下推到 SQL：存储已收敛为 SQLite 单库、数据库层 RLS 兜底随 B10
    /// 作废移除，这里不取全量再在内存里筛（那等于把作用域交给调用方自觉）。
    /// 降序按 `started_at`（同值按 `execution_id`）以保证分页稳定可复现。
    fn list(
        &self,
        filter: &ExecutionFilter,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>>;

    /// **租户作用域**读取单条执行（§十一 A3：协议读侧的唯一入口）。
    ///
    /// 与 [`Self::get`] 的区别不是便利，而是信任边界：`get` 属控制面／恢复路径
    /// （启动恢复、Worker 领取、审计）可按身份直读；协议层代表某个租户发起的读取
    /// 一律走本方法，归属不符必须返回 `None`（不是 `Conflict`）——跨租户读取
    /// 不得泄露「该身份是否存在」。
    ///
    /// `tenant_id` 为 NULL 的遗留行对任何租户都不可见（见 [`ExecutionRecord::tenant_id`]）。
    fn get_scoped(
        &self,
        tenant: &TenantId,
        execution_id: ExecutionId,
    ) -> RepositoryResult<Option<ExecutionRecord>>;

    /// **租户作用域**条件分页列表（§十一 A3）：作用域必须下推到 SQL。
    ///
    /// 不得「取全量再在内存里筛」：单库下 executions 会跨租户增长，后置筛既让
    /// 分页总数失真，也让一次越权读取先进了进程内存。
    fn list_scoped(
        &self,
        tenant: &TenantId,
        filter: &ExecutionFilter,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>>;
}

/// [`ExecutionRepository::list`] 的中立过滤条件（全 `None` = 无约束）。
///
/// 只提供已被真实用例验证过的等值维度；不提供按文本模糊匹配、不按创建人筛，
/// 避免把未审计的作用域语义泄露给协议层。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExecutionFilter {
    /// 能力标识精确匹配。
    pub capability_id: Option<String>,
    /// 状态精确匹配（十一态词表，不接字符串弱类型）。
    pub status: Option<ExecutionStatus>,
    /// 工作区精确匹配（宿主有作用域时必须给）。
    pub workspace_id: Option<WorkspaceId>,
    /// 项目精确匹配。
    pub project_id: Option<ProjectId>,
    /// 仅返回未进入终态的执行（与 `status` 互斥；同时给出时实现按冲突拒绝）。
    pub unfinished_only: bool,
}

/// 执行证据记录（MLT-IMPL-08 §10 字段表，七项 + 登记主体）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceRecord {
    /// 证据身份（外部给定，需全局唯一）。
    pub evidence_id: String,
    /// 证据类型（如 `MODEL_CREATION` / `SCHEMA_VALIDATION` / `REVISION_CREATION` /
    /// `CAPABILITY_EXECUTION` / `REPOSITORY_PERSISTENCE`）。
    pub evidence_type: String,
    /// 关联执行（IMPL-07 §11.2「两者通过 execution_id 关联」）。
    pub execution_id: ExecutionId,
    /// 被证明的对象（模型/工件身份文本）。
    pub subject_id: String,
    /// 被证明的具体修订（可空：非模型资产的证据没有修订）。
    pub subject_revision_id: Option<RevisionId>,
    /// 产物引用（内容寻址键或受控 URI，不含服务器绝对路径）。
    pub artifact_reference: String,
    /// 产物摘要（完整性凭据）。
    pub content_digest: ContentDigest,
    /// 登记时间。
    pub created_at: Timestamp,
    /// 登记主体。
    pub created_by: ActorId,
}

/// 证据登记端口（§5 `execution_evidence` 表）。
pub trait EvidenceRepository: Send + Sync {
    /// 登记证据；`evidence_id` 重复且内容不一致 → `AlreadyExists`，一致 → 幂等成功。
    fn register(&self, evidence: &EvidenceRecord) -> RepositoryResult<()>;

    /// 校验给定字节是否与登记的摘要一致（§15 第 7 项的证据侧对应）。
    ///
    /// 证据未登记 → `NotFound`；字节与摘要不符 → 返回 `false`（这是查询结论，不是错误）。
    fn verify(&self, evidence_id: &str, bytes: &[u8]) -> RepositoryResult<bool>;

    /// 按身份读取。
    fn get(&self, evidence_id: &str) -> RepositoryResult<Option<EvidenceRecord>>;

    /// 某执行的全部证据（按 `evidence_id` 升序，保证可复现）。
    fn list_for_execution(
        &self,
        execution_id: ExecutionId,
    ) -> RepositoryResult<Vec<EvidenceRecord>>;

    /// 某模型被证明过的证据（按 `created_at` 降序、同值按 `evidence_id`，分页）。
    fn list_for_model(
        &self,
        model_id: ModelId,
        page: Page,
    ) -> RepositoryResult<PageOf<EvidenceRecord>>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::error::RepositoryError;
    use modlattice_kernel::EntityId;

    struct Probe;

    impl ExecutionRepository for Probe {
        fn insert(&self, _record: &ExecutionRecord) -> RepositoryResult<()> {
            Err(RepositoryError::storage("probe"))
        }

        fn update_status(
            &self,
            _execution_id: ExecutionId,
            status: ExecutionStatus,
            _error_code: Option<&str>,
            _completed_at: Option<Timestamp>,
        ) -> RepositoryResult<()> {
            let _ = status.as_str();
            Ok(())
        }

        fn advance_status(
            &self,
            _execution_id: ExecutionId,
            _expected_from: ExecutionStatus,
            _status: ExecutionStatus,
        ) -> RepositoryResult<()> {
            Err(RepositoryError::storage("probe 不实现 CAS"))
        }

        fn commit_finalization(
            &self,
            _update: &ExecutionFinalization,
            _output: Option<&serde_json::Value>,
            _evidence: &[EvidenceRecord],
        ) -> RepositoryResult<()> {
            Err(RepositoryError::storage("probe 不实现原子提交"))
        }

        fn attach_output(
            &self,
            _execution_id: ExecutionId,
            _output_digest: ContentDigest,
        ) -> RepositoryResult<()> {
            Ok(())
        }

        fn get(&self, _execution_id: ExecutionId) -> RepositoryResult<Option<ExecutionRecord>> {
            Ok(None)
        }

        fn find_by_idempotency_key(&self, _key: &str) -> RepositoryResult<Option<ExecutionRecord>> {
            Ok(None)
        }

        fn get_scoped(
            &self,
            _tenant: &TenantId,
            _execution_id: ExecutionId,
        ) -> RepositoryResult<Option<ExecutionRecord>> {
            Ok(None)
        }

        fn list_scoped(
            &self,
            _tenant: &TenantId,
            _filter: &ExecutionFilter,
            page: Page,
        ) -> RepositoryResult<PageOf<ExecutionRecord>> {
            Ok(PageOf::empty(page))
        }

        fn list_by_correlation(
            &self,
            _correlation_id: CorrelationId,
            page: Page,
        ) -> RepositoryResult<PageOf<ExecutionRecord>> {
            Ok(PageOf::empty(page))
        }

        fn list_by_capability(
            &self,
            _capability_id: &str,
            page: Page,
        ) -> RepositoryResult<PageOf<ExecutionRecord>> {
            Ok(PageOf::empty(page))
        }

        fn list_unfinished(&self, page: Page) -> RepositoryResult<PageOf<ExecutionRecord>> {
            Ok(PageOf::empty(page))
        }

        fn list_children(
            &self,
            _parent: ExecutionId,
            page: Page,
        ) -> RepositoryResult<PageOf<ExecutionRecord>> {
            Ok(PageOf::empty(page))
        }

        fn list_by_type(
            &self,
            _exec_type: ExecutionType,
            page: Page,
        ) -> RepositoryResult<PageOf<ExecutionRecord>> {
            Ok(PageOf::empty(page))
        }

        fn list(
            &self,
            _filter: &ExecutionFilter,
            page: Page,
        ) -> RepositoryResult<PageOf<ExecutionRecord>> {
            Ok(PageOf::empty(page))
        }
    }

    impl EvidenceRepository for Probe {
        fn register(&self, _evidence: &EvidenceRecord) -> RepositoryResult<()> {
            Ok(())
        }

        fn verify(&self, _evidence_id: &str, _bytes: &[u8]) -> RepositoryResult<bool> {
            Ok(false)
        }

        fn get(&self, _evidence_id: &str) -> RepositoryResult<Option<EvidenceRecord>> {
            Ok(None)
        }

        fn list_for_execution(
            &self,
            _execution_id: ExecutionId,
        ) -> RepositoryResult<Vec<EvidenceRecord>> {
            Ok(Vec::new())
        }

        fn list_for_model(
            &self,
            _model_id: ModelId,
            page: Page,
        ) -> RepositoryResult<PageOf<EvidenceRecord>> {
            Ok(PageOf::empty(page))
        }
    }

    fn record(status: ExecutionStatus) -> ExecutionRecord {
        ExecutionRecord {
            execution_id: ExecutionId::new(EntityId::now_v7()),
            capability_id: "model.create".to_string(),
            capability_version: "1.0.0".to_string(),
            actor_id: ActorId::new(EntityId::now_v7()),
            actor_type: ActorType::System,
            workspace_id: WorkspaceId::new(EntityId::now_v7()),
            project_id: None,
            tenant_id: None,
            correlation_id: CorrelationId::new(EntityId::now_v7()),
            started_at: Timestamp::now_utc(),
            completed_at: None,
            status,
            error_code: None,
            input_digest: None,
            output_digest: None,
            idempotency_key: None,
            trace_context: None,
            execution_type: ExecutionType::Generation,
            parent_execution_id: None,
            handler_id: None,
        }
    }

    #[test]
    fn ports_are_object_safe() {
        let executions: &dyn ExecutionRepository = &Probe;
        let evidence: &dyn EvidenceRepository = &Probe;
        let page = Page::first();
        assert!(executions.list_unfinished(page).unwrap().is_empty());
        assert!(evidence.get("ev-1").unwrap().is_none());
        assert_eq!(
            executions
                .insert(&record(ExecutionStatus::Accepted))
                .expect_err("probe 不落库")
                .as_str(),
            "StorageFailure"
        );
    }

    #[test]
    fn failed_terminal_without_reason_is_detectable() {
        // IMPL-07 §7.1：拒绝/失败必须留下原因，端口侧要能把这个缺口判定出来。
        let failed = record(ExecutionStatus::Failed);
        assert!(failed.is_terminal());
        assert!(failed.terminal_without_reason());
        let with_reason = ExecutionRecord {
            error_code: Some("EXECUTION_FAILED".into()),
            ..failed
        };
        assert!(!with_reason.terminal_without_reason());
        let running = record(ExecutionStatus::Running);
        assert!(!running.is_terminal());
        assert!(!running.terminal_without_reason());
        assert!(!record(ExecutionStatus::Succeeded).terminal_without_reason());
    }

    #[test]
    fn status_and_actor_vocabularies_come_from_single_definition() {
        // 十一态与六类主体必须来自唯一来源（capability / kernel），端口不复制词表。
        assert_eq!(ExecutionStatus::ALL.len(), 11);
        assert_eq!(ActorType::ALL.len(), 6);
        for status in ExecutionStatus::ALL {
            assert_eq!(ExecutionStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(ExecutionStatus::parse("DONE"), None);
        for kind in ActorType::ALL {
            assert_eq!(ActorType::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(ActorType::parse("HUMAN"), None);
    }
}
