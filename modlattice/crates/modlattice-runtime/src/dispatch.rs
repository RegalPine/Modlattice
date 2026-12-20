//! 持久派发器（完整 P0 收口 B08 §1／§2／§3／§4）。
//!
//! ## 它在执行链路里的位置
//!
//! 同步入口（现有 `CapabilityExecutorService::execute`）内部 `begin` 直接写 **PENDING**，
//! 一次调用即走完生命周期。异步受理是另一条路：**受理**与**执行**在时间上解耦——
//!
//! 1. [`Dispatcher::accept`] 在身份／载荷／admission 全部合格后，才落一条 **ACCEPTED** 执行
//!    记录 + 一条 QUEUED 队列位，并把重启所需的原始输入写进受控内容存储，返回 `Receipt`
//!    （HTTP 202 / MCP `202-pending` / CLI 受理退出的语义核心）。任一预算不过即**直接拒绝**，
//!    绝不创建虚假 ACCEPTED（B08 验收「过载不创建虚假 ACCEPTED」）。
//! 2. [`Dispatcher::dispatch_next`] 由后台 Worker 反复调用：CAS 领取一条 QUEUED，**复用其
//!    execution_id** 逐步推进 `ACCEPTED→PENDING→AUTHORIZED→RUNNING`（B08 §1 明文），
//!    然后把队列位收尾。它**不调用** `execute`——那会再次 `begin` 造出新执行。
//!
//! ## 为什么预算判定读持久状态而非内存计数
//!
//! [`BudgetUsage`] 的四个用量维度全部来自 [`DispatchRepository`] 的持久统计（排队深度、
//! 租户在飞），因此「掉线／等待超时后不超预算」「重启后仍受同一预算约束」能被真实存储回读
//! 验证，而不是靠一个进程内 `AtomicUsize` 冒充。判定本身复用 `execution_bridge::admit`
//! （与 REST／CLI／MCP 同一套四类预算语义，不各写一份）。

use std::sync::Arc;

use modlattice_adapter_common::execution_bridge::{
    AdmissionDecision, AdmissionRequest, BudgetLimits, BudgetUsage, Receipt, Rejection, admit,
};
use modlattice_capability::ExecutionStatus;
use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, ExecutionId, ProjectId, TenantId, Timestamp,
    WorkspaceId,
};
use modlattice_repository::{
    AssetKind, ContentStore, DispatchRepository, DispatchState, DispatchTask, ExecutionRecord,
    ExecutionRepository, ExecutionType, RepositoryError, RepositoryResult,
};
use serde_json::Value;

/// 一次异步受理的最小命令输入（协议层解析后经可信装配层注入，字段全部权威）。
#[derive(Debug, Clone)]
pub struct AcceptCommand {
    /// 受理即分配、后续复用的执行身份（Dispatcher 不再另起）。
    pub execution_id: ExecutionId,
    /// 目标能力。
    pub capability_id: String,
    /// 能力契约版本。
    pub capability_version: String,
    /// 租户。
    pub tenant_id: TenantId,
    /// 执行主体。
    pub actor_id: ActorId,
    /// 主体类型。
    pub actor_type: ActorType,
    /// 所属工作区。
    pub workspace_id: WorkspaceId,
    /// 所属项目（可空）。
    pub project_id: Option<ProjectId>,
    /// 关联链标识。
    pub correlation_id: CorrelationId,
    /// 执行类型（能力分类派生）。
    pub execution_type: ExecutionType,
    /// 父执行（可空）。
    pub parent_execution_id: Option<ExecutionId>,
    /// 幂等键（可空）。
    pub idempotency_key: Option<String>,
    /// 原始任务输入（写入受控内容存储，不进 executions／日志）。
    pub input: Value,
}

/// 受理失败的可诊断原因（区分「预算拒绝」与「存储／形状故障」，供协议层映射状态码）。
#[derive(Debug)]
pub enum DispatchError {
    /// 预算不过（业务／租户／载荷／排队）：未创建任何 ACCEPTED，可映射 HTTP 429／503。
    Rejected(Rejection),
    /// 预算配置不自洽（上界为 0）：属装配错误，映射 500。
    NotWellFormed,
    /// 存储层故障（入队、写内容、落执行记录失败）。
    Repository(RepositoryError),
}

