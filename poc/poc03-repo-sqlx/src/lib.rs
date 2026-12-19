//! POC-03 候选适配器 2：sqlx（异步 SQLite，runtime-tokio）。
//!
//! 与 rusqlite 实现**同一套端口契约**（ARCH-005 §6.2 两阶段、乐观并发、恢复、不一致检测、Outbox、
//! 追溯、执行记录），供 `poc03-repo-testkit` 用相同 conformance 测试驱动，产出可对比矩阵。
//! async API 经持有 tokio Runtime 桥接到同步端口。

use poc01_domain_core::error::{DomainError, ErrorCategory};
use poc01_domain_core::identity::{AssetId, ModelId, RevisionId, SchemaId};
use poc03_repo_port::{
    BackupRepository, CommittedModel, ContentStore, EvidenceRecord, EvidenceRepository,
    ExecutionRecord, ExecutionRepository, ExecutionStatus, ModelRepository, NewModel, OutboxEntry,
    RecoveryReport, TraceChain, TraceEdge, TraceRepository, WriteState, sha256_hex,
};
use sqlx::Row;
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use std::path::Path;
use tokio::runtime::Runtime;
use uuid::Uuid;

pub struct SqlxRepo<C: ContentStore> {
    rt: Runtime,
    pool: SqlitePool,
    content: C,
}

impl<C: ContentStore> SqlxRepo<C> {
    pub fn open(path: impl AsRef<Path>, content: C) -> Result<Self, DomainError> {
        let url = format!("sqlite://{}?mode=rwc", path.as_ref().display());
        Self::connect(&url, content)
    }

    pub fn in_memory(content: C) -> Result<Self, DomainError> {
        // 共享内存库，单连接可见。
        Self::connect("sqlite::memory:", content)
    }

    fn connect(url: &str, content: C) -> Result<Self, DomainError> {
        let rt = tokio::runtime::Runtime::new().map_err(|e| {
            DomainError::new(
                ErrorCategory::Dependency,
                "RUNTIME_INIT_FAILED",
                e.to_string(),
            )
        })?;
        let pool = rt
            .block_on(async {
                SqlitePoolOptions::new()
                    .max_connections(1)
                    .acquire_timeout(std::time::Duration::from_secs(5))
                    .connect(url)
                    .await
            })
            .map_err(db_err)?;
        let repo = Self { rt, pool, content };
        repo.rt.block_on(repo.init_schema())?;
        Ok(repo)
    }

    async fn init_schema(&self) -> Result<(), DomainError> {
        let stmts = [
            "PRAGMA journal_mode=WAL",
            "PRAGMA synchronous=NORMAL",
            "PRAGMA busy_timeout=5000",
            r#"CREATE TABLE IF NOT EXISTS models(model_id TEXT PRIMARY KEY, current_revision TEXT)"#,
            r#"CREATE TABLE IF NOT EXISTS revisions(revision_id TEXT PRIMARY KEY, model_id TEXT NOT NULL, schema_id TEXT NOT NULL, schema_version INTEGER NOT NULL, content_hash TEXT NOT NULL, state TEXT NOT NULL, base_revision TEXT)"#,
            r#"CREATE INDEX IF NOT EXISTS idx_rev_model ON revisions(model_id)"#,
            r#"CREATE TABLE IF NOT EXISTS outbox(event_id TEXT PRIMARY KEY, revision_id TEXT NOT NULL, payload TEXT NOT NULL, delivered INTEGER NOT NULL DEFAULT 0)"#,
            r#"CREATE TABLE IF NOT EXISTS traces(from_id TEXT NOT NULL, to_id TEXT NOT NULL, kind TEXT NOT NULL)"#,
            r#"CREATE TABLE IF NOT EXISTS executions(execution_id TEXT PRIMARY KEY, model_id TEXT NOT NULL, status TEXT NOT NULL, evidence TEXT)"#,
            r#"CREATE TABLE IF NOT EXISTS evidence(evidence_id TEXT PRIMARY KEY, execution_id TEXT NOT NULL, content_hash TEXT NOT NULL, uri TEXT NOT NULL)"#,
            r#"CREATE INDEX IF NOT EXISTS idx_ev_exec ON evidence(execution_id)"#,
        ];
        for s in stmts {
            sqlx::query(s).execute(&self.pool).await.map_err(db_err)?;
        }
        Ok(())
    }

