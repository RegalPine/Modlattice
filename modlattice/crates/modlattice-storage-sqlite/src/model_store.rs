//! `ModelRepository` 的 SQLite 实现（MLT-IMPL-06 §6、§9、§10；ADR-004 §3、§5）。
//!
//! ## 事务边界的取法
//!
//! §6 的八步在一个事务内完成，只有「内容落地」例外——它在事务**之前**做（ADR-004 §3 第 2 步）。
//! 这不是漏洞而是设计：内容对象不可变且幂等，先落地最坏结果只是孤儿 blob；反过来若把
//! 文件写入放进事务，事务回滚无法撤销已 rename 的文件，才会产生「库说有、盘上没有」。
//!
//! ## CAS 的表达式
//!
//! ```sql
//! UPDATE models SET current_revision_id = ?new, row_version = row_version + 1
//!  WHERE model_id = ?model AND current_revision_id IS ?expected
//! ```
//!
//! `IS` 而非 `=` 是必须的：首条修订的比较值是 `NULL`，`=` 在 SQL 三值逻辑下永远不成立。
//! 影响行数 ≠ 1 → 回滚 + 立即把该修订置 `FAILED` + 返回 `Conflict`（ADR-004 §3 难逆语义）。
//!
//! ## 单连接锁纪律
//!
//! [`SqliteStore`] 内部是 `Mutex<Connection>`，因此**持锁期间绝不能再调用会取锁的端口方法**
//! （非重入锁 = 自锁死）。本模块一律经自由函数在已持有的 `&Connection` 上完成二次读取。

use modlattice_kernel::{
    ActorId, ContentDigest, DomainEvent, EventId, ModelId, RevisionId, RevisionNumber, Timestamp,
};
use modlattice_model::{
    AuditStamp, Model, ModelAssociations, ModelContent, ModelIdentity, ModelMetadata, ModelName,
    ModelRevision, ModelStatus, ModelTypeKey, RevisionRestore, Slug,
};
use modlattice_repository::{
    AssetKind, CommitReceipt, ConflictKind, HistorySort, Inconsistency, InconsistencyKind,
    ModelFilter, ModelRecord, ModelRepository, ModelSort, ModelSummary, ModelUpdate, OutboxEntry,
    Page, PageOf, PendingRevision, RecoveryEntry, RecoveryOutcome, RecoveryReport, RepositoryError,
    RepositoryResult, RevisionMeta, RevisionState, canonical_content_text,
};
use rusqlite::{Connection, OptionalExtension, params, types::Value};

use crate::store::{
    SqliteStore, count_rows, is_unique_violation, map_sql, read_model_id, read_revision_id,
    read_timestamp, stamp, window, window_bounds,
};

/// 修订行的原始列值：先取字符串再重建领域对象，避免在 SQL 层做业务判定。
#[derive(Debug, Clone)]
pub(crate) struct RevisionRow {
    pub(crate) revision_id: String,
    pub(crate) model_id: String,
    pub(crate) revision_number: i64,
    pub(crate) base_revision: Option<String>,
    pub(crate) schema_id: String,
    pub(crate) schema_version: String,
    pub(crate) content_digest: String,
    pub(crate) write_state: String,
    pub(crate) change_summary: String,
    pub(crate) created_at: String,
    pub(crate) created_by: String,
}

const REVISION_COLUMNS: &str = "revision_id, model_id, revision_number, base_revision, schema_id, \
    schema_version, content_digest, write_state, change_summary, created_at, created_by";

/// 未定义的写入状态列值（§9.2：不得静默归类）。
fn unsupported_state(text: &str, identity: &str) -> RepositoryError {
    RepositoryError::integrity(
        AssetKind::Revision,
        identity.to_string(),
        format!("write_state=\"{text}\" 不在 PREPARED/COMMITTED/FAILED 之内"),
    )
}

/// 领域校验错误 → 完整性错误（列值不满足领域约束即数据不可信）。
fn domain_to_integrity(error: modlattice_kernel::DomainError) -> RepositoryError {
    RepositoryError::integrity(AssetKind::Model, "$.columns", error.message)
}

/// 读回事件身份（Outbox 行的主键）。
fn read_event_id(text: &str) -> RepositoryResult<EventId> {
    EventId::parse(text).map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Model,
            text.to_string(),
            format!("事件身份列不可解析：{}", error.message),
        )
    })
}

fn parse_actor(asset: AssetKind, column: &str, text: &str) -> RepositoryResult<ActorId> {
    ActorId::parse(text).map_err(|error| {
        RepositoryError::integrity(
            asset,
            format!("$.{column}"),
            format!("主体列不可解析（{column}=\"{text}\"）：{}", error.message),
        )
    })
}

pub(crate) fn parse_digest(
    asset: AssetKind,
    identity: &str,
    text: &str,
) -> RepositoryResult<ContentDigest> {
    ContentDigest::from_hex(text).map_err(|error| {
        RepositoryError::integrity(
            asset,
            identity.to_string(),
            format!("摘要列不可解析：{}", error.message),
        )
    })
}

/// 修订行 → 列值形态（`Row` 生命周期太短，无法在闭包里做完校验）。
fn map_revision_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RevisionRow> {
    Ok(RevisionRow {
        revision_id: row.get(0)?,
        model_id: row.get(1)?,
        revision_number: row.get(2)?,
        base_revision: row.get(3)?,
        schema_id: row.get(4)?,
        schema_version: row.get(5)?,
        content_digest: row.get(6)?,
        write_state: row.get(7)?,
        change_summary: row.get(8)?,
        created_at: row.get(9)?,
        created_by: row.get(10)?,
    })
}

/// 在**已持有**的连接上取某修订行（不再取锁）。
pub(crate) fn fetch_revision_row(
    conn: &Connection,
    revision_id: RevisionId,
) -> RepositoryResult<Option<RevisionRow>> {
    conn.query_row(
        &format!("SELECT {REVISION_COLUMNS} FROM model_revisions WHERE revision_id = ?1"),
        params![revision_id.to_text()],
        map_revision_row,
    )
    .optional()
    .map_err(map_sql)
}

/// 在已持有的连接上读当前指针。
fn current_revision_of(
    conn: &Connection,
    model_id: ModelId,
) -> RepositoryResult<Option<RevisionId>> {
    conn.query_row(
        "SELECT current_revision_id FROM models WHERE model_id = ?1",
        params![model_id.to_text()],
        |row| row.get::<_, Option<String>>(0),
    )
    .optional()
    .map_err(map_sql)?
    .flatten()
    .map(|text| read_revision_id("models.current_revision_id", &text))
    .transpose()
}

