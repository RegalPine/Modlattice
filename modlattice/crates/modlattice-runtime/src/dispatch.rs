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
    AdmissionCommand, AdmissionDecision, AdmissionError, AdmissionErrorKind, AdmissionRequest,
    AdmissionStatus, BudgetLimits, BudgetUsage, ExecutionAdmission, Receipt, Rejection, admit,
};
use modlattice_capability::{ExecutionFinalization, ExecutionStatus};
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
    /// B09 §4：在飞进程登记表。持有后 `cancel` 对 RUNNING 执行不只是推进状态，还会向真正
    /// 跑着的进程组发取消信号（`run_approved` 轮询到即 SIGKILL 整组并 `wait` 回收）。
    /// 缺省 `None`（纯状态机派发），保持 B08 既有装配不变。
    running: Option<Arc<crate::worker::RunningProcesses>>,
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
            running: None,
        }
    }

    /// 绑定在飞进程登记表：让 [`Self::cancel`] 对 RUNNING 执行真正打断进程组（B09 §4）。
    #[must_use]
    pub fn with_running_processes(
        mut self,
        registry: Arc<crate::worker::RunningProcesses>,
    ) -> Self {
        self.running = Some(registry);
        self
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
        let body = modlattice_kernel::canonical::serialize(&command.input).map_err(|error| {
            DispatchError::Repository(RepositoryError::serialization(error.message))
        })?;
        let payload_bytes = body.len();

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
            // §十一 A3：受理入口的租户是权威的（同一个值已随 dispatch_queue 落库），
            // 执行行必须带相同归属，否则协议读侧无法把它从别的租户里筛出去。
            tenant_id: Some(command.tenant_id.clone()),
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
        self.executions.advance_status(
            task.execution_id,
            ExecutionStatus::Accepted,
            ExecutionStatus::Pending,
        )?;
        self.executions.advance_status(
            task.execution_id,
            ExecutionStatus::Pending,
            ExecutionStatus::Authorized,
        )?;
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

    /// 查询一条执行的真实状态投影（B08 §5）：从权威 `executions` 回读，
    /// 返回与 REST／CLI／MCP 一致的状态、关联链、父子与产物引用（摘要）。
    ///
    /// §十一 A3：本方法是**无作用域的控制面读**（启动恢复、Worker 侧、测试使用），
    /// 协议层回读一律走 [`Dispatcher::status_scoped`]，否则单库形态下跨租户可读。
    pub fn status(&self, execution_id: ExecutionId) -> Result<ExecutionSnapshot, RepositoryError> {
        let record = self.executions.get(execution_id)?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Execution,
                execution_id.to_text(),
                "执行记录不存在，无法回读状态",
            )
        })?;
        Ok(ExecutionSnapshot::from_record(&record))
    }

    /// 按租户作用域回读执行状态（§十一 A3）：归属不符与不存在同为 `NotFound`。
    ///
    /// 不得回 `Conflict`／`Forbidden`：那会把「这条执行存在」泄露给越权方。
    pub fn status_scoped(
        &self,
        tenant: &TenantId,
        execution_id: ExecutionId,
    ) -> Result<ExecutionSnapshot, RepositoryError> {
        let record = self
            .executions
            .get_scoped(tenant, execution_id)?
            .ok_or_else(|| {
                RepositoryError::not_found(
                    AssetKind::Execution,
                    execution_id.to_text(),
                    "本租户作用域内没有该执行（不存在或不属于本租户）",
                )
            })?;
        Ok(ExecutionSnapshot::from_record(&record))
    }

    /// 按租户作用域取消（§十一 A3）：归属不符 → `NotFound`，不进入状态机。
    ///
    /// 为什么先做归属复检再调 [`Dispatcher::cancel`]：`executions` 的取消写按
    /// `execution_id` 定位，若不先筛归属则与无作用域路径无差异；复检不是装饰，
    /// 而是把「谁能取消哪条执行」这条判定固定在协议入口同一处。
    pub fn cancel_scoped(
        &self,
        tenant: &TenantId,
        execution_id: ExecutionId,
    ) -> Result<ExecutionStatus, DispatchError> {
        self.executions
            .get_scoped(tenant, execution_id)?
            .ok_or_else(|| {
                DispatchError::Repository(RepositoryError::not_found(
                    AssetKind::Execution,
                    execution_id.to_text(),
                    "本租户作用域内没有可取消的执行（不存在或不属于本租户）",
                ))
            })?;
        self.cancel(execution_id)
    }

    /// 取消一条受理／执行中的任务（B08 §4）：按合法迁移映射，绝不强行覆盖终态，
    /// 竞争由 CAS 决定。
    ///
    /// - **派发前取消**（ACCEPTED／PENDING／AUTHORIZED）：先退休尚未领取的 QUEUED 队列位，
    ///   再按合法迁移落到 REJECTED（记录「执行前取消」）——ARCH-014 §8.1 无
    ///   `PENDING→CANCELLED` 边，故不得伪造 CANCELLED。
    /// - **运行中取消**（RUNNING）：进入 CANCEL_REQUESTED；只有 B09 确认进程树结束才 CANCELLED。
    /// - 已在取消流程或已被拒绝／已取消 → 幂等返回当前态。
    /// - 其余终态（SUCCEEDED／FAILED／TIMED_OUT／NEEDS_RECOVERY）不可取消 → 由状态机裁决返回冲突。
    pub fn cancel(&self, execution_id: ExecutionId) -> Result<ExecutionStatus, DispatchError> {
        let record = self.executions.get(execution_id)?.ok_or_else(|| {
            DispatchError::Repository(RepositoryError::not_found(
                AssetKind::Execution,
                execution_id.to_text(),
                "取消目标执行不存在",
            ))
        })?;
        match record.status {
            // 派发前：先退休队列位（若尚未领取），再推进到非终态 PENDING，最后以原子终态提交 REJECTED。
            ExecutionStatus::Accepted => {
                let _retired = self.dispatch.cancel(execution_id)?;
                self.executions.advance_status(
                    execution_id,
                    ExecutionStatus::Accepted,
                    ExecutionStatus::Pending,
                )?;
                self.finalize_cancelled(execution_id, ExecutionStatus::Pending)
            }
            ExecutionStatus::Pending => {
                let _retired = self.dispatch.cancel(execution_id)?;
                self.finalize_cancelled(execution_id, ExecutionStatus::Pending)
            }
            ExecutionStatus::Authorized => {
                self.finalize_cancelled(execution_id, ExecutionStatus::Authorized)
            }
            // 运行中：只进 CANCEL_REQUESTED，真正的 CANCELLED 由 B09 确认。
            ExecutionStatus::Running => {
                self.executions.advance_status(
                    execution_id,
                    ExecutionStatus::Running,
                    ExecutionStatus::CancelRequested,
                )?;
                // B09 §4：若装配了在飞进程登记表，向真正跑着的进程组发取消信号；
                // 运行线程回收整组后由上层调 `confirm_cancelled` 落 CANCELLED。此处不谎称已取消。
                if let Some(registry) = &self.running
                    && let Some(handle) = registry.signal(&execution_id.to_text())
                {
                    handle.cancel();
                }
                Ok(ExecutionStatus::CancelRequested)
            }
            // 幂等：已处于取消链路的非终态或已取消／已拒绝。
            ExecutionStatus::CancelRequested => Ok(ExecutionStatus::CancelRequested),
            ExecutionStatus::Rejected => Ok(ExecutionStatus::Rejected),
            ExecutionStatus::Cancelled => Ok(ExecutionStatus::Cancelled),
            // 其余终态不可取消：交给状态机，非法迁移自然返回冲突（不强行覆盖）。
            other => {
                self.executions.advance_status(
                    execution_id,
                    other,
                    ExecutionStatus::CancelRequested,
                )?;
                Ok(other)
            }
        }
    }

    /// 以原子终态提交一次「执行前取消」（REJECTED + 稳定错误码）。
    fn finalize_cancelled(
        &self,
        execution_id: ExecutionId,
        expected_from: ExecutionStatus,
    ) -> Result<ExecutionStatus, DispatchError> {
        let finalization = ExecutionFinalization {
            execution_id,
            expected_from,
            status: ExecutionStatus::Rejected,
            completed_at: Some(Timestamp::now_utc()),
            error_code: Some(CANCEL_BEFORE_EXECUTION_CODE.to_string()),
            output_digest: None,
            handler_id: None,
        };
        self.executions
            .commit_finalization(&finalization, None, &[])?;
        Ok(ExecutionStatus::Rejected)
    }

    /// B09 §4：进程树已确认终止（Worker 对进程组发 SIGKILL 并 `wait` 回收后）时，把
    /// `CANCEL_REQUESTED` 落终态 `CANCELLED`。
    ///
    /// B08 的 [`Self::cancel`] 对运行中执行只推进到 `CANCEL_REQUESTED` 并**不谎称取消完成**；
    /// 真正的 `CANCELLED` 必须由本方法在拿到「整棵进程组已消失」的证据后提交。CAS 以
    /// `expected_from = CANCEL_REQUESTED` 守护：非取消链路的执行无法被确认（返回冲突），
    /// 已 `CANCELLED` 幂等返回。计划 §4「再持久化最终状态」即此。
    pub fn confirm_cancelled(
        &self,
        execution_id: ExecutionId,
    ) -> Result<ExecutionStatus, DispatchError> {
        let record = self.executions.get(execution_id)?.ok_or_else(|| {
            DispatchError::Repository(RepositoryError::not_found(
                AssetKind::Execution,
                execution_id.to_text(),
                "确认取消目标执行不存在",
            ))
        })?;
        if record.status == ExecutionStatus::Cancelled {
            return Ok(ExecutionStatus::Cancelled);
        }
        let finalization = ExecutionFinalization {
            execution_id,
            expected_from: ExecutionStatus::CancelRequested,
            status: ExecutionStatus::Cancelled,
            completed_at: Some(Timestamp::now_utc()),
            error_code: Some(CANCELLED_WHILE_RUNNING_CODE.to_string()),
            output_digest: None,
            handler_id: None,
        };
        self.executions
            .commit_finalization(&finalization, None, &[])?;
        Ok(ExecutionStatus::Cancelled)
    }

    /// B09 §4／R-007：宿主异常／Worker 进程消失导致 `RUNNING` 执行无法确认终态时，落**非终态**
    /// `NEEDS_RECOVERY`（区别于 `CANCELLED`），供后续恢复重放（→ RUNNING）或判 `FAILED`。
    ///
    /// 这是 B08 遗留「`Execution NEEDS_RECOVERY` 的进程树侧确认属 B09」的落地：只有真正拉起过
    /// 外部进程、又在回收前失去进程树证据的执行才进入该态；迁移合法性由状态机（`RUNNING→
    /// NEEDS_RECOVERY` 允许）与 CAS 共同保证。
    pub fn mark_needs_recovery(
        &self,
        execution_id: ExecutionId,
    ) -> Result<ExecutionStatus, DispatchError> {
        self.executions.advance_status(
            execution_id,
            ExecutionStatus::Running,
            ExecutionStatus::NeedsRecovery,
        )?;
        Ok(ExecutionStatus::NeedsRecovery)
    }
}