    pub fn put_content(&mut self, model: &NewModel) -> Result<(), DomainError> {
        self.content.put(&model.content_hash, &model.content)
    }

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

impl<C: ContentStore> ModelRepository for SqlxRepo<C> {
    fn prepare(&mut self, model: &NewModel) -> Result<RevisionId, DomainError> {
        let revision = RevisionId::new();
        let rid = revision.to_string();
        let mid = model.model_id.to_string();
        let sid = model.schema_id.to_string();
        let ch = model.content_hash.clone();
        let ver = model.schema_version as i64;
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            // 记录准备时的当前指针，供恢复流程判定悬挂修订是否仍基于当前头。
            let base: Option<String> = sqlx::query("SELECT current_revision AS c FROM models WHERE model_id=?1")
                .bind(&mid)
                .fetch_optional(&pool)
                .await
                .map_err(db_err)?
                .and_then(|r| r.try_get::<Option<String>, _>("c").ok())
                .flatten();
            sqlx::query(
                "INSERT INTO revisions(revision_id, model_id, schema_id, schema_version, content_hash, state, base_revision) VALUES(?1,?2,?3,?4,?5,'PREPARED',?6)",
            )
            .bind(&rid).bind(&mid).bind(&sid).bind(ver).bind(&ch).bind(&base)
            .execute(&pool).await.map_err(db_err)?;
            Ok(revision)
        })
    }

    fn write_content(&mut self, model: &NewModel) -> Result<(), DomainError> {
        self.content.put(&model.content_hash, &model.content)
    }

    fn commit(
        &mut self,
        revision: &RevisionId,
        expected: Option<&RevisionId>,
    ) -> Result<(), DomainError> {
        let rid = revision.to_string();
        let expected_str = expected.map(|e| e.to_string());
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            let mut tx = pool.begin().await.map_err(db_err)?;
            let row = sqlx::query(
                "SELECT r.model_id AS model_id, m.current_revision AS cur \
                 FROM revisions r LEFT JOIN models m ON m.model_id=r.model_id WHERE r.revision_id=?1",
            )
            .bind(&rid)
            .fetch_optional(&mut *tx)
            .await
            .map_err(db_err)?
            .ok_or_else(|| DomainError::new(ErrorCategory::NotFound, "REVISION_NOT_FOUND", "修订不存在"))?;

            let model_id: String = row.try_get("model_id").map_err(db_err)?;

            // 只有 PREPARED 才能提交。
            let res = sqlx::query(
                "UPDATE revisions SET state='COMMITTED' WHERE revision_id=?1 AND state='PREPARED'",
            )
            .bind(&rid)
            .execute(&mut *tx)
            .await
            .map_err(db_err)?;
            if res.rows_affected() != 1 {
                return Err(DomainError::new(
                    ErrorCategory::Conflict,
                    "REVISION_NOT_PREPARED",
                    "修订状态非 PREPARED，拒绝重复提交",
                ));
            }

            // 写时 CAS：乐观并发权威判定。
            let affected = match &expected_str {
                None => sqlx::query(
                    "INSERT INTO models(model_id, current_revision) VALUES(?1,?2) ON CONFLICT(model_id) DO NOTHING",
                )
                .bind(&model_id).bind(&rid)
                .execute(&mut *tx).await.map_err(db_err)?.rows_affected(),
                Some(e) => sqlx::query(
                    "UPDATE models SET current_revision=?2 WHERE model_id=?1 AND current_revision IS ?3",
                )
                .bind(&model_id).bind(&rid).bind(e)
                .execute(&mut *tx).await.map_err(db_err)?.rows_affected(),
            };
            if affected != 1 {
                drop(tx);
                // 冲突即作废：未提交的事务回滚后单独把该修订标为 FAILED，
                // 避免恢复流程把它当作「T2 前崩溃」悬挂修订续提交。
                let pool2 = pool.clone();
                sqlx::query("UPDATE revisions SET state='FAILED' WHERE revision_id=?1 AND state='PREPARED'")
                    .bind(&rid)
                    .execute(&pool2)
                    .await
                    .map_err(db_err)?;
                return Err(DomainError::new(
                    ErrorCategory::Conflict,
                    "REVISION_CONFLICT",
                    format!("当前修订与期望 {expected_str:?} 不符，拒绝覆盖（无丢失更新）"),
                ));
            }

            sqlx::query(
                "INSERT INTO outbox(event_id, revision_id, payload, delivered) VALUES(?1,?2,?3,0)",
            )
            .bind(format!("{rid}-committed"))
            .bind(&rid)
            .bind(serde_json::json!({"revision": rid, "model": model_id}).to_string())
            .execute(&mut *tx).await.map_err(db_err)?;

            tx.commit().await.map_err(db_err)
        })
    }

    fn current_revision(&self, model_id: &ModelId) -> Result<Option<RevisionId>, DomainError> {
        let mid = model_id.to_string();
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            let row = sqlx::query("SELECT current_revision AS c FROM models WHERE model_id=?1")
                .bind(&mid)
                .fetch_optional(&pool)
                .await
                .map_err(db_err)?;
            Ok(row
                .and_then(|r| r.try_get::<Option<String>, _>("c").ok().flatten())
                .map(|s| RevisionId::from_uuid(parse_uuid(&s))))
        })
    }

    fn revision_state(&self, revision: &RevisionId) -> Result<Option<WriteState>, DomainError> {
        let rid = revision.to_string();
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            let row = sqlx::query("SELECT state AS s FROM revisions WHERE revision_id=?1")
                .bind(&rid)
                .fetch_optional(&pool)
                .await
                .map_err(db_err)?;
            Ok(row
                .and_then(|r| r.try_get::<String, _>("s").ok())
                .and_then(|s| WriteState::from_storage(&s)))
        })
    }

    fn load_committed(&self, model_id: &ModelId) -> Result<Option<CommittedModel>, DomainError> {
        let mid = model_id.to_string();
        let pool = self.pool.clone();
        let row = self.rt.block_on(async move {
            sqlx::query(
                "SELECT r.revision_id AS rev, r.schema_id AS sid, r.schema_version AS ver, r.content_hash AS ch \
                 FROM models m JOIN revisions r ON m.current_revision=r.revision_id \
                 WHERE m.model_id=?1 AND r.state='COMMITTED'",
            )
            .bind(&mid)
            .fetch_optional(&pool)
            .await
            .map_err(db_err)
        })?;
        let Some(row) = row else { return Ok(None) };
        let rev: String = row.try_get("rev").map_err(db_err)?;
        let sid: String = row.try_get("sid").map_err(db_err)?;
        let ver: i64 = row.try_get("ver").map_err(db_err)?;
        let ch: String = row.try_get("ch").map_err(db_err)?;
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
        let pool = self.pool.clone();
        let rows = self.rt.block_on(async move {
            sqlx::query("SELECT revision_id AS rev, content_hash AS ch FROM revisions WHERE state='COMMITTED'")
                .fetch_all(&pool)
                .await
                .map_err(db_err)
        })?;
        let mut bad = Vec::new();
        for r in rows {
            let rev: String = r.try_get("rev").map_err(db_err)?;
            let ch: String = r.try_get("ch").map_err(db_err)?;
            if !self.content.exists(&ch) {
                bad.push(RevisionId::from_uuid(parse_uuid(&rev)));
            }
        }
        Ok(bad)
    }

    fn recover(&mut self) -> Result<RecoveryReport, DomainError> {
        let mut report = RecoveryReport::default();
        let pool = self.pool.clone();
        let found = self.rt.block_on(async move {
            sqlx::query(
                "SELECT r.revision_id AS rev, r.model_id AS mid, r.content_hash AS ch, r.base_revision AS base, m.current_revision AS cur \
                 FROM revisions r LEFT JOIN models m ON m.model_id=r.model_id WHERE r.state='PREPARED'",
            )
                .fetch_all(&pool)
                .await
                .map_err(db_err)
        })?;
        let mut prepared = Vec::new();
        for r in found {
            prepared.push((
                r.try_get::<String, _>("rev").map_err(db_err)?,
                r.try_get::<String, _>("mid").map_err(db_err)?,
                r.try_get::<String, _>("ch").map_err(db_err)?,
                r.try_get::<Option<String>, _>("base").map_err(db_err)?,
                r.try_get::<Option<String>, _>("cur").map_err(db_err)?,
            ));
        }
        for (rev, model_id, hash, base, current) in prepared {
            if !self.content.exists(&hash) {
                let pool = self.pool.clone();
                self.rt.block_on(async move {
                    sqlx::query(
                        "UPDATE revisions SET state='RECOVERY_REQUIRED' WHERE revision_id=?1",
                    )
                    .bind(&rev)
                    .execute(&pool)
                    .await
                    .map_err(db_err)
                })?;
                report.pending_recovery += 1;
                continue;
            }
            // 悬挂修订必须仍基于当前头才能续提交，否则作废（防止恢复流程造成丢失更新）。
            if base != current {
                let pool = self.pool.clone();
                self.rt.block_on(async move {
                    sqlx::query("UPDATE revisions SET state='FAILED' WHERE revision_id=?1")
                        .bind(&rev)
                        .execute(&pool)
                        .await
                        .map_err(db_err)
                })?;
                report.marked_failed += 1;
                continue;
            }
            {
                let pool = self.pool.clone();
                self.rt.block_on(async move {
                    let mut tx = pool.begin().await.map_err(db_err)?;
                    sqlx::query("UPDATE revisions SET state='COMMITTED' WHERE revision_id=?1")
                        .bind(&rev).execute(&mut *tx).await.map_err(db_err)?;
                    sqlx::query(
                        "INSERT INTO models(model_id, current_revision) VALUES(?1,?2) \
                         ON CONFLICT(model_id) DO UPDATE SET current_revision=excluded.current_revision",
                    )
                    .bind(&model_id).bind(&rev).execute(&mut *tx).await.map_err(db_err)?;
                    sqlx::query(
                        "INSERT OR IGNORE INTO outbox(event_id, revision_id, payload, delivered) VALUES(?1,?2,?3,0)",
                    )
                    .bind(format!("{rev}-committed")).bind(&rev)
                    .bind(serde_json::json!({"recovered": rev}).to_string())
                    .execute(&mut *tx).await.map_err(db_err)?;
                    tx.commit().await.map_err(db_err)
                })?;
                report.committed += 1;
            }
        }
        Ok(report)
    }

    fn outbox(&self) -> Result<Vec<OutboxEntry>, DomainError> {
        let pool = self.pool.clone();
        let rows = self.rt.block_on(async move {
            sqlx::query(
                "SELECT event_id AS e, revision_id AS r, payload AS p, delivered AS d FROM outbox",
            )
            .fetch_all(&pool)
            .await
            .map_err(db_err)
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(OutboxEntry {
                event_id: r.try_get("e").map_err(db_err)?,
                revision_id: RevisionId::from_uuid(parse_uuid(
                    &r.try_get::<String, _>("r").map_err(db_err)?,
                )),
                payload: r.try_get("p").map_err(db_err)?,
                delivered: r.try_get::<i64, _>("d").map_err(db_err)? != 0,
            });
        }
        Ok(out)
    }

    fn mark_delivered(&mut self, event_id: &str) -> Result<(), DomainError> {
        let eid = event_id.to_string();
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            sqlx::query("UPDATE outbox SET delivered=1 WHERE event_id=?1")
                .bind(&eid)
                .execute(&pool)
                .await
                .map_err(db_err)?;
            Ok(())
        })
    }
}

