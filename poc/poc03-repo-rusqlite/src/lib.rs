//! POC-03 候选适配器 1：rusqlite（同步 SQLite）。
//!
//! 实现 ARCH-005 §6.2 两阶段写入、乐观并发（`changes()==0` 冲突识别）、幂等恢复、
//! DB↔文件不一致检测、Outbox、追溯与执行记录端口。暴露 PRAGMA 配置用于选型测量。

use poc01_domain_core::error::{DomainError, ErrorCategory};
use poc01_domain_core::identity::{AssetId, ModelId, RevisionId, SchemaId};
use poc03_repo_port::{
    BackupRepository, CommittedModel, ContentStore, EvidenceRecord, EvidenceRepository,
    ExecutionRecord, ExecutionRepository, ExecutionStatus, ModelRepository, NewModel, OutboxEntry,
    RecoveryReport, TraceChain, TraceEdge, TraceRepository, WriteState, sha256_hex,
};
use rusqlite::{Connection, params};
use std::path::Path;
use uuid::Uuid;

/// PRAGMA 配置矩阵参数（选型测量维度）。
#[derive(Debug, Clone, Copy)]
pub struct Pragma {
    pub journal_mode: &'static str, // WAL | DELETE
    pub synchronous: &'static str,  // OFF | NORMAL | FULL
    pub busy_timeout_ms: u32,
}

pub struct RusqliteRepo<C: ContentStore> {
    conn: Connection,
    content: C,
}

/// 崩溃注入子进程与父进程共享的固定模型内容（便于父侧独立推算 content_hash）。
pub const CRASH_CONTENT: &str = r#"{"elements":[{"id":"crash-1","type":"Project"}]}"#;

/// `recover()` 扫描悬挂 T1 所需的行形状：
/// `(revision_id, model_id, content_hash, base_revision, current_revision)`。
type Suspension = (String, String, String, Option<String>, Option<String>);

impl<C: ContentStore> RusqliteRepo<C> {
    /// 打开（或创建）文件库并初始化 schema + PRAGMA。
    /// 多连接并发建库时 `PRAGMA journal_mode=WAL` 可能直接返回 SQLITE_BUSY（不走 busy handler），
    /// 故此处做有界退避重试，把「建库竞态」与「业务写冲突」区分开。
    pub fn open(path: impl AsRef<Path>, pragma: Pragma, content: C) -> Result<Self, DomainError> {
        const ATTEMPTS: u32 = 40;
        let mut last: Option<DomainError> = None;
        for attempt in 0..ATTEMPTS {
            let conn = Connection::open(path.as_ref()).map_err(db_err)?;
            match Self::init(&conn, pragma) {
                Ok(()) => return Ok(Self { conn, content }),
                Err(e) if is_busy(&e) => {
                    drop(conn);
                    last = Some(e);
                    std::thread::sleep(std::time::Duration::from_millis(10 * (attempt as u64 + 1)));
                }
                Err(e) => return Err(e),
            }
        }
        Err(match last {
            Some(e) => DomainError::new(
                e.category,
                e.code,
                format!("{}（open 重试 {ATTEMPTS} 次仍 SQLITE_BUSY）", e.message),
            ),
            None => DomainError::new(
                ErrorCategory::Dependency,
                "DB_OPEN_NOT_ATTEMPTED",
                "open 未执行",
            ),
        })
    }

    /// 内存库（conformance 功能测试用）。
    pub fn in_memory(pragma: Pragma, content: C) -> Result<Self, DomainError> {
        let conn = Connection::open_in_memory().map_err(db_err)?;
        Self::init(&conn, pragma)?;
        Ok(Self { conn, content })
    }

