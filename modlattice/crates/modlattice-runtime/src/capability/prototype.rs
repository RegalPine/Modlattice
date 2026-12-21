//! P0 收口 B06：Prototype Registry 能力侧薄适配与发布（ARCH-006 §8.1、ARCH-008 §6~§7）。
//!
//! ## 职责边界（对齐 IMPL-02 §4.8：装配层不承载业务规则）
//!
//! 本文件只做**契约转换 + 端口委托**，不实现任何 Prototype 领域判定：
//! - `prototype.register`：把入参 `definition` JSON 反序列化为 [`PrototypeDefinition`]，
//!   委托注入的 [`PrototypeRegistryRepository`] 落库（Repository 是权威，B06 §1）。
//! - `prototype.discover`：把筛选条件转成 [`DiscoveryRequest`]，委托 `discover`，
//!   再把候选投影回 JSON。
//!
//! 版本不可变、生命周期迁移合法性、状态对账全部下沉到
//! `modlattice-storage-sqlite` 的 `prototype_store`（Repository 权威）与 [`modlattice_prototype`] 领域层，
//! Handler 不写 `if status == ...`（RISK-LEDGER R-1 禁第二套状态机）。
//!
//! 未注入 Registry 端口时，两条能力一律返回 `DependencyUnavailable` 而不是静默成功——
//! 「没接到权威仓储」不等于「注册/发现到了空集合」。

use std::sync::{Arc, OnceLock};

use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityError, CapabilityErrorKind,
    CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput, CapabilityProvenance,
    CapabilityResult, CapabilityStatus, CapabilityVersion, ExecutionMode, IdempotencyPolicy,
    RiskLevel, SideEffect,
};
use modlattice_prototype::{PrototypeDefinition, PrototypeLifecycleStatus};
use modlattice_repository::{DiscoveryRequest, PrototypeRegistryRepository};
use serde_json::Value;

/// Prototype 能力契约版本（对齐 ARCH-008 §7 发现流程）。
pub const PROTOTYPE_CAPABILITY_VERSION: &str = "1.0.0";

/// `prototype.*` 能力的静态规格。
pub struct PrototypeCapabilitySpec {
    /// 能力 ID 文本。
    pub id: &'static str,
    /// 一句话名称。
    pub title: &'static str,
    /// 用途说明。
    pub purpose: &'static str,
    /// 风险等级。
    pub risk: RiskLevel,
    /// 权限要求（`域:动作`，ARCH-006 §8.1）。
    pub permission: &'static str,
    /// 副作用类别。
    pub side_effect: SideEffect,
    /// 幂等策略。
    pub idempotency: IdempotencyPolicy,
    /// 输入契约。
    pub input_schema: Value,
    /// 输出契约。
    pub output_schema: Value,
}

impl PrototypeCapabilitySpec {
    /// 解析后的能力标识。
    pub fn capability_id(&self) -> CapabilityResult<CapabilityId> {
        CapabilityId::parse(self.id).map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// 解析后的契约版本。
    pub fn version(&self) -> CapabilityResult<CapabilityVersion> {
        CapabilityVersion::parse(PROTOTYPE_CAPABILITY_VERSION)
            .map_err(|err| CapabilityError::from_domain_error(&err))
    }

    /// Handler 自报身份。
    pub fn handler_id(&self) -> String {
        format!("prototype.handler.{}.v1", self.id.replace('.', "_"))
    }

    /// 派生正式 Definition。
    pub fn definition(&self) -> CapabilityResult<CapabilityDefinition> {
        CapabilityDefinition::builder(
            self.capability_id()?,
            self.title,
            self.purpose,
            CapabilityCategory::Prototype,
        )
        .version(self.version()?)
        .input_schema(self.input_schema.clone())
        .output_schema(self.output_schema.clone())
        .risk_level(self.risk)
        .permission_requirement(self.permission)
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(self.idempotency)
        .timeout_millis(5_000)
        .status(CapabilityStatus::Draft)
        .side_effect(self.side_effect)
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build()
        .map_err(|err| CapabilityError::from_domain_error(&err))
    }
}

/// `prototype.*` 能力登记表。
#[must_use]
pub fn prototype_catalogue() -> &'static [PrototypeCapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<PrototypeCapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        vec![
            PrototypeCapabilitySpec {
                id: "prototype.register",
                title: "注册 Prototype 定义",
                purpose: "把一份 PrototypeDefinition 落到 Registry（Repository 权威，B06 §1）：\
                    新 ID 插入，Draft 可更新，已发布及之后不可原位改写元数据（ARCH-008 §6.2）。",
                risk: RiskLevel::R1,
                permission: "prototype:register",
                side_effect: SideEffect::AssetMutation,
                idempotency: IdempotencyPolicy::RequestKey,
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["definition"],
                    "properties": { "definition": { "type": "object" } }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["prototypeId", "status"],
                    "properties": {
                        "prototypeId": { "type": "string" },
                        "status": { "type": "string" },
                        "latestVersion": { "type": ["string", "null"] }
                    }
                }),
            },
            PrototypeCapabilitySpec {
                id: "prototype.discover",
                title: "发现可用 Prototype",
                purpose: "按筛选维度（分类/标签/生命周期状态）从 Registry 发现候选 Prototype，\
                    只读、不猜版本、不做兼容性伪造（兼容性由领域检查产出，非固定 ACTIVE）。",
                risk: RiskLevel::R0,
                permission: "prototype:read",
                side_effect: SideEffect::ReadOnly,
                idempotency: IdempotencyPolicy::None,
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "category": { "type": "string" },
                        "status": { "type": "string" },
                        "tags": { "type": "array", "items": { "type": "string" } }
                    }
                }),
                output_schema: serde_json::json!({
                    "type": "object",
                    "required": ["candidates", "count"],
                    "properties": {
                        "candidates": { "type": "array" },
                        "count": { "type": "integer" }
                    }
                }),
            },
        ]
    })
}