/// 写入一条修订行（`state` 决定 `write_state` 列）。
fn write_revision_row(
    conn: &Connection,
    revision: &ModelRevision,
    state: RevisionState,
) -> RepositoryResult<()> {
    let reference = revision.schema_reference();
    conn.execute(
        "INSERT INTO model_revisions(revision_id, model_id, revision_number, base_revision, \
            schema_id, schema_version, content_digest, write_state, change_summary, created_at, \
            created_by) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            revision.revision_id().to_text(),
            revision.model_id().to_text(),
            // 序号是 u64：超出 i64 正区间时钉在上限，不得静默回绕成负数。
            i64::try_from(revision.revision_number().get()).unwrap_or(i64::MAX),
            revision.base_revision().map(|id| id.to_text()),
            reference.schema_id().to_text(),
            reference.version().as_str(),
            revision.content_digest().to_hex(),
            state.as_str(),
            revision.change_summary(),
            stamp(&revision.created_at()),
            revision.created_by().to_text(),
        ],
    )
    .map_err(|error| {
        // 同一 (model_id, revision_number) 重复：§5.1 唯一性由库约束保证，
        // 但调用方需要的是「冲突」而不是「SQL 失败」。
        if is_unique_violation(&error) {
            return RepositoryError::conflict(
                revision.model_id(),
                None,
                Some(revision.revision_id()),
                ConflictKind::RevisionNumber,
            );
        }
        map_sql(error)
    })?;
    Ok(())
}

/// 同事务写 Outbox（ADR-005：事件与状态变更同事务，不丢不重）。
fn insert_outbox(
    conn: &Connection,
    event_type: &str,
    model_id: ModelId,
    revision_id: RevisionId,
    occurred_at: Timestamp,
    payload: serde_json::Value,
) -> RepositoryResult<EventId> {
    let envelope = modlattice_kernel::EventEnvelope::new(
        event_type,
        model_id.as_entity_id(),
        occurred_at,
        payload,
    )
    .map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Model,
            model_id.to_text(),
            format!("事件类型名不可用：{}", error.message),
        )
    })?;
    let event_id = envelope.event_id();
    let text = serde_json::to_string(&envelope)
        .map_err(|error| RepositoryError::serialization(format!("事件信封序列化失败：{error}")))?;
    conn.execute(
        "INSERT INTO outbox(event_id, event_type, model_id, revision_id, payload, created_at, \
            delivered_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)",
        params![
            event_id.to_text(),
            event_type,
            model_id.to_text(),
            revision_id.to_text(),
            text,
            stamp(&occurred_at)
        ],
    )
    .map_err(map_sql)?;
    Ok(event_id)
}

/// 修订行 → 历史投影（列表页不读内容对象）。
fn revision_meta(row: &RevisionRow) -> RepositoryResult<RevisionMeta> {
    Ok(RevisionMeta {
        revision_id: read_revision_id("model_revisions.revision_id", &row.revision_id)?,
        model_id: read_model_id("model_revisions.model_id", &row.model_id)?,
        revision_number: row.revision_number as u64,
        base_revision: row
            .base_revision
            .as_deref()
            .map(|text| read_revision_id("model_revisions.base_revision", text))
            .transpose()?,
        content_digest: row.content_digest.clone(),
        // 真正的状态在调用处按 `write_state` 覆写：此处只是占位初值。
        state: RevisionState::Prepared,
        change_summary: row.change_summary.clone(),
        created: (
            read_timestamp(
                AssetKind::Revision,
                "model_revisions.created_at",
                &row.created_at,
            )?,
            parse_actor(
                AssetKind::Revision,
                "model_revisions.created_by",
                &row.created_by,
            )?,
        ),
    })
}

/// 取某修订被提交时写出的事件身份（幂等续提交复用，不重复造事件）。
fn committed_event_id(
    conn: &Connection,
    revision_id: RevisionId,
) -> RepositoryResult<Option<EventId>> {
    conn.query_row(
        "SELECT event_id FROM outbox WHERE revision_id = ?1 AND event_type = ?2 \
             ORDER BY created_at ASC, event_id ASC LIMIT 1",
        params![revision_id.to_text(), SqliteStore::EVENT_REVISION_COMMITTED],
        |row| row.get::<_, String>(0),
    )
    .optional()
    .map_err(map_sql)?
    .as_deref()
    .map(read_event_id)
    .transpose()
}

impl SqliteStore {
    /// 模型创建事件的稳定类型名。
    pub const EVENT_MODEL_CREATED: &'static str = "model.created";
    /// 修订提交完成事件的稳定类型名。
    pub const EVENT_REVISION_COMMITTED: &'static str = "model.revision.committed";

    /// 修订行 → 领域 `ModelRevision`（含内容读回与摘要复检）。
    ///
    /// 不取 `&Connection`：重建只读内容对象与行内列值，不再需要进库。把连接从
    /// 签名里去掉可消除「以为在事务里、其实没用」的误读。
    pub(crate) fn rebuild_revision(&self, row: &RevisionRow) -> RepositoryResult<ModelRevision> {
        let revision_id = read_revision_id("model_revisions.revision_id", &row.revision_id)?;
        let model_id = read_model_id("model_revisions.model_id", &row.model_id)?;
        let digest = parse_digest(AssetKind::Revision, &row.revision_id, &row.content_digest)?;
        let bytes = self
            .content_dir()
            .get(&digest)?
            .ok_or_else(|| self.content_missing(revision_id, model_id, &digest))?;
        // 落盘字节必须重新算出同一摘要：内容被外部改写时在此暴露，而不是带着坏内容继续。
        if ContentDigest::of_bytes(&bytes) != digest {
            return Err(RepositoryError::integrity(
                AssetKind::Revision,
                row.revision_id.clone(),
                "内容字节与登记摘要不符（内容对象已损坏）",
            ));
        }
        let text = String::from_utf8(bytes).map_err(|error| {
            RepositoryError::integrity(
                AssetKind::Revision,
                row.revision_id.clone(),
                format!("内容对象非 UTF-8：{error}"),
            )
        })?;
        // 落盘文本是 canonical 形态（ADR-017），键名与 serde 线格式不同，
        // 因此必须经 `from_value` 还原，不能用 `from_str::<ModelContent>`。
        let value: serde_json::Value = serde_json::from_str(&text).map_err(|error| {
            RepositoryError::serialization(format!("修订内容非合法 JSON：{error}"))
        })?;
        let content = ModelContent::from_value(&value).map_err(|error| {
            RepositoryError::serialization(format!("修订内容反序列化失败：{error}"))
        })?;
        // 反范式列必须与 payload 里的 Schema 引用一致：两列是为了可查询而冗余的，
        // 一旦漂移，读回的修订声称的约束依据就与内容里的不一致（§9.2 不自洽资产）。
        let reference = content.schema_reference();
        if reference.schema_id().to_text() != row.schema_id
            || reference.version().as_str() != row.schema_version
        {
            return Err(RepositoryError::integrity(
                AssetKind::Revision,
                row.revision_id.clone(),
                format!(
                    "列内 Schema 引用 {}/{} 与内容声明的 {}/{} 不符",
                    row.schema_id,
                    row.schema_version,
                    reference.schema_id().to_text(),
                    reference.version().as_str()
                ),
            ));
        }
        let number = RevisionNumber::new(row.revision_number as u64).map_err(|error| {
            RepositoryError::integrity(
                AssetKind::Revision,
                row.revision_id.clone(),
                format!("序号列不可接受：{}", error.message),
            )
        })?;
        let base = row
            .base_revision
            .as_deref()
            .map(|text| read_revision_id("model_revisions.base_revision", text))
            .transpose()?;
        ModelRevision::restore(RevisionRestore {
            revision_id,
            model_id,
            revision_number: number,
            base_revision: base,
            content,
            content_digest: digest,
            change_summary: row.change_summary.clone(),
            created: AuditStamp::new(
                parse_actor(
                    AssetKind::Revision,
                    "model_revisions.created_by",
                    &row.created_by,
                )?,
                read_timestamp(
                    AssetKind::Revision,
                    "model_revisions.created_at",
                    &row.created_at,
                )?,
            ),
        })
        .map_err(|error| {
            RepositoryError::integrity(
                AssetKind::Revision,
                row.revision_id.clone(),
                format!("修订不变量复检失败：{}", error.message),
            )
        })
    }

