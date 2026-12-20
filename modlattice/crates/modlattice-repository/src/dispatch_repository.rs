//! 持久派发队列端口（完整 P0 收口 B08 §1／§2／§4）。
//!
//! ## 为什么单列一个端口，而不是复用 executions
//!
//! [`crate::ExecutionRepository`] 记录的是**一次执行的权威生命周期事实**（十一态、输入/输出
//! 摘要、终态错误码），它并不承载「排队」这件事所需的三样东西：
//!
//! 1. **租户分桶键**——四类预算里的「租户在飞」需要按租户统计未完成任务，而 `executions`
//!    在 Local Edition 不落租户列（见 `execution_coordinator` 注释，租户隔离属 Server/PG）。
//! 2. **重启所需正文引用**——B08 §2 要求「原始任务输入不写 executions／日志」，改由受控
//!    内容存储保存正文引用与摘要，队列行持有指向它的 `input_ref`。
//! 3. **领取（claim）语义**——Dispatcher 需要一个可 CAS 的「QUEUED→CLAIMED」队列位，与执行
//!    状态机的 ACCEPTED→PENDING 分离：前者是「谁负责跑」，后者是「跑到哪一步了」。
//!
//! 因此本端口只是**持久工作队列**：它记录待办与其排队态，身份 `execution_id` 与
//! `executions` 表共享（同一次受理的同一身份），但两者的状态词表互不复制（RISK-LEDGER R-1）。
//!
//! ## 真持久、非内存冒充
//!
//! 端口不提供内存实现，也不提供「进程内 Vec」；[`DispatchRepository::list_queued`] 与
//! [`DispatchRepository::requeue_claimed`] 是「掉电重启后仍能回读并重新领取受理任务」这一
//! 验收项（B08 验收「重启受理任务可恢复」）的落点，必须由真实存储（SQLite）实现。

use modlattice_kernel::{ExecutionId, TenantId, Timestamp};
use serde::{Deserialize, Serialize};

use crate::error::RepositoryResult;

/// 队列位状态（与执行十一态**分离**，只描述「派发进度」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DispatchState {
    /// 已受理入队，尚未被 Dispatcher 领取。
    Queued,
    /// 已被 Dispatcher CAS 领取，正在推进执行（进程崩溃后此处可能滞留，靠恢复回队）。
    Claimed,
    /// 对应执行已进入终态，队列位终结。
    Completed,
    /// 派发前被取消（B08 §4）：尚未领取的 QUEUED 位退休，Dispatcher 不会再把它推进。
    Cancelled,
}

impl DispatchState {
    /// 稳定字符串（落库列值与诊断）。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "QUEUED",
            Self::Claimed => "CLAIMED",
            Self::Completed => "COMPLETED",
            Self::Cancelled => "CANCELLED",
        }
    }

    /// 解析存储列值；未知取值属数据完整性问题，交由调用方映射。
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "QUEUED" => Some(Self::Queued),
            "CLAIMED" => Some(Self::Claimed),
            "COMPLETED" => Some(Self::Completed),
            "CANCELLED" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// 是否为「尚未完成」的队列位（QUEUED / CLAIMED）——恢复与在飞统计共用。
    ///
    /// 取消（CANCELLED）与完成（COMPLETED）都不再占用在飞预算，也不参与领取/回队。
    #[must_use]
    pub fn is_outstanding(self) -> bool {
        matches!(self, Self::Queued | Self::Claimed)
    }

    /// 词表，供测试锁死未增删。
    pub const ALL: [DispatchState; 4] = [
        Self::Queued,
        Self::Claimed,
        Self::Completed,
        Self::Cancelled,
    ];
}

/// 一条持久受理任务（异步入口在身份／载荷／admission 合格后写入）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DispatchTask {
    /// 与 `executions` 共享的受理身份：Dispatcher 推进时**必须复用**该 id（B08 §1，
    /// 不得再次 begin 生成新执行）。
    pub execution_id: ExecutionId,
    /// 目标能力。
    pub capability_id: String,
    /// 能力契约版本。
    pub capability_version: String,
    /// 租户（预算分桶与按租户保护正文引用的键）。
    pub tenant_id: TenantId,
    /// 任务输入在受控内容存储中的引用（内容寻址摘要十六进制串）。
    pub input_ref: String,
    /// 任务输入摘要（canonical，供幂等与重启校验）。
    pub input_digest: String,
    /// 入队时间（领取顺序按它 + execution_id 稳定排序）。
    pub enqueued_at: Timestamp,
    /// 当前队列位状态。
    pub state: DispatchState,
}

