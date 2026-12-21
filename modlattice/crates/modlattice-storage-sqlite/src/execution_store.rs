//! `ExecutionRepository` 与 `EvidenceRepository` 的 SQLite 实现
//! （MLT-IMPL-06 §4 表、§5；MLT-IMPL-07 §9.1、§11；MLT-IMPL-08 §10；ADR-010）。
//!
//! ## 终态锁定为什么落在适配器
//!
//! 端口只提供 `update_status`，不提供任意字段 update，因此「终态不可重新打开」只能由
//! 实现方保证。判定完全交给 [`modlattice_capability::ensure_transition`]——十一态与迁移表
//! 的唯一定义处在 capability（RISK-LEDGER R-1 禁止第四套词表），本模块不复制状态机。
//!
//! 另外用 `WHERE status = ?前值` 做**乐观并发**：读状态与写状态之间若被他人推进，
//! 影响行数归零即返回 `Conflict`，不会把已过期的迁移写进库。
//!
//! ## 幂等键冲突的语义
//!
//! IMPL-07 §9.1 要求「同键不同输入不得静默复用」。复用判定属执行器（要比较 `input_digest`），
//! 适配器只负责两件事：让同键重复插入不可能发生（部分唯一索引 + 前置判定），
//! 以及把「键已被占用」表达成可诊断的 `AlreadyExists`，而不是 SQL 约束串。

use modlattice_capability::{ExecutionFinalization, ExecutionStatus, HandlerId};
use modlattice_kernel::{
    ActorType, ContentDigest, CorrelationId, ExecutionId, TenantId, Timestamp,
};
use modlattice_repository::{
    AssetKind, ConflictKind, EvidenceRecord, EvidenceRepository, ExecutionFilter, ExecutionRecord,
    ExecutionRepository, ExecutionType, Page, PageOf, RepositoryError, RepositoryResult,
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::store::{
    SqliteStore, count_rows, detached_model_id, is_unique_violation, map_sql, read_actor_id,
    read_correlation_id, read_execution_id, read_optional_timestamp, read_project_id,
    read_timestamp, read_workspace_id, stamp, window, window_bounds,
};

/// 执行行的列序（与 `EXECUTION_COLUMNS` 严格一致）。
const EXECUTION_COLUMNS: &str = "execution_id, capability_id, capability_version, actor_id, \
    actor_type, workspace_id, project_id, correlation_id, started_at, completed_at, status, \
    error_code, input_digest, output_digest, idempotency_key, trace_context, \
    execution_type, parent_execution_id, handler_id, tenant_id";

/// 租户归属列的可信读取：空串（NULL）读作「0015 之前落库的无主遗留行」；
/// 非空但不合租户形状的列属于库内数据不可信，fail-closed 为完整性错误，
/// 不得当成无租户（那会把一条真实归属的行降级成「谁都能读」的遗留行）。
fn read_tenant(identity: &str, text: Option<&str>) -> RepositoryResult<Option<TenantId>> {
    let Some(raw) = text else {
        return Ok(None);
    };
    TenantId::parse(raw).map(Some).ok_or_else(|| {
        RepositoryError::integrity(
            AssetKind::Execution,
            identity.to_string(),
            format!("executions.tenant_id=\"{raw}\" 不符合租户形状，无法判定归属"),
        )
    })
}

/// 把一行执行记录读成 `ExecutionRecord`（列值不可解析即数据不可信）。
fn map_execution(cells: &[String]) -> RepositoryResult<ExecutionRecord> {
    let identity = &cells[0];
    Ok(ExecutionRecord {
        execution_id: read_execution_id("executions.execution_id", identity)?,
        capability_id: cells[1].clone(),
        capability_version: cells[2].clone(),
        actor_id: read_actor_id("executions.actor_id", &cells[3])?,
        actor_type: ActorType::parse(&cells[4]).ok_or_else(|| {
            RepositoryError::integrity(
                AssetKind::Execution,
                identity.clone(),
                format!("actor_type=\"{}\" 不在六类主体词表内", cells[4]),
            )
        })?,
        workspace_id: read_workspace_id("executions.workspace_id", &cells[5])?,
        project_id: if cells[6].is_empty() {
            None
        } else {
            Some(read_project_id("executions.project_id", &cells[6])?)
        },
        correlation_id: read_correlation_id("executions.correlation_id", &cells[7])?,
        started_at: read_timestamp(AssetKind::Execution, "executions.started_at", &cells[8])?,
        completed_at: read_optional_timestamp(
            AssetKind::Execution,
            "executions.completed_at",
            (!cells[9].is_empty()).then(|| cells[9].clone()),
        )?,
        status: ExecutionStatus::parse(&cells[10]).ok_or_else(|| {
            RepositoryError::integrity(
                AssetKind::Execution,
                identity.clone(),
                format!("status=\"{}\" 不在 ARCH-014 §8.1 十一态词表内", cells[10]),
            )
        })?,
        error_code: none_if_empty(&cells[11]),
        input_digest: optional_digest(
            AssetKind::Execution,
            "executions.input_digest",
            identity,
            &cells[12],
        )?,
        output_digest: optional_digest(
            AssetKind::Execution,
            "executions.output_digest",
            identity,
            &cells[13],
        )?,
        idempotency_key: none_if_empty(&cells[14]),
        trace_context: none_if_empty(&cells[15]),
        execution_type: ExecutionType::parse(&cells[16]).ok_or_else(|| {
            RepositoryError::integrity(
                AssetKind::Execution,
                identity.clone(),
                format!("未知 execution_type：{}", cells[16]),
            )
        })?,
        parent_execution_id: if cells[17].is_empty() {
            None
        } else {
            Some(read_execution_id(
                "executions.parent_execution_id",
                &cells[17],
            )?)
        },
        handler_id: none_if_empty(&cells[18]),
        tenant_id: read_tenant(identity, none_if_empty(&cells[19]).as_deref())?,
    })
}

fn none_if_empty(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_string())
}

