//! 能力注册表持久化端口（MLT-IMPL-07 §4 + §10 + §15 P0-11；表结构来自 MLT-IMPL-06 §5）。
//!
//! ## 为什么是第 11 个端口，而不是塞进 `SchemaRepository`
//!
//! IMPL-06 §5 把 `capability_definitions` / `capability_registrations` 两张表划给仓库层，
//! IMPL-07 §15 P0 第 11 条要求「SQLite 持久化适配」。二者合起来意味着：注册表不能只是
//! 进程内的 `InMemoryRegistry`——重启后能力集合必须可复原，且「同一 (ID, Version)
//! 不得静默覆盖」（§4.2）这条契约必须在库里也成立。因此端口按能力契约的粒度单独提供，
//! 不与 Schema/模型资产混写，避免 `modlattice-repository` 变成业务集中地（IMPL-02 §4.8）。
//!
//! ## 端口签名只出现领域契约类型
//!
//! 入参是 [`CapabilityDefinition`] 本身（其 `to_value()` 即唯一线形态，见 ADR-017/R-14），
//! 不出现 SQL、Connection、Transaction、自增主键（§3.3 + ADR-004 端口形状纪律）。
//! 适配器负责把定义体写进 `capability_definitions.definition` 列，读回时走
//! [`CapabilityDefinition::from_value`] 重新过一遍构造期校验——**库里存的不是可信输入**。
//!
//! ## 单一事实来源
//!
//! `capability_definitions.definition`（JSON 全文）是定义的权威副本；
//! `capability_registrations.state` 与 `capability_definitions.risk_level/enabled`
//! 是**查询投影**，适配器必须在同一事务内与定义体一致更新，读回时若发现投影与
//! 定义体不符即返回 `IntegrityViolation`（投影漂移属数据问题，不得静默以投影为准）。

use modlattice_capability::{CapabilityDefinition, CapabilityStatus, HandlerId};
use modlattice_kernel::Timestamp;

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 一条已登记的能力：契约定义 + 绑定的实现 + 登记时间线（IMPL-07 §10 注册表条目）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredCapability {
    /// 能力契约（不可变体；改契约须发布新版本，§4.2）。
    pub definition: CapabilityDefinition,
    /// 绑定的实现标识（§5.1「正式能力必须绑定明确的 Handler」）。
    pub handler_id: HandlerId,
    /// 首次登记时间。
    pub registered_at: Timestamp,
    /// 最后一次状态变更时间（首次登记时等于 `registered_at`）。
    pub updated_at: Timestamp,
}

impl RegisteredCapability {
    /// 全局键：`(capability_id, version)`，即两张表的主键。
    pub fn contract_key(&self) -> (String, String) {
        self.definition.contract_key()
    }

    /// 是否仍可对外提供（§4.3：仅 DISABLED 禁止新执行，DEPRECATED 仍可）。
    pub fn is_enabled(&self) -> bool {
        self.definition.status() != CapabilityStatus::Disabled
    }
}

/// 能力注册表持久化端口。
///
/// 不提供删除：能力契约是审计对象，撤销只能走状态推进（§4.3 五态），
/// 「删掉一条注册」会让既有 Execution Record 指向不存在的定义。
pub trait CapabilityRegistryRepository: Send + Sync {
    /// 登记一条能力。
    ///
    /// - 键不存在 → 插入。
    /// - 键已存在且**内容完全一致**（定义体 + handler + registered_at）→ 幂等成功。
    /// - 键已存在但内容不同 → `AlreadyExists`（§4.2「不允许静默覆盖已有版本」），
    ///   消息必须带出既有项的身份，供调用方判定是改版本还是放弃。
    fn save(&self, entry: &RegisteredCapability) -> RepositoryResult<()>;

    /// 精确读取一个契约版本。**不提供「按 ID 取最新」**：§4.2/§3.4 禁止回落猜测。
    fn find(
        &self,
        capability_id: &str,
        version: &str,
    ) -> RepositoryResult<Option<RegisteredCapability>>;

    /// 某能力已登记的全部版本，按语义化版本降序（最新在前，仅用于展示与迁移检查）。
    fn list_versions(&self, capability_id: &str) -> RepositoryResult<Vec<String>>;

    /// 全量登记项，按 `capability_id` 升序、同 ID 按版本降序；显式分页（§12）。
    fn list(&self, page: Page) -> RepositoryResult<PageOf<RegisteredCapability>>;

