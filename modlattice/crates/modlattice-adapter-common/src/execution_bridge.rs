//! 中立同步有界预算／回执接口（完整 P0 收口 B08 §1／§3）。
//!
//! ## 职责边界
//!
//! 本模块只提供**协议无关、运行时无关**的受理判定与回执契约：四类预算
//! （业务／租户／载荷／排队）是否放行、控制操作的独立保留容量、以及异步受理返回的
//! `Receipt`（对应 HTTP 202 / MCP `202-pending` / CLI 受理退出）。真正的 Tokio 包装、
//! 许可持有与释放、进程/任务树终止确认仍留在各协议 crate（ADR-016 不在共享层引 async）。
//!
//! ## 为什么是纯判定
//!
//! 受理决策必须是**确定性**的：同一 `(limits, usage, request)` 永远给出同一结论，
//! 才能被 `admission_limits` 集成测试在持续饱和下反复核对「过载不创建虚假 ACCEPTED」。
//! 因此这里不持锁、不读时钟、不产生身份——身份与用量快照由调用方（Dispatcher／协议层）
//! 传入，本模块只做算术比较与优先级裁决。
//!
//! ## 保留容量
//!
//! `reserved_control_slots` 是查询／取消这类控制操作**独享**的额度：即便业务额度已饱和，
//! 只要保留容量未满，控制请求仍须放行，否则会「过载到连取消都进不来」。普通执行请求
//! 不得占用保留容量（它只能在 `business` 可用额度内竞争）。

use serde::{Deserialize, Serialize};

use modlattice_kernel::TenantId;

/// 四类预算中的一种（B08 §3：业务／租户／载荷／排队均有界）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetKind {
    /// 全局在飞执行数上界。
    Business,
    /// 单租户在飞执行数上界。
    Tenant,
    /// 单条任务输入字节数上界。
    Payload,
    /// 持久队列积压深度上界。
    Queue,
}

impl BudgetKind {
    /// 稳定字符串标识（供错误上下文与三协议一致投影）。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Business => "business",
            Self::Tenant => "tenant",
            Self::Payload => "payload",
            Self::Queue => "queue",
        }
    }
}

/// 预算配置：每类预算的硬上界与控制操作保留容量。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetLimits {
    /// 全局在飞执行数上界（不含控制操作）。
    pub max_in_flight_business: usize,
    /// 单租户在飞执行数上界。
    pub max_in_flight_per_tenant: usize,
    /// 单条任务输入字节数上界。
    pub max_payload_bytes: usize,
    /// 持久队列积压深度上界（受理但尚未被 Dispatcher 领取）。
    pub max_queue_depth: usize,
    /// 控制操作（查询／取消）独立保留容量，普通执行不得侵占。
    pub reserved_control_slots: usize,
}

impl BudgetLimits {
    /// 校验预算自洽：上界不得为 0（0 表示「一切皆拒」应改由开关表达，而非预算）。
    #[must_use]
    pub fn is_well_formed(self) -> bool {
        self.max_in_flight_business > 0
            && self.max_in_flight_per_tenant > 0
            && self.max_payload_bytes > 0
            && self.max_queue_depth > 0
    }
}

/// 某一时刻的真实用量快照（由 Dispatcher／协议层从权威状态读出后传入）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetUsage {
    /// 当前全局在飞执行数（业务，不含控制）。
    pub in_flight_business: usize,
    /// 该请求所属租户当前在飞执行数。
    pub in_flight_for_tenant: usize,
    /// 当前持久队列积压深度。
    pub queue_depth: usize,
    /// 当前正在处理的控制操作数。
    pub active_control: usize,
}

/// 一次受理请求的最小判定输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionRequest {
    /// 租户标识（预算按租户分桶）。
    pub tenant: String,
    /// 任务输入字节数（载荷预算判定）。
    pub payload_bytes: usize,
    /// 是否为控制操作（查询／取消），控制操作走保留容量而非业务额度。
    pub is_control: bool,
}

impl AdmissionRequest {
    /// 普通执行受理请求。
    #[must_use]
    pub fn execution(tenant: impl Into<String>, payload_bytes: usize) -> Self {
        Self {
            tenant: tenant.into(),
            payload_bytes,
            is_control: false,
        }
    }

    /// 控制操作请求（查询／取消），仅消耗保留容量。
    #[must_use]
    pub fn control(tenant: impl Into<String>) -> Self {
        Self {
            tenant: tenant.into(),
            payload_bytes: 0,
            is_control: true,
        }
    }
}

/// 受理被拒的原因，携带可读的越界数值供协议层映射错误码。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rejection {
    /// 触发的预算维度。
    pub kind: BudgetKind,
    /// 配置的硬上界。
    pub limit: usize,
    /// 请求实际需要的量（或当前用量）。
    pub requested: usize,
}