/// 可选摘要列：空串表示「尚未产出」，非空但不可解析是完整性问题。
fn optional_digest(
    asset: AssetKind,
    column: &str,
    identity: &str,
    text: &str,
) -> RepositoryResult<Option<ContentDigest>> {
    if text.is_empty() {
        return Ok(None);
    }
    ContentDigest::from_hex(text).map(Some).map_err(|error| {
        RepositoryError::integrity(
            asset,
            identity.to_string(),
            format!("{column} 不可解析：{}", error.message),
        )
    })
}

fn digest_text(digest: Option<ContentDigest>) -> Option<String> {
    digest.map(|value| value.to_hex())
}

/// 执行行查询（一条身份）。
fn fetch_execution(
    conn: &Connection,
    sql: &str,
    id: &str,
) -> RepositoryResult<Option<ExecutionRecord>> {
    let cells = window(conn, sql, &[&id.to_string()])?;
    cells.first().map(|row| map_execution(row)).transpose()
}

impl ExecutionRepository for SqliteStore {
    fn insert(&self, record: &ExecutionRecord) -> RepositoryResult<()> {
        if record.is_terminal()
            && record.error_code.is_none()
            && record.status != ExecutionStatus::Succeeded
        {
            return Err(RepositoryError::integrity(
                AssetKind::Execution,
                record.execution_id.to_text(),
                "失败类终态必须留下稳定错误码（IMPL-07 §7.1「拒绝须记录原因」）",
            ));
        }
        let guard = self.conn()?;
        // 幂等键先判定再插入：让「同键已被占用」带着可诊断的身份返回，
        // 而不是把 SQLite 的部分唯一索引错误串抬到领域层。
        if let Some(key) = record.idempotency_key.as_deref() {
            let taken: Option<String> = guard
                .query_row(
                    "SELECT execution_id FROM executions WHERE idempotency_key = ?1",
                    params![key],
                    |row| row.get(0),
                )
                .optional()
                .map_err(map_sql)?;
            if let Some(existing) = taken {
                return Err(RepositoryError::already_exists(
                    AssetKind::Execution,
                    key.to_string(),
                    format!(
                        "幂等键已被执行 {existing} 占用，应先经 find_by_idempotency_key 判定复用"
                    ),
                ));
            }
        }
        guard
            .execute(
                "INSERT INTO executions(execution_id, capability_id, capability_version, actor_id, \
                    actor_type, workspace_id, project_id, correlation_id, started_at, completed_at, \
                    status, error_code, input_digest, output_digest, idempotency_key, trace_context, \
                    execution_type, parent_execution_id, handler_id, tenant_id) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
                params![
                    record.execution_id.to_text(),
                    record.capability_id,
                    record.capability_version,
                    record.actor_id.to_text(),
                    record.actor_type.as_str(),
                    record.workspace_id.to_text(),
                    record.project_id.map(|id| id.to_text()),
                    record.correlation_id.to_text(),
                    stamp(&record.started_at),
                    record.completed_at.map(|at| stamp(&at)),
                    record.status.as_str(),
                    record.error_code,
                    digest_text(record.input_digest),
                    digest_text(record.output_digest),
                    record.idempotency_key,
                    record.trace_context,
                    record.execution_type.as_str(),
                    record.parent_execution_id.map(|id| id.to_text()),
                    record.handler_id,
                    record.tenant_id.as_ref().map(|tenant| tenant.as_str()),
                ],
            )
            .map_err(|error| {
                if is_unique_violation(&error) {
                    return RepositoryError::already_exists(
                        AssetKind::Execution,
                        record.execution_id.to_text(),
                        "执行身份或幂等键唯一约束被触发".to_string(),
                    );
                }
                map_sql(error)
            })
            .map(|_| ())
    }