impl<C: ContentStore> TraceRepository for SqlxRepo<C> {
    fn link(&mut self, edge: &TraceEdge) -> Result<(), DomainError> {
        let (f, t, k) = (
            edge.from.to_string(),
            edge.to.to_string(),
            edge.kind.as_str().to_string(),
        );
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            sqlx::query("INSERT INTO traces(from_id, to_id, kind) VALUES(?1,?2,?3)")
                .bind(&f)
                .bind(&t)
                .bind(&k)
                .execute(&pool)
                .await
                .map_err(db_err)?;
            Ok(())
        })
    }

    fn trace_from_requirement(&self, requirement: &AssetId) -> Result<TraceChain, DomainError> {
        let req = requirement.to_string();
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            let mut chain = TraceChain::default();
            let model_rows =
                sqlx::query("SELECT to_id AS t FROM traces WHERE from_id=?1 AND kind='REQ_MODEL'")
                    .bind(&req)
                    .fetch_all(&pool)
                    .await
                    .map_err(db_err)?;
            for mr in model_rows {
                let m: String = mr.try_get("t").map_err(db_err)?;
                chain.models.push(AssetId::from_uuid(parse_uuid(&m)));
                let art_rows = sqlx::query(
                    "SELECT to_id AS t FROM traces WHERE from_id=?1 AND kind='MODEL_ARTIFACT'",
                )
                .bind(&m)
                .fetch_all(&pool)
                .await
                .map_err(db_err)?;
                for ar in art_rows {
                    let a: String = ar.try_get("t").map_err(db_err)?;
                    chain.artifacts.push(AssetId::from_uuid(parse_uuid(&a)));
                }
            }
            Ok(chain)
        })
    }
}