    fn content_missing(
        &self,
        revision_id: RevisionId,
        model_id: ModelId,
        digest: &ContentDigest,
    ) -> RepositoryError {
        RepositoryError::integrity(
            AssetKind::Revision,
            revision_id.to_text(),
            format!(
                "模型 {} 的修订内容对象缺失（键 {}），需恢复检查",
                model_id.to_text(),
                digest.to_hex()
            ),
        )
    }

    /// 内容落地（ADR-004 §3 第 2 步）：canonical 文本 → 内容寻址对象。
    pub(crate) fn put_content(&self, revision: &ModelRevision) -> RepositoryResult<()> {
        let text = canonical_content_text(revision.content())?;
        self.content_dir()
            .put(&revision.content_digest(), text.as_bytes())
    }

    /// 提交一条已 PREPARED 的修订：`commit` 与 `recover` 的幂等续提交分支共用同一段代码。
    ///
    /// CAS 失败时在**同一连接**上把修订置 FAILED（绝不调用会取锁的端口方法）。
    fn commit_prepared(
        &self,
        conn: &mut Connection,
        pending: &PendingRevision,
        row: &RevisionRow,
    ) -> RepositoryResult<CommitReceipt> {
        let digest = parse_digest(AssetKind::Revision, &row.revision_id, &row.content_digest)?;
        // 内容必须先于指针：否则提交成功而对象缺失，读路径立刻失败（§9.2）。
        if !self.content_dir().exists(&digest) {
            return Err(RepositoryError::integrity(
                AssetKind::Revision,
                row.revision_id.clone(),
                "内容对象尚未落地，指针不得推进（先执行 write_content）",
            ));
        }
        let tx = conn.transaction().map_err(map_sql)?;
        // `expected` 优先取调用方声明的 CAS 凭据；缺省回落到修订自身的基线（领域事实）。
        let expected: Option<String> = pending
            .expected_current
            .or(row.base_revision.as_deref().map(|_| None).unwrap_or(None))
            .map(|id| id.to_text())
            .or_else(|| row.base_revision.clone());
        let updated = tx
            .execute(
                "UPDATE models SET current_revision_id = ?1, row_version = row_version + 1, \
                    updated_at = ?2, updated_by = ?3 \
                 WHERE model_id = ?4 AND current_revision_id IS ?5",
                params![
                    row.revision_id,
                    row.created_at,
                    row.created_by,
                    row.model_id,
                    expected
                ],
            )
            .map_err(map_sql)?;
        if updated != 1 {
            drop(tx);
            // 难逆语义：回滚后**立即**判失败，且 FAILED 不再被 recover 复活。
            conn.execute(
                "UPDATE model_revisions SET write_state = 'FAILED' \
                 WHERE revision_id = ?1 AND write_state = 'PREPARED'",
                params![row.revision_id],
            )
            .map_err(map_sql)?;
            let actual = current_revision_of(conn, pending.revision.model_id())?;
            return Err(RepositoryError::conflict(
                pending.revision.model_id(),
                pending.expected_current,
                actual,
                ConflictKind::RevisionPointer,
            ));
        }
        tx.execute(
            "UPDATE model_revisions SET write_state = 'COMMITTED' WHERE revision_id = ?1",
            params![row.revision_id],
        )
        .map_err(map_sql)?;
        let model_id = read_model_id("model_revisions.model_id", &row.model_id)?;
        let revision_id = read_revision_id("model_revisions.revision_id", &row.revision_id)?;
        let committed_at = read_timestamp(
            AssetKind::Revision,
            "model_revisions.created_at",
            &row.created_at,
        )?;
        let payload = serde_json::json!({
            "modelId": model_id.to_text(),
            "revisionId": revision_id.to_text(),
            "revisionNumber": row.revision_number,
            "contentDigest": digest.to_hex(),
        });
        let event_id = insert_outbox(
            &tx,
            Self::EVENT_REVISION_COMMITTED,
            model_id,
            revision_id,
            committed_at,
            payload,
        )?;
        tx.commit().map_err(map_sql)?;
        Ok(CommitReceipt {
            revision_id,
            model_id,
            current_revision: revision_id,
            event_id,
            committed_at,
        })
    }