/// 派发前取消的稳定错误码（供三协议一致回读「执行前取消」）。
pub const CANCEL_BEFORE_EXECUTION_CODE: &str = "EXECUTION_CANCELLED_BEFORE_START";

/// 运行中取消、经进程树确认后落 `CANCELLED` 的稳定错误码（B09 §4，三协议一致回读）。
pub const CANCELLED_WHILE_RUNNING_CODE: &str = "EXECUTION_CANCELLED";

/// 执行状态的可跨协议一致快照（B08 §5：执行记录、关联链、父子执行、状态及错误三协议一致）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionSnapshot {
    /// 执行身份。
    pub execution_id: String,
    /// 状态字符串（11 态之一）。
    pub status: String,
    /// 能力 ID。
    pub capability_id: String,
    /// 能力契约版本。
    pub capability_version: String,
    /// 关联链标识。
    pub correlation_id: String,
    /// 父执行（可空）。
    pub parent_execution_id: Option<String>,
    /// 输入摘要（指向受控内容存储的产物引用）。
    pub input_digest: Option<String>,
    /// 输出摘要（成功时非空）。
    pub output_digest: Option<String>,
    /// 稳定错误码（失败／拒绝类终态非空）。
    pub error_code: Option<String>,
}

impl ExecutionSnapshot {
    fn from_record(record: &ExecutionRecord) -> Self {
        Self {
            execution_id: record.execution_id.to_text(),
            status: record.status.as_str().to_string(),
            capability_id: record.capability_id.clone(),
            capability_version: record.capability_version.clone(),
            correlation_id: record.correlation_id.to_text(),
            parent_execution_id: record.parent_execution_id.map(|id| id.to_text()),
            input_digest: record.input_digest.map(|d| d.to_hex()),
            output_digest: record.output_digest.map(|d| d.to_hex()),
            error_code: record.error_code.clone(),
        }
    }
}

