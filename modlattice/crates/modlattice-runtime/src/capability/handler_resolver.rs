//! Handler 解析与能力契约目录的装配实现（MLT-IMPL-07 §12 `handler_resolver`）。
//!
//! ## 两个桥接件
//!
//! - [`StaticHandlerResolver`]：`HandlerResolver` 的阶段 1 实现。能力实现随进程装配
//!   一次性绑定，按 `(capability_id, capability_version)` **精确命中**，
//!   绝不「取最新可用版本」——§3.4 与 IMPL-05 §6.2 同律：静默代选会让一次执行
//!   落到调用方没见过的契约上。
//! - [`PersistentCapabilityCatalog`]：`CapabilityCatalog` 的仓储桥接，把
//!   `modlattice-repository` 的 [`CapabilityRegistryRepository`] 端口接给
//!   [`modlattice_capability::CatalogRegistry`]，使 SQLite 里的契约登记成为
//!   注册表的权威后端（§15 P0-11）。
//!
//! ## 为什么 Handler 绑定必须校验自报身份
//!
//! [`CapabilityHandler::capability_id`] 是 Handler 自己声明的。装配时把它与绑定的
//! 能力 ID 对账，能在**启动期**就抓住「把 model.read 的实现注册成 model.create」
//! 这类错配；否则要等到执行期 `check_linkage` 才暴露，而那时已经写下一条 FAILED 记录。
//!
//! ## 错误上浮纪律
//!
//! 仓储错误一律经 `to_domain_error()` → [`CapabilityError::from_domain_error`] 单点
//! 上浮，本模块不另立映射表；唯一例外是「同版本已登记」，它必须落成 §4.2 的
//! `VERSION_CONFLICT`，因此显式走 [`registration_conflict`]。

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use modlattice_capability::{
    CapabilityCatalog, CapabilityError, CapabilityErrorKind, CapabilityHandler, CapabilityId,
    CapabilityResult, CapabilityStatus, CapabilityVersion, HandlerId, HandlerLinkage,
    HandlerResolver, StoredCapability, registration_conflict,
};
use modlattice_kernel::Timestamp;
use modlattice_repository::{
    CapabilityRegistryRepository, Page, RegisteredCapability, RepositoryError,
};

/// 绑定表：键即解析键。
type Bindings = BTreeMap<(String, String), Arc<dyn CapabilityHandler>>;

/// 阶段 1 的 Handler 解析器：进程内静态绑定表。
#[derive(Default)]
pub struct StaticHandlerResolver {
    bindings: RwLock<Bindings>,
}

impl StaticHandlerResolver {
    /// 空绑定表（随后逐个 [`Self::register`]）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 从一批绑定起步：任一条不合法即整体失败，不留半截装配。
    pub fn with(
        entries: impl IntoIterator<Item = (CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)>,
    ) -> CapabilityResult<Self> {
        let resolver = Self::new();
        for (id, version, handler) in entries {
            resolver.register(&id, version, handler)?;
        }
        Ok(resolver)
    }

    /// 绑定一个实现到确定的契约版本（§5.1「必须绑定明确的 Handler」）。
    pub fn register(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        handler: Arc<dyn CapabilityHandler>,
    ) -> CapabilityResult<()> {
        // 自报身份对账：启动期失败优于执行期留下一条 FAILED 记录。
        if handler.capability_id() != capability_id.as_str() {
            return Err(CapabilityError::new(
                CapabilityErrorKind::InvalidInput,
                format!(
                    "Handler 自称实现 `{}`，却要被绑定到 `{}`（§4.1 职责 7）",
                    handler.capability_id(),
                    capability_id.as_str()
                ),
            )
            .with_detail("/handler/capability_id"));
        }
        // 形态校验与 `capability_registrations.handler_id` 的读回口径一致：
        // 脏 ID 若在写入侧才炸，定义行已经落库，留下无法读回的登记。
        let handler_id = HandlerId::parse(handler.handler_id()).map_err(|error| {
            CapabilityError::from_domain_error(&error).with_detail("/handler/handler_id")
        })?;
        // §5.1 的对偶：实现标识必须区别于能力标识，否则「绑定」等于没绑定。
        if handler_id.as_str() == capability_id.as_str() {
            return Err(CapabilityError::invalid_field(
                "/handler/handler_id",
                "Handler 标识不得与能力标识同形（§5.1 要求绑定明确的实现）",
            ));
        }
        let key = key_of(capability_id, version);
        let mut guard = self.write()?;
        if guard.contains_key(&key) {
            return Err(CapabilityError::conflict(
                true,
                format!(
                    "能力 `{}` 版本 `{}` 已绑定 Handler，装配层不覆盖既有绑定",
                    capability_id.as_str(),
                    version.to_text()
                ),
            ));
        }
        guard.insert(key, handler);
        Ok(())
    }