    fn init(conn: &Connection, pragma: Pragma) -> Result<(), DomainError> {
        Self::apply_pragmas(conn, pragma)?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS models(
                model_id TEXT PRIMARY KEY, current_revision TEXT);
            CREATE TABLE IF NOT EXISTS revisions(
                revision_id TEXT PRIMARY KEY, model_id TEXT NOT NULL,
                schema_id TEXT NOT NULL, schema_version INTEGER NOT NULL,
                content_hash TEXT NOT NULL, state TEXT NOT NULL,
                base_revision TEXT);
            CREATE INDEX IF NOT EXISTS idx_rev_model ON revisions(model_id);
            CREATE TABLE IF NOT EXISTS outbox(
                event_id TEXT PRIMARY KEY, revision_id TEXT NOT NULL,
                payload TEXT NOT NULL, delivered INTEGER NOT NULL DEFAULT 0);
            CREATE TABLE IF NOT EXISTS traces(
                from_id TEXT NOT NULL, to_id TEXT NOT NULL, kind TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS executions(
                execution_id TEXT PRIMARY KEY, model_id TEXT NOT NULL,
                status TEXT NOT NULL, evidence TEXT);
            CREATE TABLE IF NOT EXISTS evidence(
                evidence_id TEXT PRIMARY KEY, execution_id TEXT NOT NULL,
                content_hash TEXT NOT NULL, uri TEXT NOT NULL);
            CREATE INDEX IF NOT EXISTS idx_ev_exec ON evidence(execution_id);
            "#,
        )
        .map_err(db_err)
    }

    /// 应用 PRAGMA 矩阵。**busy_timeout 必须先于 journal_mode**：否则并发建库/改模式时
    /// SQLITE_BUSY 不会自动重试（选型测量口径，见报告 PRAGMA 矩阵）。
    pub fn apply_pragmas(conn: &Connection, p: Pragma) -> Result<(), DomainError> {
        conn.busy_timeout(std::time::Duration::from_millis(p.busy_timeout_ms as u64))
            .map_err(db_err)?;
        // 幂等优化：模式已符合期望时不再下发 `journal_mode=`，避免仅持读锁的连接
        // 被无关连接的改模式请求误伤为 SQLITE_BUSY。
        let current = conn
            .query_row("PRAGMA journal_mode", [], |r| r.get::<_, String>(0))
            .map_err(db_err)?;
        if !current.eq_ignore_ascii_case(p.journal_mode) {
            conn.pragma_update(None, "journal_mode", p.journal_mode)
                .map_err(db_err)?;
        }
        conn.pragma_update(None, "synchronous", p.synchronous)
            .map_err(db_err)?;
        Ok(())
    }

    /// 不可变内容提交（协议第 3 步），供编排层在 prepare 与 commit 之间调用。
    pub fn put_content(&mut self, model: &NewModel) -> Result<(), DomainError> {
        self.content.put(&model.content_hash, &model.content)
    }

    /// 库完整性检查（`PRAGMA integrity_check`），备份/崩溃后的物理一致性证据。
    pub fn integrity_check(&self) -> Result<String, DomainError> {
        self.conn
            .query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .map_err(db_err)
    }

    /// 读回当前 PRAGMA 生效值（基准前置校验，避免「配了没生效」的伪证据）。
    pub fn pragma_value(&self, key: &str) -> String {
        self.conn
            .query_row(&format!("PRAGMA {key}"), [], |r| r.get::<_, String>(0))
            .unwrap_or_default()
    }

    /// 便捷：完整两阶段写入（prepare → put_content → commit）。
    pub fn write_model(
        &mut self,
        model: &NewModel,
        expected: Option<&RevisionId>,
    ) -> Result<RevisionId, DomainError> {
        let revision = self.prepare(model)?;
        self.put_content(model)?;
        self.commit(&revision, expected)?;
        Ok(revision)
    }
}

impl<C: ContentStore> RusqliteRepo<C> {
    fn model_id_of(&self, revision: &RevisionId) -> Result<Option<(String, String)>, DomainError> {
        // 返回 (model_id, content_hash)
        let mut stmt = self
            .conn
            .prepare("SELECT model_id, content_hash FROM revisions WHERE revision_id=?1")
            .map_err(db_err)?;
        let mut rows = stmt
            .query_map(params![revision.to_string()], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })
            .map_err(db_err)?;
        match rows.next() {
            Some(res) => res.map(Some).map_err(db_err),
            None => Ok(None),
        }
    }
}

