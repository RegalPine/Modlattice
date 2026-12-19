//! MLT-IMPL-07 §16「Registry 测试」六项的**后端无关**一致性用例。
//!
//! ## 为什么单独建档而不是只看 `registry.rs` 的内联测试
//!
//! `modlattice-capability` 有两个注册表实现：[`InMemoryRegistry`]（装配自检、
//! 无数据库形态）与 [`CatalogRegistry`]（SQLite 等有持久化目录的后端）。两者共用
//! 同一套 [`check_definition`] / 冲突判定 / 状态迁移代码，但**存储路径不同**——
//! 「共用一段代码」是实现事实，不是行为事实。§16 的六项要求是对 Registry 这个
//! 抽象端口提的，因此同一组断言必须在两个后端上逐条跑通才算数
//! （`registry.rs` 模块头也预告了本文件）。
//!
//! ## 六项对应关系
//!
//! | §16 条目 | 断言函数 |
//! |---|---|
//! | 能力正常注册 | `registers_and_reads_back` |
//! | 重复版本冲突 | `duplicate_version_conflicts_without_overwrite` |
//! | 能力停用 | `disable_is_a_guarded_transition` |
//! | 版本解析 | `version_resolution_never_guesses` |
//! | 不同类别能力发现 | `discovery_separates_namespace_and_category` |
//! | 非 ACTIVE 能力的发现与执行限制 | `non_active_capability_is_not_executable` |
//!
//! 每个后端各生成一个 `#[test]`，共 12 条，便于 `scripts/evidence.py` 逐条留痕。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use modlattice_capability::{
    CapabilityCatalog, CapabilityCategory, CapabilityDefinition, CapabilityError,
    CapabilityErrorKind, CapabilityId, CapabilityProvenance, CapabilityQuery, CapabilityRegistry,
    CapabilityStatus, CapabilityVersion, CatalogRegistry, ExecutionMode, HandlerId, HandlerLinkage,
    IdempotencyPolicy, InMemoryRegistry, RiskLevel, SideEffect, StoredCapability, TimeoutPolicy,
};
use modlattice_kernel::Timestamp;

/// 统一的能力标识构造入口：`handler_id` 刻意与 `capability_id` 不同形（§5.1）。
fn handler_for(capability: &str) -> HandlerId {
    HandlerId::parse(&format!("svc.{capability}.v1")).expect("handler id 形态合法")
}

/// 把字段名列表投影成 `input_schema.properties`（§4.4「按 input_schema 查询」的依据）。
fn properties(fields: &[&str]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for field in fields {
        map.insert(
            (*field).to_string(),
            serde_json::json!({ "type": "string" }),
        );
    }
    serde_json::Value::Object(map)
}

/// 构造一份通过全部结构检查的定义。
///
/// `fields` 会写进 `input_schema.properties`，供「按契约字段发现」那一维使用。
fn definition(
    id: &str,
    category: CapabilityCategory,
    version: &str,
    status: CapabilityStatus,
    risk: RiskLevel,
    side_effect: SideEffect,
    fields: &[&str],
) -> CapabilityDefinition {
    let capability_id = CapabilityId::parse(id).expect("能力 ID 形态合法");
    // 权限名按 §8.1 的 `域:动作` 形态从能力 ID 派生（动作侧的点换为连字符：
    // `is_permission_shape` 只收小写字母/数字/`-`，且不允许多于两段），
    // 避免测试里出现自造权限串。
    let (namespace, action) = id.split_once('.').expect("能力 ID 至少两段");
    let permission = format!("{namespace}:{}", action.replace('.', "-"));
    CapabilityDefinition::builder(
        capability_id,
        format!("{id} 测试能力"),
        format!("用于 §16 Registry 一致性用例的 {id}"),
        category,
    )
    .version(CapabilityVersion::parse(version).expect("契约版本形态合法"))
    .input_schema(serde_json::json!({
        "type": "object",
        "properties": properties(fields),
    }))
    .output_schema(serde_json::json!({ "type": "object" }))
    .risk_level(risk)
    .permission_requirement(permission)
    .execution_mode(ExecutionMode::Synchronous)
    .idempotency(IdempotencyPolicy::RequestKey)
    .timeout_policy(TimeoutPolicy::new(5_000).expect("超时为正值"))
    .status(status)
    .side_effect(side_effect)
    .provenance(CapabilityProvenance::ImplementationOnly)
    .build()
    .expect("定义必须通过构造期校验")
}