    fn update_status(
        &self,
        execution_id: ExecutionId,
        status: ExecutionStatus,
        error_code: Option<&str>,
        completed_at: Option<Timestamp>,
    ) -> RepositoryResult<()> {
        let guard = self.conn()?;
        let previous: Option<String> = guard
            .query_row(
                "SELECT status FROM executions WHERE execution_id = ?1",
                params![execution_id.to_text()],
                |row| row.get(0),
            )
            .optional()
            .map_err(map_sql)?;
        let text = previous.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Execution,
                execution_id.to_text(),
                "被推进的执行记录不存在".to_string(),
            )
        })?;
        let from = ExecutionStatus::parse(&text).ok_or_else(|| {
            RepositoryError::integrity(
                AssetKind::Execution,
                execution_id.to_text(),
                format!("status=\"{text}\" 不在十一态词表内"),
            )
        })?;
        // 状态机判定唯一入口：非法迁移（含终态改写）→ Conflict / EXECUTION_TERMINAL_LOCKED。
        // 诊断信息靠 `kind` 与稳定码承载（§13 七类的 `Conflict` 变体不设自由文本），
        // 调用方可由 `get()` 读到当前态、并自行比对其请求的目标态得到完整原因。
        //
        // 顺序要求：本判定**必须早于**下面的 completed_at 完整性检查。记录已进终态时，
        // 「你不能改写」才是真正的前提冲突；若先查完整性，调用方会收到
        // 「缺少 completed_at」这种把它引向补时间戳的误导结论（ADR-010 终态锁定）。
        if modlattice_capability::ensure_transition(from, status).is_err() {
            return Err(RepositoryError::conflict(
                detached_model_id(),
                None,
                None,
                ConflictKind::ExecutionState,
            ));
        }
        // 终态必须有完成时间（§11.1）：缺失属调用方契约违约，不得静默补一个当前时间。
        if status.is_terminal() && completed_at.is_none() {
            return Err(RepositoryError::integrity(
                AssetKind::Execution,
                execution_id.to_text(),
                "进入终态必须同时写入 completed_at（§11.1）",
            ));
        }
        let updated = guard
            .execute(
                "UPDATE executions SET status = ?1, error_code = ?2, completed_at = ?3 \
                 WHERE execution_id = ?4 AND status = ?5",
                params![
                    status.as_str(),
                    error_code,
                    completed_at.map(|at| stamp(&at)),
                    execution_id.to_text(),
                    text,
                ],
            )
            .map_err(map_sql)?;
        if updated != 1 {
            // 读状态与写状态之间被并发推进：本次迁移的前提已失效。
            return Err(RepositoryError::conflict(
                detached_model_id(),
                None,
                None,
                ConflictKind::ExecutionState,
            ));
        }
        Ok(())
    }

    fn advance_status(
        &self,
        execution_id: ExecutionId,
        expected_from: ExecutionStatus,
        status: ExecutionStatus,
    ) -> RepositoryResult<()> {
        if status.is_terminal() {
            return Err(RepositoryError::integrity(
                AssetKind::Execution,
                execution_id.to_text(),
                "终态必须使用原子提交",
            ));
        }
        let mut guard = self.conn()?;
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sql)?;
        require_transition(&tx, execution_id, expected_from, status)?;
        let changed = tx
            .execute(
                "UPDATE executions SET status = ?1 WHERE execution_id = ?2 AND status = ?3",
                params![
                    status.as_str(),
                    execution_id.to_text(),
                    expected_from.as_str()
                ],
            )
            .map_err(map_sql)?;
        if changed != 1 {
            return Err(state_conflict());
        }
        tx.commit().map_err(map_sql)
    }

    fn commit_finalization(
        &self,
        update: &ExecutionFinalization,
        output: Option<&serde_json::Value>,
        evidence: &[EvidenceRecord],
    ) -> RepositoryResult<()> {
        let invalid = |message: &str| {
            RepositoryError::integrity(
                AssetKind::Execution,
                update.execution_id.to_text(),
                message.to_string(),
            )
        };
        if !update.status.is_terminal() || update.completed_at.is_none() {
            return Err(invalid("原子终态提交必须包含终态及完成时间"));
        }
        if update.status == ExecutionStatus::Succeeded {
            if update.error_code.is_some()
                || output.is_none()
                || update.output_digest.is_none()
                || update.handler_id.is_none()
                || evidence.is_empty()
            {
                return Err(invalid(
                    "成功提交必须有输出正文、摘要、Handler 和证据且不能带错误",
                ));
            }
        } else if update
            .error_code
            .as_deref()
            .is_none_or(|code| code.trim().is_empty())
            || output.is_some()
            || update.output_digest.is_some()
        {
            return Err(invalid("失败类终态必须有错误码且不得携带成功输出"));
        }
        if let Some(handler) = update.handler_id.as_deref() {
            HandlerId::parse(handler).map_err(|error| invalid(&error.message))?;
        }
        // 文件内容先落地并回读；此时尚未持数据库连接，失败只能留下孤立内容。
        if let Some(value) = output {
            let text = modlattice_kernel::canonical::serialize(value)
                .map_err(|error| invalid(&error.message))?;
            let digest = ContentDigest::of_bytes(text.as_bytes());
            if update.output_digest != Some(digest) {
                return Err(invalid("输出摘要不匹配正文"));
            }
            self.content_dir().put(&digest, text.as_bytes())?;
            let loaded = self
                .content_dir()
                .get(&digest)?
                .ok_or_else(|| invalid("输出正文落地后不可回读"))?;
            if loaded != text.as_bytes() {
                return Err(invalid("输出正文回读不一致"));
            }
        }
        for proof in evidence {
            if proof.execution_id != update.execution_id {
                return Err(invalid("证据关联执行不一致"));
            }
            let bytes = self
                .content_dir()
                .get(&proof.content_digest)?
                .ok_or_else(|| invalid("证据内容不可回读"))?;
            if ContentDigest::of_bytes(&bytes) != proof.content_digest {
                return Err(invalid("证据内容摘要不一致"));
            }
        }
        let mut guard = self.conn()?;
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sql)?;
        require_transition(
            &tx,
            update.execution_id,
            update.expected_from,
            update.status,
        )?;
        let changed = tx
            .execute(
                "UPDATE executions SET status = ?1, completed_at = ?2, error_code = ?3, \
                output_digest = ?4, handler_id = ?5 WHERE execution_id = ?6 AND status = ?7",
                params![
                    update.status.as_str(),
                    update.completed_at.map(|at| stamp(&at)),
                    update.error_code,
                    digest_text(update.output_digest),
                    update.handler_id,
                    update.execution_id.to_text(),
                    update.expected_from.as_str()
                ],
            )
            .map_err(map_sql)?;
        if changed != 1 {
            return Err(state_conflict());
        }
        for proof in evidence {
            self.register_evidence(&tx, proof)?;
        }
        tx.commit().map_err(map_sql)
    }

    fn attach_output(
        &self,
        execution_id: ExecutionId,
        output_digest: ContentDigest,
    ) -> RepositoryResult<()> {
        let mut guard = self.conn()?;
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sql)?;
        let record = fetch_execution(
            &tx,
            &format!("SELECT {EXECUTION_COLUMNS} FROM executions WHERE execution_id = ?1"),
            &execution_id.to_text(),
        )?
        .ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Execution,
                execution_id.to_text(),
                "执行不存在".to_string(),
            )
        })?;
        if record.is_terminal() {
            return Err(state_conflict());
        }
        let updated = tx
            .execute(
                "UPDATE executions SET output_digest = ?1 WHERE execution_id = ?2",
                params![output_digest.to_hex(), execution_id.to_text()],
            )
            .map_err(map_sql)?;
        if updated == 0 {
            return Err(RepositoryError::not_found(
                AssetKind::Execution,
                execution_id.to_text(),
                "补齐输出摘要需要既有执行记录".to_string(),
            ));
        }
        tx.commit().map_err(map_sql)
    }

    fn get(&self, execution_id: ExecutionId) -> RepositoryResult<Option<ExecutionRecord>> {
        let guard = self.conn()?;
        fetch_execution(
            &guard,
            &format!("SELECT {EXECUTION_COLUMNS} FROM executions WHERE execution_id = ?1"),
            &execution_id.to_text(),
        )
    }

    fn find_by_idempotency_key(&self, key: &str) -> RepositoryResult<Option<ExecutionRecord>> {
        let guard = self.conn()?;
        fetch_execution(
            &guard,
            &format!("SELECT {EXECUTION_COLUMNS} FROM executions WHERE idempotency_key = ?1"),
            key,
        )
    }

    fn list_by_correlation(
        &self,
        correlation_id: CorrelationId,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>> {
        let guard = self.conn()?;
        let correlation = correlation_id.to_text();
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            &format!(
                "SELECT {EXECUTION_COLUMNS} FROM executions WHERE correlation_id = ?1 \
                 ORDER BY started_at ASC, execution_id ASC LIMIT ?2 OFFSET ?3"
            ),
            &[&correlation, &limit, &offset],
        )?;
        page_of(rows, page)
    }

    fn list_by_capability(
        &self,
        capability_id: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>> {
        let guard = self.conn()?;
        let capability = capability_id.to_string();
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            &format!(
                "SELECT {EXECUTION_COLUMNS} FROM executions WHERE capability_id = ?1 \
                 ORDER BY started_at DESC, execution_id ASC LIMIT ?2 OFFSET ?3"
            ),
            &[&capability, &limit, &offset],
        )?;
        page_of(rows, page)
    }

    fn list_unfinished(&self, page: Page) -> RepositoryResult<PageOf<ExecutionRecord>> {
        let guard = self.conn()?;
        let (limit, offset) = window_bounds(page);
        // 终态集合由词表判定，不在 SQL 里硬编码状态串（避免第四套词表在此重生）。
        let terminal: Vec<String> = ExecutionStatus::ALL
            .iter()
            .copied()
            .filter(|status| status.is_terminal())
            .map(|status| status.as_str().to_string())
            .collect();
        let placeholders: Vec<String> = (1..=terminal.len()).map(|n| format!("?{n}")).collect();
        let sql = format!(
            "SELECT {EXECUTION_COLUMNS} FROM executions WHERE status NOT IN ({}) \
             ORDER BY started_at ASC, execution_id ASC LIMIT ?{} OFFSET ?{}",
            placeholders.join(", "),
            terminal.len() + 1,
            terminal.len() + 2,
        );
        let mut args: Vec<&dyn rusqlite::ToSql> =
            terminal.iter().map(|t| t as &dyn rusqlite::ToSql).collect();
        let limit_ref = limit;
        let offset_ref = offset;
        args.push(&limit_ref);
        args.push(&offset_ref);
        let rows = window(&guard, &sql, &args)?;
        page_of(rows, page)
    }

    fn list_children(
        &self,
        parent: ExecutionId,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>> {
        let guard = self.conn()?;
        let parent_text = parent.to_text();
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            &format!(
                "SELECT {EXECUTION_COLUMNS} FROM executions WHERE parent_execution_id = ?1 \
                 ORDER BY started_at ASC, execution_id ASC LIMIT ?2 OFFSET ?3"
            ),
            &[&parent_text, &limit, &offset],
        )?;
        page_of(rows, page)
    }

    fn list_by_type(
        &self,
        exec_type: ExecutionType,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>> {
        let guard = self.conn()?;
        let type_text = exec_type.as_str().to_string();
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            &format!(
                "SELECT {EXECUTION_COLUMNS} FROM executions WHERE execution_type = ?1 \
                 ORDER BY started_at DESC, execution_id ASC LIMIT ?2 OFFSET ?3"
            ),
            &[&type_text, &limit, &offset],
        )?;
        page_of(rows, page)
    }

    fn list(
        &self,
        filter: &ExecutionFilter,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>> {
        let guard = self.conn()?;
        query_executions(&guard, filter, page, None)
    }

    fn get_scoped(
        &self,
        tenant: &TenantId,
        execution_id: ExecutionId,
    ) -> RepositoryResult<Option<ExecutionRecord>> {
        let guard = self.conn()?;
        // 归属与身份在同一条语句里判定：不把别人的行先读进进程再筛。
        let cells = window(
            &guard,
            &format!(
                "SELECT {EXECUTION_COLUMNS} FROM executions \
                 WHERE execution_id = ?1 AND tenant_id = ?2"
            ),
            &[&execution_id.to_text(), &tenant.as_str()],
        )?;
        cells.first().map(|row| map_execution(row)).transpose()
    }

    fn list_scoped(
        &self,
        tenant: &TenantId,
        filter: &ExecutionFilter,
        page: Page,
    ) -> RepositoryResult<PageOf<ExecutionRecord>> {
        let guard = self.conn()?;
        query_executions(&guard, filter, page, Some(tenant))
    }
}

