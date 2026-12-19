//! 并发写入 TPS / SQLITE_BUSY 重试 / 乐观并发争用（MLT-02-04 §4.1 写入 P95≤1s 的相对证据）。
//! WAL + busy_timeout 允许并发写者串行化（SQLITE_BUSY 自动重试），无需应用层显式退避。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::identity::ModelId;
use poc03_repo_port::{FsContentStore, ModelRepository};
use poc03_repo_rusqlite::{CRASH_CONTENT, Pragma, RusqliteRepo};
use poc03_repo_testkit::build_model;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

static PRAGMA: Pragma = Pragma {
    journal_mode: "WAL",
    synchronous: "NORMAL",
    busy_timeout_ms: 10000,
};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("poc03-conc-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn repo(db: &PathBuf, content: &PathBuf) -> RusqliteRepo<FsContentStore> {
    RusqliteRepo::open(db, PRAGMA, FsContentStore::new(content)).unwrap()
}

#[test]
fn concurrent_distinct_writes_succeed_under_wal() {
    let dir = scratch("distinct");
    let db = dir.join("repo.db");
    let content = dir.join("content");

    // 主线程先建库（schema + WAL），把工作留给并发写者，避免“建库竞态”混入测量。
    drop(repo(&db, &content));

    let writers = 4usize;
    let per = 25usize;
    let ok = Arc::new(AtomicUsize::new(0));
    let busy = Arc::new(AtomicUsize::new(0));
    let start = Instant::now();

    let handles: Vec<_> = (0..writers)
        .map(|w| {
            let db = db.clone();
            let content = content.clone();
            let ok = ok.clone();
            let busy = busy.clone();
            std::thread::spawn(move || {
                let mut r = repo(&db, &content);
                let mut written = Vec::with_capacity(per);
                for i in 0..per {
                    let m = build_model(&format!(
                        r#"{{"elements":[{{"id":"w{w}-{i}","type":"Project"}}]}}"#
                    ));
                    // busy_timeout 内置重试：一次写成功即计一次；未抛 SQLITE_BUSY 则 busy 计数保持 0。
                    match r.write_model(&m, None) {
                        Ok(_) => {
                            ok.fetch_add(1, Ordering::Relaxed);
                            written.push((m.model_id.clone(), m.content_hash.clone()));
                        }
                        Err(e) => {
                            if e.message.contains("database is locked") {
                                busy.fetch_add(1, Ordering::Relaxed);
                            }
                            panic!("WAL + busy_timeout 下不应上抛 SQLITE_BUSY: {e}");
                        }
                    }
                }
                written
            })
        })
        .collect();
    let mut written = Vec::new();
    for h in handles {
        written.extend(h.join().unwrap());
    }

    let elapsed = start.elapsed();
    let total = writers * per;
    assert_eq!(
        ok.load(Ordering::Relaxed),
        total,
        "全部并发写入应成功（busy_timeout 吸收 SQLITE_BUSY）"
    );
    assert_eq!(
        busy.load(Ordering::Relaxed),
        0,
        "busy_timeout 应吸收全部 SQLITE_BUSY"
    );

    // 读回验证一致性：每条并发写入都可取回且内容摘要一致（无丢失、无串写）。
    let verifier = repo(&db, &content);
    assert!(verifier.detect_inconsistency().unwrap().is_empty());
    assert_eq!(written.len(), total);
    for (id, hash) in &written {
        let loaded = verifier
            .load_committed(id)
            .unwrap()
            .unwrap_or_else(|| panic!("并发写入后 {id} 不可读"));
        assert_eq!(&loaded.content_hash, hash, "读回摘要与写入摘要不一致");
    }
    // 简单 TPS 打印（PoC 证据，非断言绝对 SLA）。
    eprintln!(
        "[poc03] concurrent writes: {total} ops in {:?} → ~{:.0} TPS (SQLITE_BUSY 上抛 {})",
        elapsed,
        total as f64 / elapsed.as_secs_f64(),
        busy.load(Ordering::Relaxed)
    );
    std::fs::remove_dir_all(&dir).ok();
}

