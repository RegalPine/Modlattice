//! POC-03 候选适配器 3：diesel（同步 SQLite，编译期查询校验取向）。
//!
//! 与 rusqlite / sqlx 实现**同一套端口契约**，供 `poc03-repo-testkit` 用相同 conformance 测试驱动。
//! 刻意使用 `table!` + 类型安全 DSL（而非字符串 SQL）表达两阶段写入与 CAS：
//! 既证明「端口不暴露 SQL/事务对象」前提下 ORM 也能对齐契约，也体现其字段/类型编译期校验能力。

// `#[derive(QueryableByName)]` 宏展开出的构造函数以本文件行号上报 `redundant_field_names`，
// 非本层源码可控，故在 crate 顶层统一放行。
#![allow(clippy::redundant_field_names)]

use crate::schema::{evidence, executions, models, outbox, revisions, traces};
use diesel::connection::SimpleConnection;
use diesel::prelude::{Connection, OptionalExtension, QueryableByName, RunQueryDsl};
use diesel::result::Error as DieselError;
use diesel::sql_types::Text;
use diesel::sqlite::SqliteConnection;
use diesel::{ExpressionMethods, QueryDsl, sql_query};
use poc01_domain_core::error::{DomainError, ErrorCategory};
use poc01_domain_core::identity::{AssetId, ModelId, RevisionId, SchemaId};
use poc03_repo_port::{
    BackupRepository, CommittedModel, ContentStore, EvidenceRecord, EvidenceRepository,
    ExecutionRecord, ExecutionRepository, ExecutionStatus, ModelRepository, NewModel, OutboxEntry,
    RecoveryReport, TraceChain, TraceEdge, TraceRepository, WriteState, sha256_hex,
};
use std::cell::RefCell;
use std::path::Path;
use uuid::Uuid;

pub mod schema;

