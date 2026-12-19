//! 能力注册服务（MLT-IMPL-07 §4.1 + ADR-005「应用服务是唯一能力入口」）。
//!
//! ## 注册服务不执行能力
//!
//! §4.1 末句明确 Registry「不执行具体业务逻辑，也不负责授权决策」。因此本服务
//! **没有** `execute` 入口：执行只能经 [`crate::capability::CapabilityExecutionService`]
//! 走执行器流水线（§16 验收 2「注册、发现和执行均经过正式服务」的对偶——
//! 也不能反过来让注册服务代跑一次）。
//!
//! ## 七项注册检查在哪
//!
//! 全部在 [`modlattice_capability::CapabilityRegistry`] 内（`check_definition` +
//! 冲突判定 + 状态迁移表）。本服务只做两件事：把用例名贴到错误包络上，
//! 以及把「状态推进」这类易被误用的入口收成显式命名方法，避免调用方
//! 直接拼 `transition(id, v, Active, Draft)` 这种倒着走的迁移。

use std::sync::Arc;

use crate::error::ApplicationError;
use modlattice_capability::{
    CapabilityDefinition, CapabilityId, CapabilityRegistry, CapabilityStatus, CapabilityVersion,
    HandlerId, Registration, StoredCapability,
};

/// 注册用例名（错误包络里的定位信息，稳定串，不随文案改动）。
const USE_REGISTER: &str = "register_capability";
const USE_TRANSITION: &str = "transition_capability";
const USE_LOOKUP: &str = "lookup_capability";

/// 能力注册服务。
pub struct CapabilityRegistrationService {
    registry: Arc<dyn CapabilityRegistry>,
}

impl CapabilityRegistrationService {
    /// 以注册表端口构造（装配层注入内存版或 SQLite 版，本层不感知）。
    pub fn new(registry: Arc<dyn CapabilityRegistry>) -> Self {
        Self { registry }
    }

    /// 登记一份能力契约（§4.2 七项检查在此触发）。
    pub fn register(
        &self,
        definition: &CapabilityDefinition,
        handler_id: &HandlerId,
    ) -> Result<Registration, ApplicationError> {
        self.registry
            .register(definition, handler_id)
            .map_err(|error| ApplicationError::new(error.to_domain_error(), USE_REGISTER))
    }

    /// 让能力对外可执行：`Registered -> Active`（§4.3）。
    pub fn activate(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<CapabilityStatus, ApplicationError> {
        self.transition(
            capability_id,
            version,
            CapabilityStatus::Registered,
            CapabilityStatus::Active,
        )
    }

    /// 停止对外提供（可逆的下线，§4.3 末段：已产生的执行记录不受影响）。
    pub fn disable(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        from: CapabilityStatus,
    ) -> Result<CapabilityStatus, ApplicationError> {
        self.transition(capability_id, version, from, CapabilityStatus::Disabled)
    }

    /// 标记废弃：仍可执行但不再推荐（§4.3 `DEPRECATED` 语义）。
    pub fn deprecate(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<CapabilityStatus, ApplicationError> {
        self.transition(
            capability_id,
            version,
            CapabilityStatus::Active,
            CapabilityStatus::Deprecated,
        )
    }

    /// 显式状态推进（CAS：`from` 不符即冲突，不静默改）。
    pub fn transition(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        from: CapabilityStatus,
        to: CapabilityStatus,
    ) -> Result<CapabilityStatus, ApplicationError> {
        self.registry
            .transition(capability_id, version, from, to)
            .map_err(|error| ApplicationError::new(error.to_domain_error(), USE_TRANSITION))
    }

    /// 查登记详情（§4.1 职责 4）。
    pub fn registration(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<Option<StoredCapability>, ApplicationError> {
        self.registry
            .get(capability_id, version)
            .map_err(|error| ApplicationError::new(error.to_domain_error(), USE_LOOKUP))
    }
}
