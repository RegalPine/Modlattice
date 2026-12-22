//! §十一 阶段 2 · C4：Prototype 包正文入内容寻址存储（CAS）的可复原与防篡改取证。
//!
//! 判据（只认真实副作用，§14 可证伪）：
//! 1. 注册链把包正文逐文件按 SHA-256 落 `content/`，版本行携带 `cas:<index>` 指针；
//! 2. **把本地 `prototype-packages/` 整树移走后**，仅凭库行 `content_ref` + `content/`
//!    即可复原整包——模板数 26、整包文件数 29，且复原出的包按 Registry 登记摘要
//!    `PrototypeLoader::load` 阶段 3 走「比对通过」而不是自算；
//! 3. 负控：篡改 `content/` 里一个包正文对象一个字节，复原必须报 `DIGEST_MISMATCH`
//!    （与 A6 备份恢复的负控同一口径），拒绝产出被污染的半成品包。
//!
//! 落点：`examples/taskflow/src/e2e/phase3_registry.rs`（真实注册链）＋
//! `crates/modlattice-prototype` 的 `PrototypeLoader::{stage_content_package,
//! resolve_content_package}`（内容接口，介质由调用方注入）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use modlattice_kernel::{ActorId, ContentDigest, EntityId};
use modlattice_prototype::{ManifestParser, PrototypeLoader};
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
