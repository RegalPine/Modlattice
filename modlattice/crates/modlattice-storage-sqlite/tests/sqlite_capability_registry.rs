//! 能力注册表与执行/证据的 SQLite 集成验证（MLT-IMPL-07 §16「集成测试」+ 验收 4/5/8）。
//!
//! ## 为什么必须是真库
//!
//! §16 验收第 8 条：**不以 Mock 测试代替真实 SQLite 集成测试**。注册表的三条核心契约
//! （§4.2 不得静默覆盖、§4.3 状态迁移受表、§10 定义体是权威副本）只有在真实主键约束、
//! 真实事务、真实重启后读盘的情况下才算被证明——`InMemoryRegistry` 上跑通只说明端口
//! 语义自洽，不说明适配器没偷懒。
//!
//! ## 覆盖对应关系
//!
//! | 条目 | 测试 |
//! |---|---|
//! | §16 集成：Registry 与 SQLite Adapter 集成 | `registration_survives_reopen`、`duplicate_registration_*`、`status_transition_is_guarded_in_the_ledger`、`listing_orders_and_pages` |
//! | §10 投影漂移必须成为数据错误 | `projection_drift_is_refused_rather_than_trusted` |
//! | §16 集成：Execution Record 持久化 | `execution_record_round_trips_and_stays_queryable` |
//! | §7.2 / 验收 5 终态锁定 | `terminal_execution_cannot_be_rewritten` |
//! | §16 集成：结果与 Evidence 关联 | `evidence_links_execution_and_subject` |
//! | §9.1 幂等键复用 | `idempotency_key_lookup_finds_the_prior_record` |

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/mod.rs"]
mod support;

use modlattice_capability::{
    CapabilityCategory, CapabilityDefinition, CapabilityId, CapabilityProvenance, CapabilityStatus,
    CapabilityVersion, ExecutionMode, ExecutionStatus, HandlerId, IdempotencyPolicy, RiskLevel,
    SideEffect, TimeoutPolicy,
};
use modlattice_kernel::{ContentDigest, ErrorCategory, Timestamp, error::code};
use modlattice_repository::{
    AssetKind, CapabilityRegistryRepository, ConflictKind, EvidenceRepository, ExecutionRepository,
    Page, PageOf, RegisteredCapability, RepositoryError,
};
use modlattice_storage_sqlite::SqliteStore;
use support::{all_pages, evidence, evidence_payload, execution, open, tagged};

/// 造一份通过构造期校验的能力定义（注册表侧唯一入参就是它，§10）。
fn definition(version: &str, status: CapabilityStatus, risk: RiskLevel) -> CapabilityDefinition {
    CapabilityDefinition::builder(
        CapabilityId::parse("model.revision.create").unwrap(),
        "创建模型修订",
        "在既有模型上创建一份不可变修订（实施专用能力，见 docs/decisions/capability-mapping.md）",
        CapabilityCategory::Model,
    )
    .version(CapabilityVersion::parse(version).unwrap())
    .input_schema(serde_json::json!({
        "type": "object",
        "required": ["model_id"],
        "properties": { "model_id": { "type": "string" } }
    }))
    .output_schema(serde_json::json!({
        "type": "object",
        "required": ["revision_id"]
    }))
    .risk_level(risk)
    .permission_requirement("model:revision-create")
    .execution_mode(ExecutionMode::Synchronous)
    .idempotency(IdempotencyPolicy::NaturalKey)
    .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
    .status(status)
    .side_effect(SideEffect::ModelMutation)
    .provenance(CapabilityProvenance::ImplementationOnly)
    .build()
    .unwrap()
}

fn entry(version: &str, status: CapabilityStatus) -> RegisteredCapability {
    let now = Timestamp::now_utc();
    RegisteredCapability {
        definition: definition(version, status, RiskLevel::R1),
        handler_id: HandlerId::parse("svc.model.revision.create.v1").unwrap(),
        registered_at: now,
        updated_at: now,
    }
}

/// 取回一条登记项。
///
/// `SqliteStore` 一个类型同时实现多个端口，`find`/`get`/`update_status` 在端口间同名，
/// 因此这里一律用**全限定函数调用**而不是方法语法——这本身就是「适配器不得靠方法名
/// 猜端口」的写法约束（与 F5 既有测试一致）。
fn find(store: &SqliteStore, version: &str) -> Option<RegisteredCapability> {
    CapabilityRegistryRepository::find(store, "model.revision.create", version)
        .expect("查询本身不得失败")
}