fn model(id: &str, version: &str, status: CapabilityStatus) -> CapabilityDefinition {
    definition(
        id,
        CapabilityCategory::Model,
        version,
        status,
        RiskLevel::R1,
        SideEffect::ModelMutation,
        &["model_type"],
    )
}

// ────────────────────────────── 后端一：内存 ──────────────────────────────

fn memory() -> Arc<InMemoryRegistry> {
    Arc::new(InMemoryRegistry::new())
}

// ─────────────────────── 后端二：目录支撑（模拟持久化）───────────────────────

/// 最小目录实现：把「存储可能返回与内存不同副本」这件事做实——
/// 每次 `find`/`list` 都从内部条目**克隆**出来，注册表拿不到共享可变引用，
/// 因此状态迁移只能走 `compare_and_set_status` 这条 CAS 路径。
#[derive(Default)]
struct VecCatalog {
    entries: Mutex<Vec<StoredCapability>>,
}

impl CapabilityCatalog for VecCatalog {
    fn insert(&self, stored: &StoredCapability) -> Result<(), CapabilityError> {
        let mut guard = self.entries.lock().expect("目录未被 Poisoned");
        let hit = guard.iter().any(|entry| {
            entry.definition.capability_id() == stored.definition.capability_id()
                && entry.definition.version() == stored.definition.version()
        });
        if hit {
            return Err(CapabilityError::conflict(
                true,
                "同身份同版本已登记，不可静默覆盖".to_string(),
            ));
        }
        guard.push(stored.clone());
        Ok(())
    }

    fn find(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
    ) -> Result<Option<StoredCapability>, CapabilityError> {
        Ok(self
            .entries
            .lock()
            .expect("锁")
            .iter()
            .find(|entry| {
                entry.definition.capability_id() == capability_id
                    && entry.definition.version() == version
            })
            .cloned())
    }

    fn list(&self) -> Result<Vec<StoredCapability>, CapabilityError> {
        Ok(self.entries.lock().expect("锁").clone())
    }

    fn compare_and_set_status(
        &self,
        capability_id: &CapabilityId,
        version: CapabilityVersion,
        from: CapabilityStatus,
        to: CapabilityStatus,
    ) -> Result<bool, CapabilityError> {
        let mut guard = self.entries.lock().expect("锁");
        let Some(entry) = guard.iter_mut().find(|entry| {
            entry.definition.capability_id() == capability_id
                && entry.definition.version() == version
        }) else {
            return Ok(false);
        };
        if entry.definition.status() != from {
            return Ok(false);
        }
        // 与 SQLite 侧一致：改的是登记条目里的定义体，不是另建一份记录。
        // 复用 `transition_to` 而不是直接赋值，令「绕过状态表就能改状态」这条路
        // 在测试后端里同样走不通（IMPL-04 §12 的同一纪律，跨 crate 一致）。
        entry
            .definition
            .transition_to(to)
            .map_err(|err| CapabilityError::from_domain_error(&err))?;
        Ok(true)
    }
}

fn catalog_backed() -> Arc<CatalogRegistry> {
    Arc::new(CatalogRegistry::new(Arc::new(VecCatalog::default())))
}

// ────────────────────────────── 六项断言 ──────────────────────────────