/// `list`／`list_scoped` 的共用查询体：租户作用域在这里下推成 SQL 条件。
///
/// 独立成函数是为了让「是否施加作用域」只剩一个判定点：`Some(tenant)` 时
/// `tenant_id = ?1` 恒为首个条件，不存在忘记拼接的分支。
fn query_executions(
    conn: &Connection,
    filter: &ExecutionFilter,
    page: Page,
    tenant: Option<&TenantId>,
) -> RepositoryResult<PageOf<ExecutionRecord>> {
    // 两个作用域开关同时打开时无法确定唯一意图，fail-closed 而不是默默取交集。
    if filter.status.is_some() && filter.unfinished_only {
        return Err(RepositoryError::integrity(
            AssetKind::Execution,
            "executions.list",
            "status 与 unfinished_only 互斥，同时给出时拒绝推断调用方意图".to_string(),
        ));
    }
    let (limit, offset) = window_bounds(page);
    // 约束全部下推 SQL：单库无 RLS 兜底，取全量再内存筛等于把作用域交给调用方自觉。
    let mut clauses: Vec<String> = Vec::new();
    let mut owned: Vec<String> = Vec::new();
    let mut next = 1usize;
    // 租户作用域永远是首个条件（遗留 NULL 行因此自然不匹配任何租户）。
    if let Some(tenant) = tenant {
        clauses.push(format!("tenant_id = ?{next}"));
        owned.push(tenant.as_str().to_string());
        next += 1;
    }
    if let Some(capability) = filter.capability_id.as_ref() {
        clauses.push(format!("capability_id = ?{next}"));
        owned.push(capability.clone());
        next += 1;
    }
    if let Some(status) = filter.status {
        clauses.push(format!("status = ?{next}"));
        owned.push(status.as_str().to_string());
        next += 1;
    }
    if let Some(workspace) = filter.workspace_id.as_ref() {
        clauses.push(format!("workspace_id = ?{next}"));
        owned.push(workspace.to_text());
        next += 1;
    }
    if let Some(project) = filter.project_id.as_ref() {
        clauses.push(format!("project_id = ?{next}"));
        owned.push(project.to_text());
        next += 1;
    }
    if filter.unfinished_only {
        // 终态集合仍由词表判定，不在 SQL 里硬编码状态串（同 `list_unfinished`）。
        let terminal: Vec<String> = ExecutionStatus::ALL
            .iter()
            .copied()
            .filter(|status| status.is_terminal())
            .map(|status| status.as_str().to_string())
            .collect();
        let placeholders: Vec<String> = (0..terminal.len())
            .map(|i| format!("?{}", next + i))
            .collect();
        clauses.push(format!("status NOT IN ({})", placeholders.join(", ")));
        next += terminal.len();
        owned.extend(terminal);
    }
    let mut args: Vec<&dyn rusqlite::ToSql> = owned
        .iter()
        .map(|value| value as &dyn rusqlite::ToSql)
        .collect();
    args.push(&limit);
    args.push(&offset);
    let scope = if clauses.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", clauses.join(" AND "))
    };
    // 总数在同一组绑定参数上数出来（不用 offset + len 推算页码）。
    let total = count_rows(
        conn,
        &format!("SELECT COUNT(*) FROM executions{scope}"),
        &args[..args.len() - 2],
    )?;
    let rows = window(
        conn,
        &format!(
            "SELECT {EXECUTION_COLUMNS} FROM executions{scope} \
                 ORDER BY started_at DESC, execution_id ASC LIMIT ?{next} OFFSET ?{}",
            next + 1
        ),
        &args,
    )?;
    page_of(rows, page).map(|page| page.with_total(total))
}