    /// 已绑定的契约数量。
    pub fn len(&self) -> usize {
        self.read().map(|guard| guard.len()).unwrap_or_default()
    }

    /// 是否尚未绑定任何实现。
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 已绑定的 `capability@version` 清单（升序，供启动自检与诊断输出）。
    pub fn bindings(&self) -> Vec<String> {
        let Ok(guard) = self.read() else {
            return Vec::new();
        };
        guard
            .keys()
            .map(|(id, version)| format!("{id}@{version}"))
            .collect()
    }

    fn read(&self) -> CapabilityResult<RwLockReadGuard<'_, Bindings>> {
        self.bindings.read().map_err(poisoned)
    }

    fn write(&self) -> CapabilityResult<RwLockWriteGuard<'_, Bindings>> {
        self.bindings.write().map_err(poisoned)
    }
}

fn key_of(capability_id: &CapabilityId, version: CapabilityVersion) -> (String, String) {
    (capability_id.as_str().to_string(), version.to_text())
}

fn poisoned<T>(_: std::sync::PoisonError<T>) -> CapabilityError {
    CapabilityError::new(
        CapabilityErrorKind::InternalError,
        "Handler 绑定表被 Panic 污染，装配层拒绝继续提供服务",
    )
}

impl HandlerResolver for StaticHandlerResolver {
    fn resolve(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> CapabilityResult<Arc<dyn CapabilityHandler>> {
        // 只接受精确命中：不回落到同 ID 的其它版本（§3.4）。
        self.read()?
            .get(&key_of(capability_id, version))
            .cloned()
            .ok_or_else(|| {
                CapabilityError::new(
                    CapabilityErrorKind::DependencyUnavailable,
                    format!(
                        "没有 Handler 绑定到 `{}@{}`（不回落其它版本，§5.1）",
                        capability_id.as_str(),
                        version.to_text()
                    ),
                )
                .with_detail("/handler")
            })
    }
}

/// 把仓储端口接成能力侧目录（§15 P0-11「SQLite 持久化适配」的装配侧）。
///
/// 本类型不做任何契约判定——七项注册检查在
/// [`modlattice_capability::CatalogRegistry`] 里完成，存储侧的投影对账在
/// `registry_store` 里完成。这里**只有端口形状转换**，这正是装配层该有的厚度。
pub struct PersistentCapabilityCatalog {
    store: Arc<dyn CapabilityRegistryRepository>,
}

impl PersistentCapabilityCatalog {
    /// 以仓储端口构造。
    pub fn new(store: Arc<dyn CapabilityRegistryRepository>) -> Self {
        Self { store }
    }

    /// 仓储错误上浮：保留 L1 分类与 L2 稳定码，不就近改判。
    fn lift(error: &RepositoryError) -> CapabilityError {
        CapabilityError::from_domain_error(&error.to_domain_error())
    }

    /// 契约身份文本（诊断用，不含输入原文）。
    fn identity(capability_id: &CapabilityId, version: &str) -> String {
        format!("{}@{}", capability_id.as_str(), version)
    }