    /// 列值 → 领域 `Model`（一律经 `Model::assemble` 复检不变量，IMPL-04 §13.2）。
    #[allow(clippy::too_many_arguments)]
    fn rebuild_model(
        &self,
        conn: &Connection,
        model_id: ModelId,
        name: &str,
        slug: &str,
        description: Option<&str>,
        model_type: &str,
        status: &str,
        current: Option<RevisionId>,
        created_at: &str,
        created_by: &str,
        updated_at: &str,
        updated_by: &str,
        associations: &str,
    ) -> RepositoryResult<Model> {
        let content = match current {
            Some(revision_id) => {
                let row = fetch_revision_row(conn, revision_id)?.ok_or_else(|| {
                    RepositoryError::integrity(
                        AssetKind::Model,
                        model_id.to_text(),
                        format!("当前指针 {} 指向不存在的修订", revision_id.to_text()),
                    )
                })?;
                self.rebuild_revision(&row)?.content().clone()
            }
            None => {
                // 有模型行而无当前指针：内容未知，构造不出可信聚合。
                return Err(RepositoryError::integrity(
                    AssetKind::Model,
                    model_id.to_text(),
                    "模型没有当前修订，无法重建内容段（不得用空内容占位）",
                ));
            }
        };
        let identity = ModelIdentity::from_model_id(model_id);
        let metadata = ModelMetadata::builder(
            model_id,
            ModelName::new(name).map_err(domain_to_integrity)?,
            ModelTypeKey::new(model_type).map_err(domain_to_integrity)?,
            content.schema_reference().schema_id(),
        )
        .slug(Slug::new(slug).map_err(domain_to_integrity)?)
        .description(description)
        .status(ModelStatus::parse(status).ok_or_else(|| {
            RepositoryError::integrity(
                AssetKind::Model,
                model_id.to_text(),
                format!("status 列值 \"{status}\" 不在生命周期六态之内"),
            )
        })?)
        .created(AuditStamp::new(
            parse_actor(AssetKind::Model, "models.created_by", created_by)?,
            read_timestamp(AssetKind::Model, "models.created_at", created_at)?,
        ))
        .updated(AuditStamp::new(
            parse_actor(AssetKind::Model, "models.updated_by", updated_by)?,
            read_timestamp(AssetKind::Model, "models.updated_at", updated_at)?,
        ))
        .build()
        .map_err(domain_to_integrity)?;
        let parsed: ModelAssociations = serde_json::from_str(associations).map_err(|error| {
            RepositoryError::serialization(format!("关联段反序列化失败：{error}"))
        })?;
        Model::assemble(identity, metadata, content, parsed).map_err(|error| {
            RepositoryError::integrity(
                AssetKind::Model,
                model_id.to_text(),
                format!("模型不变量复检失败：{}", error.message),
            )
        })
    }
}

impl ModelRepository for SqliteStore {
    fn insert(&self, model: &Model, first: &ModelRevision) -> RepositoryResult<ModelRecord> {
        // §9.2「不留下半完成资产」的前置：入参自相矛盾时根本不进数据库。
        if first.model_id() != model.model_id() {
            return Err(RepositoryError::integrity(
                AssetKind::Revision,
                first.revision_id().to_text(),
                format!(
                    "修订归属模型 {} 与被创建模型 {} 不符",
                    first.model_id().to_text(),
                    model.model_id().to_text()
                ),
            ));
        }
        if !first.revision_number().is_initial() {
            return Err(RepositoryError::integrity(
                AssetKind::Revision,
                first.revision_id().to_text(),
                format!(
                    "模型首条修订序号必须是 1，实际 {}",
                    first.revision_number().get()
                ),
            ));
        }
        if first.base_revision().is_some() {
            return Err(RepositoryError::integrity(
                AssetKind::Revision,
                first.revision_id().to_text(),
                "首条修订不得声明基线",
            ));
        }
        if first.content() != model.content() {
            return Err(RepositoryError::integrity(
                AssetKind::Revision,
                first.revision_id().to_text(),
                "首条修订的内容与模型内容不一致（会出现「模型说 A、历史说 B」）",
            ));
        }
        // 第 2 步先于事务：内容对象不可变，失败时不会污染指针。
        self.put_content(first)?;
        let mut guard = self.conn()?;
        let tx = guard.transaction().map_err(map_sql)?;
        let metadata = model.metadata();
        let associations = serde_json::to_string(model.associations()).map_err(|error| {
            RepositoryError::serialization(format!("关联段序列化失败：{error}"))
        })?;
        tx.execute(
            "INSERT INTO models(model_id, name, slug, description, model_type, schema_id, status, \
                current_revision_id, row_version, created_at, created_by, updated_at, updated_by, \
                associations) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, 1, ?8, ?9, ?10, ?11, ?12)",
            params![
                model.model_id().to_text(),
                metadata.name().as_str(),
                metadata.slug().as_str(),
                metadata.description(),
                metadata.model_type().as_str(),
                metadata.schema_id().to_text(),
                metadata.status().as_str(),
                stamp(&metadata.created_at()),
                metadata.created_by().to_text(),
                stamp(&metadata.updated_at()),
                metadata.updated_by().to_text(),
                associations,
            ],
        )
        .map_err(|error| {
            if is_unique_violation(&error) {
                return RepositoryError::already_exists(
                    AssetKind::Model,
                    model.model_id().to_text(),
                    "模型身份已存在，创建不得覆盖既有资产",
                );
            }
            map_sql(error)
        })?;
        write_revision_row(&tx, first, RevisionState::Committed)?;
        tx.execute(
            "UPDATE models SET current_revision_id = ?1 WHERE model_id = ?2",
            params![first.revision_id().to_text(), model.model_id().to_text()],
        )
        .map_err(map_sql)?;
        let payload = serde_json::json!({
            "modelId": model.model_id().to_text(),
            "modelType": metadata.model_type().as_str(),
            "revisionId": first.revision_id().to_text(),
            "contentDigest": first.content_digest().to_hex(),
        });
        insert_outbox(
            &tx,
            Self::EVENT_MODEL_CREATED,
            model.model_id(),
            first.revision_id(),
            metadata.created_at(),
            payload.clone(),
        )?;
        insert_outbox(
            &tx,
            Self::EVENT_REVISION_COMMITTED,
            model.model_id(),
            first.revision_id(),
            metadata.created_at(),
            payload,
        )?;
        tx.commit().map_err(map_sql)?;
        Ok(ModelRecord {
            model: model.clone(),
            current_revision: Some(first.revision_id()),
            row_version: 1,
        })
    }