/// 受理判定结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdmissionDecision {
    /// 放行：调用方据此创建 ACCEPTED 记录并持久化任务输入引用。
    Admitted,
    /// 拒绝：绝不创建虚假 ACCEPTED（B08 验收：过载不产生假受理）。
    Rejected(Rejection),
}

impl AdmissionDecision {
    #[must_use]
    pub fn is_admitted(&self) -> bool {
        matches!(self, Self::Admitted)
    }
}

/// 受理判定纯函数：按固定优先级裁决四类预算与控制保留容量。
///
/// 优先级（先拒者先定）：载荷越界 → 控制保留容量（仅控制请求）→ 业务在飞 →
/// 租户在飞 → 队列深度。控制请求只受「载荷（恒为 0，跳过）」与「保留容量」约束，
/// 不受业务／租户／排队额度限制，确保过载时仍能取消。
#[must_use]
pub fn admit(
    limits: &BudgetLimits,
    usage: &BudgetUsage,
    request: &AdmissionRequest,
) -> AdmissionDecision {
    // 载荷预算：对执行请求生效；控制请求 payload_bytes 恒 0。
    if request.payload_bytes > limits.max_payload_bytes {
        return AdmissionDecision::Rejected(Rejection {
            kind: BudgetKind::Payload,
            limit: limits.max_payload_bytes,
            requested: request.payload_bytes,
        });
    }
    if request.is_control {
        // 控制操作只竞争保留容量。
        if usage.active_control >= limits.reserved_control_slots {
            return AdmissionDecision::Rejected(Rejection {
                kind: BudgetKind::Business,
                limit: limits.reserved_control_slots,
                requested: usage.active_control,
            });
        }
        return AdmissionDecision::Admitted;
    }
    // 普通执行：不得侵占保留容量，只在业务额度内竞争。
    let business_headroom = limits
        .max_in_flight_business
        .saturating_sub(limits.reserved_control_slots);
    if usage.in_flight_business >= business_headroom {
        return AdmissionDecision::Rejected(Rejection {
            kind: BudgetKind::Business,
            limit: business_headroom,
            requested: usage.in_flight_business,
        });
    }
    if usage.in_flight_for_tenant >= limits.max_in_flight_per_tenant {
        return AdmissionDecision::Rejected(Rejection {
            kind: BudgetKind::Tenant,
            limit: limits.max_in_flight_per_tenant,
            requested: usage.in_flight_for_tenant,
        });
    }
    if usage.queue_depth >= limits.max_queue_depth {
        return AdmissionDecision::Rejected(Rejection {
            kind: BudgetKind::Queue,
            limit: limits.max_queue_depth,
            requested: usage.queue_depth,
        });
    }
    AdmissionDecision::Admitted
}

/// 异步受理成功后返回给协议层的回执（HTTP 202 的语义核心）。
///
/// `execution_id` 由 Dispatcher 侧统一生成并复用，Dispatcher 从 ACCEPTED 推进时
/// **必须使用同一 id**（B08 §1：不得再次 begin 生成新执行）。`input_ref` 与
/// `input_digest` 指向受控内容存储里保存的重启所需正文，原始输入不落 executions／日志。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    /// 复用给 Dispatcher 的执行 ID。
    pub execution_id: String,
    /// 受理态状态字符串（恒为 "ACCEPTED"）。
    pub status: String,
    /// 能力 ID。
    pub capability_id: String,
    /// 租户标识（回读与授权校验用）。
    pub tenant: String,
    /// 任务输入在受控内容存储中的引用（不透明句柄／摘要键）。
    pub input_ref: String,
    /// 任务输入内容摘要（canonical，供幂等与重启校验）。
    pub input_digest: String,
}

impl Receipt {
    /// 受理态标识（异步入口成功受理后的稳定状态串）。
    pub const ACCEPTED_STATUS: &'static str = "ACCEPTED";
}

/// 协议层递给可信受理入口的最小命令（B08 §1／§6）。
///
/// 字段均来自**已认证的调用上下文**（主体／工作区／租户由协议层从身份入口填入），
/// 本层不生成身份、不做授权——那是宿主侧可信入口的职责。`execution_id` 不在这里：
/// 由受理实现（runtime 的 `Dispatcher`）统一分配并**复用**到后续生命周期（B08 §1）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionCommand {
    /// 目标能力。
    pub capability_id: String,
    /// 能力契约版本。
    pub capability_version: String,
    /// 租户（预算分桶与按租户保护）。
    pub tenant: String,
    /// 已认证主体（受控 UUID 文本）。
    pub actor_id: String,
    /// 所属工作区（受控 UUID 文本）。
    pub workspace_id: String,
    /// 关联链（受控 UUID 文本）。
    pub correlation_id: String,
    /// 幂等键（可空）。
    pub idempotency_key: Option<String>,
    /// 原始任务输入（受理实现写入受控内容存储，不进 executions／日志）。
    pub input: serde_json::Value,
}