// 领域快照逐字段投影为中立快照（与 adapter-common::AdmissionStatus 同形），
// 使三协议对同一条执行产生一致的对外文本。
impl From<ExecutionSnapshot> for AdmissionStatus {
    fn from(snapshot: ExecutionSnapshot) -> Self {
        Self {
            execution_id: snapshot.execution_id,
            status: snapshot.status,
            capability_id: snapshot.capability_id,
            capability_version: snapshot.capability_version,
            correlation_id: snapshot.correlation_id,
            parent_execution_id: snapshot.parent_execution_id,
            input_digest: snapshot.input_digest,
            output_digest: snapshot.output_digest,
            error_code: snapshot.error_code,
        }
    }
}

/// 仓储错误 → 中立受理错误（保留可移植的失败类别，供协议层映射状态码）。
fn map_repo_error(error: RepositoryError) -> AdmissionError {
    let kind = match &error {
        RepositoryError::NotFound { .. } => AdmissionErrorKind::NotFound,
        RepositoryError::Conflict { .. } | RepositoryError::AlreadyExists { .. } => {
            AdmissionErrorKind::RejectedState
        }
        RepositoryError::SerializationFailure { .. } => AdmissionErrorKind::InvalidInput,
        _ => AdmissionErrorKind::Storage,
    };
    AdmissionError::new(kind, error.to_string())
}