    fn get(&self, model_id: ModelId) -> RepositoryResult<Option<ModelRecord>> {
        let guard = self.conn()?;
        let found = guard
            .query_row(
                "SELECT name, slug, description, model_type, status, current_revision_id, \
                    row_version, created_at, created_by, updated_at, updated_by, associations \
                 FROM models WHERE model_id = ?1",
                params![model_id.to_text()],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, Option<String>>(5)?,
                        row.get::<_, i64>(6)?,
                        row.get::<_, String>(7)?,
                        row.get::<_, String>(8)?,
                        row.get::<_, String>(9)?,
                        row.get::<_, String>(10)?,
                        row.get::<_, String>(11)?,
                    ))
                },
            )
            .optional()
            .map_err(map_sql)?;
        let Some((
            name,
            slug,
            description,
            model_type,
            status,
            pointer,
            row_version,
            created_at,
            created_by,
            updated_at,
            updated_by,
            associations,
        )) = found
        else {
            return Ok(None);
        };
        let current = pointer
            .as_deref()
            .map(|text| read_revision_id("models.current_revision_id", text))
            .transpose()?;
        let model = self.rebuild_model(
            &guard,
            model_id,
            &name,
            &slug,
            description.as_deref(),
            &model_type,
            &status,
            current,
            &created_at,
            &created_by,
            &updated_at,
            &updated_by,
            &associations,
        )?;
        Ok(Some(ModelRecord {
            model,
            current_revision: current,
            row_version: row_version as u64,
        }))
    }

    fn find(
        &self,
        filter: &ModelFilter,
        sort: ModelSort,
        page: Page,
    ) -> RepositoryResult<PageOf<ModelSummary>> {
        let guard = self.conn()?;
        // 过滤条件是白名单字段的组合，值一律走绑定参数（§12「不得提供无限制动态 SQL」）。
        let mut clauses: Vec<String> = Vec::new();
        let mut args: Vec<Value> = Vec::new();
        let mut push = |column: &str, value: Option<String>| {
            if let Some(text) = value {
                args.push(Value::Text(text));
                clauses.push(format!("{column} = ?{}", args.len()));
            }
        };
        push("m.name", filter.name.clone());
        push("m.model_type", filter.model_type.clone());
        push(
            "m.status",
            filter.status.map(|status| status.as_str().to_string()),
        );
        push("m.schema_id", filter.schema_id.clone());
        if let Some(since) = filter.updated_since {
            args.push(Value::Text(stamp(&since)));
            clauses.push(format!("m.updated_at >= ?{}", args.len()));
        }
        let where_clause = if clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", clauses.join(" AND "))
        };
        // 总数与窗口共享同一组过滤绑定（在推入 LIMIT/OFFSET 之前数）：
        // 列表页的「共 N 条 / M 页」必须是数出来的，不能由 offset + len 推算。
        let filter_refs: Vec<&dyn rusqlite::ToSql> =
            args.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
        let total = count_rows(
            &guard,
            &format!("SELECT COUNT(*) FROM models m {where_clause}"),
            &filter_refs,
        )?;
        args.push(Value::Integer(i64::from(page.limit()) + 1));
        let limit_index = args.len();
        args.push(Value::Integer(
            i64::try_from(page.offset).unwrap_or(i64::MAX),
        ));
        let offset_index = args.len();
        let sql = format!(
            "SELECT m.model_id AS model_id, m.name AS name, m.model_type AS model_type, \
                m.status AS status, m.schema_id AS schema_id, m.current_revision_id AS current_revision_id, \
                m.created_at AS created_at, m.updated_at AS updated_at, \
                r.revision_number AS revision_number, \
                (SELECT COUNT(*) FROM model_revisions c WHERE c.model_id = m.model_id) AS revision_count \
             FROM models m LEFT JOIN model_revisions r ON r.revision_id = m.current_revision_id \
             {where_clause} ORDER BY {} LIMIT ?{limit_index} OFFSET ?{offset_index}",
            sort.order_clause()
        );
        let refs: Vec<&dyn rusqlite::ToSql> =
            args.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
        let mut statement = guard.prepare(&sql).map_err(map_sql)?;
        let rows = statement
            .query_map(refs.as_slice(), |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, i64>(9)?,
                ))
            })
            .map_err(map_sql)?;
        let mut items = Vec::new();
        for item in rows {
            let (id, name, model_type, status, schema_id, pointer, created_at, updated_at, count) =
                item.map_err(map_sql)?;
            items.push(ModelSummary {
                model_id: read_model_id("models.model_id", &id)?,
                name,
                model_type,
                status,
                schema_id,
                current_revision: pointer
                    .as_deref()
                    .map(|text| read_revision_id("models.current_revision_id", text))
                    .transpose()?,
                created_at: read_timestamp(AssetKind::Model, "models.created_at", &created_at)?,
                updated_at: read_timestamp(AssetKind::Model, "models.updated_at", &updated_at)?,
                revision_count: count as u64,
            });
        }
        Ok(PageOf::from_window(items, page).with_total(total))
    }

    fn update_metadata(&self, update: &ModelUpdate) -> RepositoryResult<ModelRecord> {
        if update.model.model_id() != update.model_id {
            return Err(RepositoryError::integrity(
                AssetKind::Model,
                update.model_id.to_text(),
                format!(
                    "更新目标的模型身份与被更新模型 {} 不符",
                    update.model.model_id().to_text()
                ),
            ));
        }
        let guard = self.conn()?;
        let current = current_revision_of(&guard, update.model_id)?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Model,
                update.model_id.to_text(),
                "模型尚无任何修订，元数据更新走 insert 之后的路径",
            )
        })?;
        let row = fetch_revision_row(&guard, current)?.ok_or_else(|| {
            RepositoryError::integrity(
                AssetKind::Model,
                update.model_id.to_text(),
                format!("当前修订 {} 不存在", current.to_text()),
            )
        })?;
        // 端口契约：本方法不改内容。内容与历史出现分叉时必须拦下。
        if row.content_digest
            != update
                .model
                .content()
                .digest()
                .ok()
                .map(|d| d.to_hex())
                .unwrap_or_default()
        {
            return Err(RepositoryError::integrity(
                AssetKind::Model,
                update.model_id.to_text(),
                "update_metadata 不得改变内容：内容演进只能经修订路径（否则历史没有对应修订）",
            ));
        }
        let metadata = update.model.metadata();
        let associations = serde_json::to_string(update.model.associations()).map_err(|error| {
            RepositoryError::serialization(format!("关联段序列化失败：{error}"))
        })?;
        // row_version 为 None 时不做比较（仅内部装配使用），否则按乐观并发 CAS。
        let sql = if update.expected_row_version.is_some() {
            "UPDATE models SET name = ?1, slug = ?2, description = ?3, model_type = ?4, \
                schema_id = ?5, status = ?6, updated_at = ?7, updated_by = ?8, associations = ?9, \
                row_version = row_version + 1 \
             WHERE model_id = ?10 AND row_version = ?11"
        } else {
            "UPDATE models SET name = ?1, slug = ?2, description = ?3, model_type = ?4, \
                schema_id = ?5, status = ?6, updated_at = ?7, updated_by = ?8, associations = ?9, \
                row_version = row_version + 1 \
             WHERE model_id = ?10"
        };
        let expected = update
            .expected_row_version
            .map(i64::try_from)
            .transpose()
            .map_err(|error| {
                RepositoryError::integrity(
                    AssetKind::Model,
                    update.model_id.to_text(),
                    format!("row_version 超出可比较范围：{error}"),
                )
            })?;
        let mut args: Vec<Value> = vec![
            Value::Text(metadata.name().as_str().to_string()),
            Value::Text(metadata.slug().as_str().to_string()),
            metadata
                .description()
                .map(|text| Value::Text(text.to_string()))
                .unwrap_or(Value::Null),
            Value::Text(metadata.model_type().as_str().to_string()),
            Value::Text(metadata.schema_id().to_text()),
            Value::Text(metadata.status().as_str().to_string()),
            Value::Text(stamp(&metadata.updated_at())),
            Value::Text(metadata.updated_by().to_text()),
            Value::Text(associations),
            Value::Text(update.model_id.to_text()),
        ];
        if let Some(version) = expected {
            args.push(Value::Integer(version));
        }
        let refs: Vec<&dyn rusqlite::ToSql> =
            args.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
        let affected = guard.execute(sql, refs.as_slice()).map_err(map_sql)?;
        if affected != 1 {
            let exists: i64 = guard
                .query_row(
                    "SELECT COUNT(*) FROM models WHERE model_id = ?1",
                    params![update.model_id.to_text()],
                    |row| row.get(0),
                )
                .map_err(map_sql)?;
            if exists == 0 {
                return Err(RepositoryError::not_found(
                    AssetKind::Model,
                    update.model_id.to_text(),
                    "模型不存在",
                ));
            }
            return Err(RepositoryError::conflict(
                update.model_id,
                None,
                Some(current),
                ConflictKind::RowVersion,
            ));
        }
        drop(guard);
        self.get(update.model_id)?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Model,
                update.model_id.to_text(),
                "更新成功却读不回，状态不可判定",
            )
        })
    }

    fn prepare(&self, pending: &PendingRevision) -> RepositoryResult<RevisionState> {
        let guard = self.conn()?;
        let revision_id = pending.revision.revision_id();
        if let Some(existing) = fetch_revision_row(&guard, revision_id)? {
            // 同 revision_id 重复 prepare 必须幂等，不得产生第二行（§6）。
            return RevisionState::from_storage(&existing.write_state)
                .ok_or_else(|| unsupported_state(&existing.write_state, &existing.revision_id));
        }
        let current = current_revision_of(&guard, pending.revision.model_id())?;
        if current.is_none()
            && pending.expected_current.is_none()
            && !model_exists(&guard, pending.revision.model_id())?
        {
            return Err(RepositoryError::not_found(
                AssetKind::Model,
                pending.revision.model_id().to_text(),
                "prepare 只能为既有模型追加修订；新建模型走 insert",
            ));
        }
        // 两个 CAS 凭据互相矛盾时立刻判定冲突，避免把矛盾状态写进库（§10）。
        if current != pending.expected_current {
            return Err(RepositoryError::conflict(
                pending.revision.model_id(),
                pending.expected_current,
                current,
                ConflictKind::RevisionPointer,
            ));
        }
        if pending.revision.base_revision() != pending.expected_current {
            return Err(RepositoryError::conflict(
                pending.revision.model_id(),
                pending.expected_current,
                Some(pending.revision.revision_id()),
                ConflictKind::RevisionNumber,
            ));
        }
        write_revision_row(&guard, &pending.revision, RevisionState::Prepared)?;
        Ok(RevisionState::Prepared)
    }

    fn write_content(&self, pending: &PendingRevision) -> RepositoryResult<()> {
        let row = {
            let guard = self.conn()?;
            fetch_revision_row(&guard, pending.revision.revision_id())?.ok_or_else(|| {
                RepositoryError::not_found(
                    AssetKind::Revision,
                    pending.revision.revision_id().to_text(),
                    "write_content 之前必须先 prepare（协议顺序不可颠倒）",
                )
            })
        }?;
        let state = RevisionState::from_storage(&row.write_state)
            .ok_or_else(|| unsupported_state(&row.write_state, &row.revision_id))?;
        if state.is_terminal() {
            return Err(RepositoryError::conflict(
                pending.revision.model_id(),
                pending.expected_current,
                Some(pending.revision.revision_id()),
                ConflictKind::RevisionPointer,
            ));
        }
        self.put_content(&pending.revision)
    }

    fn commit(&self, pending: &PendingRevision) -> RepositoryResult<CommitReceipt> {
        let mut guard = self.conn()?;
        let row = fetch_revision_row(&guard, pending.revision.revision_id())?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Revision,
                pending.revision.revision_id().to_text(),
                "待提交的修订不存在，协议第 1 步未完成",
            )
        })?;
        let state = RevisionState::from_storage(&row.write_state)
            .ok_or_else(|| unsupported_state(&row.write_state, &row.revision_id))?;
        match state {
            RevisionState::Prepared => self.commit_prepared(&mut guard, pending, &row),
            RevisionState::Committed => {
                let current = current_revision_of(&guard, pending.revision.model_id())?;
                if current == Some(pending.revision.revision_id()) {
                    // 已提交且正是当前指针：幂等返回既有事实，不重复产生事件。
                    let event_id = committed_event_id(&guard, pending.revision.revision_id())?
                        .unwrap_or_else(EventId::generate);
                    return Ok(CommitReceipt {
                        revision_id: pending.revision.revision_id(),
                        model_id: pending.revision.model_id(),
                        current_revision: pending.revision.revision_id(),
                        event_id,
                        committed_at: read_timestamp(
                            AssetKind::Revision,
                            "model_revisions.created_at",
                            &row.created_at,
                        )?,
                    });
                }
                Err(RepositoryError::conflict(
                    pending.revision.model_id(),
                    pending.expected_current,
                    current,
                    ConflictKind::RevisionPointer,
                ))
            }
            // 被拒修订不得被复活（ADR-004 §3 末段）。
            RevisionState::Failed => Err(RepositoryError::conflict(
                pending.revision.model_id(),
                pending.expected_current,
                current_revision_of(&guard, pending.revision.model_id())?,
                ConflictKind::RevisionPointer,
            )),
        }
    }

    fn current_revision(&self, model_id: ModelId) -> RepositoryResult<Option<RevisionId>> {
        let guard = self.conn()?;
        current_revision_of(&guard, model_id)
    }

    fn revision_state(&self, revision_id: RevisionId) -> RepositoryResult<Option<RevisionState>> {
        let guard = self.conn()?;
        fetch_revision_row(&guard, revision_id)?
            .map(|row| {
                RevisionState::from_storage(&row.write_state)
                    .ok_or_else(|| unsupported_state(&row.write_state, &row.revision_id))
            })
            .transpose()
    }

    fn load_revision(&self, revision_id: RevisionId) -> RepositoryResult<Option<ModelRevision>> {
        let guard = self.conn()?;
        match fetch_revision_row(&guard, revision_id)? {
            Some(row) => self.rebuild_revision(&row).map(Some),
            None => Ok(None),
        }
    }

    fn load_committed(&self, model_id: ModelId) -> RepositoryResult<Option<ModelRevision>> {
        let guard = self.conn()?;
        let Some(pointer) = current_revision_of(&guard, model_id)? else {
            return Ok(None);
        };
        let row = fetch_revision_row(&guard, pointer)?.ok_or_else(|| {
            RepositoryError::integrity(
                AssetKind::Model,
                model_id.to_text(),
                format!("当前指针 {} 指向不存在的修订", pointer.to_text()),
            )
        })?;
        let state = RevisionState::from_storage(&row.write_state)
            .ok_or_else(|| unsupported_state(&row.write_state, &row.revision_id))?;
        if state != RevisionState::Committed {
            // 「元数据说已提交、修订说没有」必须是错误，而不是静默跳过（端口契约）。
            return Err(RepositoryError::integrity(
                AssetKind::Model,
                model_id.to_text(),
                format!(
                    "当前修订 {} 处于 {} 而非 COMMITTED",
                    pointer.to_text(),
                    row.write_state
                ),
            ));
        }
        self.rebuild_revision(&row).map(Some)
    }

    fn history(
        &self,
        model_id: ModelId,
        sort: HistorySort,
        page: Page,
    ) -> RepositoryResult<PageOf<RevisionMeta>> {
        let guard = self.conn()?;
        // 修订总数与窗口同条件计数：详情页要显示真实修订数，不拿本页行数冒充。
        let total = count_rows(
            &guard,
            "SELECT COUNT(*) FROM model_revisions WHERE model_id = ?1",
            &[&model_id.to_text() as &dyn rusqlite::ToSql],
        )?;
        let sql = format!(
            "SELECT {REVISION_COLUMNS} FROM model_revisions WHERE model_id = ?1 \
             ORDER BY {} LIMIT ?2 OFFSET ?3",
            sort.order_clause()
        );
        let mut rows: Vec<RevisionRow> = Vec::new();
        {
            let mut statement = guard.prepare(&sql).map_err(map_sql)?;
            let mapped = statement
                .query_map(
                    params![
                        model_id.to_text(),
                        i64::from(page.limit()) + 1,
                        i64::try_from(page.offset).unwrap_or(i64::MAX)
                    ],
                    map_revision_row,
                )
                .map_err(map_sql)?;
            for item in mapped {
                rows.push(item.map_err(map_sql)?);
            }
        }
        let items = rows
            .iter()
            .map(|row| {
                let mut meta = revision_meta(row)?;
                meta.state = RevisionState::from_storage(&row.write_state)
                    .ok_or_else(|| unsupported_state(&row.write_state, &row.revision_id))?;
                Ok(meta)
            })
            .collect::<RepositoryResult<Vec<RevisionMeta>>>()?;
        Ok(PageOf::from_window(items, page).with_total(total))
    }

    fn detect_inconsistency(&self) -> RepositoryResult<Vec<Inconsistency>> {
        let guard = self.conn()?;
        scan_inconsistencies(&guard, self.content_dir())
    }

    fn recover(&self) -> RepositoryResult<RecoveryReport> {
        let mut guard = self.conn()?;
        let mut prepared: Vec<RevisionRow> = Vec::new();
        {
            let mut statement = guard
                .prepare(&format!(
                    "SELECT {REVISION_COLUMNS} FROM model_revisions WHERE write_state = 'PREPARED' \
                     ORDER BY revision_id ASC"
                ))
                .map_err(map_sql)?;
            let mapped = statement.query_map([], map_revision_row).map_err(map_sql)?;
            for item in mapped {
                prepared.push(item.map_err(map_sql)?);
            }
        }
        let mut report = RecoveryReport::default();
        for row in &prepared {
            let revision_id = read_revision_id("model_revisions.revision_id", &row.revision_id)?;
            let model_id = read_model_id("model_revisions.model_id", &row.model_id)?;
            let digest = parse_digest(AssetKind::Revision, &row.revision_id, &row.content_digest)?;
            // 分支一：内容缺失或坏字节 → 保持 PREPARED 并上报待恢复（不得猜成败）。
            match self.content_dir().get(&digest)? {
                None => {
                    report.record(RecoveryEntry {
                        revision_id,
                        model_id,
                        outcome: RecoveryOutcome::ContentMissing,
                    });
                    continue;
                }
                Some(bytes) if ContentDigest::of_bytes(&bytes) != digest => {
                    report.record(RecoveryEntry {
                        revision_id,
                        model_id,
                        outcome: RecoveryOutcome::ContentMissing,
                    });
                    continue;
                }
                Some(_) => {}
            }
            let current = current_revision_of(&guard, model_id)?;
            // 分支二：base != current → 判 FAILED（不得复活）。
            // 两侧均先归一为 `RevisionId` 再比：拿文本列与领域身份直接比会因大小写
            // / 连字符差异产生假阴性，那会把「可幂等续提交」误判成冲突。
            let base = row
                .base_revision
                .as_deref()
                .map(|text| read_revision_id("model_revisions.base_revision", text))
                .transpose()?;
            if current != base {
                guard
                    .execute(
                        "UPDATE model_revisions SET write_state = 'FAILED' \
                         WHERE revision_id = ?1 AND write_state = 'PREPARED'",
                        params![row.revision_id],
                    )
                    .map_err(map_sql)?;
                report.record(RecoveryEntry {
                    revision_id,
                    model_id,
                    outcome: RecoveryOutcome::BaseMismatch,
                });
                continue;
            }
            // 分支三：一致 → 按 (revision_id, content_digest) 幂等续提交。
            let pending = PendingRevision {
                revision: self.rebuild_revision(row)?,
                expected_current: current,
            };
            self.commit_prepared(&mut guard, &pending, row)?;
            report.record(RecoveryEntry {
                revision_id,
                model_id,
                outcome: RecoveryOutcome::IdempotentCommit,
            });
        }
        Ok(report)
    }

    fn outbox(&self, only_pending: bool, page: Page) -> RepositoryResult<PageOf<OutboxEntry>> {
        let guard = self.conn()?;
        let where_clause = if only_pending {
            "WHERE delivered_at IS NULL"
        } else {
            ""
        };
        let sql = format!(
            "SELECT event_id, event_type, model_id, revision_id, payload, created_at, delivered_at \
             FROM outbox {where_clause} ORDER BY created_at ASC, event_id ASC LIMIT ?1 OFFSET ?2"
        );
        let (limit, offset) = window_bounds(page);
        let rows = window(&guard, &sql, &[&limit, &offset])?;
        // `window` 把 NULL 摊成空串，投递判定因此改为「有文本即已投递」——与列语义一致
        // （`delivered_at` 只写时间戳或留 NULL，不存在第三种取值）。
        let items = rows
            .iter()
            .map(|cells| {
                Ok(OutboxEntry {
                    event_id: read_event_id(&cells[0])?,
                    event_type: cells[1].clone(),
                    model_id: read_model_id("outbox.model_id", &cells[2])?,
                    revision_id: read_revision_id("outbox.revision_id", &cells[3])?,
                    payload: cells[4].clone(),
                    created_at: read_timestamp(AssetKind::Model, "outbox.created_at", &cells[5])?,
                    delivered: !cells[6].is_empty(),
                })
            })
            .collect::<RepositoryResult<Vec<OutboxEntry>>>()?;
        Ok(PageOf::from_window(items, page))
    }

    fn mark_delivered(&self, event_id: EventId) -> RepositoryResult<usize> {
        let guard = self.conn()?;
        guard
            .execute(
                "UPDATE outbox SET delivered_at = ?1 WHERE event_id = ?2 AND delivered_at IS NULL",
                params![stamp(&Timestamp::now_utc()), event_id.to_text()],
            )
            .map_err(map_sql)
    }
}

