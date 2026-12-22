//! Phase 3 的 Registry 链（§十一 A7）：包入库 → 注册 → 权威验证 → 发布 → 按登记摘要取包装载。
//!
//! ## 这一段为什么必须存在
//!
//! B11 的历史缺口是「Prototype 包只在源码目录里被读一遍，Registry 侧的包检索与获取未接线」：
//! `lifecycle.status` 永远停在 Manifest 自述的 `validated`，而 MLT-08-02 §12.3 明确
//! **Manifest 状态不替代服务端权威状态**，MLT-ARCH-008 §6.3 又规定只有 `PUBLISHED` 的版本
//! 可作为生成输入。于是「装载」与「发布」在两轨上各说各话。
//!
//! 本模块把这条链接起来，且每一步都以库为准回读：
//!
//! 1. **包入库**：把 `prototype/` 资产目录整体复制进宿主的本地包存储
//!    （[`LocalPrototypeStorage`] 根），版本记录里的 `package_ref` 就是它的寻址键；
//!    Registry 只承载引用与摘要，包正文不随检索返回（MLT-14-02 §7.5）。
//! 2. **注册**：装载器阶段 9 派生的 [`PrototypeDefinition`]（`DRAFT`）落定义行，
//!    并写入最新版本号（§4.1 稳定身份：同一文本 ID 派生同一 UUID）。
//! 3. **权威验证**：[`PrototypeValidator`] 八层逐层真实判定，未过不得进入 `VALIDATED`。
//! 4. **发布**：`save_version` 只能插入 `VALIDATED` 行，进入 `PUBLISHED` 的唯一入口是
//!    `publish_version`（§6.2 规则 1 已发布版本不可原位修改）。
//! 5. **定义行升 `PUBLISHED`**：必须在版本行权威成立之后，顺序不能颠倒。
//! 6. **取包装载**：调用方以 `resolve_latest_published` 回读出的 `package_hash` 与
//!    `package_ref` 解析出的资产根调用 `PrototypeLoader::load(..., Some(hash))`，
//!    装载器阶段 3 由此从「无登记值，仅计算」变成「比对通过」（§8.6）。
//!
//! 重跑安全：同一数据目录第二次执行时定义行已 `PUBLISHED`，此时复用既有权威发布，
//! 但**要求登记摘要与本次包内容摘要一致**，不一致直接失败而不是静默改登记值。

use std::path::{Path, PathBuf};

use modlattice_kernel::{ContentDigest, Timestamp};
use modlattice_prototype::{
    LocalPrototypeStorage, PrototypeDefinition, PrototypeLifecycleStatus, PrototypeLoader,
    PrototypeManifest, PrototypeValidator,
};
use modlattice_repository::{PrototypeRegistryRepository, PrototypeVersionRecord};
use modlattice_storage_sqlite::ContentDir;
use serde_json::{Value, json};

use super::core_host::CoreHost;

type PhaseError = Box<dyn std::error::Error>;

/// 宿主数据目录下的本地包存储根（`package_ref` 在此根下解析）。
const PACKAGE_STORE_DIR: &str = "prototype-packages";

/// Registry 链的产出：装载入口必须改用 [`Self::package_root`] 与登记摘要。
pub struct RegistryOutcome {
    /// `resolve_latest_published` 回读出的权威版本记录。
    pub record: PrototypeVersionRecord,
    /// 由 `package_ref` 解析出的资产根（取包装载的实际入口）。
    pub package_root: PathBuf,
    /// 定义行的服务端权威状态（回读，不是返回值内存态）。
    pub authoritative_status: PrototypeLifecycleStatus,
    /// 八层验证的逐层结论。
    pub validation_layers: Vec<String>,
    /// 本次是否复用既有权威发布（重跑路径）。
    pub reused: bool,
    /// 可核对的链路段落（注册 → 验证 → 发布 → 回读）。
    pub trail: Vec<String>,
}

