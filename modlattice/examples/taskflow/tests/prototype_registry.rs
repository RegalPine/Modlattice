//! §十一 A7 集成验收：Prototype Registry 侧的包检索与获取真正接线。
//!
//! 判据只有两条，都在这里取证：
//! 1. **装载能从 Registry 取包并校验 `package_hash`**——装载入口是版本记录 `package_ref`
//!    解析出的包根，比对基线是登记值而不是装载方自算（MLT-ARCH-008 §8.6）；
//! 2. **`lifecycle.status` 在权威状态成立后才升 `PUBLISHED`**——验证事实先落到定义行，
//!    再发布版本行，最后回读以库为准（MLT-08-02 §12.3：Manifest 自述不替代权威状态）。
//!
//! 反例同样必须为真：篡改包内容后与登记摘要不符即拒装；权威验证未成立即无发布资格。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::{ActorId, EntityId, PrototypeId, Timestamp};
use modlattice_prototype::{
    ManifestParser, PrototypeCategory, PrototypeContext, PrototypeDefinition,
    PrototypeLifecycleStatus, PrototypeLoader, PrototypeName, PrototypeVersion,
};
use modlattice_repository::{PrototypeRegistryRepository, PrototypeVersionRecord};
use std::path::{Path, PathBuf};
use taskflow::e2e::core_host::CoreHost;
use taskflow::e2e::phase3_prototype;

fn open_host(dir: &Path) -> CoreHost {
    CoreHost::open(dir, ActorId::new(EntityId::now_v7())).expect("核心宿主应装配成功")
}

/// 装载阶段 3 的原文（§8.6 比对结论落点）。
fn hash_stage(context: &PrototypeContext) -> String {
    context
        .steps
        .iter()
        .find(|step| step.stage == "Verify Package Hash")
        .map(|step| step.detail.clone())
        .unwrap_or_default()
}

/// 递归数资产根下的 `.j2`（不写死常量，避免模板增删让用例空转或误红）。
fn count_templates(root: &Path) -> usize {
    count_j2(&root.join("templates"))
}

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

/// 正例：注册 → 八层权威验证 → 发布 → 取包装载，全链以库为准可回读。
#[test]
fn registry_chain_publishes_and_loads_with_registered_hash() {
    let dir = tempfile::tempdir().unwrap();
    let host = open_host(dir.path());
    let result = phase3_prototype::execute(&host, dir.path(), "gp-registry", "exec-1")
        .expect("Registry 链应成功：注册 → 验证 → 发布 → 取包装载");

    let registry = &result.manifest["registry"];
    let registered = registry["package_hash"].as_str().unwrap();
    assert_eq!(registry["reused"], false, "首次运行应走完整发布链");
    assert_eq!(registered.len(), 64, "登记摘要须是 64-hex");
    assert_eq!(
        result.manifest["package_hash"].as_str().unwrap(),
        registered,
        "装载计算出的摘要必须与 Registry 登记值一致（同一包同一摘要）"
    );
    assert_eq!(registry["authoritative_status"], "PUBLISHED");
    assert_eq!(registry["release_status"], "PUBLISHED");
    assert_eq!(registry["hash_check"], "MATCHED");
    // 阶段 3 走的是比对而不是自算——这正是 A7 之前的缺口。
    assert!(
        registry["loader_hash_stage"]
            .as_str()
            .unwrap()
            .contains("(比对通过)"),
        "装载阶段 3 应记录比对通过: {registry}"
    );
    assert!(
        registry["published_at"]
            .as_str()
            .is_some_and(|t| !t.is_empty())
    );

    // 报告口径的生命周期状态换成服务端权威值，Manifest 自述仍单列可核对。
    assert_eq!(result.manifest["lifecycle_status"], "PUBLISHED");
    assert_eq!(result.manifest["lifecycle_manifest_status"], "validated");
    assert!(
        result.manifest["loaded_from"]
            .as_str()
            .unwrap()
            .starts_with("registry:"),
        "装载入口应标注为 Registry 包引用: {}",
        result.manifest["loaded_from"]
    );

    // 八层验证逐层留痕，发布链每一跳都可核对。
    let layers = registry["validation_layers"].as_array().unwrap();
    assert_eq!(layers.len(), 8, "MLT-08-01 §12 八层应逐层留痕: {layers:?}");
    assert!(
        layers
            .iter()
            .all(|layer| layer.as_str().unwrap().ends_with("=PASS")),
        "任一未过层都不得进入 VALIDATED: {layers:?}"
    );
    let chain = registry["registry_chain"].as_array().unwrap();
    assert!(chain.len() >= 6, "注册→验证→发布→回读应成链: {chain:?}");

    // 重跑不得重放发布：定义行已 PUBLISHED 时走复用分支，摘要仍对得上。
    let again = phase3_prototype::execute(&host, dir.path(), "gp-registry", "exec-2")
        .expect("重跑应复用既有权威发布");
    let registry_again = &again.manifest["registry"];
    assert_eq!(registry_again["reused"], true);
    assert_eq!(registry_again["authoritative_status"], "PUBLISHED");
    assert_eq!(
        registry_again["package_hash"].as_str().unwrap(),
        registered,
        "复用路径的登记摘要须与首次一致"
    );

    // Registry 是权威而不是运行内存态：换个接入点重开库，发布事实仍在。
    // （不能重开 `CoreHost`：能力会在同一库里再次 publish 而撞 §4.2 版本冲突。）
    drop(host);
    let entity_id = registry["prototype_id"].as_str().unwrap().to_string();
    let store = modlattice_storage_sqlite::SqliteStore::open(dir.path()).unwrap();
    let record = store
        .resolve_latest_published(&entity_id)
        .unwrap()
        .expect("重开库后应仍能解析出已发布版本");
    assert_eq!(record.package_hash, registered);
    assert_eq!(record.release_status, PrototypeLifecycleStatus::Published);
    assert_eq!(
        store
            .find_definition(&entity_id)
            .unwrap()
            .expect("定义行应在")
            .status(),
        PrototypeLifecycleStatus::Published
    );
}