impl From<RepositoryError> for DispatchError {
    fn from(error: RepositoryError) -> Self {
        Self::Repository(error)
    }
}

impl std::fmt::Display for DispatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DispatchError::Rejected(rejection) => write!(
                f,
                "{} 预算拒绝（上界 {}，当前/请求 {}）",
                rejection.kind.as_str(),
                rejection.limit,
                rejection.requested
            ),
            DispatchError::NotWellFormed => write!(f, "预算配置不自洽：存在为 0 的硬上界"),
            DispatchError::Repository(error) => write!(f, "派发存储故障：{error}"),
        }
    }
}

impl std::error::Error for DispatchError {}

impl DispatchError {
    /// 是否为「过载拒绝」——协议层据此返回可重试状态码而非成功。
    #[must_use]
    pub fn is_overload_rejection(&self) -> bool {
        matches!(self, DispatchError::Rejected(_))
    }
}

/// 一次派发推进的结果（执行已到达 `reached`，携带从内容存储回读的真实输入）。
#[derive(Debug, Clone, PartialEq)]
pub struct DispatchedTask {
    /// 复用的受理身份。
    pub execution_id: ExecutionId,
    /// 目标能力。
    pub capability_id: String,
    /// 从受控内容存储重建的原始输入。
    pub input: Value,
    /// 本次推进到的执行状态（B08 §1 恒为 RUNNING）。
    pub reached: ExecutionStatus,
}

/// 持久派发器：把「有界受理」与「复用身份的异步生命周期推进」收成一个权威入口。
pub struct Dispatcher {
    executions: Arc<dyn ExecutionRepository>,
    dispatch: Arc<dyn DispatchRepository>,
    content: Arc<dyn ContentStore>,
    limits: BudgetLimits,
}

impl Dispatcher {
    /// 以三个端口 + 预算配置装配。
    #[must_use]
    pub fn new(
        executions: Arc<dyn ExecutionRepository>,
        dispatch: Arc<dyn DispatchRepository>,
        content: Arc<dyn ContentStore>,
        limits: BudgetLimits,
    ) -> Self {
        Self {
            executions,
            dispatch,
            content,
            limits,
        }
    }

    /// 当前预算配置（协议层展示与自检）。
    #[must_use]
    pub fn limits(&self) -> BudgetLimits {
        self.limits
    }

    /// 从持久状态读出四类预算的真实用量快照。
    ///
    /// - 业务／排队：未完成队列位总数（QUEUED + CLAIMED）。
    /// - 租户：该租户未完成队列位数。
    /// - 控制：B08 阶段控制操作（查询／取消）不计入派发持久队列，保留容量由协议层在
    ///   spawn 前后自行维护，此处快照恒 0（不影响普通执行的有界性判定）。
    pub fn usage_snapshot(&self, tenant: &TenantId) -> RepositoryResult<BudgetUsage> {
        let outstanding = self.dispatch.count_queued()?;
        let for_tenant = self.dispatch.count_in_flight_for_tenant(tenant)?;
        Ok(BudgetUsage {
            in_flight_business: outstanding,
            in_flight_for_tenant: for_tenant,
            queue_depth: outstanding,
            active_control: 0,
        })
    }