impl RegistryOutcome {
    /// 并入 GP-E09 的 Registry 事实。
    ///
    /// BASE-04 §13 的证据基线是 18 类不扩容，因此新事实并进既有证据 ID 而不是另造一类；
    /// `loader_hash_stage` 取自装载结果，用来证明阶段 3 真的走了比对而不是自算。
    #[must_use]
    pub fn facts(
        &self,
        manifest: &PrototypeManifest,
        computed_hash: &str,
        loader_hash_stage: &str,
    ) -> Value {
        json!({
            "prototype_id": self.record.prototype_id,
            "manifest_text_id": manifest.prototype.id,
            "version": self.record.version.as_str(),
            "manifest_ref": self.record.manifest_ref,
            "package_ref": self.record.package_ref,
            "content_ref": self
                .record
                .content_ref
                .clone()
                .unwrap_or_else(|| "NONE".to_string()),
            "package_hash": self.record.package_hash,
            "package_root": self.package_root.display().to_string(),
            "release_status": self.record.release_status.as_str(),
            "authoritative_status": self.authoritative_status.as_str(),
            "published_at": self
                .record
                .published_at
                .map(|at| at.to_string())
                .unwrap_or_else(|| "NOT_PUBLISHED".to_string()),
            "hash_check": if self.record.package_hash == computed_hash {
                "MATCHED"
            } else {
                "MISMATCHED"
            },
            "loader_hash_stage": loader_hash_stage,
            "validation_layers": self.validation_layers,
            "reused": self.reused,
            "registry_chain": self.trail,
        })
    }
}