/// 取包后的资产根确实是 Registry 解析出的包目录，而不是源码 `prototype/` 目录。
#[test]
fn package_root_comes_from_the_registry_record() {
    let dir = tempfile::tempdir().unwrap();
    let host = open_host(dir.path());
    let result = phase3_prototype::execute(&host, dir.path(), "gp-registry", "exec-1").unwrap();
    let registry = &result.manifest["registry"];
    let package_root = PathBuf::from(registry["package_root"].as_str().unwrap());
    let package_ref = registry["package_ref"].as_str().unwrap();

    assert!(
        package_root.is_dir(),
        "包根应真实存在: {}",
        package_root.display()
    );
    assert!(
        package_root.ends_with(package_ref),
        "包根须由 package_ref 解析：{package_ref} vs {}",
        package_root.display()
    );
    assert!(
        !package_root.starts_with(env!("CARGO_MANIFEST_DIR")),
        "装载入口不得仍指向源码 prototype/ 目录: {}",
        package_root.display()
    );
    // 包内资产入口可寻址：manifest_ref 指向的 Manifest 与声明的模板目录都在包里。
    assert!(
        package_root
            .join(registry["manifest_ref"].as_str().unwrap())
            .is_file()
    );
    let staged = count_templates(&package_root);
    let source = count_templates(&Path::new(env!("CARGO_MANIFEST_DIR")).join("prototype"));
    assert!(staged > 0 && source > 0, "两边都必须有模板");
    assert_eq!(
        result.manifest["template_assets_count"].as_u64().unwrap() as usize,
        staged,
        "报告里的模板数应等于取包根下实际数"
    );
    assert_eq!(
        staged, source,
        "包内模板数须与源资产目录一致（入库未丢文件）"
    );
}