/// §16-1 能力正常注册。
fn registers_and_reads_back(registry: &dyn CapabilityRegistry) {
    let definition = model("model.create", "1.0.0", CapabilityStatus::Active);
    let handler = handler_for("model.create");
    let registration = registry
        .register(&definition, &handler)
        .expect("合规定义必须注册成功");

    assert_eq!(registration.capability_id.as_str(), "model.create");
    assert_eq!(registration.version, CapabilityVersion::new(1, 0, 0));
    assert_eq!(registration.handler_id, handler);
    assert_eq!(registration.state, CapabilityStatus::Active);
    // §4.1 职责 7：未经 resolver 对账，注册结论不得声称「已关联」。
    assert_eq!(registration.linkage, HandlerLinkage::NotChecked);

    // 登记详情可读回（§4.1 职责 4），且携带注册时刻——内存与持久化后端都得给。
    let stored = registry
        .get(
            &CapabilityId::parse("model.create").expect("ID"),
            CapabilityVersion::new(1, 0, 0),
        )
        .expect("查询本身不得失败")
        .expect("注册后必须可取回");
    assert_eq!(stored.handler_id, handler);
    assert!(stored.registered_at <= Timestamp::now_utc());

    // 发现视图与登记视图同源：descriptor 不得凭空造 handler 绑定。
    let descriptor = registry
        .resolve(
            &CapabilityId::parse("model.create").expect("ID"),
            CapabilityVersion::new(1, 0, 0),
        )
        .expect("已登记版本必须可解析");
    assert_eq!(descriptor.handler_id, stored.handler_id);
    assert_eq!(descriptor.status, CapabilityStatus::Active);
    assert_eq!(descriptor.domain, "model");
}

/// §16-2 重复版本冲突（§4.2 核心禁令）。
fn duplicate_version_conflicts_without_overwrite(registry: &dyn CapabilityRegistry) {
    registry
        .register(
            &model("model.create", "1.0.0", CapabilityStatus::Draft),
            &handler_for("model.create"),
        )
        .expect("首次注册");
    let error = registry
        .register(
            &model("model.create", "1.0.0", CapabilityStatus::Active),
            &handler_for("model.create"),
        )
        .expect_err("同身份同版本重复注册必须被拒");

    assert_eq!(error.kind(), CapabilityErrorKind::RevisionConflict);
    assert_eq!(error.category(), modlattice_kernel::ErrorCategory::Conflict);
    assert_eq!(
        error.code(),
        modlattice_kernel::error::code::VERSION_CONFLICT
    );
    assert!(error.message().contains("静默覆盖"), "{error}");

    // 冲突必须是无副作用的：既有登记不得被后到的定义改写。
    let stored = registry
        .get(
            &CapabilityId::parse("model.create").expect("ID"),
            CapabilityVersion::new(1, 0, 0),
        )
        .expect("查询")
        .expect("登记仍在");
    assert_eq!(
        stored.definition.status(),
        CapabilityStatus::Draft,
        "被拒的注册不得改写状态"
    );

    // §4.2 给出的正当路径是「创建新版本」，不得因为同 ID 已有登记就一并拒绝。
    registry
        .register(
            &model("model.create", "1.1.0", CapabilityStatus::Draft),
            &handler_for("model.create"),
        )
        .expect("新版本是契约演进的合法出口");
}