/// Prototype 能力 Handler：只做契约转换 + 端口委托。
pub struct PrototypeCapabilityHandler {
    spec: &'static PrototypeCapabilitySpec,
    registry: Option<Arc<dyn PrototypeRegistryRepository>>,
}

impl PrototypeCapabilityHandler {
    /// 无 Registry 端口构造（能力可达但调用即 `DependencyUnavailable`）。
    #[must_use]
    pub fn new(spec: &'static PrototypeCapabilitySpec) -> Self {
        Self {
            spec,
            registry: None,
        }
    }

    /// 注入 Prototype Registry 端口（Repository 权威）。
    #[must_use]
    pub fn with_registry(
        spec: &'static PrototypeCapabilitySpec,
        registry: Arc<dyn PrototypeRegistryRepository>,
    ) -> Self {
        Self {
            spec,
            registry: Some(registry),
        }
    }

    /// 装配阶段一键构造全部 Handler（无端口，仅登记契约）。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all() -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        Self::build(|spec| Arc::new(PrototypeCapabilityHandler::new(spec)))
    }

    /// 装配阶段一键构造接入 Registry 端口的 Handler 集。
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn all_with_registry(
        registry: Arc<dyn PrototypeRegistryRepository>,
    ) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        Self::build(move |spec| {
            Arc::new(PrototypeCapabilityHandler::with_registry(
                spec,
                Arc::clone(&registry),
            ))
        })
    }

    #[allow(clippy::expect_used)]
    fn build(
        make: impl Fn(&'static PrototypeCapabilitySpec) -> Arc<PrototypeCapabilityHandler>,
    ) -> Vec<(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)> {
        prototype_catalogue()
            .iter()
            .map(|spec| {
                let id = spec.capability_id().expect("capability ID 字面量必须合法");
                let version = spec.version().expect("契约版本字面量必须合法");
                let handler: Arc<dyn CapabilityHandler> = make(spec);
                (id, version, handler)
            })
            .collect()
    }

    fn registry(&self) -> Result<&Arc<dyn PrototypeRegistryRepository>, CapabilityError> {
        self.registry.as_ref().ok_or_else(|| {
            CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                format!(
                    "{} 未接入 Prototype Registry 端口，本次不落库也不冒充结果",
                    self.spec.id
                ),
            )
        })
    }

    fn dispatch(&self, body: &Value) -> Result<Value, CapabilityError> {
        match self.spec.id {
            "prototype.register" => {
                let registry = self.registry()?;
                let raw = body.get("definition").cloned().ok_or_else(|| {
                    CapabilityError::invalid_field("/input/definition", "definition 必填")
                })?;
                let definition: PrototypeDefinition =
                    serde_json::from_value(raw).map_err(|err| {
                        CapabilityError::invalid_field(
                            "/input/definition",
                            format!("definition 不是合法的 PrototypeDefinition：{err}"),
                        )
                    })?;
                let prototype_id = definition.prototype_id().to_text();
                let status = definition.status().as_str();
                let latest = definition
                    .latest_version()
                    .map(|v| Value::String(v.as_str()));
                registry
                    .save_definition(&definition)
                    .map_err(|err| lift_domain(err.to_domain_error()))?;
                Ok(serde_json::json!({
                    "prototypeId": prototype_id,
                    "status": status,
                    "latestVersion": latest.unwrap_or(Value::Null),
                }))
            }
            "prototype.discover" => {
                let registry = self.registry()?;
                let request = build_discovery_request(body)?;
                let candidates = registry
                    .discover(&request)
                    .map_err(|err| lift_domain(err.to_domain_error()))?;
                let projected: Vec<Value> = candidates
                    .iter()
                    .map(|candidate| {
                        let def = &candidate.definition;
                        serde_json::json!({
                            "prototypeId": def.prototype_id().to_text(),
                            "name": def.name().as_str(),
                            "category": def.category().as_str(),
                            "status": def.status().as_str(),
                            "latestVersion": def
                                .latest_version()
                                .map(|v| v.as_str())
                                .unwrap_or_default(),
                            "tags": def.tags(),
                        })
                    })
                    .collect();
                let count = projected.len();
                Ok(serde_json::json!({ "candidates": projected, "count": count }))
            }
            other => Err(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                format!("未知能力 ID：{other}"),
            )),
        }
    }
}