/// 第二个能力的定义：用于跨 ID 排序与「幂等键仅在能力内生效」两条断言。
fn read_definition() -> CapabilityDefinition {
    CapabilityDefinition::builder(
        CapabilityId::parse("model.read").unwrap(),
        "读取模型",
        "按身份读取模型资产",
        CapabilityCategory::Model,
    )
    .version(CapabilityVersion::new(1, 0, 0))
    .input_schema(serde_json::json!({"type": "object"}))
    .output_schema(serde_json::json!({"type": "object"}))
    .risk_level(RiskLevel::R0)
    .permission_requirement("model:read")
    .execution_mode(ExecutionMode::Synchronous)
    .idempotency(IdempotencyPolicy::None)
    .timeout_policy(TimeoutPolicy::new(1_000).unwrap())
    .status(CapabilityStatus::Active)
    .side_effect(SideEffect::ReadOnly)
    .provenance(CapabilityProvenance::ImplementationOnly)
    .build()
    .unwrap()
}

/// §16 集成-1：登记→读回→**重启后仍在**。
///
/// 读回必须逐字段等于写入值：定义体是 JSON 全文落库（ADR-017 单一形态），任何
/// 字段在往返中被投影列「修正」过，都会在这里暴露。
#[test]
fn registration_survives_reopen() {
    let (dir, store) = open("cap_registry_reopen");
    let written = entry("1.0.0", CapabilityStatus::Active);
    CapabilityRegistryRepository::save(&store, &written).expect("首次登记必须成功");

    let read_back = find(&store, "1.0.0").expect("登记后必须读得到");
    assert_eq!(read_back, written, "读回必须逐字段等于写入值");
    // 契约身份可从定义体反查（端口不提供「按 ID 取最新」）。
    assert_eq!(
        read_back.contract_key(),
        ("model.revision.create".to_string(), "1.0.0".to_string())
    );
    assert!(read_back.is_enabled());

    // 关掉句柄、重新打开同一目录：能力集合必须可复原（§15 P0-11 的实际含义）。
    drop(store);
    let reopened = SqliteStore::open(dir.path()).expect("重开同一数据目录");
    let revived = find(&reopened, "1.0.0").expect("重启后登记项必须仍在");
    assert_eq!(revived.definition, written.definition);
    assert_eq!(revived.handler_id, written.handler_id);
    // 时间线同样落盘：不是重启时重新取 now()。
    assert_eq!(revived.registered_at, written.registered_at);
    assert_eq!(revived.updated_at, written.updated_at);
}

/// §4.2 在库里的形状：完全相同的重放幂等成功，改动已发布契约被拒。
#[test]
fn duplicate_registration_is_idempotent_only_when_identical() {
    let (_dir, store) = open("cap_registry_duplicate");
    let original = entry("1.0.0", CapabilityStatus::Active);
    CapabilityRegistryRepository::save(&store, &original).unwrap();

    // 重启后重复注册同一内容：不得报错（否则装配无法幂等重放）。
    CapabilityRegistryRepository::save(&store, &original).expect("同内容重放必须幂等");

    // 改风险等级再来一次：这是「改了已发布的契约」，必须撞墙。
    let tampered = RegisteredCapability {
        definition: definition("1.0.0", CapabilityStatus::Active, RiskLevel::R3),
        ..original.clone()
    };
    let error = CapabilityRegistryRepository::save(&store, &tampered)
        .expect_err("同 (ID, Version) 改内容不得静默覆盖");
    assert_eq!(error.category(), ErrorCategory::Conflict);
    assert!(
        matches!(&error, RepositoryError::AlreadyExists { .. }),
        "改动已发布契约必须报 AlreadyExists：{error:?}"
    );
    let text = error.to_string();
    assert!(
        text.contains("model.revision.create"),
        "冲突消息必须带出契约身份供调用方判定：{text}"
    );
    // 被拒的写入必须无痕。
    assert_eq!(find(&store, "1.0.0").unwrap(), original);

    // 新版本是允许路径（§4.2「修改契约时创建新版本」）。
    CapabilityRegistryRepository::save(&store, &entry("1.1.0", CapabilityStatus::Draft))
        .expect("新版本可登记");
    assert!(find(&store, "1.1.0").is_some());
}