/// 派发错误 → 中立受理错误。
fn map_dispatch_error(error: DispatchError) -> AdmissionError {
    match error {
        DispatchError::Rejected(rejection) => AdmissionError::new(
            AdmissionErrorKind::Overloaded,
            format!(
                "{} 预算拒绝（上界 {}，当前/请求 {}）",
                rejection.kind.as_str(),
                rejection.limit,
                rejection.requested
            ),
        ),
        DispatchError::NotWellFormed => {
            AdmissionError::new(AdmissionErrorKind::Storage, "预算配置不自洽")
        }
        DispatchError::Repository(error) => map_repo_error(error),
    }
}

/// 把 [`Dispatcher`] 适配为三协议共享的可信受理入口 [`ExecutionAdmission`]（B08 §1／§6）。
///
/// 职责：把协议层传来的中性 [`AdmissionCommand`] 解析为领域身份（非法即
/// [`AdmissionErrorKind::InvalidIdentity`]），统一分配 `execution_id`，再交给
/// [`Dispatcher`] 做有界受理与持久派发。三协议共用同一实例 → 同一事实（B08 验收）。
pub struct DispatcherAdmission {
    dispatcher: Arc<Dispatcher>,
    resolve_type: Box<dyn Fn(&str) -> ExecutionType + Send + Sync>,
}

impl DispatcherAdmission {
    /// 以默认执行类型解析器（恒 Generation）包装（独占 Dispatcher）。
    #[must_use]
    pub fn new(dispatcher: Dispatcher) -> Self {
        Self::shared(Arc::new(dispatcher))
    }

    /// 以**共享** Dispatcher 包装（宿主需在受理入口之外复用同一派发器做
    /// 启动恢复／后台 `dispatch_next` 循环时使用，B08 §6／§9）。
    #[must_use]
    pub fn shared(dispatcher: Arc<Dispatcher>) -> Self {
        Self {
            dispatcher,
            resolve_type: Box::new(|_| ExecutionType::Generation),
        }
    }

