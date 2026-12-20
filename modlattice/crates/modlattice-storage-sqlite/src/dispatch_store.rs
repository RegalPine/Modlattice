//! `DispatchRepository` 的 SQLite 实现（完整 P0 收口 B08 §1／§2／§4）。
//!
//! 队列位状态（QUEUED/CLAIMED/COMPLETED）与执行十一态**分离**：本模块只管「谁负责跑、
//! 是否领取」，执行生命周期仍由 `execution_store` 承接。领取用 `WHERE state='QUEUED'` 的
//! 更新行数做 CAS——并发下只有一方拿到同一行，与 `executions` 乐观并发同律。

use modlattice_kernel::{ContentDigest, ExecutionId, TenantId};
use modlattice_repository::{
    AssetKind, ConflictKind, ContentStore, DispatchRepository, DispatchState, DispatchTask,
    RepositoryError, RepositoryResult,
};
use rusqlite::{TransactionBehavior, params};

use crate::store::{
    SqliteStore, detached_model_id, is_unique_violation, map_sql, read_execution_id,
    read_timestamp, stamp, window,
};

/// `dispatch_queue` 列序（与 INSERT/SELECT 严格对应）。
const DISPATCH_COLUMNS: &str = "execution_id, capability_id, capability_version, tenant_id, \
    input_ref, input_digest, enqueued_at, state";

fn parse_state(text: &str, identity: &str) -> RepositoryResult<DispatchState> {
    DispatchState::parse(text).ok_or_else(|| {
        RepositoryError::integrity(
            AssetKind::Execution,
            identity.to_string(),
            format!("派发队列状态 \"{text}\" 不在词表内"),
        )
    })
}

fn parse_tenant(text: &str) -> RepositoryResult<TenantId> {
    TenantId::parse(text).ok_or_else(|| {
        RepositoryError::integrity(
            AssetKind::Execution,
            "tenant_id",
            format!("租户标识 \"{text}\" 不是合法形状"),
        )
    })
}

/// 从一行重建 `DispatchTask`（cells 顺序与 `DISPATCH_COLUMNS` 一致）。
fn read_task(cells: &[String]) -> RepositoryResult<DispatchTask> {
    Ok(DispatchTask {
        execution_id: read_execution_id("dispatch_queue.execution_id", &cells[0])?,
        capability_id: cells[1].clone(),
        capability_version: cells[2].clone(),
        tenant_id: parse_tenant(&cells[3])?,
        input_ref: cells[4].clone(),
        input_digest: cells[5].clone(),
        enqueued_at: read_timestamp(AssetKind::Execution, "enqueued_at", &cells[6])?,
        state: parse_state(&cells[7], &cells[0])?,
    })
}

fn fetch_task(
    guard: &rusqlite::Connection,
    execution_id: ExecutionId,
) -> RepositoryResult<Option<DispatchTask>> {
    let sql = format!("SELECT {DISPATCH_COLUMNS} FROM dispatch_queue WHERE execution_id = ?1");
    let rows = window(guard, &sql, &[&execution_id.to_text()])?;
    rows.first().map(|c| read_task(c)).transpose()
}

