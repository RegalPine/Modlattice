//! diesel 适配器跑同一套共享 conformance 套件（P0-0.4 可对比矩阵第三列）。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc03_repo_diesel::DieselRepo;
use poc03_repo_port::{BackupRepository, FsContentStore, MemContentStore, ModelRepository};
use poc03_repo_testkit::{build_model, run_conformance};
use std::path::PathBuf;

#[test]
fn diesel_passes_conformance() {
    let content = MemContentStore::new();
    let mut repo = DieselRepo::in_memory(content.clone()).expect("open");
    run_conformance(&mut repo, content);
}

#[test]
fn diesel_applies_pragmas_via_typed_options() {
    let dir = std::env::temp_dir().join(format!("poc03-diesel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let repo = DieselRepo::open(
        dir.join("repo.db"),
        "WAL",
        "NORMAL",
        FsContentStore::new(dir.join("content")),
    )
    .expect("open");
    assert_eq!(repo.journal_mode().to_lowercase(), "wal", "PRAGMA 未生效");
    assert_eq!(repo.integrity_check().unwrap(), "ok");

    // 写入 + 快照 + 从快照重开（备份/恢复维度）。
    let mut repo = repo;
    let m = build_model(r#"{"elements":[{"id":"d1","type":"Project"}]}"#);
    let rev = repo.write_model(&m, None).unwrap();
    let snap = repo.snapshot(&dir.join("snaps")).unwrap();
    drop(repo);

    let restored: PathBuf = dir.join("restored.db");
    std::fs::copy(&snap, &restored).unwrap();
    let r2 = DieselRepo::open(
        &restored,
        "WAL",
        "NORMAL",
        FsContentStore::new(dir.join("content")),
    )
    .unwrap();
    let loaded = r2.load_committed(&m.model_id).unwrap().expect("恢复后可读");
    assert_eq!(loaded.revision_id, rev);
    assert_eq!(loaded.content_hash, m.content_hash);
    assert_eq!(
        poc03_repo_diesel::count_by_state(&r2, "COMMITTED").unwrap(),
        1
    );
    std::fs::remove_dir_all(&dir).ok();
}