/// 受理／查询／取消失败的可移植原因（协议层据此映射 HTTP 状态／CLI 退出码／JSON-RPC）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionErrorKind {
    /// 四类预算任一越界（可重试）——HTTP 429／503。
    Overloaded,
    /// 目标执行不存在——HTTP 404。
    NotFound,
    /// 身份字符串非法（非受控 UUID／租户形状）——HTTP 400。
    InvalidIdentity,
    /// 输入形状非法（不可 canonical 序列化）——HTTP 400。
    InvalidInput,
    /// 当前状态不允许该操作（如取消已终结执行）——HTTP 409。
    RejectedState,
    /// 存储／持久层故障——HTTP 500。
    Storage,
}

/// 携带可读信息的受理失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionError {
    /// 失败类别。
    pub kind: AdmissionErrorKind,
    /// 人读诊断（协议层原样投影到 `message`）。
    pub message: String,
}

impl AdmissionError {
    /// 构造一个失败。
    #[must_use]
    pub fn new(kind: AdmissionErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

/// 执行状态的可跨协议一致快照（B08 §5：三协议回读同一事实的公共形态）。
///
/// 全部字段是稳定的中性文本／摘要串，不绑定任何领域类型，使 REST／CLI／MCP 能对
/// 同一条执行产生**逐字段一致**的投影。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionStatus {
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
    /// 输入摘要（产物引用）。
    pub input_digest: Option<String>,
    /// 输出摘要（成功时非空）。
    pub output_digest: Option<String>,
    /// 稳定错误码（失败／拒绝类终态非空）。
    pub error_code: Option<String>,
}

/// 有界受理的可信入口（B08 验收「三协议完成相同操作并回读同一事实」）。
///
/// 三种协议适配器共享**同一个实现**（runtime 的 `DispatcherAdmission`），本层只定义契约：
/// - [`accept`](ExecutionAdmission::accept) 有界受理一条异步任务，合格返回 [`Receipt`]（→ 202）；
///   过载／非法即拒，绝不创建虚假 ACCEPTED。
/// - [`status`](ExecutionAdmission::status) 回读真实执行状态投影。
/// - [`cancel`](ExecutionAdmission::cancel) 按合法迁移取消并回读新状态。
///
/// §十一 A3：`status`／`cancel` 的租户参数是**签名强制**而非可选过滤。存储收敛为
/// SQLite 单库后数据库层无 RLS 兜底（计划 §一 明确接受的缺口），不按租户筛就是
/// 全库可读；调用侧的 `tenant` 只能来自已验证会话或宿主自身配置。归属不符与
/// 「不存在」同为 `NotFound`，不得以 403 类结论泄露其它租户的执行存在性。
pub trait ExecutionAdmission: Send + Sync {
    /// 有界受理一条异步执行。
    fn accept(&self, command: &AdmissionCommand) -> Result<Receipt, AdmissionError>;

    /// 按租户作用域回读一条执行的真实状态投影（§5／§十一 A3）。
    fn status(
        &self,
        tenant: &TenantId,
        execution_id: &str,
    ) -> Result<AdmissionStatus, AdmissionError>;

    /// 按租户作用域取消一条执行并回读新状态（§4／§十一 A3）。
    fn cancel(
        &self,
        tenant: &TenantId,
        execution_id: &str,
    ) -> Result<AdmissionStatus, AdmissionError>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::sync::Arc;

    fn limits() -> BudgetLimits {
        BudgetLimits {
            max_in_flight_business: 10,
            max_in_flight_per_tenant: 3,
            max_payload_bytes: 1024,
            max_queue_depth: 100,
            reserved_control_slots: 2,
        }
    }

    #[test]
    fn idle_admits_execution() {
        let decision = admit(
            &limits(),
            &BudgetUsage::default(),
            &AdmissionRequest::execution("t1", 512),
        );
        assert_eq!(decision, AdmissionDecision::Admitted);
    }

    #[test]
    fn oversize_payload_rejected_before_any_other_budget() {
        let decision = admit(
            &limits(),
            &BudgetUsage::default(),
            &AdmissionRequest::execution("t1", 2048),
        );
        assert_eq!(
            decision,
            AdmissionDecision::Rejected(Rejection {
                kind: BudgetKind::Payload,
                limit: 1024,
                requested: 2048,
            })
        );
    }