/// 注册 → 验证 → 发布 → 回读，产出可供装载消费的权威包记录。
///
/// # Errors
///
/// 定义行已存在但未完成发布链、版本登记摘要与包内容摘要不符、八层验证未通过、
/// 状态机无合法路径等情况一律返回错误（fail-closed），不降级为「未发布也算成功」。
pub fn register_and_publish(
    host: &CoreHost,
    data_dir: &Path,
    manifest: &PrototypeManifest,
    definition: &PrototypeDefinition,
    computed_hash: &str,
    source_root: &Path,
) -> Result<RegistryOutcome, PhaseError> {
    let registry = host.runtime().prototypes();
    let now = Timestamp::now_utc();
    let version = manifest.prototype_version().map_err(|e| {
        format!(
            "Manifest 版本号不合 §4.3 严格 SemVer，无从登记版本: {}",
            e.message
        )
    })?;
    let entity_id = definition.prototype_id().to_text();
    // `PrototypeVersion::as_str()` 产出 owned 文本，先钉住以免版本被记录结构体移走。
    let version_text = version.as_str();

    // 1) 包入库：package_ref 是 Registry 侧对包正文的唯一寻址。
    let store = LocalPrototypeStorage::new(data_dir.join(PACKAGE_STORE_DIR));
    let package_ref = format!("{}/{}", manifest.prototype.id, version_text);
    let package_root = stage_package(&store, &package_ref, source_root)?;
    // C4：把包正文逐文件入内容寻址存储（`data_dir/content`，与 SqliteStore 同源的 ADR-014 备份单元），
    // 得到指向「relpath → 摘要」索引对象的 `cas:<index>` 指针，写入版本行 `content_ref`。
    // `package_ref` 仍指本地目录副本（装载热路径不变），二者分离：搬走 `prototype-packages/` 后，
    // 仅凭库行 content_ref + `content/` 即可复原整包（见 `golden_content_package.rs` 取证）。
    let content_ref = stage_package_content(data_dir, source_root)?;
    let mut trail = vec![format!(
        "包入库：{} → {PACKAGE_STORE_DIR}/prototypes/{package_ref}",
        source_root.display()
    )];

    // 2) 重跑路径：已有权威发布时复用，但摘要必须仍然对得上。
    if let Some(existing) = registry
        .find_definition(&entity_id)
        .map_err(|e| format!("回读定义行 {entity_id} 失败: {e}"))?
    {
        if existing.status() == PrototypeLifecycleStatus::Published {
            let record = registry
                .resolve_latest_published(&entity_id)
                .map_err(|e| format!("回读已发布版本失败: {e}"))?
                .ok_or_else(|| format!("定义行已 PUBLISHED 却解析不出已发布版本：{entity_id}"))?;
            if record.package_hash != computed_hash {
                return Err(format!(
                    "Registry 已登记的摘要与本次包内容不一致（登记 {}，本次 {computed_hash}）；\
                     版本不可原位修改，请升版本号后重新发布",
                    record.package_hash
                )
                .into());
            }
            trail.push(format!(
                "复用既有权威发布：{}@{}（published_at {:?}）",
                record.prototype_id,
                record.version.as_str(),
                record.published_at.map(|at| at.to_string())
            ));
            return Ok(RegistryOutcome {
                record,
                package_root,
                authoritative_status: existing.status(),
                validation_layers: vec![
                    "REUSED=权威验证事实已在先前运行成立，本次不重跑状态机".to_string(),
                ],
                reused: true,
                trail,
            });
        }
    } else {
        // 首次注册：装载器派生的定义（DRAFT）+ 最新版本号。
        let mut seed = definition.clone();
        seed.set_latest_version(version, now);
        registry
            .save_definition(&seed)
            .map_err(|e| format!("注册定义行失败: {e}"))?;
        trail.push(format!(
            "注册定义行：{entity_id} DRAFT，latest_version={version_text}"
        ));
    }

    // 3) 权威验证：判据取自库里的定义行，而不是调用方手里的内存态。
    let stored = registry
        .find_definition(&entity_id)
        .map_err(|e| format!("回读定义行 {entity_id} 失败: {e}"))?
        .ok_or_else(|| format!("定义行 {entity_id} 注册后读不到"))?;
    let report = PrototypeValidator::validate(&stored, manifest);
    let layers: Vec<String> = report
        .diagnostics
        .iter()
        .map(|d| format!("{}={}", d.layer, if d.passed { "PASS" } else { "FAIL" }))
        .collect();
    if !report.is_valid {
        return Err(format!("PrototypeValidator 八层验证未通过：{}", layers.join(" ")).into());
    }
    trail.push(format!("八层验证通过：{}", layers.join(" ")));

    // 4) 权威状态推进到 VALIDATED（验证事实落到定义行上，才有发布资格）。
    drive_to(
        &registry,
        &entity_id,
        PrototypeLifecycleStatus::Validated,
        now,
        &mut trail,
    )?;

    // 5) 版本登记：save_version 只能插入，重复键即 §6.2 规则 1 的不可原位修改。
    let existing_version = registry
        .find_version(&entity_id, &version_text)
        .map_err(|e| format!("回读版本行失败: {e}"))?;
    match existing_version {
        Some(record) if record.package_hash != computed_hash => {
            return Err(format!(
                "版本 {}@{} 已登记为摘要 {}，与本次包内容摘要 {computed_hash} 不符",
                record.prototype_id,
                record.version.as_str(),
                record.package_hash
            )
            .into());
        }
        Some(_) => trail.push(format!(
            "版本行已登记：{entity_id}@{version_text}（不改写）"
        )),
        None => {
            registry
                .save_version(&PrototypeVersionRecord {
                    prototype_id: entity_id.clone(),
                    version,
                    manifest_ref: MANIFEST_ENTRY.to_string(),
                    package_ref: package_ref.clone(),
                    content_ref: Some(content_ref.clone()),
                    package_hash: computed_hash.to_string(),
                    release_status: PrototypeLifecycleStatus::Validated,
                    published_at: None,
                    created_at: now,
                })
                .map_err(|e| format!("登记版本记录失败: {e}"))?;
            trail.push(format!("登记版本行：{entity_id}@{version_text} VALIDATED"));
        }
    }

    // 6) 发布版本行（进入 PUBLISHED 的唯一入口）。
    let registered = registry
        .find_version(&entity_id, &version_text)
        .map_err(|e| format!("回读版本行失败: {e}"))?
        .ok_or_else(|| format!("版本行 {entity_id}@{version_text} 登记后读不到"))?;
    if registered.is_published() {
        trail.push("版本行已 PUBLISHED，发布动作无需重放".to_string());
    } else {
        let published = registry
            .publish_version(&entity_id, &version_text, now)
            .map_err(|e| format!("发布版本行被拒（{}）：{e}", error_kind(&e)))?;
        if !published.is_published() {
            return Err(format!(
                "publish_version 返回的状态不是 PUBLISHED：{}",
                published.release_status.as_str()
            )
            .into());
        }
        trail.push(format!(
            "发布版本行：{entity_id}@{version_text} → PUBLISHED，published_at {:?}",
            published.published_at.map(|at| at.to_string())
        ));
    }

    // 7) 版本权威成立后，定义行才升 PUBLISHED（顺序颠倒会让后续版本永远发不出去）。
    drive_to(
        &registry,
        &entity_id,
        PrototypeLifecycleStatus::Published,
        now,
        &mut trail,
    )?;

    // 8) 回读以库为准：定义行状态与 latest_published 记录都得是真的。
    let authoritative = registry
        .find_definition(&entity_id)
        .map_err(|e| format!("回读定义行 {entity_id} 失败: {e}"))?
        .ok_or_else(|| format!("定义行 {entity_id} 读不到"))?
        .status();
    let record = registry
        .resolve_latest_published(&entity_id)
        .map_err(|e| format!("回读已发布版本失败: {e}"))?
        .ok_or_else(|| format!("发布后 resolve_latest_published 仍为空：{entity_id}"))?;
    trail.push(format!(
        "回读：定义行 {}，latest_published {}@{} 摘要 {}",
        authoritative.as_str(),
        record.prototype_id,
        record.version.as_str(),
        record.package_hash
    ));

    Ok(RegistryOutcome {
        record,
        package_root,
        authoritative_status: authoritative,
        validation_layers: layers,
        reused: false,
        trail,
    })
}

