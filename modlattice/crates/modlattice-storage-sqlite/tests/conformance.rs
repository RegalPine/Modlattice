//! MLT-IMPL-06 §15 第 12 项：Repository 接口一致性（真实 SQLite 执行）。
//!
//! ## 挂载方式的原因
//!
//! 用例本体在 Port crate 的 `tests/conformance.rs` 里（§15 第 12 项要求「同一套用例供
//! 每个 adapter 复用」）。而 `modlattice-repository` **不得依赖任何 adapter**
//! （`scripts/deps-check.py` 禁令 6），所以它自己无法执行这些用例；这里以 `#[path]` 把
//! 同一份源码并入本测试目标，在真实 `SqliteStore` 上逐条跑。
//!
//! 用 `#[path]` 而不是 dev-dependency：加一条 `modlattice-repository` 的 dev 依赖同样
//! 违反禁令 6 的字面（依赖边会进 `cargo metadata`），且需要把用例做成 lib 导出面，
//! 反而让「测试专用代码」进入公共 API。
//!
//! ## 这里跑的是真实库

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../modlattice-repository/tests/conformance.rs"]
mod cases;

#[path = "support/mod.rs"]
mod support;

use cases::{
    case_committed_revision_is_immutable, case_create_and_read, case_digest_is_verified_on_read,
    case_metadata_update_requires_row_version, case_outbox_one_event_per_commit,
    case_pagination_does_not_leak_probe_row, case_recover_reports_nothing_when_clean,
    case_revision_creation_is_atomic, case_stale_expected_current_is_rejected,
};
use modlattice_repository::ModelRepository;
use support::open;

/// §15 第 1 项：Model 创建与读取。
#[test]
fn sqlite_conforms_create_and_read() {
    let (_dir, store) = open("conf-create");
    case_create_and_read(&store);
}

/// §15 第 2 项：Revision 原子创建。
#[test]
fn sqlite_conforms_revision_atomicity() {
    let (_dir, store) = open("conf-atomic");
    case_revision_creation_is_atomic(&store);
}

/// §15 第 3 项：Revision 不可变性。
#[test]
fn sqlite_conforms_revision_immutability() {
    let (_dir, store) = open("conf-immutable");
    case_committed_revision_is_immutable(&store);
}

/// §15 第 6 项：并发更新冲突（CAS 凭据过期即被拒）。
#[test]
fn sqlite_conforms_stale_cas_rejected() {
    let (_dir, store) = open("conf-cas");
    case_stale_expected_current_is_rejected(&store);
}

/// §15 第 7 项：内容摘要校验。
#[test]
fn sqlite_conforms_digest_verified_on_read() {
    let (_dir, store) = open("conf-digest");
    case_digest_is_verified_on_read(&store);
}

/// ADR-005：提交与事件同事务产生，投递标记幂等。
#[test]
fn sqlite_conforms_outbox_per_commit() {
    let (_dir, store) = open("conf-outbox");
    case_outbox_one_event_per_commit(&store);
}

/// §10：元数据更新的乐观锁语义。
#[test]
fn sqlite_conforms_row_version_cas() {
    let (_dir, store) = open("conf-rowver");
    case_metadata_update_requires_row_version(&store);
}

/// §15 第 5/8 项之外，恢复协议不得凭空创造成功。
#[test]
fn sqlite_conforms_recover_is_noop_when_clean() {
    let (_dir, store) = open("conf-recover");
    case_recover_reports_nothing_when_clean(&store);
}

/// §12：分页窗口语义（探针行不外泄、尾页 has_more 为假）。
#[test]
fn sqlite_conforms_pagination_contract() {
    let (_dir, store) = open("conf-page");
    case_pagination_does_not_leak_probe_row(&store);
}

/// 端口对象安全：`SqliteStore` 可装箱为 `dyn ModelRepository` 后语义不变。
///
/// 这一条不是为了「能编译」，而是保证上层（应用服务）确实只经端口取用能力，
/// 不需要知道背后是 SQLite（IMPL-02 §5.2 依赖方向 + ADR-001）。
#[test]
fn sqlite_store_is_usable_through_the_port_only() {
    let (_dir, store) = open("conf-dyn");
    let repo: Box<dyn ModelRepository> = Box::new(store);
    let (model, first) = cases::fresh_model();
    repo.insert(&model, &first).expect("经端口写入必然成功");
    let read = repo
        .get(model.model_id())
        .expect("端口读取不应失败")
        .expect("经端口写入的模型必须可见");
    assert_eq!(read.row_version, 1);
}