/// §16-3 能力停用（§4.1 职责 3：状态迁移受领域表与 CAS 双重守卫）。
fn disable_is_a_guarded_transition(registry: &dyn CapabilityRegistry) {
    let id = CapabilityId::parse("model.publish").expect("ID");
    let version = CapabilityVersion::new(1, 0, 0);
    registry
        .register(
            &definition(
                "model.publish",
                CapabilityCategory::Model,
                "1.0.0",
                CapabilityStatus::Active,
                RiskLevel::R2,
                SideEffect::ModelMutation,
                &["model_id"],
            ),
            &handler_for("model.publish"),
        )
        .expect("首次注册");

    // 期望态不符：CAS 前置失败，不得「反正结果一样就直接改」。
    // 稳定码与「状态表非法迁移」不同——前者是并发语义（REVISION_CONFLICT），
    // 后者是领域语义（INVALID_STATE），调用方的处置分支因此可区分。
    let error = registry
        .transition(
            &id,
            version,
            CapabilityStatus::Registered,
            CapabilityStatus::Disabled,
        )
        .expect_err("from 与当前状态不符必须被拒");
    assert_eq!(
        error.code(),
        modlattice_kernel::error::code::REVISION_CONFLICT
    );
    assert!(error.message().contains("当前状态是 ACTIVE"), "{error}");

    // 期望态相符但迁移本身越表：同样被拒，且理由是状态表而非 CAS。
    let error = registry
        .transition(
            &id,
            version,
            CapabilityStatus::Active,
            CapabilityStatus::Registered,
        )
        .expect_err("ACTIVE -> REGISTERED 未在 §4.3 定义");
    assert_eq!(error.code(), modlattice_kernel::error::code::INVALID_STATE);

    assert_eq!(
        registry
            .transition(
                &id,
                version,
                CapabilityStatus::Active,
                CapabilityStatus::Disabled
            )
            .expect("ACTIVE -> DISABLED 合法"),
        CapabilityStatus::Disabled
    );

    // 停用后：对外不可发现，但契约仍可解析（治理与兼容查询不能被停用动作摧毁）。
    let visible = registry
        .discover(&CapabilityQuery::all())
        .expect("发现不得失败");
    assert!(visible.is_empty(), "停用能力不得出现在对外发现结果里");

    let governed = registry
        .discover(&CapabilityQuery {
            include_hidden: true,
            ..CapabilityQuery::all()
        })
        .expect("治理视图查询");
    assert_eq!(governed.len(), 1);
    assert!(!governed[0].availability.executable);
    assert!(!governed[0].availability.discoverable);
    assert_eq!(governed[0].status, CapabilityStatus::Disabled);
    registry
        .resolve(&id, version)
        .expect("停用不影响已登记契约的可解析性");

    // 重复停用：自迁移非法，不是幂等静默成功（§4.3）。
    let error = registry
        .transition(
            &id,
            version,
            CapabilityStatus::Active,
            CapabilityStatus::Disabled,
        )
        .expect_err("已停用的能力不得再次以 ACTIVE 为前提停用");
    assert!(error.message().contains("DISABLED"), "{error}");

    // 停用后可显式重新启用（§4.1 职责 3 的「启用」半边）。
    assert_eq!(
        registry
            .transition(
                &id,
                version,
                CapabilityStatus::Disabled,
                CapabilityStatus::Active
            )
            .expect("DISABLED -> ACTIVE 合法"),
        CapabilityStatus::Active
    );
    assert_eq!(
        registry
            .discover(&CapabilityQuery::all())
            .expect("发现")
            .len(),
        1
    );
}

/// §16-4 版本解析（§3.4：不得回落到「最新」）。
fn version_resolution_never_guesses(registry: &dyn CapabilityRegistry) {
    registry
        .register(
            &model("model.create", "1.0.0", CapabilityStatus::Active),
            &handler_for("model.create"),
        )
        .expect("注册 1.0.0");
    registry
        .register(
            &model("model.create", "2.0.0", CapabilityStatus::Draft),
            &handler_for("model.create"),
        )
        .expect("注册 2.0.0");
    let id = CapabilityId::parse("model.create").expect("ID");

    // 未登记的版本：NotFound，且不得代选一个「最接近」的。
    let error = registry
        .resolve(&id, CapabilityVersion::parse("1.5.0").expect("版本形态"))
        .expect_err("未登记版本不得被代选");
    assert_eq!(error.kind(), CapabilityErrorKind::CapabilityNotFound);
    assert!(error.message().contains("不回落最新"), "{error}");

    // 精确命中，与状态无关：Draft 也能解析到它自己的契约（解析 ≠ 可执行）。
    assert_eq!(
        registry
            .resolve(&id, CapabilityVersion::new(1, 0, 0))
            .expect("解析 1.0.0")
            .version
            .to_text(),
        "1.0.0"
    );
    let draft = registry
        .resolve(&id, CapabilityVersion::new(2, 0, 0))
        .expect("解析 2.0.0");
    assert_eq!(draft.status, CapabilityStatus::Draft);
    assert!(!draft.availability.executable);

    // 完全未注册的能力 ID：同为 NotFound，不与「版本缺失」混为一谈。
    let missing = registry
        .resolve(
            &CapabilityId::parse("model.delete").expect("ID"),
            CapabilityVersion::new(1, 0, 0),
        )
        .expect_err("未注册能力必须 NotFound");
    assert_eq!(missing.kind(), CapabilityErrorKind::CapabilityNotFound);
}

