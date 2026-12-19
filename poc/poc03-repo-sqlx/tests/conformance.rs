//! sqlx 适配器跑同一套共享 conformance 套件（P0-0.4 可对比矩阵第二列）。

use poc03_repo_port::MemContentStore;
use poc03_repo_sqlx::SqlxRepo;
use poc03_repo_testkit::run_conformance;

#[test]
fn sqlx_passes_conformance() {
    let content = MemContentStore::new();
    let mut repo = SqlxRepo::in_memory(content.clone()).expect("open");
    run_conformance(&mut repo, content);
}
