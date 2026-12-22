//! §十一 阶段 2 · C4/C5：Prototype 包正文入内容寻址存储（CAS）的可复原、防篡改与随备份恢复取证。
//!
//! C4 判据（只认真实副作用，§14 可证伪）：
//! 1. 注册链把包正文逐文件按 SHA-256 落 `content/`，版本行携带 `cas:<index>` 指针；
//! 2. **把本地 `prototype-packages/` 整树移走后**，仅凭库行 `content_ref` + `content/`
//!    即可复原整包——模板数 26、整包文件数 29，且复原出的包按 Registry 登记摘要
//!    `PrototypeLoader::load` 阶段 3 走「比对通过」而不是自算；
//! 3. 负控：篡改 `content/` 里一个包正文对象一个字节，复原必须报 `DIGEST_MISMATCH`
//!    （与 A6 备份恢复的负控同一口径），拒绝产出被污染的半成品包。
//!
//! C5 判据（包正文纳入 A6 快照/恢复）：`VACUUM INTO` 快照→恢复到事先为空的新实例→
//! 退役主实例→**仅凭恢复实例的 `repo.db`（读回 `content_ref`）+ 恢复的 `content/`**
//! 复原整包（模板数 26）；缺正文对象即 fail，不得产出半成品包。
//!
//! 落点：`examples/taskflow/src/e2e/phase3_registry.rs`（真实注册链）＋
//! `crates/modlattice-prototype` 的 `PrototypeLoader::{stage_content_package,
//! resolve_content_package}`（内容接口，介质由调用方注入）＋ A6 `BackupRepository::snapshot`
//! （`content/` 随快照搬移，见 `backup_store.rs`）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use modlattice_kernel::{ActorId, ContentDigest, EntityId};
use modlattice_prototype::{ManifestParser, PrototypeLoader};
use modlattice_repository::BackupRepository;
use modlattice_runtime::assembly::RepositorySet;
use modlattice_storage_sqlite::ContentDir;
use taskflow::e2e::core_host::CoreHost;
use taskflow::e2e::{phase3_prototype, phase3_registry};

/// 整包（含 manifest/mapping/structure）与模板目录的真实文件数基准。
const TOTAL_PACKAGE_FILES: usize = 29;
const TEMPLATE_COUNT: usize = 26;

fn count_j2(dir: &Path) -> usize {
    if !dir.is_dir() {
        return 0;
    }
    let mut total = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            total += count_j2(&path);
        } else if path.extension().and_then(|e| e.to_str()) == Some("j2") {
            total += 1;
        }
    }
    total
}

/// 跑一次真实注册链，返回 `(data_dir, registry 证据)`。
fn register(host_dir: &Path) -> serde_json::Value {
    let host =
        CoreHost::open(host_dir, ActorId::new(EntityId::now_v7())).expect("核心宿主应装配成功");
    let result = phase3_prototype::execute(&host, host_dir, "gp-c4", "exec-1")
        .expect("Registry 链应成功：注册 → 验证 → 发布 → 取包装载");
    result.manifest["registry"].clone()
}

/// 正例：搬走本地包副本后，仅凭库行 content_ref + content/ 复原整包并可按登记摘要装载。
#[test]
fn package_body_is_recoverable_from_content_store_alone() {
    let host_dir = tempfile::tempdir().unwrap();
    let registry = register(host_dir.path());

    let content_ref = registry["content_ref"].as_str().unwrap();
    assert!(
        content_ref.starts_with("cas:"),
        "包正文应入内容寻址存储并留下 cas 指针，实得 {content_ref}"
    );
    let package_hash = registry["package_hash"].as_str().unwrap().to_string();
    let package_root = PathBuf::from(registry["package_root"].as_str().unwrap());
    assert!(package_root.is_dir(), "装载入口初始应为本地包副本");

    // 搬运：把本地包目录整体删掉——复原不得再依赖它。
    std::fs::remove_dir_all(host_dir.path().join("prototype-packages")).unwrap();
    assert!(
        !package_root.exists(),
        "搬运后本地包副本应已不存在：{}",
        package_root.display()
    );

    // 仅凭库行 content_ref + content/ 复原到新目录。
    let restored = tempfile::tempdir().unwrap();
    let count = phase3_registry::restore_package_from_content(
        host_dir.path(),
        Some(content_ref),
        restored.path(),
    )
    .unwrap()
    .expect("cas 引用应复原成功");
    assert_eq!(
        count, TOTAL_PACKAGE_FILES,
        "整包复原文件数应为 {TOTAL_PACKAGE_FILES}"
    );

    // 模板数 26、manifest 存在——复原的是完整资产树而非个别文件。
    let templates = count_j2(&restored.path().join("templates"));
    assert_eq!(
        templates, TEMPLATE_COUNT,
        "复原包内模板数应为 {TEMPLATE_COUNT}，实得 {templates}"
    );
    assert!(restored.path().join("manifest.yaml").is_file());

    // 复原的包按登记摘要装载必须比对通过：证明复原产物是可用整包，不只是字节堆。
    let manifest_text = std::fs::read_to_string(restored.path().join("manifest.yaml")).unwrap();
    let manifest = ManifestParser::parse_yaml(&manifest_text).unwrap();
    let context = PrototypeLoader::load(manifest, restored.path(), Some(&package_hash))
        .expect("复原包应按 Registry 登记摘要比对通过装载");
    assert!(
        context
            .steps
            .iter()
            .any(|step| step.stage == "Verify Package Hash" && step.detail.contains("(比对通过)")),
        "装载阶段 3 应记录比对通过：{:?}",
        context
            .steps
            .iter()
            .map(|s| s.detail.clone())
            .collect::<Vec<_>>()
    );
}

