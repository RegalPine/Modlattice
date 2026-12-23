//! 能力执行服务（MLT-IMPL-07 §6 + ADR-005「应用服务是唯一能力入口」）。
//!
//! ## 适配器为什么绕不过去
//!
//! 本服务只接受**协议层文本**（能力 ID、版本文本、输入 JSON、幂等键），内部才组装成
//! [`CapabilityExecutionRequest`] 并交给 [`CapabilityExecutor`]。协议适配器（MCP/CLI/REST）
//! 拿不到注册表、拿不到 Handler、也拿不到执行记录端口，因此不存在「直接调 Handler」
//! 这条通路——这正是 §16 验收 6 的结构化保证，而不是靠约定提醒。
//!
//! ## `ExecutionContext` 由调用边界提供，不由请求体提供
//!
//! §6.2「调用方不得伪造 ExecutionContext」的含义是：**身份来自已认证的边界**，
//! 不来自请求体字段。因此本服务的方法签名把上下文与输入分开收：
//! `context` 由边界构造，`input` 里若出现身份类保留键，服务层当场拒
//! （[`forged_identity_field`]），执行器还会再拦一道（纵深防御，同一套词表）。
//!
//! ## 执行成功 ≠ 业务成功
//!
//! 返回值是 [`CapabilityExecutionResult`]：`status` 说执行器有没有跑完，
//! `business_outcome` 说业务规则满不满足。调用方两者都要看，见
//! [`modlattice_capability::business_outcome`]。

use std::sync::Arc;

use crate::error::ApplicationError;
use modlattice_capability::{
    CapabilityError, CapabilityExecutionRequest, CapabilityExecutionResult, CapabilityExecutor,
    DelegationResolver, forged_identity_field, is_delegated_subject,
};
use modlattice_kernel::ExecutionContext;

/// 执行用例名。
const USE_EXECUTE: &str = "execute_capability";

/// 能力执行服务：协议边界与执行器之间的唯一通道。
pub struct CapabilityExecutionService {
    executor: Arc<dyn CapabilityExecutor>,
    /// 宿主可信侧的委托解析器（§8.2）。`None` 表示未装配委托链（如 REST/CLI）。
    delegation_resolver: Option<Arc<dyn DelegationResolver>>,
}

impl CapabilityExecutionService {
    /// 以执行器端口构造（不装配委托解析器）。
    pub fn new(executor: Arc<dyn CapabilityExecutor>) -> Self {
        Self {
            executor,
            delegation_resolver: None,
        }
    }

    /// 注入宿主可信侧的委托解析器，启用 §8.2 委托通道（仅受委托主体路径生效）。
    #[must_use]
    pub fn with_delegation_resolver(mut self, resolver: Arc<dyn DelegationResolver>) -> Self {
        self.delegation_resolver = Some(resolver);
        self
    }

    /// 递交一次能力调用。
    ///
    /// 版本必填：非法版本文本（`latest`、空串）在构造请求期即被拒，
    /// 不存在「默认取最新」这条通道（§3.4）。
    pub fn execute(
        &self,
        context: &ExecutionContext,
        capability_id: &str,
        capability_version: &str,
        input: serde_json::Value,
        idempotency_key: Option<String>,
    ) -> Result<CapabilityExecutionResult, ApplicationError> {
        // 先拦身份伪造：这条判定的诊断价值在于「你试图用输入体冒充主体」，
        // 若留到执行器里，报错会被包成一次真实执行的 FAILED 记录。
        if let Some(field) = forged_identity_field(&input) {
            return Err(ApplicationError::new(
                CapabilityError::invalid_field(
                    format!("/input/{field}"),
                    format!("输入携带保留身份字段 `{field}`：身份只来自执行上下文（§6.2）"),
                )
                .to_domain_error(),
                USE_EXECUTE,
            ));
        }
        let mut request = CapabilityExecutionRequest::new(
            capability_id,
            capability_version,
            input,
            idempotency_key,
        )
        .map_err(|error| ApplicationError::new(error.to_domain_error(), USE_EXECUTE))?;
        // §8.2：仅对受委托主体（Agent / MCP 客户端）从宿主可信存储解析委托并贴入请求。
        // 委托不来自客户端参数（入参无此路径），故不可被伪造；REST/CLI 等非委托主体不受影响。
        if let Some(resolver) = self.delegation_resolver.as_ref()
            && is_delegated_subject(context.actor_type())
            && let Some(delegation) = resolver.resolve(&context.actor_id(), &request.capability_id)
        {
            request = request.with_delegation(delegation);
        }
        self.executor
            .execute(context, &request)
            .map_err(|error| ApplicationError::new(error.to_domain_error(), USE_EXECUTE))
    }
}