    /// 自定义能力→执行类型解析（宿主按注册表派生时使用）。
    #[must_use]
    pub fn with_resolver(
        dispatcher: Dispatcher,
        resolve_type: impl Fn(&str) -> ExecutionType + Send + Sync + 'static,
    ) -> Self {
        Self::shared_with_resolver(Arc::new(dispatcher), resolve_type)
    }

    /// 共享 Dispatcher + 自定义解析器。
    #[must_use]
    pub fn shared_with_resolver(
        dispatcher: Arc<Dispatcher>,
        resolve_type: impl Fn(&str) -> ExecutionType + Send + Sync + 'static,
    ) -> Self {
        Self {
            dispatcher,
            resolve_type: Box::new(resolve_type),
        }
    }

    /// 内部派发器（宿主取用做后台 `dispatch_next`／`recover`）。
    #[must_use]
    pub fn dispatcher(&self) -> &Arc<Dispatcher> {
        &self.dispatcher
    }

    /// 将中性命令解析为领域受理命令（身份均严格校验）。
    fn to_accept_command(
        &self,
        command: &AdmissionCommand,
    ) -> Result<AcceptCommand, AdmissionError> {
        let invalid = AdmissionErrorKind::InvalidIdentity;
        let tenant_id = TenantId::parse(&command.tenant).ok_or_else(|| {
            AdmissionError::new(invalid, format!("租户标识非法：{}", command.tenant))
        })?;
        let actor_id = ActorId::parse(&command.actor_id).map_err(|error| {
            AdmissionError::new(invalid, format!("主体身份非法：{}", error.message))
        })?;
        let workspace_id = WorkspaceId::parse(&command.workspace_id).map_err(|error| {
            AdmissionError::new(invalid, format!("工作区身份非法：{}", error.message))
        })?;
        let correlation_id = CorrelationId::parse(&command.correlation_id).map_err(|error| {
            AdmissionError::new(invalid, format!("关联链非法：{}", error.message))
        })?;
        Ok(AcceptCommand {
            // 受理即分配统一身份，后续 Dispatcher 必须复用（B08 §1）。
            execution_id: ExecutionId::generate(),
            capability_id: command.capability_id.clone(),
            capability_version: command.capability_version.clone(),
            tenant_id,
            actor_id,
            actor_type: ActorType::System,
            workspace_id,
            project_id: None,
            correlation_id,
            execution_type: (self.resolve_type)(&command.capability_id),
            parent_execution_id: None,
            idempotency_key: command.idempotency_key.clone(),
            input: command.input.clone(),
        })
    }
}

impl ExecutionAdmission for DispatcherAdmission {
    fn accept(&self, command: &AdmissionCommand) -> Result<Receipt, AdmissionError> {
        let accept = self.to_accept_command(command)?;
        self.dispatcher.accept(&accept).map_err(map_dispatch_error)
    }

    fn status(
        &self,
        tenant: &TenantId,
        execution_id: &str,
    ) -> Result<AdmissionStatus, AdmissionError> {
        let id = ExecutionId::parse(execution_id).map_err(|error| {
            AdmissionError::new(
                AdmissionErrorKind::InvalidIdentity,
                format!("执行身份非法：{}", error.message),
            )
        })?;
        // §十一 A3：协议回读带租户作用域，跨租户与不存在同为 NotFound。
        self.dispatcher
            .status_scoped(tenant, id)
            .map(AdmissionStatus::from)
            .map_err(map_repo_error)
    }