/// 模型行是否存在（`prepare` 用它区分「新模型」与「既有模型」）。
fn model_exists(conn: &Connection, model_id: ModelId) -> RepositoryResult<bool> {
    Ok(conn
        .query_row(
            "SELECT COUNT(*) FROM models WHERE model_id = ?1",
            params![model_id.to_text()],
            |row| row.get::<_, i64>(0),
        )
        .map_err(map_sql)?
        > 0)
}

/// §9.2 一致性扫描（自由函数，可在只读连接上复跑）。
///
/// 抽出来的理由不是复用便利：`BackupRepository::verify_backup` 必须在**只读连接**上
/// 跑同一套判定（不能因为校验就把快照迁移到新结构版本），而端口方法签名绑死了 `&self`。
/// 两侧共用本函数才能保证「主库说一致」与「快照说一致」是同一个结论。
pub(crate) fn scan_inconsistencies(
    guard: &Connection,
    content: &crate::content::ContentDir,
) -> RepositoryResult<Vec<Inconsistency>> {
    let mut revisions: Vec<RevisionRow> = Vec::new();
    {
        let mut statement = guard
            .prepare(&format!("SELECT {REVISION_COLUMNS} FROM model_revisions"))
            .map_err(map_sql)?;
        let mapped = statement.query_map([], map_revision_row).map_err(map_sql)?;
        for item in mapped {
            revisions.push(item.map_err(map_sql)?);
        }
    }
    let mut found: Vec<Inconsistency> = Vec::new();
    for row in &revisions {
        let revision_id = read_revision_id("model_revisions.revision_id", &row.revision_id)?;
        let model_id = read_model_id("model_revisions.model_id", &row.model_id)?;
        let state = RevisionState::from_storage(&row.write_state)
            .ok_or_else(|| unsupported_state(&row.write_state, &row.revision_id))?;
        let digest = parse_digest(AssetKind::Revision, &row.revision_id, &row.content_digest)?;
        if state == RevisionState::Committed {
            match content.get(&digest)? {
                None => found.push(Inconsistency {
                    revision_id,
                    model_id,
                    kind: InconsistencyKind::ContentMissing,
                    detail: "已提交修订的内容对象缺失".to_string(),
                }),
                Some(bytes) if ContentDigest::of_bytes(&bytes) != digest => {
                    found.push(Inconsistency {
                        revision_id,
                        model_id,
                        kind: InconsistencyKind::DigestMismatch,
                        detail: "内容字节与登记摘要不符".to_string(),
                    })
                }
                Some(_) => {}
            }
        }
        // 链侧：序号与基线必须互相印证（§5.1「Revision 必须关联有效 Model」）。
        let chain_broken = if row.revision_number <= 1 {
            row.base_revision.is_some()
        } else {
            match row.base_revision.as_deref() {
                    None => true,
                    Some(base) => guard
                        .query_row(
                            "SELECT COUNT(*) FROM model_revisions WHERE revision_id = ?1 AND model_id = ?2",
                            params![base, row.model_id],
                            |r| r.get::<_, i64>(0),
                        )
                        .unwrap_or(0)
                        == 0,
                }
        };
        if chain_broken && state != RevisionState::Failed {
            found.push(Inconsistency {
                revision_id,
                model_id,
                kind: InconsistencyKind::OrphanRevision,
                detail: format!(
                    "修订序号 {} 与基线声明不成立（write_state={}）",
                    row.revision_number, row.write_state
                ),
            });
        }
        if !model_exists(guard, model_id)? {
            found.push(Inconsistency {
                revision_id,
                model_id,
                kind: InconsistencyKind::OrphanRevision,
                detail: "修订所属模型不存在".to_string(),
            });
        }
    }
    // 指针侧：`models.current_revision_id` 必须指向存在且 COMMITTED 的修订。
    let mut pointers: Vec<(String, Option<String>)> = Vec::new();
    {
        let mut statement = guard
            .prepare("SELECT model_id, current_revision_id FROM models")
            .map_err(map_sql)?;
        let mapped = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
            })
            .map_err(map_sql)?;
        for item in mapped {
            pointers.push(item.map_err(map_sql)?);
        }
    }
    for (model, pointer) in pointers.into_iter().filter_map(|(m, p)| p.map(|p| (m, p))) {
        let model_id = read_model_id("models.model_id", &model)?;
        let revision_id = read_revision_id("models.current_revision_id", &pointer)?;
        let state = guard
            .query_row(
                "SELECT write_state FROM model_revisions WHERE revision_id = ?1 AND model_id = ?2",
                params![pointer, model],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(map_sql)?;
        match state.as_deref() {
            None => found.push(Inconsistency {
                revision_id,
                model_id,
                kind: InconsistencyKind::DanglingPointer,
                detail: "当前指针指向不存在的修订".to_string(),
            }),
            Some(text) if text != RevisionState::Committed.as_str() => found.push(Inconsistency {
                revision_id,
                model_id,
                kind: InconsistencyKind::DanglingPointer,
                detail: format!("当前指针指向 {text} 状态的修订"),
            }),
            Some(_) => {}
        }
    }
    // 可复现输出：身份升序 + 同类去重（同一修订同一缺陷只报一次）。
    found.sort_by(|a, b| {
        (
            a.model_id.to_text(),
            a.revision_id.to_text(),
            a.kind.as_str(),
        )
            .cmp(&(
                b.model_id.to_text(),
                b.revision_id.to_text(),
                b.kind.as_str(),
            ))
    });
    found.dedup_by(|a, b| {
        a.model_id == b.model_id && a.revision_id == b.revision_id && a.kind == b.kind
    });
    Ok(found)
}