    /// `RegisteredCapability` → `StoredCapability`。
    fn project(entry: RegisteredCapability) -> StoredCapability {
        StoredCapability {
            definition: entry.definition,
            handler_id: entry.handler_id,
            registered_at: entry.registered_at,
            // 库里没有「已实到校验」这一列：关联状态一律如实标未校验，
            // 由装配自检注入 resolver 后经 `check_linkage` 重新给出结论。
            linkage: HandlerLinkage::NotChecked,
        }
    }
}

impl CapabilityCatalog for PersistentCapabilityCatalog {
    fn insert(&self, stored: &StoredCapability) -> CapabilityResult<()> {
        let entry = RegisteredCapability {
            definition: stored.definition.clone(),
            handler_id: stored.handler_id.clone(),
            registered_at: stored.registered_at,
            updated_at: stored.registered_at,
        };
        self.store.save(&entry).map_err(|error| {
            // §4.2 的结论是「契约版本冲突」，必须带 VERSION_CONFLICT；
            // 仓储侧的 AlreadyExists 稳定码是 BUSINESS_RULE_VIOLATION，语义过宽。
            // 版本取定义体而不是主键文本：它已是受控类型，无需再解析一次。
            if matches!(error, RepositoryError::AlreadyExists { .. }) {
                return registration_conflict(
                    stored.definition.capability_id(),
                    stored.definition.version(),
                );
            }
            Self::lift(&error)
        })
    }

    fn find(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> CapabilityResult<Option<StoredCapability>> {
        let text = version.to_text();
        let entry = self
            .store
            .find(capability_id.as_str(), &text)
            .map_err(|error| Self::lift(&error))?;
        let Some(entry) = entry else {
            return Ok(None);
        };
        // 主键与定义体必须自洽：不符即库内数据不可信，绝不「以其中一个为准」继续。
        if entry.definition.version() != version {
            return Err(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                format!(
                    "契约 `{}` 的定义体自称版本 `{}`，与主键不符",
                    Self::identity(capability_id, &text),
                    entry.definition.version().to_text()
                ),
            )
            .with_detail("$.capability.version"));
        }
        Ok(Some(Self::project(entry)))
    }

    fn list(&self) -> CapabilityResult<Vec<StoredCapability>> {
        // 目录端口不分页，而仓储端口禁止无限制查询（IMPL-06 §12），
        // 因此这里按最大页步进翻页取全，`has_more` 为假即止。
        let mut offset = 0_u64;
        let mut all = Vec::new();
        loop {
            let page = Page::new(offset, Page::MAX_LIMIT).map_err(|error| Self::lift(&error))?;
            let window = self.store.list(page).map_err(|error| Self::lift(&error))?;
            let more = window.has_more;
            let taken = window.items.len() as u64;
            all.extend(window.items.into_iter().map(Self::project));
            if !more || taken == 0 {
                return Ok(all);
            }
            offset += taken;
        }
    }

    fn compare_and_set_status(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        from: CapabilityStatus,
        to: CapabilityStatus,
    ) -> CapabilityResult<bool> {
        let text = version.to_text();
        let current = self
            .store
            .find(capability_id.as_str(), &text)
            .map_err(|error| Self::lift(&error))?
            .ok_or_else(|| {
                CapabilityError::new(
                    CapabilityErrorKind::CapabilityNotFound,
                    format!(
                        "契约 `{}` 未登记，无法推进状态（§4.2 不提供按 ID 取最新的回落）",
                        Self::identity(capability_id, &text)
                    ),
                )
            })?;
        // 前置态不符返回 `false`，让 `CatalogRegistry` 给出带当前态的 CAS 诊断；
        // 而非法迁移（仓储侧 Conflict）仍按错误上浮，两层各管一件事。
        if current.definition.status() != from {
            return Ok(false);
        }
        self.store
            .update_status(capability_id.as_str(), &text, to, Timestamp::now_utc())
            .map_err(|error| Self::lift(&error))?;
        Ok(true)
    }
}

/// 装配便捷入口：以持久化目录建注册表（§15 P0-11 的唯一推荐构造路径）。
pub fn persistent_registry(
    store: Arc<dyn CapabilityRegistryRepository>,
) -> Arc<dyn modlattice_capability::CapabilityRegistry> {
    Arc::new(modlattice_capability::CatalogRegistry::new(Arc::new(
        PersistentCapabilityCatalog::new(store),
    )))
}