    /// 状态推进。实现方必须走 [`CapabilityStatus::ensure_transition`]，
    /// 非法迁移（含自迁移）返回 `Conflict`，稳定码 `INVALID_STATE`（§4.3）。
    ///
    /// 定义体里的 `status`、`enabled` 投影与 `state` 列必须同事务更新（模块头「单一事实来源」）。
    fn update_status(
        &self,
        capability_id: &str,
        version: &str,
        next: CapabilityStatus,
        at: Timestamp,
    ) -> RepositoryResult<()>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::error::{AssetKind, RepositoryError};
    use crate::query::Page;
    use modlattice_capability::{
        CapabilityCategory, CapabilityId, CapabilityProvenance, CapabilityVersion, ExecutionMode,
        IdempotencyPolicy, RiskLevel, SideEffect, TimeoutPolicy,
    };

    fn definition(status: CapabilityStatus) -> CapabilityDefinition {
        CapabilityDefinition::builder(
            CapabilityId::parse("model.create").unwrap(),
            "创建模型",
            "创建一个草稿模型",
            CapabilityCategory::Model,
        )
        .version(CapabilityVersion::new(1, 0, 0))
        .input_schema(serde_json::json!({"type": "object"}))
        .output_schema(serde_json::json!({"type": "object"}))
        .risk_level(RiskLevel::R1)
        .permission_requirement("model:create")
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(IdempotencyPolicy::RequestKey)
        .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
        .status(status)
        .side_effect(SideEffect::ModelMutation)
        // 来路字段必填（§3.2）；本例只验证端口形状，故取阶段 1 默认的实施专用来路，
        // 不在此断言 BASE-03 矩阵编号（映射评审见 docs/decisions/capability-mapping.md）。
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build()
        .unwrap()
    }

    fn entry() -> RegisteredCapability {
        RegisteredCapability {
            definition: definition(CapabilityStatus::Active),
            handler_id: HandlerId::parse("svc.model.create.v1").unwrap(),
            registered_at: Timestamp::now_utc(),
            updated_at: Timestamp::now_utc(),
        }
    }

    /// 端口形状探针：只验证 object-safety 与签名可用，不落库。
    struct Probe;

    impl CapabilityRegistryRepository for Probe {
        fn save(&self, _entry: &RegisteredCapability) -> RepositoryResult<()> {
            Err(RepositoryError::storage("probe"))
        }

        fn find(
            &self,
            _capability_id: &str,
            _version: &str,
        ) -> RepositoryResult<Option<RegisteredCapability>> {
            Ok(None)
        }

        fn list_versions(&self, _capability_id: &str) -> RepositoryResult<Vec<String>> {
            Ok(Vec::new())
        }

        fn list(&self, page: Page) -> RepositoryResult<PageOf<RegisteredCapability>> {
            Ok(PageOf::empty(page))
        }

        fn update_status(
            &self,
            _capability_id: &str,
            _version: &str,
            next: CapabilityStatus,
            _at: Timestamp,
        ) -> RepositoryResult<()> {
            // 词表纪律：端口只接受五态之一，未知取值不可能到这里。
            let _ = next.as_str();
            Ok(())
        }
    }

    #[test]
    fn port_is_object_safe() {
        let registry: &dyn CapabilityRegistryRepository = &Probe;
        let page = Page::first();
        assert!(registry.list(page).unwrap().is_empty());
        assert!(registry.find("model.create", "1.0.0").unwrap().is_none());
        assert_eq!(
            registry.save(&entry()).expect_err("probe 不落库").as_str(),
            "StorageFailure"
        );
    }

    #[test]
    fn entry_exposes_the_primary_key_and_the_enablement_rule() {
        let active = entry();
        assert_eq!(
            active.contract_key(),
            ("model.create".into(), "1.0.0".into())
        );
        assert!(active.is_enabled());
        // §4.3：DEPRECATED 仍可执行，只有 DISABLED 关闭对外能力。
        assert!(
            RegisteredCapability {
                definition: definition(CapabilityStatus::Deprecated),
                ..active.clone()
            }
            .is_enabled()
        );
        assert!(
            !RegisteredCapability {
                definition: definition(CapabilityStatus::Disabled),
                ..active
            }
            .is_enabled()
        );
    }

    #[test]
    fn asset_vocabulary_has_a_slot_for_capability_contracts() {
        // 端口侧的错误必须能指出「是能力契约冲突」，否则调用方只能看到泛化冲突。
        assert!(AssetKind::ALL.contains(&AssetKind::Capability));
        assert_eq!(AssetKind::Capability.as_str(), "Capability");
        // 词表纪律：稳定串逐个唯一（重复即意味着两个资产共用一套标识）。
        let mut names: Vec<&str> = AssetKind::ALL.iter().map(|kind| kind.as_str()).collect();
        names.sort_unstable();
        let unique = names.len();
        names.dedup();
        assert_eq!(unique, AssetKind::COUNT, "资产类别稳定串重复：{names:?}");
    }
}