/// §4.3 状态推进在库里同样受领域表约束，且三处投影同事务更新。
#[test]
fn status_transition_is_guarded_in_the_ledger() {
    let (_dir, store) = open("cap_registry_status");
    CapabilityRegistryRepository::save(&store, &entry("1.0.0", CapabilityStatus::Active)).unwrap();

    // 非法迁移（ACTIVE -> REGISTERED）与自迁移都必须被拒，稳定码 INVALID_STATE。
    for illegal in [CapabilityStatus::Registered, CapabilityStatus::Active] {
        let error = CapabilityRegistryRepository::update_status(
            &store,
            "model.revision.create",
            "1.0.0",
            illegal,
            Timestamp::now_utc(),
        )
        .expect_err("{illegal:?} 不应可达");
        assert_eq!(error.code(), code::INVALID_STATE, "{error}");
        assert_eq!(error.category(), ErrorCategory::Conflict);
    }

    // 合法迁移：ACTIVE -> DEPRECATED -> DISABLED（§4.3 单向，弃用不再回 ACTIVE）。
    CapabilityRegistryRepository::update_status(
        &store,
        "model.revision.create",
        "1.0.0",
        CapabilityStatus::Deprecated,
        Timestamp::now_utc(),
    )
    .unwrap();
    let deprecated = find(&store, "1.0.0").unwrap();
    assert_eq!(deprecated.definition.status(), CapabilityStatus::Deprecated);
    // 定义体（权威）与 is_enabled 投影（派生）必须同向：DEPRECATED 仍可用。
    assert!(deprecated.is_enabled());
    CapabilityRegistryRepository::update_status(
        &store,
        "model.revision.create",
        "1.0.0",
        CapabilityStatus::Disabled,
        Timestamp::now_utc(),
    )
    .unwrap();
    let disabled = find(&store, "1.0.0").unwrap();
    assert!(!disabled.is_enabled());

    // 未登记的契约：状态推进必须报「找不到」，不得凭空插一行。
    let error = CapabilityRegistryRepository::update_status(
        &store,
        "model.revision.create",
        "9.9.9",
        CapabilityStatus::Active,
        Timestamp::now_utc(),
    )
    .expect_err("未登记的版本不可被推进");
    assert_eq!(error.category(), ErrorCategory::NotFound);
    assert!(find(&store, "9.9.9").is_none());
}

/// §10 单一事实来源：手工改投影列必须被读回对账抓出来，不得以投影为准。
#[test]
fn projection_drift_is_refused_rather_than_trusted() {
    let (_dir, store) = open("cap_registry_drift");
    CapabilityRegistryRepository::save(&store, &entry("1.0.0", CapabilityStatus::Active)).unwrap();

    // 绕过端口，直接把投影列改成 R3（模拟库文件被手工编辑 / 旧版本写入）。
    // `SqliteStore::conn()` 是 crate 私有——测试只能另开一条连接到同一库文件，
    // 这恰好把「外部写入者」的角色做实（不是拿内部引用改自己）。
    {
        let conn = rusqlite::Connection::open(store.database_path()).unwrap();
        conn.execute(
            "UPDATE capability_definitions SET risk_level = 'R3' \
             WHERE capability_id = 'model.revision.create'",
            [],
        )
        .unwrap();
    }

    let error = CapabilityRegistryRepository::find(&store, "model.revision.create", "1.0.0")
        .expect_err("投影与定义体不符必须成为数据错误");
    assert_eq!(
        error.category(),
        ErrorCategory::Internal,
        "投影属数据一致性问题"
    );
    assert_eq!(error.code(), code::RECOVERY_REQUIRED);
    assert!(
        matches!(
            &error,
            RepositoryError::IntegrityViolation {
                asset: AssetKind::Capability,
                ..
            }
        ),
        "必须报明是哪类资产的一致性受损：{error:?}"
    );
    assert!(
        error.to_string().contains("model.revision.create"),
        "错误必须点名是哪份契约：{error}"
    );
    // 全量列出同样不得静默放过。
    assert!(CapabilityRegistryRepository::list(&store, all_pages()).is_err());
}