impl<C: ContentStore> ExecutionRepository for SqlxRepo<C> {
    fn insert(&mut self, record: &ExecutionRecord) -> Result<(), DomainError> {
        let (eid, mid, st, ev) = (
            record.execution_id.clone(),
            record.model_id.to_string(),
            record.status.as_str().to_string(),
            record.evidence.clone(),
        );
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            sqlx::query("INSERT INTO executions(execution_id, model_id, status, evidence) VALUES(?1,?2,?3,?4)")
                .bind(&eid).bind(&mid).bind(&st).bind(&ev)
                .execute(&pool).await.map_err(db_err)?;
            Ok(())
        })
    }

    fn update_status(
        &mut self,
        execution_id: &str,
        status: ExecutionStatus,
        evidence: Option<&str>,
    ) -> Result<(), DomainError> {
        let eid = execution_id.to_string();
        let st = status.as_str().to_string();
        let ev = evidence.map(|s| s.to_string());
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            let row = sqlx::query("SELECT status AS s FROM executions WHERE execution_id=?1")
                .bind(&eid).fetch_optional(&pool).await.map_err(db_err)?;
            if let Some(r) = row {
                if let Some(cur) = ExecutionStatus::from_storage(&r.try_get::<String, _>("s").map_err(db_err)?) {
                    if cur.is_terminal() {
                        return Err(DomainError::new(
                            ErrorCategory::Conflict,
                            "EXECUTION_TERMINAL_LOCKED",
                            format!("执行 {eid} 已处终态 {}", cur.as_str()),
                        ));
                    }
                }
            }
            sqlx::query("UPDATE executions SET status=?2, evidence=COALESCE(?3, evidence) WHERE execution_id=?1")
                .bind(&eid).bind(&st).bind(&ev)
                .execute(&pool).await.map_err(db_err)?;
            Ok(())
        })
    }

    fn get(&self, execution_id: &str) -> Result<Option<ExecutionRecord>, DomainError> {
        let eid = execution_id.to_string();
        let pool = self.pool.clone();
        let row = self.rt.block_on(async move {
            sqlx::query("SELECT model_id AS m, status AS s, evidence AS e FROM executions WHERE execution_id=?1")
                .bind(&eid).fetch_optional(&pool).await.map_err(db_err)
        })?;
        let Some(r) = row else { return Ok(None) };
        let m: String = r.try_get("m").map_err(db_err)?;
        let s: String = r.try_get("s").map_err(db_err)?;
        let e: Option<String> = r.try_get("e").map_err(db_err)?;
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

impl<C: ContentStore> EvidenceRepository for SqlxRepo<C> {
    fn register(&mut self, evidence: &EvidenceRecord) -> Result<(), DomainError> {
        let (eid, xid, ch, uri) = (
            evidence.evidence_id.clone(),
            evidence.execution_id.clone(),
            evidence.content_hash.clone(),
            evidence.uri.clone(),
        );
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            sqlx::query("INSERT INTO evidence(evidence_id, execution_id, content_hash, uri) VALUES(?1,?2,?3,?4)")
                .bind(&eid).bind(&xid).bind(&ch).bind(&uri)
                .execute(&pool).await.map_err(db_err)?;
            Ok(())
        })
    }

    fn verify(&self, evidence_id: &str, content: &str) -> Result<bool, DomainError> {
        let eid = evidence_id.to_string();
        let pool = self.pool.clone();
        let stored = self.rt.block_on(async move {
            sqlx::query("SELECT content_hash AS h FROM evidence WHERE evidence_id=?1")
                .bind(&eid)
                .fetch_optional(&pool)
                .await
                .map_err(db_err)
        })?;
        let Some(r) = stored else {
            return Err(DomainError::new(
                ErrorCategory::NotFound,
                "EVIDENCE_NOT_FOUND",
                "证据未登记",
            ));
        };
        let h: String = r.try_get("h").map_err(db_err)?;
        Ok(h == sha256_hex(content))
    }

    fn list_for_execution(&self, execution_id: &str) -> Result<Vec<EvidenceRecord>, DomainError> {
        let xid = execution_id.to_string();
        let pool = self.pool.clone();
        let rows = self.rt.block_on(async move {
            sqlx::query("SELECT evidence_id AS e, content_hash AS h, uri AS u FROM evidence WHERE execution_id=?1")
                .bind(&xid).fetch_all(&pool).await.map_err(db_err)
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(EvidenceRecord {
                evidence_id: r.try_get("e").map_err(db_err)?,
                execution_id: execution_id.to_string(),
                content_hash: r.try_get("h").map_err(db_err)?,
                uri: r.try_get("u").map_err(db_err)?,
            });
        }
        Ok(out)
    }
}

impl<C: ContentStore> BackupRepository for SqlxRepo<C> {
    /// 一致性快照：`VACUUM INTO`（与 rusqlite 适配器同一机制，便于可比）。
    fn snapshot(&self, dest_dir: &Path) -> Result<String, DomainError> {
        std::fs::create_dir_all(dest_dir).map_err(|e| {
            DomainError::new(ErrorCategory::Dependency, "BACKUP_IO_FAILED", e.to_string())
        })?;
        let stamp = Uuid::now_v7().simple().to_string();
        let target = dest_dir.join(format!("snapshot-{stamp}.db"));
        let lit = target.to_string_lossy().replace('\'', "''");
        let pool = self.pool.clone();
        self.rt.block_on(async move {
            sqlx::query(&format!("VACUUM INTO '{lit}'"))
                .execute(&pool)
                .await
                .map_err(db_err)
        })?;
        Ok(target.to_string_lossy().into_owned())
    }
}

fn parse_uuid(s: &str) -> Uuid {
    Uuid::parse_str(s).unwrap_or_else(|_| Uuid::nil())
}

fn db_err(e: sqlx::Error) -> DomainError {
    DomainError::new(ErrorCategory::Dependency, "DB_ERROR", e.to_string())
}