/// 负例：包内容与登记摘要不符即拒装（§8.6 的比对真的在拦东西）。
#[test]
fn tampered_package_content_is_refused_against_registered_hash() {
    let dir = tempfile::tempdir().unwrap();
    let host = open_host(dir.path());
    let result = phase3_prototype::execute(&host, dir.path(), "gp-registry", "exec-1").unwrap();
    let registry = &result.manifest["registry"];
    let package_root = PathBuf::from(registry["package_root"].as_str().unwrap());
    let registered = registry["package_hash"].as_str().unwrap().to_string();

    let manifest_text = std::fs::read_to_string(package_root.join("manifest.yaml")).unwrap();
    let manifest = ManifestParser::parse_yaml(&manifest_text).unwrap();

    // 对照：未改动的包按登记值装载必须通过，否则下面的拒绝是假阳性。
    let clean = PrototypeLoader::load(manifest.clone(), &package_root, Some(&registered))
        .expect("原包应按登记摘要比对通过");
    assert!(hash_stage(&clean).contains("(比对通过)"));

    // 篡改包内容（这里改 Manifest 的 description，等价于包正文被替换）后摘要即变。
    let mut tampered = manifest.clone();
    tampered.prototype.description.push_str("（包正文被替换）");
    let tampered_digest = PrototypeLoader::load(tampered.clone(), &package_root, None)
        .expect("篡改包本身仍可装载（无登记值时只计算）");
    assert_ne!(
        tampered_digest.package_hash, registered,
        "篡改未改变摘要，说明本用例没有真正触达包内容"
    );

    let err = PrototypeLoader::load(tampered, &package_root, Some(&registered))
        .expect_err("与 Registry 登记摘要不一致的包不得被装载");
    assert!(
        err.message.contains("package hash mismatch"),
        "应报出摘要比对失败并保留双方取值: {}",
        err.message
    );
    assert!(
        err.message.contains(&registered),
        "应保留 Registry 登记值以供核对: {}",
        err.message
    );
}

/// 负例：服务端权威验证未成立就没有发布资格，且未登记与不可发布可区分。
#[test]
fn publish_requires_established_authority() {
    let dir = tempfile::tempdir().unwrap();
    let host = open_host(dir.path());
    let registry = host.runtime().prototypes();
    let now = Timestamp::now_utc();
    let definition = PrototypeDefinition::create(
        PrototypeId::generate(),
        PrototypeName::new("未验证候选").unwrap(),
        "用于 A7 反例：验证事实未落到定义行",
        PrototypeCategory::Application,
        now,
    );
    let id = definition.prototype_id().to_text();
    let version = PrototypeVersion::parse("1.0.0").unwrap();
    registry.save_definition(&definition).unwrap();

    // 版本行自称 VALIDATED，但定义行仍是 DRAFT：权威验证未成立 → Conflict。
    registry
        .save_version(&PrototypeVersionRecord {
            prototype_id: id.clone(),
            version,
            manifest_ref: "manifest.yaml".to_string(),
            package_ref: "com.example/unvalidated@1.0.0".to_string(),
            content_ref: None,
            package_hash: "a".repeat(64),
            release_status: PrototypeLifecycleStatus::Validated,
            published_at: None,
            created_at: now,
        })
        .unwrap();
    let err = registry
        .publish_version(&id, "1.0.0", now)
        .expect_err("服务端验证未成立不得发布");
    assert_eq!(err.as_str(), "Conflict", "应为状态冲突: {err}");
    assert!(
        registry.resolve_latest_published(&id).unwrap().is_none(),
        "发布未成功不得留下已发布假象"
    );

    // 权威验证事实落到定义行后，同一次发布即获成功（判据后半段）。
    registry
        .update_lifecycle_status(&id, PrototypeLifecycleStatus::Validating, now)
        .unwrap();
    registry
        .update_lifecycle_status(&id, PrototypeLifecycleStatus::Validated, now)
        .unwrap();
    let published = registry.publish_version(&id, "1.0.0", now).unwrap();
    assert!(published.is_published());
    assert!(published.published_at.is_some());
    assert_eq!(
        registry
            .find_definition(&id)
            .unwrap()
            .expect("定义行应在")
            .status(),
        PrototypeLifecycleStatus::Validated,
        "发布版本行不会顺带改写定义行的权威状态"
    );

    // 未登记坐标：NotFound 而非 Conflict，两类事实不得混为一份证据。
    let err = registry
        .publish_version(&id, "9.9.9", now)
        .expect_err("未登记的版本无从发布");
    assert_eq!(err.as_str(), "NotFound");
}