/// §12 列表：同 ID 版本降序、跨 ID 升序、分页探针正确。
#[test]
fn listing_orders_and_pages() {
    let (_dir, store) = open("cap_registry_listing");
    for version in ["1.0.0", "1.10.0", "1.2.0", "2.0.0"] {
        CapabilityRegistryRepository::save(&store, &entry(version, CapabilityStatus::Active))
            .expect("登记版本");
    }
    CapabilityRegistryRepository::save(
        &store,
        &RegisteredCapability {
            definition: read_definition(),
            handler_id: HandlerId::parse("svc.model.read.v1").unwrap(),
            registered_at: Timestamp::now_utc(),
            updated_at: Timestamp::now_utc(),
        },
    )
    .unwrap();

    // 版本降序按**语义化**而非字典序：1.10.0 必须排在 1.2.0 之后。
    assert_eq!(
        store.list_versions("model.revision.create").unwrap(),
        vec!["2.0.0", "1.10.0", "1.2.0", "1.0.0"]
    );
    // 未登记的能力：空集合，不是错误。
    assert!(store.list_versions("model.delete").unwrap().is_empty());

    let first = CapabilityRegistryRepository::list(&store, Page::new(0, 3).unwrap()).unwrap();
    assert!(first.has_more, "还有第 4、5 条：{first:?}");
    assert_eq!(first.items.len(), 3);
    // 跨 ID 升序：model.read < model.revision.create。
    assert_eq!(
        first
            .items
            .iter()
            .map(|item| item.definition.capability_id().as_str().to_string())
            .collect::<Vec<_>>(),
        vec![
            "model.read".to_string(),
            "model.revision.create".to_string(),
            "model.revision.create".to_string()
        ]
    );
    let second = CapabilityRegistryRepository::list(&store, Page::new(3, 3).unwrap()).unwrap();
    assert!(!second.has_more);
    assert_eq!(second.items.len(), 2);
    // 翻页不重不漏。
    let total: usize = first.items.len() + second.items.len();
    assert_eq!(total, 5);
    let PageOf { items, .. } = CapabilityRegistryRepository::list(&store, all_pages()).unwrap();
    assert_eq!(items.len(), 5);
}

/// §16 集成-3：Execution Record 落库、可查询、重启后仍在。
#[test]
fn execution_record_round_trips_and_stays_queryable() {
    let (dir, store) = open("cap_execution_roundtrip");
    let mut record = execution(ExecutionStatus::Running);
    record.capability_id = "model.revision.create".to_string();
    record.idempotency_key = Some(tagged("idem", record.execution_id));
    store.insert(&record).expect("执行记录必须落库");

    let fetched = ExecutionRepository::get(&store, record.execution_id)
        .expect("查询不得失败")
        .unwrap();
    assert_eq!(fetched, record, "执行记录必须逐字段往返");
    assert_eq!(fetched.status, ExecutionStatus::Running);
    // 三个查询维度（§11.1 可关联、§12 可审计）。
    assert_eq!(
        store
            .list_by_correlation(record.correlation_id, all_pages())
            .unwrap()
            .items
            .len(),
        1
    );
    assert_eq!(
        store
            .list_by_capability("model.revision.create", all_pages())
            .unwrap()
            .items
            .len(),
        1
    );
    // 未结束的执行必须出现在恢复视图里（NEEDS_RECOVERY 的判定依据）。
    assert_eq!(store.list_unfinished(all_pages()).unwrap().items.len(), 1);

    // 推进到终态。
    ExecutionRepository::update_status(
        &store,
        record.execution_id,
        ExecutionStatus::Succeeded,
        None,
        Some(Timestamp::now_utc()),
    )
    .unwrap();
    drop(store);
    let reopened = SqliteStore::open(dir.path()).unwrap();
    let revived = ExecutionRepository::get(&reopened, record.execution_id)
        .unwrap()
        .expect("重启后执行记录必须仍在");
    assert_eq!(revived.status, ExecutionStatus::Succeeded);
    assert!(
        revived.completed_at.is_some(),
        "终态必须带结束时间：{revived:?}"
    );
    assert!(
        reopened
            .list_unfinished(all_pages())
            .unwrap()
            .items
            .is_empty(),
        "终态执行不得再出现在恢复视图里"
    );
    // 不存在的执行：None 而非错误（NotFound 与查询失败是两件事）。
    assert!(
        ExecutionRepository::get(
            &reopened,
            modlattice_kernel::ExecutionId::new(modlattice_kernel::EntityId::now_v7())
        )
        .unwrap()
        .is_none()
    );
}

