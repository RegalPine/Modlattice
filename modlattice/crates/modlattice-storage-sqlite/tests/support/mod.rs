//! F5 集成测试夹具（MLT-IMPL-06 §15）。
//!
//! ## 为什么自己实现临时目录
//!
//! 阶段 1 的外部依赖表由 `scripts/deps-check.py` 与 ADR-001 依赖纪律共同锁定，
//! 为测试引入 `tempfile` 会新增一条运行时依赖边（且进 `Cargo.lock`）。临时目录
//! 在这里只需要「唯一命名 + 用完删除」两件事，`std::fs` 足够，不为此扩表。
//!
//! ## 这里的 store 一律是真实 SQLite
//!
//! §15 末段明令「不能只通过 Mock Repository 证明持久化正确」，因此本模块只负责
//! 造目录、开库、造领域对象，不提供任何内存替身。

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_capability::ExecutionStatus;
use modlattice_kernel::{
    ActorId, ActorType, ContentDigest, CorrelationId, EntityId, ExecutionId, ModelId, ProjectId,
    RevisionId, TenantId, Timestamp, WorkspaceId,
};
use modlattice_model::{
    AuditStamp, BaselineMember, Model, ModelBaseline, ModelContent, ModelIdentity, ModelName,
    ModelRevision, ModelTypeKey, ModelVersion, SchemaReference, SchemaVersion,
};
use modlattice_repository::{
    EvidenceRecord, ExecutionRecord, ExecutionType, Page, PendingRevision, TraceEdge, TraceKind,
};
use modlattice_schema::{LayerResult, SchemaDefinition, ValidationLayer, ValidationResult};
use modlattice_storage_sqlite::SqliteStore;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// 一次性数据目录，Drop 时递归删除。
///
/// 删除失败一律忽略：测试进程的退出码已由断言决定，清理失败不该伪装成断言失败；
/// 但路径会打印出来，便于手工排查残留。
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// 在系统临时目录下开一个唯一子目录（含 `content/` 由适配器自建）。
    pub fn new(tag: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("modlattice-f5-{}-{tag}-{seq}", std::process::id()));
        std::fs::create_dir_all(&path)
            .unwrap_or_else(|error| panic!("临时目录不可建 {}：{error}", path.display()));
        Self { path }
    }

    /// 数据目录路径。
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        if std::fs::remove_dir_all(&self.path).is_err() {
            eprintln!("临时目录清理失败：{}", self.path.display());
        }
    }
}

/// 开一个真实 SQLite 仓库（默认 PRAGMA 基线）。
pub fn open(tag: &str) -> (TempDir, SqliteStore) {
    let dir = TempDir::new(tag);
    let store = SqliteStore::open(dir.path())
        .unwrap_or_else(|error| panic!("{} 打开失败：{error:?}", dir.path().display()));
    (dir, store)
}

/// 走完两阶段写入协议，返回提交回执。
pub fn commit(store: &SqliteStore, expected: Option<RevisionId>, revision: &ModelRevision) {
    use modlattice_repository::ModelRepository;
    let pending = PendingRevision {
        revision: revision.clone(),
        expected_current: expected,
    };
    store
        .prepare(&pending)
        .unwrap_or_else(|error| panic!("prepare 失败：{error:?}"));
    store
        .write_content(&pending)
        .unwrap_or_else(|error| panic!("write_content 失败：{error:?}"));
    store
        .commit(&pending)
        .unwrap_or_else(|error| panic!("commit 失败：{error:?}"));
}

/// 新建模型（含首条已提交修订）。
pub fn seeded(store: &SqliteStore) -> (Model, ModelRevision) {
    use modlattice_repository::ModelRepository;
    let (model, first) = fresh_model();
    store
        .insert(&model, &first)
        .unwrap_or_else(|error| panic!("insert 失败：{error:?}"));
    (model, first)
}

/// 造一个可编辑模型及其首条修订。
pub fn fresh_model() -> (Model, ModelRevision) {
    let stamp = stamp();
    let content = content(serde_json::json!({ "title": "f5 fixture" }));
    let model = Model::establish(
        ModelIdentity::from_model_id(ModelId::new(EntityId::now_v7())),
        ModelName::new("f5-probe").expect("字面量名称必然合法"),
        ModelTypeKey::new("probe.type").expect("字面量类型键必然合法"),
        content,
        stamp,
    )
    .expect("新建模型必然满足不变量");
    let first = model
        .revise(None, "首次修订", stamp)
        .expect("首条修订必然可建立");
    (model, first)
}

/// 当前审计戳。
pub fn stamp() -> AuditStamp {
    AuditStamp::new(ActorId::new(EntityId::now_v7()), Timestamp::now_utc())
}

/// 用固定 Schema 引用包一段 payload。
pub fn content(payload: serde_json::Value) -> ModelContent {
    let reference = SchemaReference::new(
        modlattice_kernel::SchemaId::new(EntityId::now_v7()),
        SchemaVersion::new("1.0.0").expect("字面量版本必然合法"),
    );
    ModelContent::new(reference, payload).expect("内容契约必然合法")
}

/// 在既有模型上追加一条修订（内容随 payload 变化）。
pub fn revise(
    model: &mut Model,
    previous: &ModelRevision,
    payload: serde_json::Value,
) -> ModelRevision {
    let audit = stamp();
    let content =
        ModelContent::new(previous.schema_reference().clone(), payload).expect("内容契约必然合法");
    model
        .replace_content(content, audit)
        .expect("可编辑模型换内容必然成功");
    model
        .revise(Some(previous), "追加修订", audit)
        .expect("前驱属于本模型，追加必然成功")
}