/// 负控：篡改 content/ 里一个包正文对象一个字节，复原必须报 DIGEST_MISMATCH。
#[test]
fn tampered_content_blob_breaks_recovery_with_digest_mismatch() {
    let host_dir = tempfile::tempdir().unwrap();
    let registry = register(host_dir.path());
    let content_ref = registry["content_ref"].as_str().unwrap().to_string();
    // 本地副本是否还在不影响复原判据——这里只针对 content/ 对象动手。
    std::fs::remove_dir_all(host_dir.path().join("prototype-packages")).ok();

    let content = ContentDir::new(host_dir.path().join("content"));
    let index_hex = content_ref.strip_prefix("cas:").unwrap();
    let index_digest = ContentDigest::from_hex(index_hex).unwrap();
    let index_bytes = content
        .get(&index_digest)
        .unwrap()
        .expect("内容索引对象应在");
    let index: serde_json::Value = serde_json::from_slice(&index_bytes).unwrap();
    let files = index["files"].as_object().unwrap();
    // 挑一个模板正文对象（不是索引本身），改写一字节即令摘要与文件名不再自洽。
    let (_, digest_value) = files
        .iter()
        .find(|(path, _)| path.ends_with(".j2"))
        .expect("索引应登记模板正文对象");
    let blob = content.path_for(&ContentDigest::from_hex(digest_value.as_str().unwrap()).unwrap());
    assert!(blob.is_file(), "被篡改目标应是已入库的内容对象");
    let mut bytes = std::fs::read(&blob).unwrap();
    bytes.push(b'X');
    std::fs::write(&blob, &bytes).unwrap();

    let restored = tempfile::tempdir().unwrap();
    let error = phase3_registry::restore_package_from_content(
        host_dir.path(),
        Some(&content_ref),
        restored.path(),
    )
    .expect_err("篡改内容对象后复原必须失败，不得产出被污染的半成品包");
    assert!(
        error.to_string().contains("DIGEST_MISMATCH"),
        "应报 DIGEST_MISMATCH，实得 {error}"
    );
}

// ───────────────────────── C5：包正文纳入 A6 快照/恢复 ─────────────────────────