impl<C: ContentStore> ModelRepository for RusqliteRepo<C> {
    /// T1：写入 PREPARED 修订，同时记录「准备时的当前指针」作为 `base_revision`，
    /// 供恢复流程判断该悬挂修订是否仍基于当前头（避免被恢复流程复活造成丢失更新）。
    fn prepare(&mut self, model: &NewModel) -> Result<RevisionId, DomainError> {
        let revision = RevisionId::new();
        let base: Option<String> = self
            .conn
            .query_row(
                "SELECT current_revision FROM models WHERE model_id=?1",
                params![model.model_id.to_string()],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional_map()?
            .flatten();
        self.conn
            .execute(
                "INSERT INTO revisions(revision_id, model_id, schema_id, schema_version, content_hash, state, base_revision)
                 VALUES(?1,?2,?3,?4,?5,'PREPARED',?6)",
                params![
                    revision.to_string(),
                    model.model_id.to_string(),
                    model.schema_id.to_string(),
                    model.schema_version,
                    model.content_hash,
                    base
                ],
            )
            .map_err(db_err)?;
        Ok(revision)
    }

    fn write_content(&mut self, model: &NewModel) -> Result<(), DomainError> {
        self.content.put(&model.content_hash, &model.content)
    }

    fn commit(
        &mut self,
        revision: &RevisionId,
        expected: Option<&RevisionId>,
    ) -> Result<(), DomainError> {
        let (model_id, _hash) = self
            .model_id_of(revision)?
            .ok_or_else(|| not_found("REVISION_NOT_FOUND", "修订不存在"))?;

        let tx = self.conn.transaction().map_err(db_err)?;

        // 只有 PREPARED 才能提交；changes()==0 → 重复/非法提交冲突。
        let changed = tx
            .execute(
                "UPDATE revisions SET state='COMMITTED' WHERE revision_id=?1 AND state='PREPARED'",
                params![revision.to_string()],
            )
            .map_err(db_err)?;
        if changed != 1 {
            drop(tx);
            return Err(DomainError::new(
                ErrorCategory::Conflict,
                "REVISION_NOT_PREPARED",
                "修订状态非 PREPARED，拒绝重复提交",
            ));
        }

        // 写时 CAS：乐观并发的权威判定（免疫 WAL 快照陈旧导致的丢失更新）。
        let expected_str = expected.map(|e| e.to_string());
        let affected = match &expected_str {
            // 首次创建：当前指针必须不存在（INSERT 冲突 → 0 行 → 冲突）。
            None => tx
                .execute(
                    "INSERT INTO models(model_id, current_revision) VALUES(?1,?2) ON CONFLICT(model_id) DO NOTHING",
                    params![model_id, revision.to_string()],
                )
                .map_err(db_err)?,
            // 追加：仅当 current_revision 仍等于 expected 时前移指针。
            Some(e) => tx
                .execute(
                    "UPDATE models SET current_revision=?2 WHERE model_id=?1 AND current_revision IS ?3",
                    params![model_id, revision.to_string(), e],
                )
                .map_err(db_err)?,
        };
        if affected != 1 {
            drop(tx);
            // 冲突即作废：在事务外把该修订标为 FAILED，否则后续恢复流程会把它当成
            // 「T2 前崩溃」悬挂修订幂等续提交，仍造成丢失更新。
            self.conn
                .execute(
                    "UPDATE revisions SET state='FAILED' WHERE revision_id=?1 AND state='PREPARED'",
                    params![revision.to_string()],
                )
                .map_err(db_err)?;
            return Err(DomainError::new(
                ErrorCategory::Conflict,
                "REVISION_CONFLICT",
                format!("当前修订与期望 {expected_str:?} 不符，拒绝覆盖（无丢失更新）"),
            ));
        }

        // Outbox（同事务，保证事件与状态原子）。
        let event_id = format!("{revision}-committed");
        tx.execute(
            "INSERT INTO outbox(event_id, revision_id, payload, delivered) VALUES(?1,?2,?3,0)",
            params![
                event_id,
                revision.to_string(),
                serde_json::json!({"revision": revision.to_string(), "model": model_id})
                    .to_string()
            ],
        )
        .map_err(db_err)?;

        tx.commit().map_err(db_err)?;
        Ok(())
    }

    fn current_revision(&self, model_id: &ModelId) -> Result<Option<RevisionId>, DomainError> {
        let s: Option<Option<String>> = self
            .conn
            .query_row(
                "SELECT current_revision FROM models WHERE model_id=?1",
                params![model_id.to_string()],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional_map()?;
        Ok(s.flatten().map(|x| RevisionId::from_uuid(parse_uuid(&x))))
    }

    fn revision_state(&self, revision: &RevisionId) -> Result<Option<WriteState>, DomainError> {
        let s: Option<String> = self
            .conn
            .query_row(
                "SELECT state FROM revisions WHERE revision_id=?1",
                params![revision.to_string()],
                |r| r.get::<_, String>(0),
            )
            .optional_map()?;
        Ok(s.and_then(|x| WriteState::from_storage(&x)))
    }

    fn load_committed(&self, model_id: &ModelId) -> Result<Option<CommittedModel>, DomainError> {
        let row = self.conn.query_row(
            "SELECT r.revision_id, r.schema_id, r.schema_version, r.content_hash
             FROM models m JOIN revisions r ON m.current_revision=r.revision_id
             WHERE m.model_id=?1 AND r.state='COMMITTED'",
            params![model_id.to_string()],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                ))
            },
        );
        let (rev_id, schema_id, schema_version, content_hash) = match row.optional_map()? {
            Some(v) => v,
            None => return Ok(None),
        };
        let content = self.content.get(&content_hash)?.ok_or_else(|| {
            DomainError::new(
                ErrorCategory::Conflict,
                "STORAGE_INCONSISTENCY",
                format!("元数据 COMMITTED 但内容缺失: {content_hash}"),
            )
            .with_path(rev_id.clone())
        })?;
        Ok(Some(CommittedModel {
            model_id: model_id.clone(),
            revision_id: RevisionId::from_uuid(parse_uuid(&rev_id)),
            schema_id: SchemaId::from_uuid(parse_uuid(&schema_id)),
            schema_version: schema_version as u32,
            content_hash,
            content,
        }))
    }

    fn detect_inconsistency(&self) -> Result<Vec<RevisionId>, DomainError> {
        let mut stmt = self
            .conn
            .prepare("SELECT revision_id, content_hash FROM revisions WHERE state='COMMITTED'")
            .map_err(db_err)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(db_err)?;
        let mut bad = Vec::new();
        for res in rows {
            let (rev, hash) = res.map_err(db_err)?;
            if !self.content.exists(&hash) {
                bad.push(RevisionId::from_uuid(parse_uuid(&rev)));
            }
        }
        Ok(bad)
    }

    fn recover(&mut self) -> Result<RecoveryReport, DomainError> {
        let mut report = RecoveryReport::default();
        // (revision_id, model_id, content_hash, base_revision, current_revision)
        let found: Vec<Suspension> = {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT r.revision_id, r.model_id, r.content_hash, r.base_revision, m.current_revision \
                     FROM revisions r LEFT JOIN models m ON m.model_id=r.model_id WHERE r.state='PREPARED'",
                )
                .map_err(db_err)?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, Option<String>>(3)?,
                        r.get::<_, Option<String>>(4)?,
                    ))
                })
                .map_err(db_err)?;
            let mut v = Vec::new();
            for res in rows {
                v.push(res.map_err(db_err)?);
            }
            v
        };

        for (rev, model_id, hash, base, current) in found {
            if !self.content.exists(&hash) {
                // 仅 T1，第 3 步未完成 → 标记待恢复，不静默成功（§6.2/§6.4）。
                self.conn
                    .execute(
                        "UPDATE revisions SET state='RECOVERY_REQUIRED' WHERE revision_id=?1",
                        params![rev],
                    )
                    .map_err(db_err)?;
                report.pending_recovery += 1;
                continue;
            }
            // 内容已在不可变位置，但仍需确认该悬挂修订仍基于当前头：
            // 否则它是已被冲突作废/被后继覆盖的陈旧尝试，不得被恢复流程复活（丢失更新）。
            if base != current {
                self.conn
                    .execute(
                        "UPDATE revisions SET state='FAILED' WHERE revision_id=?1",
                        params![rev],
                    )
                    .map_err(db_err)?;
                report.marked_failed += 1;
                continue;
            }
            {
                let tx = self.conn.transaction().map_err(db_err)?;
                tx.execute(
                    "UPDATE revisions SET state='COMMITTED' WHERE revision_id=?1",
                    params![rev],
                )
                .map_err(db_err)?;
                tx.execute(
                    "INSERT INTO models(model_id, current_revision) VALUES(?1,?2)
                     ON CONFLICT(model_id) DO UPDATE SET current_revision=excluded.current_revision",
                    params![model_id, rev],
                )
                .map_err(db_err)?;
                tx.execute(
                    "INSERT OR IGNORE INTO outbox(event_id, revision_id, payload, delivered) VALUES(?1,?2,?3,0)",
                    params![format!("{rev}-committed"), rev, serde_json::json!({"recovered": rev}).to_string()],
                )
                .map_err(db_err)?;
                tx.commit().map_err(db_err)?;
                report.committed += 1;
            }
        }
        Ok(report)
    }

    fn outbox(&self) -> Result<Vec<OutboxEntry>, DomainError> {
        let mut stmt = self
            .conn
            .prepare("SELECT event_id, revision_id, payload, delivered FROM outbox")
            .map_err(db_err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(OutboxEntry {
                    event_id: r.get(0)?,
                    revision_id: RevisionId::from_uuid(parse_uuid(&r.get::<_, String>(1)?)),
                    payload: r.get(2)?,
                    delivered: r.get::<_, i64>(3)? != 0,
                })
            })
            .map_err(db_err)?;
        let mut out = Vec::new();
        for res in rows {
            out.push(res.map_err(db_err)?);
        }
        Ok(out)
    }

    fn mark_delivered(&mut self, event_id: &str) -> Result<(), DomainError> {
        self.conn
            .execute(
                "UPDATE outbox SET delivered=1 WHERE event_id=?1",
                params![event_id],
            )
            .map_err(db_err)?;
        Ok(())
    }
}