/// §16-5 不同类别能力发现（§4.4 多维过滤 + ARCH-006 §6.1 按域）。
fn discovery_separates_namespace_and_category(registry: &dyn CapabilityRegistry) {
    registry
        .register(
            &model("model.create", "1.0.0", CapabilityStatus::Active),
            &handler_for("model.create"),
        )
        .expect("model.create");
    registry
        .register(
            &definition(
                "model.read",
                CapabilityCategory::Model,
                "1.0.0",
                CapabilityStatus::Active,
                RiskLevel::R0,
                SideEffect::ReadOnly,
                &["model_id"],
            ),
            &handler_for("model.read"),
        )
        .expect("model.read");
    registry
        .register(
            &definition(
                "project.plan",
                CapabilityCategory::Project,
                "1.0.0",
                CapabilityStatus::Active,
                RiskLevel::R1,
                SideEffect::ProjectMutation,
                &["project_id"],
            ),
            &handler_for("project.plan"),
        )
        .expect("project.plan");
    // 业务扩展命名空间：非核心分类，只能以实施专用来路登记（RISK-LEDGER R-3）。
    registry
        .register(
            &definition(
                "taskflow.task.create",
                CapabilityCategory::Project,
                "1.0.0",
                CapabilityStatus::Active,
                RiskLevel::R1,
                SideEffect::AssetMutation,
                &["project_id", "title"],
            ),
            &handler_for("taskflow.task.create"),
        )
        .expect("taskflow.task.create");

    let ids = |query: &CapabilityQuery| -> Vec<String> {
        registry
            .discover(query)
            .expect("发现不得失败")
            .into_iter()
            .map(|descriptor| descriptor.capability_id.as_str().to_string())
            .collect()
    };

    // 按域：model.* 命中两条，且 domain 与命名空间一致。
    let in_model = registry
        .discover(&CapabilityQuery::in_namespace("model"))
        .expect("按域发现");
    assert_eq!(in_model.len(), 2);
    assert!(
        in_model.iter().all(|d| d.domain == "model"),
        "domain 必须由命名空间派生"
    );

    // 按分类：Requirement 一条都没有；Model 两条；Project 两条（含 taskflow）。
    assert!(
        ids(&CapabilityQuery {
            category: Some(CapabilityCategory::Requirement),
            ..CapabilityQuery::all()
        })
        .is_empty()
    );
    assert_eq!(
        ids(&CapabilityQuery {
            category: Some(CapabilityCategory::Project),
            ..CapabilityQuery::all()
        })
        .len(),
        2
    );

    // 分类与域是两个正交维度，同时给定时取交集（不得退化成「或」）。
    assert_eq!(
        ids(&CapabilityQuery {
            category: Some(CapabilityCategory::Project),
            namespace: Some("project".to_string()),
            ..CapabilityQuery::all()
        }),
        vec!["project.plan".to_string()],
        "taskflow.task.create 分类同为 Project，但命名空间不同，必须被排除"
    );

    // 按风险上限：R0 只放出只读能力。
    assert_eq!(
        ids(&CapabilityQuery::executable_within(RiskLevel::R0)),
        vec!["model.read".to_string()]
    );

    // 按契约字段声明。
    assert_eq!(
        ids(&CapabilityQuery {
            required_input_fields: vec!["title".to_string()],
            ..CapabilityQuery::all()
        }),
        vec!["taskflow.task.create".to_string()]
    );

    // 结果顺序稳定：同一查询连跑两次必须同序（协议层分页与 diff 依赖它）。
    assert_eq!(ids(&CapabilityQuery::all()), ids(&CapabilityQuery::all()));
    assert_eq!(ids(&CapabilityQuery::all()).len(), 4);
}