    /// 有界受理：合格后落 ACCEPTED 执行 + QUEUED 队列 + 内容存储正文，返回回执；
    /// 任一预算不过即拒绝且不产生任何持久记录。
    pub fn accept(&self, command: &AcceptCommand) -> Result<Receipt, DispatchError> {
        if !self.limits.is_well_formed() {
            return Err(DispatchError::NotWellFormed);
        }
        // 载荷预算：以 canonical 序列化后的真实字节数计量（表达差异不影响计数）。
        let body = modlattice_kernel::canonical::serialize(&command.input)
            .map_err(|error| DispatchError::Repository(RepositoryError::serialization(error.message)))?;
        let payload_bytes = body.as_bytes().len();

        let usage = self.usage_snapshot(&command.tenant_id)?;
        let request = AdmissionRequest::execution(command.tenant_id.as_str(), payload_bytes);
        if let AdmissionDecision::Rejected(rejection) = admit(&self.limits, &usage, &request) {
            return Err(DispatchError::Rejected(rejection));
        }

        // 判定合格后才产生持久副作用：先落不可变内容，再落 ACCEPTED 执行，最后入队。
        let bytes = body.into_bytes();
        let digest = ContentDigest::of_bytes(&bytes);
        self.content.put(&digest, &bytes)?;

        let record = ExecutionRecord {
            execution_id: command.execution_id,
            capability_id: command.capability_id.clone(),
            capability_version: command.capability_version.clone(),
            actor_id: command.actor_id,
            actor_type: command.actor_type,
            workspace_id: command.workspace_id,
            project_id: command.project_id,
            correlation_id: command.correlation_id,
            started_at: Timestamp::now_utc(),
            completed_at: None,
            status: ExecutionStatus::Accepted,
            error_code: None,
            input_digest: Some(digest),
            output_digest: None,
            idempotency_key: command.idempotency_key.clone(),
            trace_context: None,
            execution_type: command.execution_type,
            parent_execution_id: command.parent_execution_id,
            handler_id: None,
        };
        self.executions.insert(&record)?;

        let task = DispatchTask {
            execution_id: command.execution_id,
            capability_id: command.capability_id.clone(),
            capability_version: command.capability_version.clone(),
            tenant_id: command.tenant_id.clone(),
            input_ref: digest.to_hex(),
            input_digest: digest.to_hex(),
            enqueued_at: Timestamp::now_utc(),
            state: DispatchState::Queued,
        };
        self.dispatch.enqueue(&task)?;

        Ok(Receipt {
            execution_id: command.execution_id.to_text(),
            status: Receipt::ACCEPTED_STATUS.to_string(),
            capability_id: command.capability_id.clone(),
            tenant: command.tenant_id.to_string(),
            input_ref: digest.to_hex(),
            input_digest: digest.to_hex(),
        })
    }