/// 终态锁定：已定格的执行不得被改写，也不得被「再执行一次」顶掉（§7.2 + 验收 5）。
#[test]
fn terminal_execution_cannot_be_rewritten() {
    let (_dir, store) = open("cap_execution_terminal");
    // 从非终态进起：`execution(Succeeded)` 造出的记录插入时已定格，那样就测不到
    // 「首次进入终态合法」与「终态后不得重开」的分界线。
    let record = execution(ExecutionStatus::Running);
    store.insert(&record).unwrap();
    ExecutionRepository::update_status(
        &store,
        record.execution_id,
        ExecutionStatus::Succeeded,
        None,
        Some(Timestamp::now_utc()),
    )
    .expect("首次进入终态合法");

    // 终态改写：稳定码必须是 EXECUTION_TERMINAL_LOCKED，不能复用 REVISION_CONFLICT。
    for target in [
        ExecutionStatus::Running,
        ExecutionStatus::Failed,
        ExecutionStatus::Succeeded,
    ] {
        let error = ExecutionRepository::update_status(
            &store,
            record.execution_id,
            target,
            None,
            Some(Timestamp::now_utc()),
        )
        .expect_err("终态不可重开");
        assert_eq!(error.code(), code::EXECUTION_TERMINAL_LOCKED, "{error}");
        assert!(
            matches!(
                &error,
                RepositoryError::Conflict {
                    kind: ConflictKind::ExecutionState,
                    ..
                }
            ),
            "冲突维度必须可与修订指针区分：{error:?}"
        );
    }
    // 再次执行必须是新记录（§7.2 末句）。
    let second = execution(ExecutionStatus::Running);
    store.insert(&second).unwrap();
    assert_eq!(
        store
            .list_by_capability("model.revision.create", all_pages())
            .unwrap()
            .items
            .len(),
        2
    );
    assert_ne!(second.execution_id, record.execution_id);
    // 输出摘要可补写，但不得借补写改状态。
    ExecutionRepository::attach_output(
        &store,
        second.execution_id,
        ContentDigest::of_bytes(b"handler-output"),
    )
    .expect("输出摘要补写");
    let after = ExecutionRepository::get(&store, second.execution_id)
        .unwrap()
        .unwrap();
    assert_eq!(after.status, ExecutionStatus::Running);
    assert_eq!(
        after.output_digest,
        Some(ContentDigest::of_bytes(b"handler-output")),
        "补写的摘要必须读得回"
    );
}

/// §9.1 幂等：同键必须能被后来的调用找回来（「指认」而非「重放」）。
///
/// 库里 `idempotency_key` 是**全局**部分唯一索引（`ux_executions_idempotency`），不按
/// 能力分区。这不是漏洞而是保守选择：把「同键」当成一个跨能力的调用身份，避开
/// 「两个能力共用键时谁能复用」的不确定裁决。因此本例的断言方向是：同一能力同键
/// 可指认既有记录，**跨能力同键必须碰撞**而非静默另起一条。
#[test]
fn idempotency_key_lookup_finds_the_prior_record() {
    let (_dir, store) = open("cap_execution_idempotency");
    let key = "idem-key-1";
    let mut record = execution(ExecutionStatus::Succeeded);
    record.idempotency_key = Some(key.to_string());
    record.capability_id = "model.create".to_string();
    store.insert(&record).unwrap();

    let prior = ExecutionRepository::find_by_idempotency_key(&store, key)
        .unwrap()
        .expect("同键必须命中既有执行");
    assert_eq!(prior.execution_id, record.execution_id);
    // 复用判定需要的三件信息必须一次取齐：能力归属、输入摘要、终态结论。
    // 缺任何一件，上层就无法区分「同键同输入可复用」与「同键异输入要报冲突」。
    assert_eq!(prior.capability_id, "model.create");
    assert_eq!(prior.input_digest, record.input_digest);
    assert_eq!(prior.status, ExecutionStatus::Succeeded);
    // 未用过的键：None，不是错误。
    assert!(
        ExecutionRepository::find_by_idempotency_key(&store, "idem-key-unused")
            .unwrap()
            .is_none()
    );

    // 跳能力同键：必须被拒，不得静默插入第二条（否则后来的 find 会拿错结论）。
    let mut squatter = execution(ExecutionStatus::Running);
    squatter.capability_id = "model.read".to_string();
    squatter.idempotency_key = Some(key.to_string());
    let error = store
        .insert(&squatter)
        .expect_err("同键跳能力不得静默另起一条");
    assert_eq!(error.category(), ErrorCategory::Conflict);
    assert!(
        matches!(&error, RepositoryError::AlreadyExists { .. }),
        "占用必须报成身份冲突而非存储错误：{error:?}"
    );
    assert!(
        error.to_string().contains(key),
        "消息必须带出被占用的键：{error}"
    );
    // 被拒方不得落库：全局只能看到那一条带键记录。
    assert_eq!(
        store
            .list_by_capability("model.read", all_pages())
            .unwrap()
            .items
            .len(),
        0
    );

    // 无键执行不参与唯一约束（部分索引 WHERE idempotency_key IS NOT NULL）：
    // 多条不带键的执行必须能共存。
    store.insert(&execution(ExecutionStatus::Running)).unwrap();
    store.insert(&execution(ExecutionStatus::Running)).unwrap();
    assert_eq!(store.list_unfinished(all_pages()).unwrap().items.len(), 2);
}