impl<C: ContentStore> TraceRepository for RusqliteRepo<C> {
    fn link(&mut self, edge: &TraceEdge) -> Result<(), DomainError> {
        self.conn
            .execute(
                "INSERT INTO traces(from_id, to_id, kind) VALUES(?1,?2,?3)",
                params![
                    edge.from.to_string(),
                    edge.to.to_string(),
                    edge.kind.as_str()
                ],
            )
            .map_err(db_err)?;
        Ok(())
    }

    fn trace_from_requirement(&self, requirement: &AssetId) -> Result<TraceChain, DomainError> {
        let mut chain = TraceChain::default();
        // Requirement -> Model
        let mut s1 = self
            .conn
            .prepare("SELECT to_id FROM traces WHERE from_id=?1 AND kind='REQ_MODEL'")
            .map_err(db_err)?;
        let models: Vec<String> = s1
            .query_map(params![requirement.to_string()], |r| r.get::<_, String>(0))
            .map_err(db_err)?
            .filter_map(|x| x.ok())
            .collect();
        for m in &models {
            chain.models.push(AssetId::from_uuid(parse_uuid(m)));
            // Model -> Artifact
            let mut s2 = self
                .conn
                .prepare("SELECT to_id FROM traces WHERE from_id=?1 AND kind='MODEL_ARTIFACT'")
                .map_err(db_err)?;
            let arts: Vec<String> = s2
                .query_map(params![m], |r| r.get::<_, String>(0))
                .map_err(db_err)?
                .filter_map(|x| x.ok())
                .collect();
            for a in arts {
                chain.artifacts.push(AssetId::from_uuid(parse_uuid(&a)));
            }
        }
        Ok(chain)
    }
}

