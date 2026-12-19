//! rusqlite 适配器跑共享 conformance 套件（P0-0.4 可对比矩阵来源之一）。

use poc03_repo_port::MemContentStore;
use poc03_repo_rusqlite::{Pragma, RusqliteRepo};
use poc03_repo_testkit::run_conformance;

const PRAGMA: Pragma = Pragma {
    journal_mode: "MEMORY",
    synchronous: "OFF",
    busy_timeout_ms: 5000,
};

#[test]
fn rusqlite_passes_conformance() {
    let content = MemContentStore::new();
    let mut repo = RusqliteRepo::in_memory(PRAGMA, content.clone()).expect("open");
    run_conformance(&mut repo, content);
}
