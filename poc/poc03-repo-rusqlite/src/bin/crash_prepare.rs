//! 崩溃注入子进程：完成 T1（可选第 3 步内容提交）后停在 T2 之前，等待父进程 SIGKILL。
//!
//! 用途：`tests/crash.rs` 以**真实进程终止**（SIGKILL，无 Drop、无 tx.commit）验证
//! ARCH-005 §6.2 两阶段协议在中断后按 `revision_id + content_hash` 幂等恢复（R-007）。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::identity::{ModelId, SchemaId};
use poc03_repo_port::{FsContentStore, ModelRepository, NewModel, sha256_hex};
use poc03_repo_rusqlite::{CRASH_CONTENT, Pragma, RusqliteRepo};
use std::time::Duration;
use uuid::Uuid;

const PRAGMA: Pragma = Pragma {
    journal_mode: "WAL",
    synchronous: "FULL",
    busy_timeout_ms: 5000,
};

fn main() {
    let db = std::env::var("POC03_DB").expect("POC03_DB");
    let content_dir = std::env::var("POC03_CONTENT").expect("POC03_CONTENT");
    let marker = std::env::var("POC03_MARKER").expect("POC03_MARKER");
    let model_id =
        Uuid::parse_str(&std::env::var("POC03_MODEL").expect("POC03_MODEL")).expect("uuid");
    let put_content = std::env::var("POC03_PUT_CONTENT")
        .map(|v| v == "1")
        .unwrap_or(false);

    let mut repo =
        RusqliteRepo::open(&db, PRAGMA, FsContentStore::new(&content_dir)).expect("open");
    let model = NewModel {
        model_id: ModelId::from_uuid(model_id),
        schema_id: SchemaId::new(),
        schema_version: 1,
        content: CRASH_CONTENT.to_string(),
        content_hash: sha256_hex(CRASH_CONTENT),
    };

    // T1：写入 PREPARED 修订并事务提交（这一步必须在 kill 前持久化）。
    let rev = repo.prepare(&model).expect("prepare");
    if put_content {
        repo.write_content(&model).expect("content");
    }
    std::fs::write(&marker, rev.to_string()).expect("marker");

    // 停在「内容已就位/未就位，T2 未执行」的窗口，等待被 SIGKILL。
    loop {
        std::thread::sleep(Duration::from_millis(50));
    }
}