fn state_conflict() -> RepositoryError {
    RepositoryError::conflict(
        detached_model_id(),
        None,
        None,
        ConflictKind::ExecutionState,
    )
}

/// 同一事务中读取和核对调用方的期望态，不采用重新读取后的状态替代 expected_from。
fn require_transition(
    conn: &Connection,
    id: ExecutionId,
    expected: ExecutionStatus,
    target: ExecutionStatus,
) -> RepositoryResult<()> {
    let current = fetch_execution(
        conn,
        &format!("SELECT {EXECUTION_COLUMNS} FROM executions WHERE execution_id = ?1"),
        &id.to_text(),
    )?
    .ok_or_else(|| {
        RepositoryError::not_found(AssetKind::Execution, id.to_text(), "执行不存在".to_string())
    })?;
    if current.status != expected
        || modlattice_capability::ensure_transition(expected, target).is_err()
    {
        return Err(state_conflict());
    }
    Ok(())
}

/// 原始行 → 领域记录 → 分页窗口。
fn page_of(rows: Vec<Vec<String>>, page: Page) -> RepositoryResult<PageOf<ExecutionRecord>> {
    let items = rows
        .iter()
        .map(|cells| map_execution(cells))
        .collect::<RepositoryResult<Vec<ExecutionRecord>>>()?;
    Ok(PageOf::from_window(items, page))
}