impl<C: ContentStore> ExecutionRepository for RusqliteRepo<C> {
    fn insert(&mut self, record: &ExecutionRecord) -> Result<(), DomainError> {
        self.conn
            .execute(
                "INSERT INTO executions(execution_id, model_id, status, evidence) VALUES(?1,?2,?3,?4)",
                params![
                    record.execution_id,
                    record.model_id.to_string(),
                    record.status.as_str(),
                    record.evidence
                ],
            )
            .map_err(db_err)?;
        Ok(())
    }

    fn update_status(
        &mut self,
        execution_id: &str,
        status: ExecutionStatus,
        evidence: Option<&str>,
    ) -> Result<(), DomainError> {
        // 终态不得被普通更新重新打开（§8.1）。
        let cur: Option<String> = self
            .conn
            .query_row(
                "SELECT status FROM executions WHERE execution_id=?1",
                params![execution_id],
                |r| r.get::<_, String>(0),
            )
            .optional_map()?;
        if let Some(cs) = cur.and_then(|s| ExecutionStatus::from_storage(&s)) {
            if cs.is_terminal() {
                return Err(DomainError::new(
                    ErrorCategory::Conflict,
                    "EXECUTION_TERMINAL_LOCKED",
                    format!("执行 {execution_id} 已处终态 {}", cs.as_str()),
                ));
            }
        }
        self.conn
            .execute(
                "UPDATE executions SET status=?2, evidence=COALESCE(?3, evidence) WHERE execution_id=?1",
                params![execution_id, status.as_str(), evidence],
            )
            .map_err(db_err)?;
        Ok(())
    }