/// §16-6 非 ACTIVE 能力的发现与执行限制（§4.3 + 「可发现 ≠ 可执行」）。
fn non_active_capability_is_not_executable(registry: &dyn CapabilityRegistry) {
    for (index, status) in CapabilityStatus::ALL.iter().copied().enumerate() {
        let id = format!("model.state{index}");
        registry
            .register(
                &model(&id, "1.0.0", status),
                &handler_for(&format!("model.state{index}")),
            )
            .expect("五态定义均应可登记");
    }

    let public = registry
        .discover(&CapabilityQuery::all())
        .expect("对外发现");
    // §4.3：只有 ACTIVE / DEPRECATED 参与对外发现。
    assert_eq!(public.len(), 2, "对外只该看见 ACTIVE 与 DEPRECATED");
    assert!(
        public.iter().all(|d| matches!(
            d.status,
            CapabilityStatus::Active | CapabilityStatus::Deprecated
        )),
        "{public:?}"
    );

    for descriptor in &public {
        assert!(descriptor.availability.executable);
        // DEPRECATED 可供兼容查询，但不得作为默认推荐（§4.3 末段）。
        assert_eq!(
            descriptor.availability.recommended,
            descriptor.status == CapabilityStatus::Active
        );
    }

    // 不可对外的三态在治理视图里可见，且一律标记为不可执行并给出原因。
    let governed = registry
        .discover(&CapabilityQuery {
            include_hidden: true,
            ..CapabilityQuery::all()
        })
        .expect("治理视图");
    assert_eq!(governed.len(), 5);
    for descriptor in governed.iter().filter(|d| !d.availability.discoverable) {
        assert!(
            !descriptor.availability.executable,
            "{:?} 不可执行",
            descriptor.status
        );
        let reason = descriptor
            .availability
            .blocked_reason
            .as_deref()
            .expect("不可执行必须给出原因");
        assert!(
            reason.contains(descriptor.status.as_str()),
            "拒绝原因要点名当前状态，实际为 {reason}"
        );
    }

    // 治理视图不影响版本解析：状态不改变契约的可查询性。
    registry
        .resolve(
            &CapabilityId::parse("model.state0").expect("ID"),
            CapabilityVersion::new(1, 0, 0),
        )
        .expect("DRAFT 契约仍应可被解析（执行限制在 Executor 侧另行判定）");
}

// ────────────────────────────── 两个后端各跑一遍 ──────────────────────────────

#[test]
fn memory_registers_and_reads_back() {
    registers_and_reads_back(&*memory());
}

#[test]
fn catalog_registers_and_reads_back() {
    registers_and_reads_back(&*catalog_backed());
}

#[test]
fn memory_duplicate_version_conflicts_without_overwrite() {
    duplicate_version_conflicts_without_overwrite(&*memory());
}

#[test]
fn catalog_duplicate_version_conflicts_without_overwrite() {
    duplicate_version_conflicts_without_overwrite(&*catalog_backed());
}

#[test]
fn memory_disable_is_a_guarded_transition() {
    disable_is_a_guarded_transition(&*memory());
}

#[test]
fn catalog_disable_is_a_guarded_transition() {
    disable_is_a_guarded_transition(&*catalog_backed());
}

#[test]
fn memory_version_resolution_never_guesses() {
    version_resolution_never_guesses(&*memory());
}

#[test]
fn catalog_version_resolution_never_guesses() {
    version_resolution_never_guesses(&*catalog_backed());
}

#[test]
fn memory_discovery_separates_namespace_and_category() {
    discovery_separates_namespace_and_category(&*memory());
}

#[test]
fn catalog_discovery_separates_namespace_and_category() {
    discovery_separates_namespace_and_category(&*catalog_backed());
}

#[test]
fn memory_non_active_capability_is_not_executable() {
    non_active_capability_is_not_executable(&*memory());
}

#[test]
fn catalog_non_active_capability_is_not_executable() {
    non_active_capability_is_not_executable(&*catalog_backed());
}