impl EvidenceRepository for SqliteStore {
    fn register(&self, evidence: &EvidenceRecord) -> RepositoryResult<()> {
        let guard = self.conn()?;
        self.register_evidence(&guard, evidence)
    }

    fn verify(&self, evidence_id: &str, bytes: &[u8]) -> RepositoryResult<bool> {
        let evidence = EvidenceRepository::get(self, evidence_id)?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Evidence,
                evidence_id.to_string(),
                "校验需要先有登记的证据".to_string(),
            )
        })?;
        Ok(ContentDigest::of_bytes(bytes) == evidence.content_digest)
    }

    fn get(&self, evidence_id: &str) -> RepositoryResult<Option<EvidenceRecord>> {
        let guard = self.conn()?;
        self.read_evidence(&guard, evidence_id)
    }

    fn list_for_execution(
        &self,
        execution_id: ExecutionId,
    ) -> RepositoryResult<Vec<EvidenceRecord>> {
        let guard = self.conn()?;
        let execution = execution_id.to_text();
        let rows = window(
            &guard,
            &format!(
                "SELECT {EVIDENCE_COLUMNS} FROM execution_evidence WHERE execution_id = ?1 ORDER BY evidence_id ASC"
            ),
            &[&execution],
        )?;
        rows.iter().map(|cells| map_evidence(cells)).collect()
    }

    fn list_for_model(
        &self,
        model_id: modlattice_kernel::ModelId,
        page: Page,
    ) -> RepositoryResult<PageOf<EvidenceRecord>> {
        let guard = self.conn()?;
        let subject = model_id.to_text();
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            &format!(
                "SELECT {EVIDENCE_COLUMNS} FROM execution_evidence WHERE subject_id = ?1 ORDER BY created_at DESC, evidence_id ASC LIMIT ?2 OFFSET ?3"
            ),
            &[&subject, &limit, &offset],
        )?;
        let items = rows
            .iter()
            .map(|cells| map_evidence(cells))
            .collect::<RepositoryResult<Vec<EvidenceRecord>>>()?;
        Ok(PageOf::from_window(items, page))
    }
}