impl DispatchRepository for SqliteStore {
    fn enqueue(&self, task: &DispatchTask) -> RepositoryResult<DispatchTask> {
        let guard = self.conn()?;
        // 幂等：同 execution_id 已存在 → 内容一致返回既有行，不一致报身份复用。
        if let Some(existing) = fetch_task(&guard, task.execution_id)? {
            if existing.input_digest == task.input_digest
                && existing.tenant_id == task.tenant_id
                && existing.capability_id == task.capability_id
            {
                return Ok(existing);
            }
            return Err(RepositoryError::already_exists(
                AssetKind::Execution,
                task.execution_id.to_text(),
                "派发队列已存在同身份但输入/租户/能力不一致的记录，拒绝静默覆盖",
            ));
        }
        guard
            .execute(
                "INSERT INTO dispatch_queue (execution_id, capability_id, capability_version, \
                 tenant_id, input_ref, input_digest, enqueued_at, state) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    task.execution_id.to_text(),
                    task.capability_id,
                    task.capability_version,
                    task.tenant_id.as_str(),
                    task.input_ref,
                    task.input_digest,
                    stamp(&task.enqueued_at),
                    task.state.as_str(),
                ],
            )
            .map_err(|error| {
                if is_unique_violation(&error) {
                    RepositoryError::already_exists(
                        AssetKind::Execution,
                        task.execution_id.to_text(),
                        "并发方已抢先入队同一执行".to_string(),
                    )
                } else {
                    map_sql(error)
                }
            })?;
        fetch_task(&guard, task.execution_id)?
            .ok_or_else(|| RepositoryError::storage("入队后无法读回派发任务"))
    }

    fn claim_next(&self) -> RepositoryResult<Option<DispatchTask>> {
        let mut guard = self.conn()?;
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sql)?;
        let rows = window(
            &tx,
            &format!(
                "SELECT {DISPATCH_COLUMNS} FROM dispatch_queue WHERE state = 'QUEUED' \
                 ORDER BY enqueued_at ASC, execution_id ASC LIMIT 1"
            ),
            &[],
        )?;
        let Some(candidate) = rows.first().cloned() else {
            tx.commit().map_err(map_sql)?;
            return Ok(None);
        };
        let execution_id = candidate[0].clone();
        let changed = tx
            .execute(
                "UPDATE dispatch_queue SET state = 'CLAIMED' \
                 WHERE execution_id = ?1 AND state = 'QUEUED'",
                params![execution_id],
            )
            .map_err(map_sql)?;
        if changed != 1 {
            // 读队与领取之间被并发方抢先：本次领取前提失效，交回空（调用方下一轮重试）。
            tx.commit().map_err(map_sql)?;
            return Ok(None);
        }
        tx.commit().map_err(map_sql)?;
        // `candidate` 是 UPDATE 前的快照（state 仍为 QUEUED）；既然 CAS 已把它置为 CLAIMED，
        // 返回体必须反映领取后的真实态，否则调用方会误以为仍在排队。
        let mut claimed = read_task(&candidate)?;
        claimed.state = DispatchState::Claimed;
        Ok(Some(claimed))
    }

    fn list_queued(&self) -> RepositoryResult<Vec<DispatchTask>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!(
                "SELECT {DISPATCH_COLUMNS} FROM dispatch_queue \
                 WHERE state IN ('QUEUED', 'CLAIMED') \
                 ORDER BY enqueued_at ASC, execution_id ASC"
            ),
            &[],
        )?;
        rows.iter().map(|c| read_task(c)).collect()
    }

    fn count_queued(&self) -> RepositoryResult<usize> {
        let guard = self.conn()?;
        let count = guard
            .query_row(
                "SELECT COUNT(*) FROM dispatch_queue WHERE state IN ('QUEUED', 'CLAIMED')",
                [],
                |row| row.get::<_, i64>(0),
            )
            .map_err(map_sql)?;
        Ok(count.max(0) as usize)
    }

    fn count_in_flight_for_tenant(&self, tenant_id: &TenantId) -> RepositoryResult<usize> {
        let guard = self.conn()?;
        let count = guard
            .query_row(
                "SELECT COUNT(*) FROM dispatch_queue \
                 WHERE tenant_id = ?1 AND state IN ('QUEUED', 'CLAIMED')",
                params![tenant_id.as_str()],
                |row| row.get::<_, i64>(0),
            )
            .map_err(map_sql)?;
        Ok(count.max(0) as usize)
    }

    fn mark_completed(&self, execution_id: ExecutionId) -> RepositoryResult<()> {
        let guard = self.conn()?;
        let changed = guard
            .execute(
                "UPDATE dispatch_queue SET state = 'COMPLETED' \
                 WHERE execution_id = ?1 AND state = 'CLAIMED'",
                params![execution_id.to_text()],
            )
            .map_err(map_sql)?;
        if changed == 1 {
            return Ok(());
        }
        // 非 CLAIMED 来源：要么记录不存在，要么跳过领取直接终结——都属派发链路异常。
        match fetch_task(&guard, execution_id)? {
            None => Err(RepositoryError::not_found(
                AssetKind::Execution,
                execution_id.to_text(),
                "标记完成时派发记录不存在",
            )),
            Some(task) if task.state == DispatchState::Completed => Ok(()), // 幂等
            Some(_) => Err(RepositoryError::conflict(
                detached_model_id(),
                None,
                None,
                ConflictKind::ExecutionState,
            )),
        }
    }

    fn requeue_claimed(&self) -> RepositoryResult<usize> {
        let guard = self.conn()?;
        let changed = guard
            .execute(
                "UPDATE dispatch_queue SET state = 'QUEUED' WHERE state = 'CLAIMED'",
                [],
            )
            .map_err(map_sql)?;
        Ok(changed)
    }

    fn cancel(&self, execution_id: ExecutionId) -> RepositoryResult<bool> {
        let guard = self.conn()?;
        // 只退休尚未领取的 QUEUED；已被领取（CLAIMED）的行不能在这里取消——
        // 那属执行状态机职责（B08 §4：RUNNING 取消走 CANCEL_REQUESTED）。
        let changed = guard
            .execute(
                "UPDATE dispatch_queue SET state = 'CANCELLED' \
                 WHERE execution_id = ?1 AND state = 'QUEUED'",
                params![execution_id.to_text()],
            )
            .map_err(map_sql)?;
        if changed == 1 {
            return Ok(true);
        }
        // 未命中 QUEUED：区分「记录不存在」与「已被领取/已终结（无需再退休）」。
        match fetch_task(&guard, execution_id)? {
            None => Err(RepositoryError::not_found(
                AssetKind::Execution,
                execution_id.to_text(),
                "取消时派发记录不存在",
            )),
            // 已领取、已完成或已取消 → 幂等返回 false（本次未退休任何排队行）。
            Some(_) => Ok(false),
        }
    }
}