impl CapabilityHandler for PrototypeCapabilityHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        static IDS: OnceLock<Vec<(&str, String)>> = OnceLock::new();
        let table = IDS.get_or_init(|| {
            prototype_catalogue()
                .iter()
                .map(|s| (s.id, s.handler_id()))
                .collect()
        });
        table
            .iter()
            .find(|(id, _)| *id == self.spec.id)
            .map(|(_, h)| h.as_str())
            .unwrap_or(self.spec.id)
    }

    fn execute(
        &self,
        _context: &modlattice_kernel::ExecutionContext,
        input: CapabilityInput,
    ) -> CapabilityResult<CapabilityOutput> {
        let body = input.as_value();
        let output = self.dispatch(body)?;
        CapabilityOutput::object(output)
    }
}

/// 从入参构造 [`DiscoveryRequest`]：仅接受显式筛选，缺省即不设限（不猜默认状态）。
fn build_discovery_request(body: &Value) -> Result<DiscoveryRequest, CapabilityError> {
    let mut request = DiscoveryRequest::default();
    if let Some(text) = body.get("category").and_then(Value::as_str) {
        request.category = Some(text.to_string());
    }
    if let Some(text) = body.get("status").and_then(Value::as_str) {
        let status = PrototypeLifecycleStatus::parse(text).ok_or_else(|| {
            CapabilityError::invalid_field(
                "/input/status",
                format!("未知 Prototype 生命周期状态：{text}"),
            )
        })?;
        request.status = Some(status);
    }
    if let Some(tags) = body.get("tags").and_then(Value::as_array) {
        request.tags = tags
            .iter()
            .map(|t| {
                t.as_str().map(str::to_string).ok_or_else(|| {
                    CapabilityError::invalid_field("/input/tags", "tags 元素必须是字符串")
                })
            })
            .collect::<Result<_, _>>()?;
    }
    Ok(request)
}