    /// 领取并推进一条受理任务：CAS 领取 → 复用 execution_id 走完
    /// `ACCEPTED→PENDING→AUTHORIZED→RUNNING` → 收尾队列位。队空返回 `None`。
    ///
    /// 关键纪律（B08 §1）：全程复用领取到的 `execution_id`，绝不调用会再次 begin 的
    /// 同步 `execute`；从内容存储回读原始输入，证明「重启后仍能拿到执行正文」。
    pub fn dispatch_next(&self) -> Result<Option<DispatchedTask>, RepositoryError> {
        let Some(task) = self.dispatch.claim_next()? else {
            return Ok(None);
        };
        let digest = ContentDigest::from_hex(&task.input_ref).map_err(|error| {
            RepositoryError::integrity(
                AssetKind::Execution,
                task.execution_id.to_text(),
                format!("派发输入引用不是合法摘要：{}", error.message),
            )
        })?;
        let bytes = self.content.get(&digest)?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Execution,
                task.execution_id.to_text(),
                "受控内容存储缺少受理任务的原始输入正文",
            )
        })?;
        let input: Value = serde_json::from_slice(&bytes).map_err(|error| {
            RepositoryError::integrity(
                AssetKind::Execution,
                task.execution_id.to_text(),
                format!("任务输入正文不可反序列化：{error}"),
            )
        })?;

        // 复用受理身份逐步 CAS；任一步非法迁移都会由仓储层返回 Conflict。
        self.executions
            .advance_status(task.execution_id, ExecutionStatus::Accepted, ExecutionStatus::Pending)?;
        self.executions
            .advance_status(task.execution_id, ExecutionStatus::Pending, ExecutionStatus::Authorized)?;
        self.executions.advance_status(
            task.execution_id,
            ExecutionStatus::Authorized,
            ExecutionStatus::Running,
        )?;

        self.dispatch.mark_completed(task.execution_id)?;

        Ok(Some(DispatchedTask {
            execution_id: task.execution_id,
            capability_id: task.capability_id.clone(),
            input,
            reached: ExecutionStatus::Running,
        }))
    }

    /// 恢复动作：把上次进程遗留的 CLAIMED 队列位重新回队（B08 验收「重启受理任务可恢复」）。
    pub fn recover(&self) -> RepositoryResult<usize> {
        self.dispatch.requeue_claimed()
    }

    /// 列出尚未完成派发的受理任务（重启回读入口）。
    pub fn pending(&self) -> RepositoryResult<Vec<DispatchTask>> {
        self.dispatch.list_queued()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;
    use modlattice_storage_sqlite::SqliteStore;
    use std::path::PathBuf;

    fn temp_store() -> (PathBuf, Arc<SqliteStore>) {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "modlattice-dispatcher-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            serial
        ));
        let store = Arc::new(SqliteStore::open(&dir).unwrap());
        (dir, store)
    }

    fn limits(business: usize, tenant: usize, queue: usize) -> BudgetLimits {
        BudgetLimits {
            max_in_flight_business: business,
            max_in_flight_per_tenant: tenant,
            max_payload_bytes: 1024,
            max_queue_depth: queue,
            reserved_control_slots: 2,
        }
    }

    fn command(tenant: &str) -> AcceptCommand {
        AcceptCommand {
            execution_id: ExecutionId::new(EntityId::now_v7()),
            capability_id: "generation.run".into(),
            capability_version: "1.0.0".into(),
            tenant_id: TenantId::parse(tenant).unwrap(),
            actor_id: ActorId::new(EntityId::now_v7()),
            actor_type: ActorType::System,
            workspace_id: WorkspaceId::new(EntityId::now_v7()),
            project_id: None,
            correlation_id: CorrelationId::new(EntityId::now_v7()),
            execution_type: ExecutionType::Generation,
            parent_execution_id: None,
            idempotency_key: None,
            input: serde_json::json!({"target": "app", "n": 3}),
        }
    }

    fn dispatcher(store: Arc<SqliteStore>, limits: BudgetLimits) -> Dispatcher {
        Dispatcher::new(
            Arc::clone(&store) as Arc<dyn ExecutionRepository>,
            Arc::clone(&store) as Arc<dyn DispatchRepository>,
            Arc::clone(&store) as Arc<dyn ContentStore>,
            limits,
        )
    }

    #[test]
    fn accept_then_dispatch_reuses_execution_id() {
        let (_dir, store) = temp_store();
        let dispatcher = dispatcher(Arc::clone(&store), limits(10, 10, 100));
        let cmd = command("acme");
        let receipt = dispatcher.accept(&cmd).unwrap();
        assert_eq!(receipt.status, "ACCEPTED");
        assert_eq!(receipt.execution_id, cmd.execution_id.to_text());

        let dispatched = dispatcher.dispatch_next().unwrap().unwrap();
        // §1：同一条执行身份被复用推进到 RUNNING，不是新造的执行。
        assert_eq!(dispatched.execution_id, cmd.execution_id);
        assert_eq!(dispatched.reached, ExecutionStatus::Running);

        let record = ExecutionRepository::get(&*store, cmd.execution_id)
            .unwrap()
            .expect("受理记录必须在");
        assert_eq!(record.status, ExecutionStatus::Running);
        assert_eq!(record.input_digest.map(|d| d.to_hex()), Some(receipt.input_digest));
        // 队列已收尾。
        assert_eq!(store.count_queued().unwrap(), 0);
        let _ = std::fs::remove_dir_all(&_dir);
    }

    #[test]
    fn overload_rejects_without_fake_accepted() {
        let (_dir, store) = temp_store();
        // 业务上界 2（减保留 2 = 0 空额度）：任何普通执行都应被拒。
        let dispatcher = dispatcher(Arc::clone(&store), limits(2, 2, 100));
        let err = dispatcher
            .accept(&command("acme"))
            .expect_err("饱和必须拒绝");
        assert!(err.is_overload_rejection(), "{err:?}");
        // 拒绝不得留下任何 ACCEPTED / 队列记录。
        assert_eq!(store.count_queued().unwrap(), 0);
        let _ = std::fs::remove_dir_all(&_dir);
    }
}