/// 包存储里 Manifest 的相对路径（`manifest_ref` 的取值口径）。
pub const MANIFEST_ENTRY: &str = "manifest.yaml";

/// 把资产目录复制进本地包存储，返回包根路径。
///
/// 每次重新入库：包正文与登记摘要的一致性由调用方的摘要比对守住，
/// 留着旧副本反而会让「改了模板但没升版本」这种状态被静默掩盖。
fn stage_package(
    store: &LocalPrototypeStorage,
    package_ref: &str,
    source_root: &Path,
) -> Result<PathBuf, PhaseError> {
    // 走存储自身的路径安全校验（MLT-08-02 §9.3），不自己拼完路径就算数。
    let manifest_entry = store
        .asset_path(package_ref, MANIFEST_ENTRY)
        .map_err(|e| format!("包路径 {package_ref} 不合存储安全规则: {}", e.message))?;
    let target = manifest_entry
        .parent()
        .ok_or_else(|| format!("包路径 {package_ref} 无父目录"))?
        .to_path_buf();
    if target.exists() {
        std::fs::remove_dir_all(&target)
            .map_err(|e| format!("清理旧包副本 {} 失败: {e}", target.display()))?;
    }
    std::fs::create_dir_all(&target)
        .map_err(|e| format!("创建包目录 {} 失败: {e}", target.display()))?;
    copy_tree(source_root, &target)?;
    Ok(target)
}

/// C4：把包正文逐文件入内容寻址存储，返回 `cas:<index>` 指针（写入版本行 `content_ref`）。
///
/// 存储介质由 [`ContentDir`] 承接（`<data_dir>/content/`，ADR-014 备份一致单元），索引协议
/// 由 [`PrototypeLoader::stage_content_package`] 单一定义（relpath → 逐文件摘要的 canonical blob）。
/// 同键异内容会被 `ContentDir` 拒为 `IntegrityViolation`，不静默覆盖。
fn stage_package_content(data_dir: &Path, source_root: &Path) -> Result<String, PhaseError> {
    let content = ContentDir::new(data_dir.join("content"));
    let put = |digest: &ContentDigest, bytes: &[u8]| {
        content
            .put(digest, bytes)
            .map_err(|error| error.to_domain_error())
    };
    Ok(PrototypeLoader::stage_content_package(source_root, &put)?)
}

/// C4：仅凭库行 `content_ref` + 内容存储把整包复原到 `target_root`，返回复原的文件数。
///
/// `content_ref` 缺失或非 `cas:` 引用（历史行／未入库）时返回 `Ok(None)`，让调用方回落到
/// `package_ref` 的本地目录副本——复原是新增能力，不得因此让旧登记报错。逐 blob 复原时
/// `PrototypeLoader::resolve_content_package` 会复验摘要，被篡改一字节即报 `DIGEST_MISMATCH`。
pub fn restore_package_from_content(
    data_dir: &Path,
    content_ref: Option<&str>,
    target_root: &Path,
) -> Result<Option<usize>, PhaseError> {
    let Some(reference) = content_ref.filter(|value| PrototypeLoader::is_content_ref(value)) else {
        return Ok(None);
    };
    let content = ContentDir::new(data_dir.join("content"));
    let get = |digest: &ContentDigest| content.get(digest).map_err(|error| error.to_domain_error());
    Ok(Some(PrototypeLoader::resolve_content_package(
        reference,
        &get,
        target_root,
    )?))
}