/// 持久派发队列端口（MLT-ARCH-014 §8 异步受理；B08 §1／§2／§4）。
pub trait DispatchRepository: Send + Sync {
    /// 入队一条受理任务。同 `execution_id` 重复入队且内容一致 → 幂等返回既有行；
    /// 内容不一致 → `AlreadyExists`（身份复用属危险信号，不得静默覆盖）。
    fn enqueue(&self, task: &DispatchTask) -> RepositoryResult<DispatchTask>;

    /// 原子领取最早一条 QUEUED：CAS `QUEUED → CLAIMED`，返回被领取的任务；队空返回 `None`。
    ///
    /// 并发下只有一个调用方能拿到同一行（`WHERE state = 'QUEUED'` 的更新行数决定）。
    fn claim_next(&self) -> RepositoryResult<Option<DispatchTask>>;

    /// 列出尚未完成（QUEUED + CLAIMED）的队列位，按 `enqueued_at` 升序、同值按 `execution_id`。
    ///
    /// 这是「重启后回读受理任务」的入口：崩溃时停留在 CLAIMED 的行可经
    /// [`DispatchRepository::requeue_claimed`] 重新回队。
    fn list_queued(&self) -> RepositoryResult<Vec<DispatchTask>>;

    /// 当前排队深度（QUEUED + CLAIMED）——「排队预算」的权威用量来源（B08 §3）。
    fn count_queued(&self) -> RepositoryResult<usize>;

    /// 某租户未完成（QUEUED + CLAIMED）的任务数——「租户在飞预算」的权威用量来源。
    fn count_in_flight_for_tenant(&self, tenant_id: &TenantId) -> RepositoryResult<usize>;

    /// 标记队列位完成（CLAIMED → COMPLETED）。非 CLAIMED 来源（QUEUED/COMPLETED）拒绝并返回
    /// `Conflict`，避免跳过领取直接终结掩盖派发链路断裂。
    fn mark_completed(&self, execution_id: ExecutionId) -> RepositoryResult<()>;

    /// 恢复动作：把所有 CLAIMED 重新置为 QUEUED，返回回队条数（供重启后重新领取）。
    fn requeue_claimed(&self) -> RepositoryResult<usize>;

    /// 派发前取消（B08 §4）：把尚未领取的 QUEUED 位置为 CANCELLED，返回是否真正退休了一行。
    ///
    /// 只有 QUEUED→CANCELLED 才返回 `true`；若该行已被 Dispatcher 领取（CLAIMED）或已
    /// 完成/取消，返回 `false`——调用方据此知道「任务已进入执行，取消须走执行状态机」。
    /// 记录不存在返回 `NotFound`。取消是终局动作，绝不重新回队（与恢复区分）。
    fn cancel(&self, execution_id: ExecutionId) -> RepositoryResult<bool>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    #[test]
    fn state_round_trips_through_storage_text() {
        for state in DispatchState::ALL {
            assert_eq!(DispatchState::parse(state.as_str()), Some(state));
        }
        assert_eq!(DispatchState::parse("DONE"), None);
    }

    #[test]
    fn outstanding_excludes_completed_only() {
        assert!(DispatchState::Queued.is_outstanding());
        assert!(DispatchState::Claimed.is_outstanding());
        assert!(!DispatchState::Completed.is_outstanding());
    }

    #[test]
    fn port_is_object_safe() {
        struct Probe;
        impl DispatchRepository for Probe {
            fn enqueue(&self, task: &DispatchTask) -> RepositoryResult<DispatchTask> {
                Ok(task.clone())
            }
            fn claim_next(&self) -> RepositoryResult<Option<DispatchTask>> {
                Ok(None)
            }
            fn list_queued(&self) -> RepositoryResult<Vec<DispatchTask>> {
                Ok(Vec::new())
            }
            fn count_queued(&self) -> RepositoryResult<usize> {
                Ok(0)
            }
            fn count_in_flight_for_tenant(&self, _tenant: &TenantId) -> RepositoryResult<usize> {
                Ok(0)
            }
            fn mark_completed(&self, _id: ExecutionId) -> RepositoryResult<()> {
                Ok(())
            }
            fn requeue_claimed(&self) -> RepositoryResult<usize> {
                Ok(0)
            }
            fn cancel(&self, _id: ExecutionId) -> RepositoryResult<bool> {
                Ok(false)
            }
        }
        let repo: &dyn DispatchRepository = &Probe;
        assert_eq!(repo.count_queued().unwrap(), 0);
        assert!(repo.claim_next().unwrap().is_none());
        let _ = ExecutionId::new(EntityId::now_v7());
    }
}