impl SqliteStore {
    /// 在已有连接或事务中登记；原子终态提交不能重新取连接锁。
    fn register_evidence(
        &self,
        guard: &Connection,
        evidence: &EvidenceRecord,
    ) -> RepositoryResult<()> {
        let existing = self.read_evidence(guard, &evidence.evidence_id)?;
        if let Some(previous) = existing {
            // 证据不可改写：同内容重放 = 幂等成功，内容不符 = 拒绝。
            if previous == *evidence {
                return Ok(());
            }
            return Err(RepositoryError::already_exists(
                AssetKind::Evidence,
                evidence.evidence_id.clone(),
                "证据身份已存在且内容不符：既有证据不得被改写".to_string(),
            ));
        }
        guard
            .execute(
                "INSERT INTO execution_evidence(evidence_id, evidence_type, execution_id, \
                    subject_id, subject_revision_id, artifact_reference, content_digest, \
                    created_at, created_by) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    evidence.evidence_id,
                    evidence.evidence_type,
                    evidence.execution_id.to_text(),
                    evidence.subject_id,
                    evidence.subject_revision_id.map(|id| id.to_text()),
                    evidence.artifact_reference,
                    evidence.content_digest.to_hex(),
                    stamp(&evidence.created_at),
                    evidence.created_by.to_text(),
                ],
            )
            .map_err(|error| {
                if is_unique_violation(&error) {
                    // 并发同键登记：与前置判定同样以「不可改写」表述，调用方需自行读回比较。
                    return RepositoryError::already_exists(
                        AssetKind::Evidence,
                        evidence.evidence_id.clone(),
                        "证据身份已被并发登记".to_string(),
                    );
                }
                map_sql(error)
            })?;
        Ok(())
    }
}