const DDL: &str = r#"
CREATE TABLE IF NOT EXISTS models(model_id TEXT PRIMARY KEY, current_revision TEXT);
CREATE TABLE IF NOT EXISTS revisions(revision_id TEXT PRIMARY KEY, model_id TEXT NOT NULL, schema_id TEXT NOT NULL, schema_version INTEGER NOT NULL, content_hash TEXT NOT NULL, state TEXT NOT NULL, base_revision TEXT);
CREATE INDEX IF NOT EXISTS idx_rev_model ON revisions(model_id);
CREATE TABLE IF NOT EXISTS outbox(event_id TEXT PRIMARY KEY, revision_id TEXT NOT NULL, payload TEXT NOT NULL, delivered INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS traces(id INTEGER PRIMARY KEY AUTOINCREMENT, from_id TEXT NOT NULL, to_id TEXT NOT NULL, kind TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS executions(execution_id TEXT PRIMARY KEY, model_id TEXT NOT NULL, status TEXT NOT NULL, evidence TEXT);
CREATE TABLE IF NOT EXISTS evidence(evidence_id TEXT PRIMARY KEY, execution_id TEXT NOT NULL, content_hash TEXT NOT NULL, uri TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS idx_ev_exec ON evidence(execution_id);
"#;

pub struct DieselRepo<C: ContentStore> {
    conn: RefCell<SqliteConnection>,
    content: C,
}

#[derive(QueryableByName)]
struct PragmaRow {
    #[diesel(sql_type = Text)]
    journal_mode: String,
}

impl<C: ContentStore> DieselRepo<C> {
    /// PRAGMA 组合经 `batch_execute` 施加（diesel 2.x 未提供类型化 connect options，
    /// 这是相对 rusqlite `Connection::open` + `busy_timeout` 的 API 口径差异，记入选型矩阵）。
    pub fn open(
        path: impl AsRef<Path>,
        journal: &'static str,
        synchronous: &'static str,
        content: C,
    ) -> Result<Self, DomainError> {
        let path = path.as_ref();
        // diesel 的 establish 不保证创建文件库，先行空文件创建（幂等）。
        if !path.exists() {
            std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                // 仅在文件缺失时创建：显式 truncate(false) 声明不截断既有库。
                .truncate(false)
                .open(path)
                .map_err(|e| {
                    DomainError::new(ErrorCategory::Dependency, "BACKUP_IO_FAILED", e.to_string())
                })?;
        }
        let url = format!("sqlite://{}", path.display());
        let mut conn = SqliteConnection::establish(&url).map_err(connect_err)?;
        Self::apply_pragmas(&mut conn, journal, synchronous)?;
        Self::init(&mut conn)?;
        Ok(Self {
            conn: RefCell::new(conn),
            content,
        })
    }

    pub fn in_memory(content: C) -> Result<Self, DomainError> {
        let mut conn = SqliteConnection::establish(":memory:").map_err(connect_err)?;
        Self::init(&mut conn)?;
        Ok(Self {
            conn: RefCell::new(conn),
            content,
        })
    }

    /// busy_timeout 先于 journal_mode（与 rusqlite 适配器同一口径，避免 SQLITE_BUSY 不重试）。
    fn apply_pragmas(
        conn: &mut SqliteConnection,
        journal: &str,
        sync: &str,
    ) -> Result<(), DomainError> {
        conn.batch_execute(&format!(
            "PRAGMA busy_timeout=5000; PRAGMA journal_mode={journal}; PRAGMA synchronous={sync};"
        ))
        .map_err(db_err)
    }

    fn init(conn: &mut SqliteConnection) -> Result<(), DomainError> {
        conn.batch_execute(DDL).map_err(db_err)
    }

    /// 生效的 journal_mode（前置校验，避免「配了没生效」的伪证据）。
    pub fn journal_mode(&self) -> String {
        sql_query("PRAGMA journal_mode")
            .load::<PragmaRow>(&mut *self.conn.borrow_mut())
            .map(|r| {
                r.first()
                    .map(|x| x.journal_mode.clone())
                    .unwrap_or_default()
            })
            .unwrap_or_default()
    }

    /// 库完整性检查（备份/崩溃后的物理一致性证据）。
    pub fn integrity_check(&self) -> Result<String, DomainError> {
        #[derive(QueryableByName)]
        struct OkRow {
            #[diesel(sql_type = Text)]
            integrity_check: String,
        }
        sql_query("PRAGMA integrity_check")
            .load::<OkRow>(&mut *self.conn.borrow_mut())
            .map(|r| {
                r.first()
                    .map(|x| x.integrity_check.clone())
                    .unwrap_or_default()
            })
            .map_err(db_err)
    }

    pub fn write_model(
        &mut self,
        model: &NewModel,
        expected: Option<&RevisionId>,
    ) -> Result<RevisionId, DomainError> {
        let revision = self.prepare(model)?;
        self.write_content(model)?;
        self.commit(&revision, expected)?;
        Ok(revision)
    }
}

impl<C: ContentStore> ModelRepository for DieselRepo<C> {
    /// T1：写入 PREPARED 修订 + base_revision（准备时的当前指针）。
    fn prepare(&mut self, model: &NewModel) -> Result<RevisionId, DomainError> {
        let revision = RevisionId::new();
        let mid = model.model_id.to_string();
        let conn = &mut *self.conn.borrow_mut();
        let base: Option<String> = models::table
            .find(mid.clone())
            .select(models::current_revision)
            .get_result::<Option<String>>(conn)
            .optional()
            .map_err(db_err)?
            .flatten();

        diesel::insert_into(revisions::table)
            .values((
                revisions::revision_id.eq(revision.to_string()),
                revisions::model_id.eq(mid),
                revisions::schema_id.eq(model.schema_id.to_string()),
                revisions::schema_version.eq(model.schema_version as i64),
                revisions::content_hash.eq(model.content_hash.clone()),
                revisions::state.eq("PREPARED"),
                revisions::base_revision.eq(base),
            ))
            .execute(conn)
            .map_err(db_err)?;
        Ok(revision)
    }

    fn write_content(&mut self, model: &NewModel) -> Result<(), DomainError> {
        self.content.put(&model.content_hash, &model.content)
    }

    /// T2：同事务内「仅 PREPARED 可提交」+ 类型安全 CAS + Outbox。
    fn commit(
        &mut self,
        revision: &RevisionId,
        expected: Option<&RevisionId>,
    ) -> Result<(), DomainError> {
        let rid = revision.to_string();
        let expected_str = expected.map(|e| e.to_string());

        let outcome: Result<(), DieselError> = (*self.conn.borrow_mut()).transaction(|conn| {
            let model_id = revisions::table
                .find(rid.clone())
                .select(revisions::model_id)
                .get_result::<String>(conn)
                .map_err(|_| DieselError::NotFound)?;

            // 只有 PREPARED 才能提交（0 行 → 重复/非法提交）。
            let changed = diesel::update(revisions::table.find(rid.clone()))
                .filter(revisions::state.eq("PREPARED"))
                .set(revisions::state.eq("COMMITTED"))
                .execute(conn)?;
            if changed != 1 {
                return Err(DieselError::NotFound);
            }

            // 乐观并发 CAS：首次创建要求「指针行不存在」，追加要求 current == expected。
            let affected = match &expected_str {
                None => diesel::insert_into(models::table)
                    .values((
                        models::model_id.eq(model_id.clone()),
                        models::current_revision.eq(rid.clone()),
                    ))
                    .on_conflict_do_nothing()
                    .execute(conn)?,
                Some(e) => diesel::update(models::table.find(model_id.clone()))
                    .filter(models::current_revision.eq(e.clone()))
                    .set(models::current_revision.eq(rid.clone()))
                    .execute(conn)?,
            };
            if affected != 1 {
                // 以专用错误变体区分「冲突」，触发事务回滚。
                return Err(DieselError::RollbackTransaction);
            }

            diesel::insert_into(outbox::table)
                .values((
                    outbox::event_id.eq(format!("{rid}-committed")),
                    outbox::revision_id.eq(rid.clone()),
                    outbox::payload.eq(
                        serde_json::json!({"revision": rid.clone(), "model": model_id}).to_string(),
                    ),
                    outbox::delivered.eq(0i64),
                ))
                .execute(conn)?;
            Ok(())
        });

        if let Err(e) = outcome {
            if matches!(e, DieselError::RollbackTransaction) {
                // 冲突即作废：事务已回滚，此处标 FAILED，禁止被恢复流程复活。
                diesel::update(revisions::table.find(rid))
                    .filter(revisions::state.eq("PREPARED"))
                    .set(revisions::state.eq("FAILED"))
                    .execute(&mut *self.conn.borrow_mut())
                    .map_err(db_err)?;
                return Err(DomainError::new(
                    ErrorCategory::Conflict,
                    "REVISION_CONFLICT",
                    format!("当前修订与期望 {expected_str:?} 不符，拒绝覆盖（无丢失更新）"),
                ));
            }
            if matches!(e, DieselError::NotFound) {
                return Err(DomainError::new(
                    ErrorCategory::Conflict,
                    "REVISION_NOT_PREPARED",
                    "修订状态非 PREPARED，拒绝重复提交",
                ));
            }
            return Err(db_err(e));
        }
        Ok(())
    }

    fn current_revision(&self, model_id: &ModelId) -> Result<Option<RevisionId>, DomainError> {
        let s = models::table
            .find(model_id.to_string())
            .select(models::current_revision)
            .get_result::<Option<String>>(&mut *self.conn.borrow_mut())
            .optional()
            .map_err(db_err)?
            .flatten();
        Ok(s.map(|x| RevisionId::from_uuid(parse_uuid(&x))))
    }

    fn revision_state(&self, revision: &RevisionId) -> Result<Option<WriteState>, DomainError> {
        let s = revisions::table
            .find(revision.to_string())
            .select(revisions::state)
            .get_result::<String>(&mut *self.conn.borrow_mut())
            .optional()
            .map_err(db_err)?;
        Ok(s.and_then(|x| WriteState::from_storage(&x)))
    }

    fn load_committed(&self, model_id: &ModelId) -> Result<Option<CommittedModel>, DomainError> {
        let cur = match self.current_revision(model_id)? {
            Some(c) => c,
            None => return Ok(None),
        };
        let row = revisions::table
            .find(cur.to_string())
            .filter(revisions::state.eq("COMMITTED"))
            .select((
                revisions::revision_id,
                revisions::schema_id,
                revisions::schema_version,
                revisions::content_hash,
            ))
            .get_result::<(String, String, i64, String)>(&mut *self.conn.borrow_mut())
            .optional()
            .map_err(db_err)?;
        let Some((rev, sid, ver, ch)) = row else {
            return Ok(None);
        };
        let content = self.content.get(&ch)?.ok_or_else(|| {
            DomainError::new(
                ErrorCategory::Conflict,
                "STORAGE_INCONSISTENCY",
                format!("元数据 COMMITTED 但内容缺失: {ch}"),
            )
            .with_path(rev.clone())
        })?;
        Ok(Some(CommittedModel {
            model_id: model_id.clone(),
            revision_id: RevisionId::from_uuid(parse_uuid(&rev)),
            schema_id: SchemaId::from_uuid(parse_uuid(&sid)),
            schema_version: ver as u32,
            content_hash: ch,
            content,
        }))
    }

    fn detect_inconsistency(&self) -> Result<Vec<RevisionId>, DomainError> {
        let rows = revisions::table
            .filter(revisions::state.eq("COMMITTED"))
            .select((revisions::revision_id, revisions::content_hash))
            .load::<(String, String)>(&mut *self.conn.borrow_mut())
            .map_err(db_err)?;
        Ok(rows
            .into_iter()
            .filter(|(_, ch)| !self.content.exists(ch))
            .map(|(rev, _)| RevisionId::from_uuid(parse_uuid(&rev)))
            .collect())
    }

    fn recover(&mut self) -> Result<RecoveryReport, DomainError> {
        let mut report = RecoveryReport::default();
        let rows = sql_query(
            "SELECT r.revision_id AS revision_id, r.model_id AS model_id, r.content_hash AS content_hash, \
             r.base_revision AS base_revision, m.current_revision AS current_revision \
             FROM revisions r LEFT JOIN models m ON m.model_id=r.model_id WHERE r.state='PREPARED'",
        )
        .load::<Suspension>(&mut *self.conn.borrow_mut())
        .map_err(db_err)?;

        for s in rows {
            if !self.content.exists(&s.content_hash) {
                diesel::update(revisions::table.find(s.revision_id))
                    .set(revisions::state.eq("RECOVERY_REQUIRED"))
                    .execute(&mut *self.conn.borrow_mut())
                    .map_err(db_err)?;
                report.pending_recovery += 1;
                continue;
            }
            // 悬挂修订必须仍基于当前头才能续提交，否则作废（防止恢复流程造成丢失更新）。
            if s.base_revision != s.current_revision {
                diesel::update(revisions::table.find(s.revision_id))
                    .set(revisions::state.eq("FAILED"))
                    .execute(&mut *self.conn.borrow_mut())
                    .map_err(db_err)?;
                report.marked_failed += 1;
                continue;
            }
            let rev = s.revision_id.clone();
            let model_id = s.model_id.clone();
            (*self.conn.borrow_mut())
                .transaction(|conn| {
                    diesel::update(revisions::table.find(rev.as_str()))
                        .set(revisions::state.eq("COMMITTED"))
                        .execute(conn)?;
                    diesel::insert_into(models::table)
                        .values((
                            models::model_id.eq(model_id.as_str()),
                            models::current_revision.eq(rev.as_str()),
                        ))
                        .on_conflict(models::model_id)
                        .do_update()
                        .set(models::current_revision.eq(rev.as_str()))
                        .execute(conn)?;
                    diesel::insert_into(outbox::table)
                        .values((
                            outbox::event_id.eq(format!("{rev}-committed")),
                            outbox::revision_id.eq(rev.as_str()),
                            outbox::payload.eq(serde_json::json!({"recovered": rev}).to_string()),
                            outbox::delivered.eq(0i64),
                        ))
                        .on_conflict_do_nothing()
                        .execute(conn)?;
                    Ok(())
                })
                .map_err(db_err)?;
            report.committed += 1;
        }
        Ok(report)
    }

    fn outbox(&self) -> Result<Vec<OutboxEntry>, DomainError> {
        let rows = outbox::table
            .select((
                outbox::event_id,
                outbox::revision_id,
                outbox::payload,
                outbox::delivered,
            ))
            .load::<(String, String, String, i64)>(&mut *self.conn.borrow_mut())
            .map_err(db_err)?;
        Ok(rows
            .into_iter()
            .map(|(e, r, p, d)| OutboxEntry {
                event_id: e,
                revision_id: RevisionId::from_uuid(parse_uuid(&r)),
                payload: p,
                delivered: d != 0,
            })
            .collect())
    }

    fn mark_delivered(&mut self, event_id: &str) -> Result<(), DomainError> {
        diesel::update(outbox::table.find(event_id.to_string()))
            .set(outbox::delivered.eq(1i64))
            .execute(&mut *self.conn.borrow_mut())
            .map_err(db_err)?;
        Ok(())
    }
}

#[derive(QueryableByName)]
struct Suspension {
    #[diesel(sql_type = Text)]
    revision_id: String,
    #[diesel(sql_type = Text)]
    model_id: String,
    #[diesel(sql_type = Text)]
    content_hash: String,
    #[diesel(sql_type = diesel::sql_types::Nullable<Text>)]
    base_revision: Option<String>,
    #[diesel(sql_type = diesel::sql_types::Nullable<Text>)]
    current_revision: Option<String>,
}

impl<C: ContentStore> TraceRepository for DieselRepo<C> {
    fn link(&mut self, edge: &TraceEdge) -> Result<(), DomainError> {
        diesel::insert_into(traces::table)
            .values((
                traces::from_id.eq(edge.from.to_string()),
                traces::to_id.eq(edge.to.to_string()),
                traces::kind.eq(edge.kind.as_str()),
            ))
            .execute(&mut *self.conn.borrow_mut())
            .map_err(db_err)?;
        Ok(())
    }

    fn trace_from_requirement(&self, requirement: &AssetId) -> Result<TraceChain, DomainError> {
        let mut chain = TraceChain::default();
        let conn = &mut *self.conn.borrow_mut();
        let models = traces::table
            .filter(traces::from_id.eq(requirement.to_string()))
            .filter(traces::kind.eq("REQ_MODEL"))
            .select(traces::to_id)
            .load::<String>(conn)
            .map_err(db_err)?;
        for m in models {
            chain.models.push(AssetId::from_uuid(parse_uuid(&m)));
            let arts = traces::table
                .filter(traces::from_id.eq(m))
                .filter(traces::kind.eq("MODEL_ARTIFACT"))
                .select(traces::to_id)
                .load::<String>(conn)
                .map_err(db_err)?;
            for a in arts {
                chain.artifacts.push(AssetId::from_uuid(parse_uuid(&a)));
            }
        }
        Ok(chain)
    }
}

impl<C: ContentStore> ExecutionRepository for DieselRepo<C> {
    fn insert(&mut self, record: &ExecutionRecord) -> Result<(), DomainError> {
        diesel::insert_into(executions::table)
            .values((
                executions::execution_id.eq(record.execution_id.clone()),
                executions::model_id.eq(record.model_id.to_string()),
                executions::status.eq(record.status.as_str()),
                executions::evidence.eq(record.evidence.clone()),
            ))
            .execute(&mut *self.conn.borrow_mut())
            .map_err(db_err)?;
        Ok(())
    }

    fn update_status(
        &mut self,
        execution_id: &str,
        status: ExecutionStatus,
        evidence: Option<&str>,
    ) -> Result<(), DomainError> {
        let cur = executions::table
            .find(execution_id.to_string())
            .select(executions::status)
            .get_result::<String>(&mut *self.conn.borrow_mut())
            .optional()
            .map_err(db_err)?;
        if let Some(cs) = cur.and_then(|s| ExecutionStatus::from_storage(&s)) {
            if cs.is_terminal() {
                return Err(DomainError::new(
                    ErrorCategory::Conflict,
                    "EXECUTION_TERMINAL_LOCKED",
                    format!("执行 {execution_id} 已处终态 {}", cs.as_str()),
                ));
            }
        }
        // 分支而非 boxed：diesel 的 UpdateStatement 不支持 boxed 后再 .set()（API 约束，记入矩阵）。
        let n = match evidence {
            Some(ev) => diesel::update(executions::table.find(execution_id.to_string()))
                .set((
                    executions::status.eq(status.as_str()),
                    executions::evidence.eq(ev.to_string()),
                ))
                .execute(&mut *self.conn.borrow_mut())
                .map_err(db_err)?,
            None => diesel::update(executions::table.find(execution_id.to_string()))
                .set(executions::status.eq(status.as_str()))
                .execute(&mut *self.conn.borrow_mut())
                .map_err(db_err)?,
        };
        if n == 0 {
            return Err(not_found("EXECUTION_NOT_FOUND", "执行记录不存在"));
        }
        Ok(())
    }

    fn get(&self, execution_id: &str) -> Result<Option<ExecutionRecord>, DomainError> {
        let row = executions::table
            .find(execution_id.to_string())
            .select((
                executions::model_id,
                executions::status,
                executions::evidence,
            ))
            .get_result::<(String, String, Option<String>)>(&mut *self.conn.borrow_mut())
            .optional()
            .map_err(db_err)?;
        let Some((m, s, e)) = row else {
            return Ok(None);
        };
        Ok(
            ExecutionStatus::from_storage(&s).map(|status| ExecutionRecord {
                execution_id: execution_id.to_string(),
                model_id: ModelId::from_uuid(parse_uuid(&m)),
                status,
                evidence: e,
                baseline: None,
                version: None,
            }),
        )
    }
}

impl<C: ContentStore> EvidenceRepository for DieselRepo<C> {
    fn register(&mut self, ev: &EvidenceRecord) -> Result<(), DomainError> {
        diesel::insert_into(evidence::table)
            .values((
                evidence::evidence_id.eq(ev.evidence_id.clone()),
                evidence::execution_id.eq(ev.execution_id.clone()),
                evidence::content_hash.eq(ev.content_hash.clone()),
                evidence::uri.eq(ev.uri.clone()),
            ))
            .execute(&mut *self.conn.borrow_mut())
            .map_err(db_err)?;
        Ok(())
    }

    fn verify(&self, evidence_id: &str, content: &str) -> Result<bool, DomainError> {
        let stored = evidence::table
            .find(evidence_id.to_string())
            .select(evidence::content_hash)
            .get_result::<String>(&mut *self.conn.borrow_mut())
            .optional()
            .map_err(db_err)?
            .ok_or_else(|| {
                DomainError::new(ErrorCategory::NotFound, "EVIDENCE_NOT_FOUND", "证据未登记")
            })?;
        Ok(stored == sha256_hex(content))
    }

    fn list_for_execution(&self, execution_id: &str) -> Result<Vec<EvidenceRecord>, DomainError> {
        let rows = evidence::table
            .filter(evidence::execution_id.eq(execution_id.to_string()))
            .select((evidence::evidence_id, evidence::content_hash, evidence::uri))
            .load::<(String, String, String)>(&mut *self.conn.borrow_mut())
            .map_err(db_err)?;
        Ok(rows
            .into_iter()
            .map(|(e, h, u)| EvidenceRecord {
                evidence_id: e,
                execution_id: execution_id.to_string(),
                content_hash: h,
                uri: u,
            })
            .collect())
    }
}

impl<C: ContentStore> BackupRepository for DieselRepo<C> {
    /// 一致性快照：`VACUUM INTO`（与其余适配器同机制，便于横向可比）。
    fn snapshot(&self, dest_dir: &Path) -> Result<String, DomainError> {
        std::fs::create_dir_all(dest_dir).map_err(|e| {
            DomainError::new(ErrorCategory::Dependency, "BACKUP_IO_FAILED", e.to_string())
        })?;
        let stamp = Uuid::now_v7().simple().to_string();
        let target = dest_dir.join(format!("snapshot-{stamp}.db"));
        // batch_execute 不支持绑定参数：路径作为 SQL 字面量并转义单引号。
        let lit = target.to_string_lossy().replace('\'', "''");
        self.conn
            .borrow_mut()
            .batch_execute(&format!("VACUUM INTO '{lit}'"))
            .map_err(db_err)?;
        Ok(target.to_string_lossy().into_owned())
    }
}

/// 编译期查询校验演示：DSL 表达「按状态计数」，字段名/类型写错在编译期即失败（选型维度之一）。
pub fn count_by_state(
    repo: &DieselRepo<impl ContentStore>,
    state: &str,
) -> Result<i64, DomainError> {
    revisions::table
        .filter(revisions::state.eq(state.to_string()))
        .count()
        .get_result(&mut *repo.conn.borrow_mut())
        .map_err(db_err)
}

fn parse_uuid(s: &str) -> Uuid {
    Uuid::parse_str(s).unwrap_or_else(|_| Uuid::nil())
}

fn db_err(e: DieselError) -> DomainError {
    DomainError::new(ErrorCategory::Dependency, "DB_ERROR", e.to_string())
}

fn connect_err(e: diesel::ConnectionError) -> DomainError {
    DomainError::new(
        ErrorCategory::Dependency,
        "DB_CONNECT_FAILED",
        e.to_string(),
    )
}

fn not_found(code: &'static str, msg: &str) -> DomainError {
    DomainError::new(ErrorCategory::NotFound, code, msg)
}
