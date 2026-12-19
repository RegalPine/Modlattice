//! Capability Registry（MLT-IMPL-07 §4 + §13 接口建议，ADR-016 同步转录）。
//!
//! ## 七项注册检查的落点（§4.2）
//!
//! | §4.2 要求 | 落点 | 不满足时 |
//! |---|---|---|
//! | Capability ID 合法 | 类型 [`CapabilityId`] 已排除非法形态，此处再查命名空间与 category 一致 | `InvalidInput` |
//! | 定义结构完整 | [`CapabilityDefinition::validate`] | `InvalidInput` |
//! | 输入输出 Schema 有效 | 同上（两个 Schema 必须是非空对象且 `type` 形态合法） | `InvalidInput` |
//! | 版本是否冲突 | 同 `(id, version)` 已存在 → **拒绝，不静默覆盖** | `Conflict` + `VERSION_CONFLICT` |
//! | 风险等级明确 | 类型必填 + 写副作用不得 R0（§8.3） | `InvalidInput` |
//! | 权限要求是否存在 | 类型必填 + `域:动作` 形态 | `InvalidInput` |
//! | Handler 是否可解析 | 提供 resolver 时实到对账；未提供则如实记 `NotChecked` | `DependencyUnavailable` |
//!
//! ## 「注册不执行」
//!
//! §4.1 末句：Registry 不执行具体业务逻辑，也不负责授权决策。因此本模块**没有**
//! `PermissionCheckPort`/`HandlerResolver` 之外的输入，也不写执行记录。
//!
//! ## 契约不可变（§4.2 末段）
//!
//! 已登记的 `(id, version)` 定义不可就地改字段——要改契约就注册新版本。
//! 唯一可变的列是生命周期 `status`，且必须走 [`CapabilityStatus::ensure_transition`]。

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use modlattice_kernel::Timestamp;

use crate::definition::{CapabilityCategory, CapabilityDefinition, CapabilityStatus};
use crate::discovery::{CapabilityDescriptor, CapabilityQuery};
use crate::error::{CapabilityError, CapabilityErrorKind};
use crate::handler::HandlerResolver;
use crate::identity::{CapabilityId, CapabilityVersion, HandlerId};

/// 定义与实现的关联状态（§4.1 职责 7 的可查询结论）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerLinkage {
    /// 已用 resolver 实到解析，且 Handler 自报的能力 ID 与定义一致。
    Linked,
    /// 注册时未提供 resolver：关联**未校验**，不得冒充已校验。
    NotChecked,
}

/// 已登记的能力（Registry 的内部视图，也是持久化端口的载荷形状）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredCapability {
    /// 能力契约。
    pub definition: CapabilityDefinition,
    /// 绑定的实现标识（§5.1「必须绑定明确的 Handler」）。
    pub handler_id: HandlerId,
    /// 登记时间。
    pub registered_at: Timestamp,
    /// 关联校验结论。
    pub linkage: HandlerLinkage,
}

impl StoredCapability {
    /// 对外描述符（§4.4「发现结果必须包含能力契约和执行限制」）。
    pub fn descriptor(&self) -> CapabilityDescriptor {
        CapabilityDescriptor::from_definition(&self.definition, self.handler_id.clone())
    }
}

/// 注册结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registration {
    /// 能力身份。
    pub capability_id: CapabilityId,
    /// 契约版本。
    pub version: CapabilityVersion,
    /// 绑定实现。
    pub handler_id: HandlerId,
    /// 首发状态。
    pub state: CapabilityStatus,
    /// 关联校验结论。
    pub linkage: HandlerLinkage,
}

/// 注册入口（§4.1 七项职责的同步端口面，ADR-016 落地形状）。
pub trait CapabilityRegistry: Send + Sync {
    /// 注册能力定义。
    fn register(
        &self,
        definition: &CapabilityDefinition,
        handler_id: &HandlerId,
    ) -> Result<Registration, CapabilityError>;