/// 递归复制目录（恢复 = 把快照内容落到一个空目录，不共享任何 inode）。
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let target = to.join(entry.file_name());
        if path.is_dir() {
            copy_tree(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

/// 跑一次「真实注册链 → `VACUUM INTO` 快照 → 恢复到空实例 → 退役主实例」。
///
/// 返回 `(恢复实例目录守卫, prototype_id)`。退役把主实例的 `repo.db`/`content/` 整体删除，
/// 此后任何复原都不可能回落到原库——只能靠恢复实例自带的库行与内容目录。
fn snapshot_then_restore() -> (tempfile::TempDir, String) {
    let host_dir = tempfile::tempdir().unwrap();
    let registry = register(host_dir.path());
    let prototype_id = registry["prototype_id"].as_str().unwrap().to_string();

    // 在线快照：`checkpoint` + `VACUUM INTO` + 随附 `content/` 与 `.modlattice/`。
    let backup = host_dir.path().join("backup");
    let receipt = RepositorySet::open_local(host_dir.path())
        .unwrap()
        .store()
        .snapshot(&backup)
        .expect("在线快照必须成功");
    assert!(
        receipt.is_recoverable(),
        "快照自身不可恢复：integrity_check={}",
        receipt.integrity_check
    );
    // C5 的物理前提：包正文所在的 `content/` 必须真的进了快照目录。
    assert!(backup.join("repo.db").is_file(), "快照缺 repo.db");
    assert!(
        backup.join("content").is_dir(),
        "快照未携带 content/，包正文无从随备份恢复"
    );

    // 恢复：把快照整体复制进一个此前完全为空的目录（新实例）。
    let restored = tempfile::tempdir().unwrap();
    assert!(
        std::fs::read_dir(restored.path()).unwrap().next().is_none(),
        "恢复目标必须是空实例"
    );
    copy_tree(&backup, restored.path());

    // 退役主实例：删掉原库数据文件，此后读取只能落在恢复实例上。
    for name in ["repo.db", "repo.db-wal", "repo.db-shm", "content"] {
        let path = host_dir.path().join(name);
        if path.is_dir() {
            std::fs::remove_dir_all(&path).unwrap();
        } else if path.exists() {
            std::fs::remove_file(&path).unwrap();
        }
    }
    assert!(
        !host_dir.path().join("repo.db").exists(),
        "主实例库文件未退役，恢复断言会失真"
    );

    (restored, prototype_id)
}

/// 正例：主实例退役后，仅凭恢复实例的库行 `content_ref` + 恢复的 `content/` 复原整包。
#[test]
fn package_body_survives_backup_snapshot_and_restore() {
    let (restored, prototype_id) = snapshot_then_restore();

    // content_ref 必须从恢复实例自己的 repo.db 读回（不是主实例内存态）：
    // 这才证明「版本行的 CAS 指针随快照搬到了新实例」。
    let record = RepositorySet::open_local(restored.path())
        .unwrap()
        .prototypes()
        .resolve_latest_published(&prototype_id)
        .unwrap()
        .unwrap_or_else(|| panic!("恢复实例应能解析权威发布版本 {prototype_id}"));
    let content_ref = record
        .content_ref
        .clone()
        .expect("恢复后版本行应携带 content_ref");
    assert!(
        content_ref.starts_with("cas:"),
        "恢复实例库行的 content_ref 应是 cas 指针，实得 {content_ref}"
    );

    // 仅凭恢复实例复原整包到新目录。
    let target = tempfile::tempdir().unwrap();
    let count = phase3_registry::restore_package_from_content(
        restored.path(),
        Some(&content_ref),
        target.path(),
    )
    .unwrap()
    .expect("恢复实例的 cas 引用应复原成功");
    assert_eq!(
        count, TOTAL_PACKAGE_FILES,
        "恢复实例复原文件数应为 {TOTAL_PACKAGE_FILES}"
    );
    assert_eq!(
        count_j2(&target.path().join("templates")),
        TEMPLATE_COUNT,
        "恢复实例复原的包内模板数应为 {TEMPLATE_COUNT}"
    );
    assert!(target.path().join("manifest.yaml").is_file());

    // 复原出的包按恢复实例库行登记的摘要装载必须比对通过——
    // 证明恢复链交付的是可用整包，而不只是字节堆。
    let manifest_text = std::fs::read_to_string(target.path().join("manifest.yaml")).unwrap();
    let manifest = ManifestParser::parse_yaml(&manifest_text).unwrap();
    let context = PrototypeLoader::load(manifest, target.path(), Some(&record.package_hash))
        .expect("恢复实例复原的包应按登记摘要比对通过装载");
    assert!(
        context
            .steps
            .iter()
            .any(|step| step.stage == "Verify Package Hash" && step.detail.contains("(比对通过)")),
        "装载阶段 3 应记录比对通过：{:?}",
        context
            .steps
            .iter()
            .map(|s| s.detail.clone())
            .collect::<Vec<_>>()
    );
}

/// 负控：恢复实例 `content/` 缺一个包正文对象，复原必须失败（缺正文即 fail）。
#[test]
fn restored_snapshot_missing_package_blob_fails_recovery() {
    let (restored, prototype_id) = snapshot_then_restore();
    let record = RepositorySet::open_local(restored.path())
        .unwrap()
        .prototypes()
        .resolve_latest_published(&prototype_id)
        .unwrap()
        .unwrap();
    let content_ref = record.content_ref.clone().unwrap();

    // 从恢复实例的 content/ 里删掉一个模板正文对象——缺正文不得产出半成品包。
    let content = ContentDir::new(restored.path().join("content"));
    let index = ContentDigest::from_hex(content_ref.strip_prefix("cas:").unwrap()).unwrap();
    let index_bytes = content.get(&index).unwrap().expect("索引对象应在");
    let parsed: serde_json::Value = serde_json::from_slice(&index_bytes).unwrap();
    let files = parsed["files"].as_object().unwrap();
    let (_, digest_value) = files
        .iter()
        .find(|(path, _)| path.ends_with(".j2"))
        .expect("索引应登记模板正文对象");
    let blob = content.path_for(&ContentDigest::from_hex(digest_value.as_str().unwrap()).unwrap());
    assert!(blob.is_file(), "被删除目标应是已入快照的内容对象");
    std::fs::remove_file(&blob).unwrap();

    let target = tempfile::tempdir().unwrap();
    let error = phase3_registry::restore_package_from_content(
        restored.path(),
        Some(&content_ref),
        target.path(),
    )
    .expect_err("恢复实例缺包正文对象时复原必须失败，不得产出半成品包");
    let message = error.to_string();
    assert!(
        message.contains("内容对象缺失") || message.contains("DIGEST_MISMATCH"),
        "应报正文缺失或摘要不符，实得 {message}"
    );
}