/// 仓储错误上浮：只走 [`CapabilityError::from_domain_error`]（稳定码直通，ADR-002）。
fn lift_domain(err: modlattice_kernel::DomainError) -> CapabilityError {
    CapabilityError::from_domain_error(&err)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::{PrototypeId, Timestamp};
    use modlattice_prototype::PrototypeVersion;
    use modlattice_prototype::category::PrototypeCategory;
    use modlattice_prototype::identity::definition::PrototypeName;
    use modlattice_repository::{Page, PageOf, PrototypeVersionRecord};

    struct InMemoryRegistry {
        defs: std::sync::Mutex<Vec<PrototypeDefinition>>,
    }

    impl InMemoryRegistry {
        fn new() -> Self {
            Self {
                defs: std::sync::Mutex::new(Vec::new()),
            }
        }
    }

    impl PrototypeRegistryRepository for InMemoryRegistry {
        fn save_definition(
            &self,
            definition: &PrototypeDefinition,
        ) -> modlattice_repository::RepositoryResult<()> {
            let mut guard = self.defs.lock().unwrap();
            guard.retain(|d| d.prototype_id() != definition.prototype_id());
            guard.push(definition.clone());
            Ok(())
        }
        fn find_definition(
            &self,
            prototype_id: &str,
        ) -> modlattice_repository::RepositoryResult<Option<PrototypeDefinition>> {
            Ok(self
                .defs
                .lock()
                .unwrap()
                .iter()
                .find(|d| d.prototype_id().to_text() == prototype_id)
                .cloned())
        }
        fn list_definitions(
            &self,
            page: Page,
        ) -> modlattice_repository::RepositoryResult<PageOf<PrototypeDefinition>> {
            Ok(PageOf::from_window(self.defs.lock().unwrap().clone(), page))
        }
        fn save_version(
            &self,
            _record: &PrototypeVersionRecord,
        ) -> modlattice_repository::RepositoryResult<()> {
            Ok(())
        }
        fn find_version(
            &self,
            _id: &str,
            _ver: &str,
        ) -> modlattice_repository::RepositoryResult<Option<PrototypeVersionRecord>> {
            Ok(None)
        }
        fn list_versions(
            &self,
            _id: &str,
        ) -> modlattice_repository::RepositoryResult<Vec<PrototypeVersionRecord>> {
            Ok(Vec::new())
        }
        fn resolve_latest_published(
            &self,
            _id: &str,
        ) -> modlattice_repository::RepositoryResult<Option<PrototypeVersionRecord>> {
            Ok(None)
        }
        fn publish_version(
            &self,
            _id: &str,
            _ver: &str,
            _at: Timestamp,
        ) -> modlattice_repository::RepositoryResult<PrototypeVersionRecord> {
            // 内存假件不建模发布：真实语义只由 SQLite 权威实现承担。
            Err(modlattice_repository::RepositoryError::storage(
                "内存注册表不支持版本发布",
            ))
        }
        fn update_lifecycle_status(
            &self,
            _id: &str,
            _next: PrototypeLifecycleStatus,
            _at: Timestamp,
        ) -> modlattice_repository::RepositoryResult<()> {
            Ok(())
        }
    }

    fn sample_definition() -> PrototypeDefinition {
        let mut def = PrototypeDefinition::create(
            PrototypeId::generate(),
            PrototypeName::new("React Web App").unwrap(),
            "a react prototype",
            PrototypeCategory::Application,
            Timestamp::now_utc(),
        )
        .with_tag("rust");
        // discover 默认只回「有最新版本」的候选（ARCH-008 §7.2：不猜版本），
        // 故样本必须带版本才能被真实语义发现命中。
        def.set_latest_version(
            PrototypeVersion::parse("1.0.0").unwrap(),
            Timestamp::now_utc(),
        );
        def
    }

    #[test]
    fn catalogue_has_two_prototype_capabilities() {
        let cat = prototype_catalogue();
        assert_eq!(cat.len(), 2);
        let ids: Vec<&str> = cat.iter().map(|s| s.id).collect();
        assert_eq!(ids, vec!["prototype.register", "prototype.discover"]);
    }

    #[test]
    fn every_definition_builds_clean() {
        for spec in prototype_catalogue() {
            let def = spec
                .definition()
                .unwrap_or_else(|e| panic!("{} 定义失败：{e}", spec.id));
            assert_eq!(def.category(), CapabilityCategory::Prototype);
        }
    }

    #[test]
    fn register_without_registry_reports_dependency_unavailable() {
        let handler = PrototypeCapabilityHandler::new(&prototype_catalogue()[0]);
        let err = handler
            .dispatch(&serde_json::json!({ "definition": {} }))
            .expect_err("未接端口必须拒绝");
        assert!(matches!(
            err.kind(),
            CapabilityErrorKind::DependencyUnavailable
        ));
    }

    #[test]
    fn register_then_discover_roundtrips_through_registry() {
        let registry = Arc::new(InMemoryRegistry::new());
        let register =
            PrototypeCapabilityHandler::with_registry(&prototype_catalogue()[0], registry.clone());
        let discover =
            PrototypeCapabilityHandler::with_registry(&prototype_catalogue()[1], registry.clone());
        let def = sample_definition();
        let id = def.prototype_id().to_text();
        let body = serde_json::json!({ "definition": serde_json::to_value(&def).unwrap() });
        let out = register.dispatch(&body).unwrap();
        assert_eq!(out["prototypeId"], id);
        assert_eq!(out["status"], "DRAFT");

        let found = discover
            .dispatch(&serde_json::json!({ "tags": ["rust"] }))
            .unwrap();
        assert_eq!(found["count"], 1);
        assert_eq!(found["candidates"][0]["prototypeId"], id);
    }

    #[test]
    fn discover_rejects_unknown_status() {
        let registry = Arc::new(InMemoryRegistry::new());
        let discover =
            PrototypeCapabilityHandler::with_registry(&prototype_catalogue()[1], registry);
        let err = discover
            .dispatch(&serde_json::json!({ "status": "NOPE" }))
            .expect_err("未知状态必须拒绝");
        assert!(matches!(err.kind(), CapabilityErrorKind::InvalidInput));
    }
}