    /// 按条件发现（§4.4）。
    fn discover(
        &self,
        query: &CapabilityQuery,
    ) -> Result<Vec<CapabilityDescriptor>, CapabilityError>;

    /// 解析具体版本的契约（§3.4：不得回落到「最新」）。
    fn resolve(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<CapabilityDescriptor, CapabilityError>;

    /// 停用/启用（§4.1 职责 3）：以 `from -> to` 做 CAS，返回最终状态。
    fn transition(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        from: CapabilityStatus,
        to: CapabilityStatus,
    ) -> Result<CapabilityStatus, CapabilityError>;

    /// 查询登记详情（§4.1 职责 4）。
    fn get(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<Option<StoredCapability>, CapabilityError>;

    /// 对账定义与实现（§4.1 职责 7）：不修改登记内容，只报告。
    fn check_linkage(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        resolver: &dyn HandlerResolver,
    ) -> Result<HandlerLinkage, CapabilityError>;
}

/// §4.2 前六项的结构检查（不依赖存储，两个实现共用）。
pub fn check_definition(
    definition: &CapabilityDefinition,
    handler_id: &HandlerId,
) -> Result<(), CapabilityError> {
    // 第 2、3、5、6 项：结构、两个 Schema、风险等级、权限要求。
    definition
        .validate()
        .map_err(|err| CapabilityError::from_domain_error(&err))?;
    // 第 1 项的第二层：命名空间、分类、来路三者自洽（判定与构造期共用同一函数，
    // 避免两套规则漂移；ARCH-006 §6.1 按域发现与 R-3 处置都依赖它）。
    let id = definition.capability_id();
    if !CapabilityCategory::is_coherent_with(id, definition.category(), definition.provenance()) {
        let field = if CapabilityCategory::covers_core_namespace(id) {
            "/capability_definition/category"
        } else {
            "/capability_definition/provenance"
        };
        return Err(CapabilityError::invalid_field(
            field,
            format!(
                "分类 {} / 命名空间 `{}` / 来路 {:?} 三者不自洽（§3.3 末句 + R-3）",
                definition.category().as_str(),
                id.namespace(),
                definition.provenance()
            ),
        ));
    }
    // 第 4 项在第 7 项处与存储一起完成；这里先守一条：实现标识不得就是能力名本身
    // （§5.1 要求 Handler 是**明确实现**，拿能力 ID 当 handler_id 等于没绑定）。
    if handler_id.as_str() == definition.capability_id().as_str() {
        return Err(CapabilityError::invalid_field(
            "/handler_id",
            "Handler 标识不得与能力标识同形（§5.1 要求绑定明确的实现）".to_string(),
        ));
    }
    Ok(())
}

/// §4.1 职责 7：实到对账（Handler 自报 ID 必须与定义一致）。
pub fn verify_linkage(
    definition: &CapabilityDefinition,
    resolver: &dyn HandlerResolver,
) -> Result<HandlerLinkage, CapabilityError> {
    let handler = resolver.resolve(definition.capability_id(), definition.version())?;
    if handler.capability_id() != definition.capability_id().as_str() {
        return Err(CapabilityError::new(
            CapabilityErrorKind::DependencyUnavailable,
            format!(
                "解析到的 Handler 声明的能力是 `{}`，与登记的 `{}` 不一致",
                handler.capability_id(),
                definition.capability_id().as_str()
            ),
        )
        .with_detail("/handler/capability_id"));
    }
    Ok(HandlerLinkage::Linked)
}

/// 内存实现：用于装配自检、测试与「无数据库形态」的阶段 1 交付。
///
/// 与 [`CatalogRegistry`] 走**同一套** [`check_definition`] / 冲突判定 / 状态迁移代码，
/// 因此 §16 的 Registry 用例对两者通用（见 `tests/registry_conformance.rs`）。
#[derive(Debug, Default)]
pub struct InMemoryRegistry {
    entries: RwLock<BTreeMap<(String, String), StoredCapability>>,
}

impl InMemoryRegistry {
    /// 空注册表。
    pub fn new() -> Self {
        Self::default()
    }

    /// 已登记条目数。
    pub fn len(&self) -> usize {
        self.read_all().len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn read_all(&self) -> Vec<StoredCapability> {
        self.entries
            .read()
            .map(|guard| guard.values().cloned().collect())
            .unwrap_or_default()
    }

    fn key(id: &CapabilityId, version: CapabilityVersion) -> (String, String) {
        (id.as_str().to_string(), version.to_text())
    }
}

impl CapabilityRegistry for InMemoryRegistry {
    fn register(
        &self,
        definition: &CapabilityDefinition,
        handler_id: &HandlerId,
    ) -> Result<Registration, CapabilityError> {
        check_definition(definition, handler_id)?;
        // §4.2「同一 Capability ID 和 Version 不允许静默覆盖」。
        let key = Self::key(definition.capability_id(), definition.version());
        let mut guard = self.entries.write().map_err(|_| {
            CapabilityError::new(CapabilityErrorKind::InternalError, "注册表被 Poisoned")
        })?;
        if guard.contains_key(&key) {
            return Err(registration_conflict(
                definition.capability_id(),
                definition.version(),
            ));
        }
        let stored = StoredCapability {
            definition: definition.clone(),
            handler_id: handler_id.clone(),
            registered_at: Timestamp::now_utc(),
            linkage: HandlerLinkage::NotChecked,
        };
        let state = stored.definition.status();
        let linkage = stored.linkage;
        guard.insert(key, stored);
        Ok(Registration {
            capability_id: definition.capability_id().clone(),
            version: definition.version(),
            handler_id: handler_id.clone(),
            state,
            linkage,
        })
    }

    fn discover(
        &self,
        query: &CapabilityQuery,
    ) -> Result<Vec<CapabilityDescriptor>, CapabilityError> {
        Ok(crate::discovery::filter(&self.read_all(), query))
    }

    fn resolve(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<CapabilityDescriptor, CapabilityError> {
        self.get(capability_id, version)?
            .map(|stored| stored.descriptor())
            .ok_or_else(|| unresolved(capability_id, version))
    }

    fn transition(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        from: CapabilityStatus,
        to: CapabilityStatus,
    ) -> Result<CapabilityStatus, CapabilityError> {
        let key = Self::key(capability_id, version);
        let mut guard = self.entries.write().map_err(|_| {
            CapabilityError::new(CapabilityErrorKind::InternalError, "注册表被 Poisoned")
        })?;
        let stored = guard
            .get_mut(&key)
            .ok_or_else(|| unresolved(capability_id, version))?;
        if stored.definition.status() != from {
            return Err(status_cas_failed(
                capability_id,
                version,
                from,
                stored.definition.status(),
            ));
        }
        // 唯一改状态入口：领域表先判合法，再落内部字段。
        stored
            .definition
            .transition_to(to)
            .map_err(|err| CapabilityError::from_domain_error(&err))?;
        Ok(to)
    }

    fn get(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<Option<StoredCapability>, CapabilityError> {
        let key = Self::key(capability_id, version);
        Ok(self
            .entries
            .read()
            .map_err(|_| {
                CapabilityError::new(CapabilityErrorKind::InternalError, "注册表被 Poisoned")
            })?
            .get(&key)
            .cloned())
    }

    fn check_linkage(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        resolver: &dyn HandlerResolver,
    ) -> Result<HandlerLinkage, CapabilityError> {
        let stored = self
            .get(capability_id, version)?
            .ok_or_else(|| unresolved(capability_id, version))?;
        verify_linkage(&stored.definition, resolver)
    }
}

/// 持久化目录端口（IMPL-07 §12 把「注册数据持久化」划给 storage-sqlite）。
///
/// 端口定义在能力侧、实现在仓储侧：能力 crate 不能依赖 `modlattice-repository`
/// （后者已依赖本 crate），因此这里只给形状，由装配层装箱 SQLite 实现。
pub trait CapabilityCatalog: Send + Sync {
    /// 插入登记；同 `(id, version)` 已存在 → 返回 `Conflict`（§4.2 禁静默覆盖）。
    fn insert(&self, stored: &StoredCapability) -> Result<(), CapabilityError>;

    /// 按身份 + 版本取回。
    fn find(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<Option<StoredCapability>, CapabilityError>;

    /// 全量列出（阶段 1 规模小，§4.4 的过滤在内存侧完成；分页属 P1）。
    fn list(&self) -> Result<Vec<StoredCapability>, CapabilityError>;

    /// 状态 CAS 更新：库中不是 `from` 即返回 `false`，不覆盖。
    fn compare_and_set_status(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        from: CapabilityStatus,
        to: CapabilityStatus,
    ) -> Result<bool, CapabilityError>;
}

/// 目录支撑的注册表：把 §4.2 检查与端口写入组合起来（SQLite 适配走这条路）。
pub struct CatalogRegistry {
    catalog: Arc<dyn CapabilityCatalog>,
}

impl CatalogRegistry {
    /// 以持久化目录为后端构造。
    pub fn new(catalog: Arc<dyn CapabilityCatalog>) -> Self {
        Self { catalog }
    }

    /// 是否已存在同身份同版本。
    fn ensure_absent(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<(), CapabilityError> {
        if self.catalog.find(capability_id, version)?.is_some() {
            return Err(registration_conflict(capability_id, version));
        }
        Ok(())
    }
}

impl CapabilityRegistry for CatalogRegistry {
    fn register(
        &self,
        definition: &CapabilityDefinition,
        handler_id: &HandlerId,
    ) -> Result<Registration, CapabilityError> {
        check_definition(definition, handler_id)?;
        self.ensure_absent(definition.capability_id(), definition.version())?;
        let stored = StoredCapability {
            definition: definition.clone(),
            handler_id: handler_id.clone(),
            registered_at: Timestamp::now_utc(),
            linkage: HandlerLinkage::NotChecked,
        };
        self.catalog.insert(&stored)?;
        Ok(Registration {
            capability_id: definition.capability_id().clone(),
            version: definition.version(),
            handler_id: handler_id.clone(),
            state: definition.status(),
            linkage: stored.linkage,
        })
    }

    fn discover(
        &self,
        query: &CapabilityQuery,
    ) -> Result<Vec<CapabilityDescriptor>, CapabilityError> {
        Ok(crate::discovery::filter(&self.catalog.list()?, query))
    }

    fn resolve(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<CapabilityDescriptor, CapabilityError> {
        self.get(capability_id, version)?
            .map(|stored| stored.descriptor())
            .ok_or_else(|| unresolved(capability_id, version))
    }

    fn transition(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        from: CapabilityStatus,
        to: CapabilityStatus,
    ) -> Result<CapabilityStatus, CapabilityError> {
        let stored = self
            .get(capability_id, version)?
            .ok_or_else(|| unresolved(capability_id, version))?;
        if stored.definition.status() != from {
            return Err(status_cas_failed(
                capability_id,
                version,
                from,
                stored.definition.status(),
            ));
        }
        // 迁移合法性由领域表判定，端口只负责 CAS（两层各管一件事）。
        let mut probe = stored.definition.clone();
        probe
            .transition_to(to)
            .map_err(|err| CapabilityError::from_domain_error(&err))?;
        if !self
            .catalog
            .compare_and_set_status(capability_id, version, from, to)?
        {
            return Err(status_cas_failed(
                capability_id,
                version,
                from,
                stored.definition.status(),
            ));
        }
        Ok(to)
    }

    fn get(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<Option<StoredCapability>, CapabilityError> {
        self.catalog.find(capability_id, version)
    }

    fn check_linkage(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        resolver: &dyn HandlerResolver,
    ) -> Result<HandlerLinkage, CapabilityError> {
        let stored = self
            .get(capability_id, version)?
            .ok_or_else(|| unresolved(capability_id, version))?;
        verify_linkage(&stored.definition, resolver)
    }
}

/// §4.2 版本冲突表达。
pub fn registration_conflict(
    capability_id: &CapabilityId,
    version: CapabilityVersion,
) -> CapabilityError {
    CapabilityError::conflict(
        true,
        format!(
            "能力 `{}` 的版本 `{version}` 已登记，契约不可静默覆盖（§4.2）",
            capability_id.as_str()
        ),
    )
    .with_detail(format!("/capability_definition/{}", capability_id.as_str()))
}

/// §3.4 版本不可解析。
pub fn unresolved(capability_id: &CapabilityId, version: CapabilityVersion) -> CapabilityError {
    CapabilityError::new(
        CapabilityErrorKind::CapabilityNotFound,
        format!(
            "未登记能力 `{}` 的版本 `{version}`（不回落最新、不静默代选，§6.2 IMPL-05 同律）",
            capability_id.as_str()
        ),
    )
    .with_detail("/capability_version")
}

/// 状态 CAS 失败。
fn status_cas_failed(
    capability_id: &CapabilityId,
    version: CapabilityVersion,
    from: CapabilityStatus,
    actual: CapabilityStatus,
) -> CapabilityError {
    CapabilityError::conflict(
        false,
        format!(
            "能力 `{}` 版本 `{version}` 当前状态是 {}，不是期望的 {}，未执行迁移",
            capability_id.as_str(),
            actual.as_str(),
            from.as_str()
        ),
    )
    .with_detail("/capability_definition/status")
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::definition::{
        CapabilityCategory, ExecutionMode, RiskLevel, SideEffect, TimeoutPolicy,
    };
    use crate::idempotency::IdempotencyPolicy;
    use crate::identity::CapabilityProvenance;

    fn definition(id: &str, version: &str, status: CapabilityStatus) -> CapabilityDefinition {
        CapabilityDefinition::builder(
            CapabilityId::parse(id).unwrap(),
            "创建模型",
            "创建一个草稿模型",
            CapabilityCategory::Model,
        )
        .version(CapabilityVersion::parse(version).unwrap())
        .input_schema(serde_json::json!({ "type": "object", "required": ["model_type"] }))
        .output_schema(serde_json::json!({ "type": "object" }))
        .risk_level(RiskLevel::R1)
        .permission_requirement("model:create")
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(IdempotencyPolicy::RequestKey)
        .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
        .status(status)
        .side_effect(SideEffect::ModelMutation)
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build()
        .unwrap()
    }

    fn handler_id() -> HandlerId {
        HandlerId::parse("svc.model.create.v1").unwrap()
    }

    #[test]
    fn registration_reports_the_seven_checks_it_performed() {
        let registry = InMemoryRegistry::new();
        let reg = registry
            .register(
                &definition("model.create", "1.0.0", CapabilityStatus::Draft),
                &handler_id(),
            )
            .unwrap();
        assert_eq!(reg.capability_id.as_str(), "model.create");
        assert_eq!(reg.state, CapabilityStatus::Draft);
        // 未给 resolver ⇒ 关联状态必须是「未校验」，不能冒充已校验。
        assert_eq!(reg.linkage, HandlerLinkage::NotChecked);
        assert_eq!(registry.len(), 1);
        assert!(!registry.is_empty());
    }

    #[test]
    fn same_id_and_version_is_never_silently_overwritten() {
        // §4.2 核心禁令。
        let registry = InMemoryRegistry::new();
        registry
            .register(
                &definition("model.create", "1.0.0", CapabilityStatus::Draft),
                &handler_id(),
            )
            .unwrap();
        let err = registry
            .register(
                &definition("model.create", "1.0.0", CapabilityStatus::Active),
                &handler_id(),
            )
            .expect_err("同版本重复注册必须被拒");
        assert_eq!(err.category(), modlattice_kernel::ErrorCategory::Conflict);
        assert_eq!(err.code(), modlattice_kernel::error::code::VERSION_CONFLICT);
        assert!(err.message().contains("不可静默覆盖"), "{err}");
        // 新版本是允许的路径（§4.2「修改契约时创建新版本」）。
        assert!(
            registry
                .register(
                    &definition("model.create", "1.1.0", CapabilityStatus::Draft),
                    &handler_id()
                )
                .is_ok()
        );
        assert_eq!(registry.len(), 2);
    }

    #[test]
    fn incoherent_namespace_category_provenance_triples_are_refused() {
        // 核心命名空间 + 错分类：无论来路如何均被拒（否则按域发现失真）。
        let mismatched = CapabilityDefinition::builder(
            CapabilityId::parse("schema.validate").unwrap(),
            "校验模型",
            "把校验归到 model 分类但身份在 schema 域",
            CapabilityCategory::Model,
        )
        .version(CapabilityVersion::new(1, 0, 0))
        .input_schema(serde_json::json!({ "type": "object" }))
        .output_schema(serde_json::json!({ "type": "object" }))
        .risk_level(RiskLevel::R0)
        .permission_requirement("schema:read")
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(IdempotencyPolicy::None)
        .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
        .status(CapabilityStatus::Draft)
        .side_effect(SideEffect::ReadOnly)
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build();
        let err = mismatched.expect_err("核心命名空间与分类矛盾不得成为定义");
        assert_eq!(err.category, modlattice_kernel::ErrorCategory::Validation);
        // 诊断必须点名是哪两者矛盾，否则调用方只能盲猜。
        assert!(err.message.contains("矛盾"), "{err}");
        assert!(err.message.contains("`schema`"), "{err}");

        // 非核心命名空间（业务扩展）+ 正式矩阵来路：拒（R-3 不擅扩矩阵）。
        let claim = CapabilityDefinition::builder(
            CapabilityId::parse("taskflow.project.create").unwrap(),
            "创建项目",
            "声称是矩阵能力的业务扩展",
            CapabilityCategory::Project,
        )
        .version(CapabilityVersion::new(1, 0, 0))
        .input_schema(serde_json::json!({ "type": "object" }))
        .output_schema(serde_json::json!({ "type": "object" }))
        .risk_level(RiskLevel::R1)
        .permission_requirement("project:create")
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(IdempotencyPolicy::None)
        .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
        .status(CapabilityStatus::Draft)
        .side_effect(SideEffect::AssetMutation)
        .provenance(CapabilityProvenance::Formal(
            crate::identity::CapabilityMatrixRef::parse("CAP-PRJ-01").unwrap(),
        ))
        .build();
        let err = claim.expect_err("正式矩阵能力不得占用非核心命名空间");
        assert_eq!(err.category, modlattice_kernel::ErrorCategory::Validation);
        assert!(err.message.contains("ImplementationOnly"), "{err}");
    }

    #[test]
    fn business_extension_namespace_is_registerable_as_implementation_only() {
        // F7 闭环需要 `taskflow.*` 可注册：实施专用来路是 R-3 登记的合法通道。
        let registry = InMemoryRegistry::new();
        let def = CapabilityDefinition::draft_implementation_only(
            CapabilityId::parse("taskflow.project.create").unwrap(),
            "创建项目",
            "创建一个任务流项目",
            CapabilityCategory::Project,
        )
        .version(CapabilityVersion::new(1, 0, 0))
        .input_schema(serde_json::json!({ "type": "object", "required": ["name"] }))
        .output_schema(serde_json::json!({ "type": "object" }))
        .risk_level(RiskLevel::R1)
        .permission_requirement("project:create")
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(IdempotencyPolicy::RequestKey)
        .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
        .status(CapabilityStatus::Registered)
        .side_effect(SideEffect::AssetMutation)
        .build()
        .unwrap();
        let reg = registry
            .register(
                &def,
                &HandlerId::parse("svc.taskflow.project.create").unwrap(),
            )
            .unwrap();
        assert_eq!(reg.capability_id.namespace(), "taskflow");
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn handler_identity_sharing_the_capability_name_is_rejected() {
        // §5.1「绑定明确的 Handler」：拿能力 ID 当实现标识等于没绑定。
        let registry = InMemoryRegistry::new();
        let fake = HandlerId::parse("model.create").unwrap();
        let err = registry
            .register(
                &definition("model.create", "1.0.0", CapabilityStatus::Draft),
                &fake,
            )
            .expect_err("实现标识与能力标识同形必须被拒");
        assert_eq!(err.kind(), CapabilityErrorKind::InvalidInput);
        assert!(err.message().contains("同形"), "{err}");
    }

    #[test]
    fn transition_follows_the_lifecycle_table() {
        let registry = InMemoryRegistry::new();
        registry
            .register(
                &definition("model.create", "1.0.0", CapabilityStatus::Registered),
                &handler_id(),
            )
            .unwrap();
        let id = CapabilityId::parse("model.create").unwrap();
        let ver = CapabilityVersion::parse("1.0.0").unwrap();
        assert_eq!(
            registry
                .transition(
                    &id,
                    ver,
                    CapabilityStatus::Registered,
                    CapabilityStatus::Active
                )
                .unwrap(),
            CapabilityStatus::Active
        );
        // 期望前置态已变：CAS 拒绝。
        let err = registry
            .transition(
                &id,
                ver,
                CapabilityStatus::Registered,
                CapabilityStatus::Disabled,
            )
            .expect_err("前置态不符必须拒绝");
        assert_eq!(err.category(), modlattice_kernel::ErrorCategory::Conflict);
        assert!(err.message().contains("当前状态是 ACTIVE"), "{err}");
        // 非法迁移（ACTIVE → REGISTERED）由领域表拒绝。
        let err = registry
            .transition(
                &id,
                ver,
                CapabilityStatus::Active,
                CapabilityStatus::Registered,
            )
            .expect_err("非法迁移必须被拒");
        assert_eq!(err.code(), modlattice_kernel::error::code::INVALID_STATE);
    }

    #[test]
    fn resolve_refuses_to_guess_a_latest_version() {
        let registry = InMemoryRegistry::new();
        registry
            .register(
                &definition("model.create", "1.0.0", CapabilityStatus::Active),
                &handler_id(),
            )
            .unwrap();
        registry
            .register(
                &definition("model.create", "2.0.0", CapabilityStatus::Draft),
                &handler_id(),
            )
            .unwrap();
        let id = CapabilityId::parse("model.create").unwrap();
        // 已登记但未提供的版本：NotFound，且不回落到 2.0.0。
        let err = registry
            .resolve(&id, CapabilityVersion::parse("1.5.0").unwrap())
            .expect_err("未登记的版本不得被代选");
        assert_eq!(err.kind(), CapabilityErrorKind::CapabilityNotFound);
        assert!(err.message().contains("不回落最新"), "{err}");
        assert_eq!(
            registry
                .resolve(&id, CapabilityVersion::new(1, 0, 0))
                .unwrap()
                .version
                .to_text(),
            "1.0.0"
        );
    }

    #[test]
    fn linkage_check_compares_the_handler_self_reported_identity() {
        struct Matching;
        impl HandlerResolver for Matching {
            fn resolve(
                &self,
                _id: &CapabilityId,
                _version: CapabilityVersion,
            ) -> Result<Arc<dyn crate::handler::CapabilityHandler>, CapabilityError> {
                struct H;
                impl crate::handler::CapabilityHandler for H {
                    fn capability_id(&self) -> &str {
                        "model.read"
                    }
                    fn handler_id(&self) -> &str {
                        "svc.model.read.v1"
                    }
                    fn execute(
                        &self,
                        _ctx: &modlattice_kernel::ExecutionContext,
                        _input: crate::handler::CapabilityInput,
                    ) -> crate::error::CapabilityResult<crate::handler::CapabilityOutput>
                    {
                        crate::handler::CapabilityOutput::object(serde_json::json!({}))
                    }
                }
                Ok(Arc::new(H))
            }
        }
        let registry = InMemoryRegistry::new();
        let def = definition("model.create", "1.0.0", CapabilityStatus::Active);
        registry.register(&def, &handler_id()).unwrap();
        let id = CapabilityId::parse("model.create").unwrap();
        // 登记的是 model.create，解析到的 Handler 自称 model.read → 必须报不一致。
        let err = registry
            .check_linkage(&id, CapabilityVersion::new(1, 0, 0), &Matching)
            .expect_err("实现与定义错配必须被发现");
        assert_eq!(err.kind(), CapabilityErrorKind::DependencyUnavailable);
        assert_eq!(err.details(), ["/handler/capability_id"]);
    }

    #[test]
    fn catalog_backed_registry_shares_the_same_rules() {
        // 用内存目录模拟持久化后端，验证两个实现走同一套判定（§16 Registry 用例通用）。
        #[derive(Default)]
        struct MemCatalog {
            rows: RwLock<Vec<StoredCapability>>,
        }
        impl CapabilityCatalog for MemCatalog {
            fn insert(&self, stored: &StoredCapability) -> Result<(), CapabilityError> {
                let mut rows = self.rows.write().unwrap();
                if rows.iter().any(|row| {
                    row.definition.capability_id() == stored.definition.capability_id()
                        && row.definition.version() == stored.definition.version()
                }) {
                    return Err(registration_conflict(
                        stored.definition.capability_id(),
                        stored.definition.version(),
                    ));
                }
                rows.push(stored.clone());
                Ok(())
            }
            fn find(
                &self,
                capability_id: &CapabilityId,
                version: CapabilityVersion,
            ) -> Result<Option<StoredCapability>, CapabilityError> {
                Ok(self
                    .rows
                    .read()
                    .unwrap()
                    .iter()
                    .find(|row| {
                        row.definition.capability_id() == capability_id
                            && row.definition.version() == version
                    })
                    .cloned())
            }
            fn list(&self) -> Result<Vec<StoredCapability>, CapabilityError> {
                Ok(self.rows.read().unwrap().clone())
            }
            fn compare_and_set_status(
                &self,
                capability_id: &CapabilityId,
                version: CapabilityVersion,
                from: CapabilityStatus,
                to: CapabilityStatus,
            ) -> Result<bool, CapabilityError> {
                let mut rows = self.rows.write().unwrap();
                let Some(row) = rows.iter_mut().find(|row| {
                    row.definition.capability_id() == capability_id
                        && row.definition.version() == version
                        && row.definition.status() == from
                }) else {
                    return Ok(false);
                };
                row.definition
                    .transition_to(to)
                    .map_err(|err| CapabilityError::from_domain_error(&err))?;
                Ok(true)
            }
        }
        let registry = CatalogRegistry::new(Arc::new(MemCatalog::default()));
        let def = definition("model.create", "1.0.0", CapabilityStatus::Registered);
        let reg = registry.register(&def, &handler_id()).unwrap();
        assert_eq!(reg.state, CapabilityStatus::Registered);
        let err = registry
            .register(&def, &handler_id())
            .expect_err("目录后端同样禁止静默覆盖");
        assert_eq!(err.code(), modlattice_kernel::error::code::VERSION_CONFLICT);
        let id = CapabilityId::parse("model.create").unwrap();
        assert_eq!(
            registry
                .transition(
                    &id,
                    CapabilityVersion::new(1, 0, 0),
                    CapabilityStatus::Registered,
                    CapabilityStatus::Active
                )
                .unwrap(),
            CapabilityStatus::Active
        );
        assert_eq!(
            registry
                .resolve(&id, CapabilityVersion::new(1, 0, 0))
                .unwrap()
                .status,
            CapabilityStatus::Active
        );
    }
}