    fn get(&self, execution_id: &str) -> Result<Option<ExecutionRecord>, DomainError> {
        let row = self
            .conn
            .query_row(
                "SELECT model_id, status, evidence FROM executions WHERE execution_id=?1",
                params![execution_id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, Option<String>>(2)?,
                    ))
                },
            )
            .optional_map()?;
        Ok(row.and_then(|(m, s, e)| {
            ExecutionStatus::from_storage(&s).map(|status| ExecutionRecord {
                execution_id: execution_id.to_string(),
                model_id: ModelId::from_uuid(parse_uuid(&m)),
                status,
                evidence: e,
                baseline: None,
                version: None,
            })
        }))
    }
}

impl<C: ContentStore> EvidenceRepository for RusqliteRepo<C> {
    fn register(&mut self, evidence: &EvidenceRecord) -> Result<(), DomainError> {
        self.conn
            .execute(
                "INSERT INTO evidence(evidence_id, execution_id, content_hash, uri) VALUES(?1,?2,?3,?4)",
                params![evidence.evidence_id, evidence.execution_id, evidence.content_hash, evidence.uri],
            )
            .map_err(db_err)?;
        Ok(())
    }

    fn verify(&self, evidence_id: &str, content: &str) -> Result<bool, DomainError> {
        let stored: Option<String> = self
            .conn
            .query_row(
                "SELECT content_hash FROM evidence WHERE evidence_id=?1",
                params![evidence_id],
                |r| r.get::<_, String>(0),
            )
            .optional_map()?;
        let Some(stored) = stored else {
            return Err(not_found("EVIDENCE_NOT_FOUND", "证据未登记"));
        };
        Ok(stored == sha256_hex(content))
    }

    fn list_for_execution(&self, execution_id: &str) -> Result<Vec<EvidenceRecord>, DomainError> {
        let mut stmt = self
            .conn
            .prepare("SELECT evidence_id, content_hash, uri FROM evidence WHERE execution_id=?1")
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![execution_id], |r| {
                Ok(EvidenceRecord {
                    evidence_id: r.get::<_, String>(0)?,
                    execution_id: execution_id.to_string(),
                    content_hash: r.get::<_, String>(1)?,
                    uri: r.get::<_, String>(2)?,
                })
            })
            .map_err(db_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(db_err)?);
        }
        Ok(out)
    }
}

impl<C: ContentStore> BackupRepository for RusqliteRepo<C> {
    /// 一致性快照：`VACUUM INTO`（SQLite 在线备份语句）导出自包含库文件。
    fn snapshot(&self, dest_dir: &Path) -> Result<String, DomainError> {
        std::fs::create_dir_all(dest_dir).map_err(io_err)?;
        let stamp = Uuid::now_v7().simple().to_string();
        let target = dest_dir.join(format!("snapshot-{stamp}.db"));
        let lit = target.to_string_lossy().replace('\'', "''");
        self.conn
            .execute_batch(&format!("VACUUM INTO '{lit}'"))
            .map_err(db_err)?;
        Ok(target.to_string_lossy().into_owned())
    }
}

fn parse_uuid(s: &str) -> Uuid {
    Uuid::parse_str(s).unwrap_or_else(|_| Uuid::nil())
}

fn not_found(code: &'static str, msg: &str) -> DomainError {
    DomainError::new(ErrorCategory::NotFound, code, msg)
}

fn db_err(e: rusqlite::Error) -> DomainError {
    DomainError::new(ErrorCategory::Dependency, "DB_ERROR", e.to_string())
}

fn io_err(e: std::io::Error) -> DomainError {
    DomainError::new(ErrorCategory::Dependency, "BACKUP_IO_FAILED", e.to_string())
}

/// 是否为 SQLITE_BUSY 类错误（建库/改模式竞态，可退避重试）。
fn is_busy(e: &DomainError) -> bool {
    let m = e.message.to_lowercase();
    m.contains("database is locked") || m.contains("sqlite_busy")
}

/// rusqlite `OptionalExtension` 的轻量替代：把 `QueryReturnedNoRows` 映射为 `Ok(None)`。
trait OptionalExt<T> {
    fn optional_map(self) -> Result<Option<T>, DomainError>;
}
impl<T> OptionalExt<T> for rusqlite::Result<T> {
    fn optional_map(self) -> Result<Option<T>, DomainError> {
        match self {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(db_err(e)),
        }
    }
}