/// §16 集成-4：执行结果与 Evidence 正确关联——证据必须同时指向执行与被证明对象。
#[test]
fn evidence_links_execution_and_subject() {
    let (_dir, store) = open("cap_evidence_linkage");
    let record = execution(ExecutionStatus::Succeeded);
    store.insert(&record).unwrap();
    // 对象必须真实落库：`execution_evidence.subject_revision_id` 外键指向
    // `model_revisions`，拿一个未入库的 revision 造证据会先撞外键而非跑到证据层。
    let (model, revision) = support::seeded(&store);
    let subject = revision.revision_id();
    let mut proof = evidence(record.execution_id, model.model_id(), subject);
    proof.evidence_type = "capability.execution".to_string();
    store.register(&proof).expect("证据登记");

    let listed = store.list_for_execution(record.execution_id).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].execution_id, record.execution_id);
    assert_eq!(
        listed[0].subject_revision_id,
        Some(subject),
        "证据必须绑定具体修订，不得只指向模型（IMPL-08 §11.4）"
    );
    assert_eq!(
        store
            .list_for_model(model.model_id(), all_pages())
            .unwrap()
            .items
            .len(),
        1,
        "按被证明对象也能反查证据"
    );

    // 摘要校验：登记的 content_digest 来自 evidence_payload，verify 必须为真；
    // 内容不符时返回假的 bool（校验是个判定，不是异常路径）。
    let bytes = evidence_payload(record.execution_id, subject);
    assert!(store.verify(&proof.evidence_id, &bytes).unwrap());
    assert!(
        !store.verify(&proof.evidence_id, b"other-bytes").unwrap(),
        "内容不符必须报假，不得假装校验通过"
    );
    // 不存在的证据身份：NotFound，与「内容不符」区分开。
    assert_eq!(
        store.verify("ev:missing", &bytes).unwrap_err().category(),
        ErrorCategory::NotFound
    );

    // 同 id 不同内容重复登记：不得覆盖既有证据。
    let mut conflicting = proof.clone();
    conflicting.artifact_reference = "content://tampered".to_string();
    let error = store.register(&conflicting).expect_err("证据不可原地改写");
    assert_eq!(error.category(), ErrorCategory::Conflict);
    assert!(
        matches!(&error, RepositoryError::AlreadyExists { .. }),
        "改写必须报成身份冲突：{error:?}"
    );
    assert!(
        error.to_string().contains("改写"),
        "消息得说清是被改写而非并发丢失：{error}"
    );
    assert_eq!(
        store.list_for_execution(record.execution_id).unwrap()[0].artifact_reference,
        proof.artifact_reference,
        "被拒的登记不得留下任何痕迹"
    );

    // 悬空证据（指向不存在的执行）不得落库：关联由库级外键守住，
    // 违反时以存储层约束错误上浮（不得静默插入一条无主的证据）。
    // 另一份对象同样真实入库，以排除「主体外键也在同时违反」。
    let (other_model, other_revision) = support::seeded(&store);
    let dangling = evidence(
        modlattice_kernel::ExecutionId::new(modlattice_kernel::EntityId::now_v7()),
        other_model.model_id(),
        other_revision.revision_id(),
    );
    let error = store.register(&dangling).expect_err("悬空证据必须被拒");
    assert_eq!(error.category(), ErrorCategory::Dependency, "{error}");
    assert!(error.to_string().contains("约束违反"), "{error}");
    // 外键违反不得被当成「身份已登记」——两者处置不同（前者要恢复，后者可幂等）。
    assert!(
        !matches!(&error, RepositoryError::AlreadyExists { .. }),
        "引用完整性缺陷不得伪装成重复登记：{error:?}"
    );
    assert!(
        store
            .list_for_execution(dangling.execution_id)
            .unwrap()
            .is_empty(),
        "被拒的证据不得留下任何行"
    );
}
