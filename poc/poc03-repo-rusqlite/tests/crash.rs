//! 真实崩溃注入（R-007 / ARCH-005 §6.2）：文件库 + FsContentStore，进程内 drop 模拟 T1 后 / T2 前崩溃，
//! 重开后按 revision_id + content_hash 幂等恢复。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::identity::ModelId;
use poc03_repo_port::{FsContentStore, ModelRepository, WriteState, sha256_hex};
use poc03_repo_rusqlite::{Pragma, RusqliteRepo};
use poc03_repo_testkit::build_model;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("poc03-crash-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const PRAGMA: Pragma = Pragma {
    journal_mode: "WAL",
    synchronous: "FULL",
    busy_timeout_ms: 5000,
};

#[test]
fn crash_after_t1_before_content_recovers_as_pending() {
    let dir = scratch("pending");
    let db = dir.join("repo.db");
    let content_dir = dir.join("content");
    let m = build_model(r#"{"elements":[{"id":"x","type":"Project"}]}"#);

    let rev;
    {
        let mut repo = RusqliteRepo::open(&db, PRAGMA, FsContentStore::new(&content_dir)).unwrap();
        rev = repo.prepare(&m).unwrap(); // T1 写入 PREPARED
        // 崩溃发生在内容提交（第 3 步）之前 → 无内容。
        drop(repo);
    }
    // 重开（等价进程重启）。
    let mut repo2 = RusqliteRepo::open(&db, PRAGMA, FsContentStore::new(&content_dir)).unwrap();
    let report = repo2.recover().unwrap();
    assert_eq!(report.pending_recovery, 1, "无内容中断应标记待恢复");
    assert_eq!(report.committed, 0);
    assert_eq!(
        repo2.revision_state(&rev).unwrap(),
        Some(WriteState::RecoveryRequired)
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn crash_after_content_before_t2_recovers_idempotently() {
    let dir = scratch("committed");
    let db = dir.join("repo.db");
    let content_dir = dir.join("content");
    let m = build_model(r#"{"elements":[{"id":"y","type":"Task","status":"todo"}]}"#);

    let rev;
    {
        let mut repo = RusqliteRepo::open(&db, PRAGMA, FsContentStore::new(&content_dir)).unwrap();
        rev = repo.prepare(&m).unwrap(); // T1
        repo.write_content(&m).unwrap(); // 第 3 步：内容已入不可变位置
        // 崩溃发生在 T2 提交之前。
        drop(repo);
    }
    let mut repo2 = RusqliteRepo::open(&db, PRAGMA, FsContentStore::new(&content_dir)).unwrap();
    let report = repo2.recover().unwrap();
    assert_eq!(report.committed, 1, "内容已就位的中断应被幂等续提交");
    assert_eq!(
        repo2.revision_state(&rev).unwrap(),
        Some(WriteState::Committed)
    );
    let loaded = repo2
        .load_committed(&m.model_id)
        .unwrap()
        .expect("恢复后可读");
    assert_eq!(loaded.content, m.content);
    // 幂等：再次 recover 不重复处理。
    assert_eq!(repo2.recover().unwrap().committed, 0);
    std::fs::remove_dir_all(&dir).ok();
}

/// 真实 SIGKILL 崩溃注入（比进程内 drop 更强：无 Drop、无 tx.commit、WAL 残留）。
/// `put_content=true` → 内容已在不可变位置 → 应幂等续提交；false → 应标记待恢复。
fn kill_between_phases(put_content: bool) {
    let tag = if put_content {
        "kill-committed"
    } else {
        "kill-pending"
    };
    let dir = scratch(tag);
    let db = dir.join("repo.db");
    let content_dir = dir.join("content");
    let marker = dir.join("prepared");
    let model_id = ModelId::new();

    let mut child: Child = Command::new(env!("CARGO_BIN_EXE_crash_prepare"))
        .env("POC03_DB", &db)
        .env("POC03_CONTENT", &content_dir)
        .env("POC03_MARKER", &marker)
        .env("POC03_MODEL", model_id.to_string())
        .env("POC03_PUT_CONTENT", if put_content { "1" } else { "0" })
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("spawn crash_prepare");

    // 有界等待子进程完成 T1（标记文件出现），避免时间竞态。
    let deadline = Instant::now() + Duration::from_secs(20);
    while !marker.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(marker.exists(), "子进程未在期限内完成 T1");
    let rev_text = std::fs::read_to_string(&marker).unwrap();

    // SIGKILL：进程立即终止，无清理（等价掉电/被 OOM kill）。
    child.kill().expect("kill");
    let status = child.wait().expect("wait");
    assert!(!status.success(), "被 SIGKILL 的进程不应以成功退出");

    // 重开（等价进程重启）：SQLite 自行回收 WAL 未提交帧，应用层按内容判定恢复。
    let mut repo = RusqliteRepo::open(&db, PRAGMA, FsContentStore::new(&content_dir)).unwrap();
    let report = repo.recover().unwrap();
    if put_content {
        assert_eq!(
            report.committed, 1,
            "内容已就位的 SIGKILL 中断应被幂等续提交"
        );
        assert_eq!(report.pending_recovery, 0);
        let loaded = repo.load_committed(&model_id).unwrap().expect("恢复后可读");
        assert_eq!(
            loaded.revision_id.to_string(),
            rev_text,
            "恢复的应是崩溃前那个修订"
        );
        assert_eq!(
            loaded.content_hash,
            sha256_hex(poc03_repo_rusqlite::CRASH_CONTENT)
        );
    } else {
        assert_eq!(
            report.pending_recovery, 1,
            "内容缺失的 SIGKILL 中断应标记待恢复"
        );
        assert_eq!(report.committed, 0, "绝不静默成功");
        assert_eq!(
            repo.revision_state(&parse_rev(&rev_text)).unwrap(),
            Some(WriteState::RecoveryRequired)
        );
        assert!(
            repo.load_committed(&model_id).unwrap().is_none(),
            "未提交不可读为正式版本"
        );
    }
    // 幂等：二次恢复不重复处理。
    assert_eq!(repo.recover().unwrap(), Default::default(), "恢复必须幂等");
    assert_eq!(
        repo.integrity_check().unwrap(),
        "ok",
        "SIGKILL 后库完整性应 ok"
    );
    std::fs::remove_dir_all(&dir).ok();
}

fn parse_rev(s: &str) -> poc01_domain_core::identity::RevisionId {
    poc01_domain_core::identity::RevisionId::from_uuid(uuid::Uuid::parse_str(s.trim()).unwrap())
}

#[test]
fn sigkill_after_content_before_t2_recovers_idempotently() {
    kill_between_phases(true);
}

#[test]
fn sigkill_after_t1_before_content_marks_pending_recovery() {
    kill_between_phases(false);
}