/// PRAGMA 矩阵第三维（busy_timeout）的**确定性**对照：人为占用写锁，
/// 测量 `busy_timeout=0` 与 `busy_timeout=300` 下同一写入的上抛延迟。
/// 目的：证明上一测试的「SQLITE_BUSY 上抛 0」来自 busy_timeout 吸收，而非争用不存在。
#[test]
fn busy_timeout_controls_lock_waiting() {
    let dir = scratch("busywait");
    let db = dir.join("repo.db");
    let content = dir.join("content");
    // 先以充足超时建库（schema + WAL 一次性完成）。
    drop(repo(&db, &content));

    // 外部持锁者：裸连接占住 RESERVED，直到本测试结束才释放。
    let blocker = rusqlite::Connection::open(&db).unwrap();
    blocker.execute_batch("BEGIN IMMEDIATE").unwrap();

    let atemp = |ms: u32| Pragma {
        journal_mode: "WAL",
        synchronous: "NORMAL",
        busy_timeout_ms: ms,
    };

    // busy_timeout=0：应几乎立即上抛 SQLITE_BUSY。
    let mut r0 = RusqliteRepo::open(&db, atemp(0), FsContentStore::new(dir.join("c0"))).unwrap();
    let t0 = Instant::now();
    let err0 = r0
        .write_model(&build_model(CRASH_CONTENT), None)
        .expect_err("写锁被占，busy_timeout=0 应失败");
    let quick = t0.elapsed();
    assert!(
        err0.message.contains("database is locked"),
        "预期 SQLITE_BUSY，实际: {err0}"
    );
    assert!(
        quick < std::time::Duration::from_millis(250),
        "busy_timeout=0 不应等待，实际 {quick:?}"
    );

    // busy_timeout=300：同一失败前先等待（验证 PRAGMA 确实生效）。
    let mut r1 = RusqliteRepo::open(&db, atemp(300), FsContentStore::new(dir.join("c1"))).unwrap();
    let t1 = Instant::now();
    let err1 = r1
        .write_model(&build_model(CRASH_CONTENT), None)
        .expect_err("写锁仍被占，应超时失败");
    let waited = t1.elapsed();
    assert!(
        err1.message.contains("database is locked"),
        "预期 SQLITE_BUSY，实际: {err1}"
    );
    assert!(
        waited >= std::time::Duration::from_millis(250),
        "busy_timeout=300 应等待至超时，实际仅 {waited:?}"
    );

    drop(blocker);
    eprintln!("[poc03-busy] busy_timeout=0 → {quick:?}; =300 → {waited:?}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn optimistic_contention_has_no_lost_update() {
    let dir = scratch("contention");
    let db = dir.join("repo.db");
    let content = dir.join("content");

    // 单一 model_id，多线程带 expected 追加，冲突必须被识别（无静默覆盖）。
    let shared_model = ModelId::new();
    let seed = build_model(r#"{"elements":[{"id":"s0","type":"Project"}]}"#);
    let mut seed = seed;
    seed.model_id = shared_model.clone();
    let mut r0 = repo(&db, &content);
    let r_initial = r0.write_model(&seed, None).unwrap();

    let contenders = 6usize;
    let committed = Arc::new(AtomicUsize::new(0));
    let conflicts = Arc::new(AtomicUsize::new(0));

    let handles: Vec<_> = (0..contenders)
        .map(|c| {
            let db = db.clone();
            let content = content.clone();
            let initial = r_initial.clone();
            let target = shared_model.clone();
            let committed = committed.clone();
            let conflicts = conflicts.clone();
            std::thread::spawn(move || {
                let mut r = repo(&db, &content);
                // 争用同一 model_id 的同一期望修订（否则不构成 CAS 竞争）。
                let mut m = build_model(&format!(
                    r#"{{"elements":[{{"id":"c{c}","type":"Project"}}]}}"#
                ));
                m.model_id = target;
                let rev = r.prepare(&m).unwrap();
                r.write_content(&m).unwrap();
                // 以初始修订为期望做 CAS；只有一个能成功，其余应判冲突。
                match r.commit(&rev, Some(&initial)) {
                    Ok(_) => committed.fetch_add(1, Ordering::SeqCst),
                    Err(e) if e.category == poc01_domain_core::error::ErrorCategory::Conflict => {
                        conflicts.fetch_add(1, Ordering::SeqCst)
                    }
                    Err(e) => panic!("非冲突错误: {e}"),
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }

    eprintln!(
        "[poc03-contention] committed={} conflicts={}",
        committed.load(Ordering::SeqCst),
        conflicts.load(Ordering::SeqCst)
    );
    assert_eq!(
        committed.load(Ordering::SeqCst),
        1,
        "同一期望仅一个 CAS 成功"
    );
    assert_eq!(
        conflicts.load(Ordering::SeqCst),
        contenders - 1,
        "其余必须识别为冲突（无丢失更新）"
    );
    std::fs::remove_dir_all(&dir).ok();
}