    #[test]
    fn business_saturation_rejects_but_control_still_admits_via_reserved() {
        // 业务额度 = 10 - 保留 2 = 8；用量 8 即饱和。
        let usage = BudgetUsage {
            in_flight_business: 8,
            in_flight_for_tenant: 1,
            queue_depth: 5,
            active_control: 0,
        };
        let exec = admit(&limits(), &usage, &AdmissionRequest::execution("t1", 10));
        assert_eq!(
            exec,
            AdmissionDecision::Rejected(Rejection {
                kind: BudgetKind::Business,
                limit: 8,
                requested: 8,
            })
        );
        // 控制操作在保留容量内仍须放行——过载时取消不能进不来。
        let ctrl = admit(&limits(), &usage, &AdmissionRequest::control("t1"));
        assert_eq!(ctrl, AdmissionDecision::Admitted);
    }

    #[test]
    fn control_capacity_exhausted_rejects_control() {
        let usage = BudgetUsage {
            active_control: 2,
            ..BudgetUsage::default()
        };
        let ctrl = admit(&limits(), &usage, &AdmissionRequest::control("t1"));
        assert_eq!(
            ctrl,
            AdmissionDecision::Rejected(Rejection {
                kind: BudgetKind::Business,
                limit: 2,
                requested: 2,
            })
        );
    }

    #[test]
    fn tenant_bucket_is_bounded_independently() {
        let usage = BudgetUsage {
            in_flight_business: 2,
            in_flight_for_tenant: 3,
            queue_depth: 0,
            active_control: 0,
        };
        let decision = admit(&limits(), &usage, &AdmissionRequest::execution("t1", 10));
        assert_eq!(
            decision,
            AdmissionDecision::Rejected(Rejection {
                kind: BudgetKind::Tenant,
                limit: 3,
                requested: 3,
            })
        );
    }

    #[test]
    fn queue_depth_is_bounded() {
        let usage = BudgetUsage {
            queue_depth: 100,
            ..BudgetUsage::default()
        };
        let decision = admit(&limits(), &usage, &AdmissionRequest::execution("t1", 10));
        assert_eq!(
            decision,
            AdmissionDecision::Rejected(Rejection {
                kind: BudgetKind::Queue,
                limit: 100,
                requested: 100,
            })
        );
    }

    #[test]
    fn decision_is_deterministic() {
        let usage = BudgetUsage {
            in_flight_business: 9,
            in_flight_for_tenant: 1,
            queue_depth: 50,
            active_control: 1,
        };
        let request = AdmissionRequest::execution("t1", 100);
        let first = admit(&limits(), &usage, &request);
        let second = admit(&limits(), &usage, &request);
        assert_eq!(first, second, "同一输入必须给出同一受理结论");
    }

    #[test]
    fn well_formed_flags_zero_bounds() {
        assert!(limits().is_well_formed());
        let bad = BudgetLimits {
            max_payload_bytes: 0,
            ..limits()
        };
        assert!(!bad.is_well_formed());
    }

    #[test]
    fn admission_port_is_object_safe() {
        // 锁死 ExecutionAdmission 可作为 `Arc<dyn ExecutionAdmission>` 被三协议共享。
        struct Probe;
        impl ExecutionAdmission for Probe {
            fn accept(&self, _command: &AdmissionCommand) -> Result<Receipt, AdmissionError> {
                Err(AdmissionError::new(
                    AdmissionErrorKind::Overloaded,
                    "saturated",
                ))
            }
            fn status(
                &self,
                _tenant: &TenantId,
                _execution_id: &str,
            ) -> Result<AdmissionStatus, AdmissionError> {
                Err(AdmissionError::new(AdmissionErrorKind::NotFound, "absent"))
            }
            fn cancel(
                &self,
                _tenant: &TenantId,
                _execution_id: &str,
            ) -> Result<AdmissionStatus, AdmissionError> {
                Err(AdmissionError::new(
                    AdmissionErrorKind::RejectedState,
                    "settled",
                ))
            }
        }
        let port: Arc<dyn ExecutionAdmission> = Arc::new(Probe);
        let command = AdmissionCommand {
            capability_id: "generation.run".into(),
            capability_version: "1.0.0".into(),
            tenant: "acme".into(),
            actor_id: "a".into(),
            workspace_id: "w".into(),
            correlation_id: "c".into(),
            idempotency_key: None,
            input: serde_json::json!({"n": 1}),
        };
        let err = port.accept(&command).expect_err("Probe 恒拒");
        assert_eq!(err.kind, AdmissionErrorKind::Overloaded);
        // §十一 A3：回读／取消都要带租户作用域（契约层不留无作用域入口）。
        let scope = TenantId::parse("acme").expect("夹具租户合法");
        assert_eq!(
            port.status(&scope, "missing").unwrap_err().kind,
            AdmissionErrorKind::NotFound
        );
        assert_eq!(
            port.cancel(&scope, "settled").unwrap_err().kind,
            AdmissionErrorKind::RejectedState
        );
    }
}
