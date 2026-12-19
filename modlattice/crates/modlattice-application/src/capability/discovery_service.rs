//! 能力发现服务（MLT-IMPL-07 §4.4 + §16「不同类别能力发现」）。
//!
//! ## 为什么发现要有服务层
//!
//! 注册表端口允许 `include_hidden = true`（§4.4 的完整视图）。但**对外发现**默认
//! 只能看到可发现的能力：把隐藏项开给调用方等于泄露未发布契约与已停用契约，
//! 而 §16 的「非 ACTIVE 能力的发现与执行限制」正是要求这一层收口。
//! 因此 [`CapabilityDiscoveryService::discover`] 会强制 `include_hidden = false`，
//! 完整视图另走 [`CapabilityDiscoveryService::discover_audit`]（审计专用，命名即隔离）。
//!
//! ## 发现结果不是执行许可
//!
//! 描述符里的 `availability.executable` 只是**契约层**的判断（状态是否开放执行、
//! 执行模式是否受支持）。真正能否执行还要过授权（§8）与幂等（§9），
//! 这两步只在执行器流水线里发生。本服务不提供任何绕过路径。

use std::sync::Arc;

use crate::error::ApplicationError;
use modlattice_capability::{
    CapabilityDescriptor, CapabilityId, CapabilityQuery, CapabilityRegistry, CapabilityVersion,
    HandlerLinkage, HandlerResolver,
};

/// 发现用例名。
const USE_DISCOVER: &str = "discover_capabilities";
const USE_RESOLVE: &str = "resolve_capability";
const USE_LINKAGE: &str = "check_capability_linkage";

/// 能力发现服务。
pub struct CapabilityDiscoveryService {
    registry: Arc<dyn CapabilityRegistry>,
}

impl CapabilityDiscoveryService {
    /// 以注册表端口构造（与注册服务共用同一实例，避免两套视图漂移）。
    pub fn new(registry: Arc<dyn CapabilityRegistry>) -> Self {
        Self { registry }
    }

    /// 对外发现：隐藏项一律排除（§4.4 的调用方视图）。
    pub fn discover(
        &self,
        query: &CapabilityQuery,
    ) -> Result<Vec<CapabilityDescriptor>, ApplicationError> {
        let bounded = Self::external_view(query);
        self.registry
            .discover(&bounded)
            .map_err(|error| ApplicationError::new(error.to_domain_error(), USE_DISCOVER))
    }

    /// 审计视图：包含非可发现项，供运维与自检使用（不对外暴露）。
    pub fn discover_audit(
        &self,
        query: &CapabilityQuery,
    ) -> Result<Vec<CapabilityDescriptor>, ApplicationError> {
        let mut full = query.clone();
        full.include_hidden = true;
        self.registry
            .discover(&full)
            .map_err(|error| ApplicationError::new(error.to_domain_error(), USE_DISCOVER))
    }

    /// 解析到确定版本的契约（§3.4：不提供「取最新」的入口）。
    pub fn resolve(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<CapabilityDescriptor, ApplicationError> {
        self.registry
            .resolve(capability_id, version)
            .map_err(|error| ApplicationError::new(error.to_domain_error(), USE_RESOLVE))
    }

    /// 对账定义与实现（§4.1 职责 7）：只报告，不改登记内容。
    pub fn check_linkage(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        resolver: &dyn HandlerResolver,
    ) -> Result<HandlerLinkage, ApplicationError> {
        self.registry
            .check_linkage(capability_id, version, resolver)
            .map_err(|error| ApplicationError::new(error.to_domain_error(), USE_LINKAGE))
    }

    /// 把调用方的查询收窄成对外视图：仅改写 `include_hidden`，其余条件原样保留
    /// （过滤条件是调用方的意图，服务层不替调用方决定要查什么）。
    fn external_view(query: &CapabilityQuery) -> CapabilityQuery {
        let mut bounded = query.clone();
        bounded.include_hidden = false;
        bounded
    }
}