/// 造一份 DRAFT 状态的 Schema 定义。
pub fn schema(model_type: &str, version: &str) -> SchemaDefinition {
    SchemaDefinition::draft(model_type, "f5 schema", version)
        .unwrap_or_else(|error| panic!("Schema 草稿必然可建：{error:?}"))
}

/// 造一份四层全部执行过的验证结果。
pub fn validation(
    model_id: ModelId,
    revision_id: RevisionId,
    reference: &SchemaReference,
) -> ValidationResult {
    let started = Timestamp::now_utc();
    let mut builder = ValidationResult::builder(model_id, revision_id, reference.clone(), started);
    for layer in ValidationLayer::ALL {
        builder = builder.layer(LayerResult::completed(layer, 1, Vec::new()));
    }
    builder
        .completed_at(Timestamp::now_utc())
        .finish()
        .unwrap_or_else(|error| panic!("验证结果必然可收尾：{error:?}"))
}

/// 造一条执行记录（默认非终态，字段自洽）。
///
/// `tenant_id` 故意置 `None`：那正是 0015 之前历史行的形状，默认夹具必须能表达它
/// （跨租户门禁要靠「无主遗留行对任何租户都不可见」这一例）。需要归属时用
/// [`execution_for_tenant`]。
pub fn execution(status: ExecutionStatus) -> ExecutionRecord {
    let started = Timestamp::now_utc();
    let terminal = status.is_terminal();
    ExecutionRecord {
        execution_id: ExecutionId::new(EntityId::now_v7()),
        capability_id: "model.revision.create".to_string(),
        capability_version: "1.0.0".to_string(),
        actor_id: ActorId::new(EntityId::now_v7()),
        actor_type: ActorType::User,
        workspace_id: WorkspaceId::new(EntityId::now_v7()),
        project_id: Some(ProjectId::new(EntityId::now_v7())),
        correlation_id: CorrelationId::new(EntityId::now_v7()),
        started_at: started,
        completed_at: terminal.then(Timestamp::now_utc),
        status,
        error_code: None,
        input_digest: Some(ContentDigest::of_bytes(b"fixture-input")),
        output_digest: None,
        idempotency_key: None,
        trace_context: None,
        execution_type: ExecutionType::Generation,
        parent_execution_id: None,
        handler_id: None,
        tenant_id: None,
    }
}

/// 造一条**已归属某租户**的执行记录（§十一 A3 跨租户门禁的输入形状）。
pub fn execution_for_tenant(status: ExecutionStatus, tenant: &str) -> ExecutionRecord {
    ExecutionRecord {
        tenant_id: Some(
            TenantId::parse(tenant).unwrap_or_else(|| panic!("夹具租户非法：{tenant}")),
        ),
        ..execution(status)
    }
}

/// 证据登记的字节：`verify` 要拿同一段字节才能判定为真，因此必须与构造器同源。
pub fn evidence_payload(execution_id: ExecutionId, revision: RevisionId) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "execution_id": execution_id.to_text(),
        "revision_id": revision.to_text(),
    }))
    .expect("证据载荷必然可序列化")
}

/// 造一条证据记录。
pub fn evidence(
    execution_id: ExecutionId,
    subject: ModelId,
    revision: RevisionId,
) -> EvidenceRecord {
    let bytes = evidence_payload(execution_id, revision);
    EvidenceRecord {
        evidence_id: tagged("ev", subject),
        evidence_type: "model.revision.created".to_string(),
        execution_id,
        subject_id: subject.to_text(),
        subject_revision_id: Some(revision),
        artifact_reference: format!("content://{}", revision.to_text()),
        content_digest: ContentDigest::of_bytes(&bytes),
        created_at: Timestamp::now_utc(),
        created_by: ActorId::new(EntityId::now_v7()),
    }
}

/// 前缀 + 身份拼一个唯一且可读的文本标识。
pub fn tagged(prefix: &str, id: impl std::fmt::Display) -> String {
    let text = id.to_string();
    let mut out = String::with_capacity(prefix.len() + text.len() + 1);
    out.push_str(prefix);
    out.push(':');
    out.push_str(&text);
    out
}

/// 造一条追溯边（走端口的统一入口，端点格式已校验）。
pub fn trace_edge(from: &str, to: EntityId, kind: TraceKind) -> TraceEdge {
    modlattice_repository::trace_edge(from, &to.to_text(), kind, Timestamp::now_utc())
        .unwrap_or_else(|error| panic!("追溯边端点必然合法：{error:?}"))
}

/// 造一个由确定修订发布的版本。
pub fn version_of(revision: &ModelRevision, label: &str) -> ModelVersion {
    ModelVersion::publish(revision, label, Some("F5 集成测试发布"), stamp())
        .unwrap_or_else(|error| panic!("版本发布必然成立：{error:?}"))
}

/// 造一个包含给定修订的基线。
pub fn baseline_of(revisions: &[ModelRevision]) -> ModelBaseline {
    let members: Vec<BaselineMember> = revisions
        .iter()
        .map(BaselineMember::from_revision)
        .collect();
    ModelBaseline::create(
        ModelName::new("f5-baseline").expect("字面量名称必然合法"),
        Some("F5 集成测试基线"),
        members,
        stamp(),
    )
    .unwrap_or_else(|error| panic!("基线建立必然成立：{error:?}"))
}

/// 全量分页（大到足以覆盖测试数据量，且仍走 `limit + 1` 探针路径）。
pub fn all_pages() -> Page {
    Page::first()
}