// B08 §2：受控内容存储保存派发任务的重启所需正文。`SqliteStore` 委托其内联的
// `ContentDir`（内容寻址、tmp→rename 原子落地），使 `Arc<SqliteStore>` 可直接作为
// `Arc<dyn ContentStore>` 注入 Dispatcher——原始输入不落 executions／日志，只落此内容目录。
impl ContentStore for SqliteStore {
    fn put(&self, digest: &ContentDigest, bytes: &[u8]) -> RepositoryResult<()> {
        self.content_dir().put(digest, bytes)
    }

    fn get(&self, digest: &ContentDigest) -> RepositoryResult<Option<Vec<u8>>> {
        self.content_dir().get(digest)
    }

    fn exists(&self, digest: &ContentDigest) -> RepositoryResult<bool> {
        Ok(self.content_dir().exists(digest))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::Timestamp;

    fn temp_store() -> SqliteStore {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "modlattice-dispatch-store-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            serial
        ));
        SqliteStore::open(&dir).unwrap()
    }

    fn task(tenant: &str) -> DispatchTask {
        DispatchTask {
            execution_id: ExecutionId::generate(),
            capability_id: "generation.run".into(),
            capability_version: "1.0.0".into(),
            tenant_id: TenantId::parse(tenant).unwrap(),
            input_ref: "a".repeat(64),
            input_digest: "a".repeat(64),
            enqueued_at: Timestamp::now_utc(),
            state: DispatchState::Queued,
        }
    }

    #[test]
    fn enqueue_and_claim_roundtrip() {
        let store = temp_store();
        let item = task("acme");
        let saved = store.enqueue(&item).unwrap();
        assert_eq!(saved.execution_id, item.execution_id);
        assert_eq!(saved.state, DispatchState::Queued);

        let claimed = store.claim_next().unwrap().expect("应领到刚入队的任务");
        assert_eq!(claimed.execution_id, item.execution_id);
        assert_eq!(claimed.state, DispatchState::Claimed);
        // 队列只剩这一条且已 CLAIMED → 再领取为空。
        assert!(store.claim_next().unwrap().is_none());

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn enqueue_is_idempotent_on_identity() {
        let store = temp_store();
        let item = task("acme");
        store.enqueue(&item).unwrap();
        // 同身份、同内容重放 → 幂等返回既有行，不产生第二条。
        let again = store.enqueue(&item).unwrap();
        assert_eq!(again.execution_id, item.execution_id);
        assert_eq!(store.count_queued().unwrap(), 1);

        // 同身份、不同摘要 → 拒绝静默覆盖。
        let conflict = DispatchTask {
            input_digest: "b".repeat(64),
            ..item.clone()
        };
        let err = store.enqueue(&conflict).expect_err("身份复用必须报已存在");
        assert_eq!(err.as_str(), "AlreadyExists");

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn claim_reserves_fifo_order() {
        let store = temp_store();
        let mut first = task("acme");
        first.enqueued_at = Timestamp::from_unix_nanos(1_700_000_000_000_000_000).unwrap();
        let mut second = task("acme");
        second.enqueued_at = Timestamp::from_unix_nanos(1_800_000_000_000_000_000).unwrap();
        // 先写 second 再写 first：领取必须按 enqueued_at 升序，而非写入序。
        store.enqueue(&second).unwrap();
        store.enqueue(&first).unwrap();
        let claimed = store.claim_next().unwrap().unwrap();
        assert_eq!(claimed.execution_id, first.execution_id);

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn counts_bucket_by_tenant_and_state() {
        let store = temp_store();
        let acme = task("acme");
        let globex = task("globex");
        store.enqueue(&acme).unwrap();
        store.enqueue(&globex).unwrap();
        assert_eq!(store.count_queued().unwrap(), 2);
        assert_eq!(
            store.count_in_flight_for_tenant(&acme.tenant_id).unwrap(),
            1
        );

        // 领取 acme → 仍是未完成，租户计数不变；完成 → 掉出统计。
        store.claim_next().unwrap();
        store.mark_completed(acme.execution_id).unwrap();
        assert_eq!(store.count_queued().unwrap(), 1);
        assert_eq!(
            store.count_in_flight_for_tenant(&acme.tenant_id).unwrap(),
            0
        );

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn mark_completed_requires_prior_claim() {
        let store = temp_store();
        let item = task("acme");
        store.enqueue(&item).unwrap();
        // 未领取直接完成 → 冲突（掩盖派发链路断裂）。
        let err = store
            .mark_completed(item.execution_id)
            .expect_err("QUEUED 直接完成必须冲突");
        assert_eq!(err.as_str(), "Conflict");

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn requeue_claimed_recovers_interrupted_work() {
        let store = temp_store();
        let a = task("acme");
        let b = task("acme");
        store.enqueue(&a).unwrap();
        store.enqueue(&b).unwrap();
        // 领取两条后模拟崩溃：两条停在 CLAIMED。
        store.claim_next().unwrap().unwrap();
        store.claim_next().unwrap().unwrap();
        assert!(store.claim_next().unwrap().is_none());
        // 恢复：CLAIMED→QUEUED，可再次领取。
        assert_eq!(store.requeue_claimed().unwrap(), 2);
        let reclaimed = store.claim_next().unwrap().expect("恢复后应能重新领取");
        assert_eq!(reclaimed.state, DispatchState::Claimed);

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn cancel_retires_queued_but_not_claimed() {
        let store = temp_store();
        // 两条：to_claim 入队更早（会被先领取停在 CLAIMED），queued 更晚（保持 QUEUED）。
        let mut to_claim = task("acme");
        to_claim.enqueued_at = Timestamp::from_unix_nanos(1_700_000_000_000_000_000).unwrap();
        let mut queued = task("acme");
        queued.enqueued_at = Timestamp::from_unix_nanos(1_800_000_000_000_000_000).unwrap();
        store.enqueue(&to_claim).unwrap();
        store.enqueue(&queued).unwrap();
        // 领取最早的一条 → 停在 CLAIMED。
        let claimed = store.claim_next().unwrap().unwrap();
        assert_eq!(claimed.execution_id, to_claim.execution_id);

        // 取消尚未领取的 queued → 退休成功。
        assert!(store.cancel(queued.execution_id).unwrap());
        // 再取消同一条（已 CANCELLED）→ 幂等返回 false。
        assert!(!store.cancel(queued.execution_id).unwrap());
        // 取消已被领取的一条 → false（派发已接手，须走执行状态机）。
        assert!(!store.cancel(to_claim.execution_id).unwrap());
        // 取消不存在的记录 → NotFound。
        let err = store
            .cancel(ExecutionId::generate())
            .expect_err("不存在应报 NotFound");
        assert_eq!(err.as_str(), "NotFound");

        // CANCELLED 行不会被恢复回队（只回队 CLAIMED）。
        assert_eq!(store.requeue_claimed().unwrap(), 1);
        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }
}