/// 证据行查询（同一连接上，不取锁）。
const EVIDENCE_COLUMNS: &str = "evidence_id, evidence_type, execution_id, subject_id, \
    subject_revision_id, artifact_reference, content_digest, created_at, created_by";

impl SqliteStore {
    /// 在已持有的连接上读一条证据（`register` 的前置判定与 `get` 共用同一条路径）。
    fn read_evidence(
        &self,
        conn: &Connection,
        evidence_id: &str,
    ) -> RepositoryResult<Option<EvidenceRecord>> {
        let rows = window(
            conn,
            &format!("SELECT {EVIDENCE_COLUMNS} FROM execution_evidence WHERE evidence_id = ?1"),
            &[&evidence_id.to_string()],
        )?;
        rows.first().map(|cells| map_evidence(cells)).transpose()
    }
}

/// 证据行 → 领域记录。
fn map_evidence(cells: &[String]) -> RepositoryResult<EvidenceRecord> {
    let identity = &cells[0];
    let digest = ContentDigest::from_hex(&cells[6]).map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Evidence,
            identity.clone(),
            format!("证据摘要列不可解析：{}", error.message),
        )
    })?;
    Ok(EvidenceRecord {
        evidence_id: cells[0].clone(),
        evidence_type: cells[1].clone(),
        execution_id: read_execution_id("execution_evidence.execution_id", &cells[2])?,
        subject_id: cells[3].clone(),
        subject_revision_id: if cells[4].is_empty() {
            None
        } else {
            Some(read_revision_id_evidence(&cells[4])?)
        },
        artifact_reference: cells[5].clone(),
        content_digest: digest,
        created_at: read_timestamp(
            AssetKind::Evidence,
            "execution_evidence.created_at",
            &cells[7],
        )?,
        created_by: read_actor_id("execution_evidence.created_by", &cells[8])?,
    })
}

/// 证据可指向任意资产的修订，故此处只校验身份格式（不假设它属于某模型）。
fn read_revision_id_evidence(text: &str) -> RepositoryResult<modlattice_kernel::RevisionId> {
    modlattice_kernel::RevisionId::parse(text).map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Evidence,
            text.to_string(),
            format!("修订列不可解析：{}", error.message),
        )
    })
}