    fn cancel(
        &self,
        tenant: &TenantId,
        execution_id: &str,
    ) -> Result<AdmissionStatus, AdmissionError> {
        let id = ExecutionId::parse(execution_id).map_err(|error| {
            AdmissionError::new(
                AdmissionErrorKind::InvalidIdentity,
                format!("执行身份非法：{}", error.message),
            )
        })?;
        // 取消前先过归属关（§十一 A3），取消成功后按同一作用域回读新状态
        // （§4／§5：三协议看到一致的回读事实）。
        self.dispatcher
            .cancel_scoped(tenant, id)
            .map_err(map_dispatch_error)?;
        self.dispatcher
            .status_scoped(tenant, id)
            .map(AdmissionStatus::from)
            .map_err(map_repo_error)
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
        assert_eq!(
            record.input_digest.map(|d| d.to_hex()),
            Some(receipt.input_digest)
        );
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

    #[test]
    fn pre_dispatch_cancel_rejects_and_retires_queue() {
        let (_dir, store) = temp_store();
        let dispatcher = dispatcher(Arc::clone(&store), limits(10, 10, 100));
        let cmd = command("acme");
        let receipt = dispatcher.accept(&cmd).unwrap();
        assert_eq!(receipt.status, "ACCEPTED");

        // 尚未派发就取消 → 按合法迁移落 REJECTED（执行前取消）。
        let reached = dispatcher.cancel(cmd.execution_id).unwrap();
        assert_eq!(reached, ExecutionStatus::Rejected);

        // 状态回读：REJECTED + 稳定的「执行前取消」错误码（B08 §5 投影）。
        let snapshot = dispatcher.status(cmd.execution_id).unwrap();
        assert_eq!(snapshot.status, "REJECTED");
        assert_eq!(
            snapshot.error_code.as_deref(),
            Some(CANCEL_BEFORE_EXECUTION_CODE)
        );
        // 队列位已退休 → 不会再被派发。
        assert_eq!(store.count_queued().unwrap(), 0);
        assert!(
            dispatcher.dispatch_next().unwrap().is_none(),
            "已取消的任务不得再被领取推进"
        );
        // 幂等：重复取消已 REJECTED → 返回当前态，不再改写。
        assert_eq!(
            dispatcher.cancel(cmd.execution_id).unwrap(),
            ExecutionStatus::Rejected
        );
        let _ = std::fs::remove_dir_all(&_dir);
    }

    #[test]
    fn running_cancel_requests_but_does_not_finalize() {
        let (_dir, store) = temp_store();
        let dispatcher = dispatcher(Arc::clone(&store), limits(10, 10, 100));
        let cmd = command("acme");
        dispatcher.accept(&cmd).unwrap();
        // 先派发到 RUNNING。
        dispatcher.dispatch_next().unwrap().unwrap();
        assert_eq!(
            dispatcher.status(cmd.execution_id).unwrap().status,
            "RUNNING"
        );

        // RUNNING 取消 → 只进 CANCEL_REQUESTED，真正的 CANCELLED 属 B09。
        let reached = dispatcher.cancel(cmd.execution_id).unwrap();
        assert_eq!(reached, ExecutionStatus::CancelRequested);
        assert_eq!(
            dispatcher.status(cmd.execution_id).unwrap().status,
            "CANCEL_REQUESTED"
        );
        // 取消是幂等的：已在取消链路再取消不强行覆盖终态。
        assert_eq!(
            dispatcher.cancel(cmd.execution_id).unwrap(),
            ExecutionStatus::CancelRequested
        );
        let _ = std::fs::remove_dir_all(&_dir);
    }

    #[test]
    fn confirm_cancelled_finalizes_only_after_process_tree_gone() {
        let (_dir, store) = temp_store();
        let dispatcher = dispatcher(Arc::clone(&store), limits(10, 10, 100));
        let cmd = command("acme");
        dispatcher.accept(&cmd).unwrap();
        // 派发到 RUNNING，再请求取消停在 CANCEL_REQUESTED（B08 不谎称取消完成）。
        dispatcher.dispatch_next().unwrap().unwrap();
        assert_eq!(
            dispatcher.cancel(cmd.execution_id).unwrap(),
            ExecutionStatus::CancelRequested
        );

        // B09 §4：拿到「整棵进程组已消失」的证据后，确认落终态 CANCELLED。
        assert_eq!(
            dispatcher.confirm_cancelled(cmd.execution_id).unwrap(),
            ExecutionStatus::Cancelled
        );
        let snapshot = dispatcher.status(cmd.execution_id).unwrap();
        assert_eq!(snapshot.status, "CANCELLED");
        assert_eq!(
            snapshot.error_code.as_deref(),
            Some(CANCELLED_WHILE_RUNNING_CODE)
        );
        // 幂等：已 CANCELLED 再确认返回当前态，不再改写。
        assert_eq!(
            dispatcher.confirm_cancelled(cmd.execution_id).unwrap(),
            ExecutionStatus::Cancelled
        );
        let _ = std::fs::remove_dir_all(&_dir);
    }

    #[test]
    fn confirm_cancelled_rejects_non_cancel_chain() {
        let (_dir, store) = temp_store();
        let dispatcher = dispatcher(Arc::clone(&store), limits(10, 10, 100));
        let cmd = command("acme");
        dispatcher.accept(&cmd).unwrap();
        // 仍处 ACCEPTED（未派发），不在取消链路上：确认取消必须被 CAS 拒绝。
        dispatcher
            .confirm_cancelled(cmd.execution_id)
            .expect_err("非 CANCEL_REQUESTED 的执行不得被确认为 CANCELLED");
        // 原始 ACCEPTED 记录未被篡改。
        assert_eq!(
            dispatcher.status(cmd.execution_id).unwrap().status,
            "ACCEPTED"
        );
        let _ = std::fs::remove_dir_all(&_dir);
    }

    #[test]
    fn running_execution_marks_needs_recovery_as_non_terminal() {
        let (_dir, store) = temp_store();
        let dispatcher = dispatcher(Arc::clone(&store), limits(10, 10, 100));
        let cmd = command("acme");
        dispatcher.accept(&cmd).unwrap();
        dispatcher.dispatch_next().unwrap().unwrap();
        assert_eq!(
            dispatcher.status(cmd.execution_id).unwrap().status,
            "RUNNING"
        );

        // B09 §4／R-007：宿主失去进程树证据 → 落非终态 NEEDS_RECOVERY（区别于 CANCELLED）。
        assert_eq!(
            dispatcher.mark_needs_recovery(cmd.execution_id).unwrap(),
            ExecutionStatus::NeedsRecovery
        );
        let record = ExecutionRepository::get(&*store, cmd.execution_id)
            .unwrap()
            .expect("执行记录必须在");
        assert_eq!(record.status, ExecutionStatus::NeedsRecovery);
        // 非终态：completed_at 不应被写入（仍可恢复重放或判 FAILED）。
        assert!(record.completed_at.is_none(), "NEEDS_RECOVERY 必须是非终态");
        let _ = std::fs::remove_dir_all(&_dir);
    }

    #[test]
    fn running_cancel_signals_live_process_group() {
        // B09 §4：绑定登记表后，对 RUNNING 执行的 cancel 必须真正打断正在跑的进程组。
        let (_dir, store) = temp_store();
        let registry = Arc::new(crate::worker::RunningProcesses::new());
        let dispatcher = dispatcher(Arc::clone(&store), limits(10, 10, 100))
            .with_running_processes(Arc::clone(&registry));
        let cmd = command("acme");
        dispatcher.accept(&cmd).unwrap();
        dispatcher.dispatch_next().unwrap().unwrap(); // → RUNNING
        let exec_id = cmd.execution_id.to_text();

        // 先登记令牌再拉起一个长 sleep；后台线程用 run_approved 真实执行。
        let token = registry.register(&exec_id);
        let runner = std::thread::spawn(move || {
            let inv = crate::worker::SanitizedInvocation {
                program: crate::worker::ProgramId::new("sleep").expect("sleep 合法裸名"),
                args: vec!["30".to_string()],
                cwd: std::env::temp_dir(),
                env: vec![(
                    "PATH".to_string(),
                    std::env::var("PATH").unwrap_or_default(),
                )],
            };
            let limits = crate::worker::ResourceLimits {
                timeout: std::time::Duration::from_secs(30),
                max_stdout_bytes: 1024,
                max_stderr_bytes: 1024,
            };
            crate::worker::process::run_approved(&inv, &limits, &token)
        });
        // 让进程真正跑起来。
        std::thread::sleep(std::time::Duration::from_millis(150));

        assert_eq!(
            dispatcher.cancel(cmd.execution_id).unwrap(),
            ExecutionStatus::CancelRequested
        );
        let outcome = runner.join().unwrap().expect("sleep 应可执行");
        assert!(outcome.cancelled, "运行中取消应真正打断进程组");
        registry.complete(&exec_id);
        let _ = std::fs::remove_dir_all(&_dir);
    }
}