/// 递归复制目录（fail-closed：任一条目失败即上抛，不产出半成品包）。
fn copy_tree(source: &Path, target: &Path) -> Result<(), PhaseError> {
    let entries = std::fs::read_dir(source)
        .map_err(|e| format!("读取资产目录 {} 失败: {e}", source.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("读取 {} 目录项失败: {e}", source.display()))?;
        let from = entry.path();
        let to = target.join(entry.file_name());
        if from.is_dir() {
            std::fs::create_dir_all(&to)
                .map_err(|e| format!("创建包子目录 {} 失败: {e}", to.display()))?;
            copy_tree(&from, &to)?;
            continue;
        }
        std::fs::copy(&from, &to)
            .map_err(|e| format!("复制包文件 {} 失败: {e}", from.display()))?;
    }
    Ok(())
}

/// 沿状态机把定义行推进到目标态（ARCH-008 §6.3 的六态图，逐边合法迁移）。
fn drive_to(
    registry: &std::sync::Arc<dyn PrototypeRegistryRepository>,
    prototype_id: &str,
    target: PrototypeLifecycleStatus,
    now: Timestamp,
    trail: &mut Vec<String>,
) -> Result<(), PhaseError> {
    let current = registry
        .find_definition(prototype_id)
        .map_err(|e| format!("回读定义行 {prototype_id} 失败: {e}"))?
        .ok_or_else(|| format!("定义行 {prototype_id} 不存在，无从推进权威状态"))?
        .status();
    if current == target {
        return Ok(());
    }
    let path = path_between(current, target).ok_or_else(|| {
        format!(
            "权威状态从 {} 到 {} 在 ARCH-008 §6.3 状态图上无合法路径",
            current.as_str(),
            target.as_str()
        )
    })?;
    let mut walked = current;
    for hop in path {
        registry
            .update_lifecycle_status(prototype_id, hop, now)
            .map_err(|e| {
                format!(
                    "权威状态推进 {} → {} 被拒: {e}",
                    walked.as_str(),
                    hop.as_str()
                )
            })?;
        trail.push(format!(
            "权威状态推进：{} → {}",
            walked.as_str(),
            hop.as_str()
        ));
        walked = hop;
    }
    Ok(())
}

/// 状态图上的最短前进路径（六节点，BFS 即可，避免在这里硬编码边表）。
fn path_between(
    from: PrototypeLifecycleStatus,
    target: PrototypeLifecycleStatus,
) -> Option<Vec<PrototypeLifecycleStatus>> {
    if from == target {
        return Some(Vec::new());
    }
    let mut visited = vec![from];
    let mut frontier: Vec<(PrototypeLifecycleStatus, Vec<PrototypeLifecycleStatus>)> =
        vec![(from, Vec::new())];
    while !frontier.is_empty() {
        let mut next_frontier = Vec::new();
        for (node, walked) in frontier {
            for edge in node.allowed_targets() {
                if visited.contains(edge) {
                    continue;
                }
                let mut reached = walked.clone();
                reached.push(*edge);
                if *edge == target {
                    return Some(reached);
                }
                visited.push(*edge);
                next_frontier.push((*edge, reached));
            }
        }
        frontier = next_frontier;
    }
    None
}

/// 仓储错误的一级分类，用于把「拒绝」与「未登记」两类事实分开表述。
fn error_kind(error: &modlattice_repository::RepositoryError) -> String {
    error.as_str().to_string()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// 状态图路径要能真实走通：`DRAFT → PUBLISHED` 必须经过两个中间态。
    #[test]
    fn path_between_walks_the_state_graph() {
        assert_eq!(
            path_between(
                PrototypeLifecycleStatus::Draft,
                PrototypeLifecycleStatus::Validated
            ),
            Some(vec![
                PrototypeLifecycleStatus::Validating,
                PrototypeLifecycleStatus::Validated
            ])
        );
        assert_eq!(
            path_between(
                PrototypeLifecycleStatus::Draft,
                PrototypeLifecycleStatus::Published
            ),
            Some(vec![
                PrototypeLifecycleStatus::Validating,
                PrototypeLifecycleStatus::Validated,
                PrototypeLifecycleStatus::Published
            ])
        );
        // 同态无需推进。
        assert_eq!(
            path_between(
                PrototypeLifecycleStatus::Published,
                PrototypeLifecycleStatus::Published
            ),
            Some(Vec::new())
        );
        // RETIRED 是终态，走不到任何别处。
        assert_eq!(
            path_between(
                PrototypeLifecycleStatus::Retired,
                PrototypeLifecycleStatus::Published
            ),
            None
        );
    }
}
