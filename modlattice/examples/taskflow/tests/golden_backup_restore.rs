//! §十一 A6：SQLite `VACUUM INTO` 备份恢复到**独立空实例**并验证引用。
//!
//! ## 这里验的是「备份真的能救回整条交付链」
//!
//! B10 把 `pg_dump` 验收作废后，备份口径全部落到 SQLite 路径上，而既有取证
//! （`sqlite_recovery.rs`）只证明了两件事：快照自身 `integrity_check = ok`、同名快照拒绝覆盖。
//! 那两条都不回答出口判据的问题——**换一台空机器、只给这份快照，还能不能把证据链引用的
//! 对象读回来**。本文件因此做四件事：
//!
//! 1. 快照（`BackupRepository::snapshot`）后断言 `is_recoverable()`，并断言快照目录**真的带上**
//!    `.modlattice/` 的 Journal 主记录（这是 A6 抓出的缺口：只复制 `repo.db` + `content/`
//!    会让恢复后「索引查得到、主记录读不出」）；
//! 2. 把快照复制进一个全新空目录，并把主实例的 `repo.db`／`content/` 整体移走退役——此后
//!    任何读取都不可能回落到原实例；再在退役位置新开一个空实例作反证：同一批资产坐标
//!    在空实例里必须读不到；
//! 3. 只靠恢复实例逐条解析证据链里的引用：模型/修订（含摘要复验）、`generation_records`
//!    索引指向的 Journal 主记录、Project Baseline、追溯边；一致性巡检必须为空；
//! 4. 负控：篡改恢复实例里的一个内容对象，巡检必须报出 `DIGEST_MISMATCH` 且该修订不可读——
//!    否则第 3 步的「干净」只是没人检查过。
//!
//! ## 备份范围边界（不是遗漏，是分工）
//!
//! 快照承载的是平台状态：`repo.db` + `content/` + `.modlattice/`。十八份证据 JSON 由示例侧
//! `EvidenceCollector` 落在 `<数据目录>/evidence/`，属交付件而非平台对象，故不在快照内。
//! 本文件的取数是「证据文件给出坐标 → 恢复实例给出对象」，坐标来源仍是交付件，
//! 被证明的是**引用可解析**，不是「证据文件也一起搬回来了」。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use modlattice_kernel::ContentDigest;
use modlattice_model::{ModelId, RevisionId};
use modlattice_repository::{BackupReceipt, BackupRepository, InconsistencyKind, Page};
use modlattice_runtime::assembly::RepositorySet;
use modlattice_storage_sqlite::content::ContentDir;
use serde_json::Value;
use taskflow::e2e::{evidence_audit, phase4_generation, phase5_verification};

/// 真跑现场落盘目录（与 `golden_evidence_matrix.rs` 同一 env，未设置时只打印不落盘）。
const EVIDENCE_DIR_ENV: &str = "MODLATTICE_A6_EVIDENCE_DIR";

/// 一次「跑链 → 快照 → 恢复 → 退役主实例」的现场。
///
/// 目录选址规则：未设 `MODLATTICE_A6_EVIDENCE_DIR` 时用临时目录（跑完即弃，不给仓库
/// 留产物）；设了就直接在取证目录里建三套目录并**保留**，使「备份恢复到独立空实例」
/// 这一条结论可被人事后翻目录复核，而不是只留一句断言通过。
struct Site {
    /// 临时目录守卫（取证模式下为 `None`，目录不自动清理）。
    _guard: Option<tempfile::TempDir>,
    /// 主实例数据目录（E2E 真实写入处，事后被退役）。
    primary: PathBuf,
    /// 快照目录。
    backup: PathBuf,
    /// 恢复用的独立空实例目录（快照前完全为空）。
    restored: PathBuf,
    receipt: BackupReceipt,
    evidence: Vec<(String, Value)>,
    /// 被移走的主实例文件（用于报告与「确实不可回落」的断言）。
    retired: Vec<String>,
}

/// 现场根目录：取证模式下按 `tag` 建子目录（两个用例各留一套现场，互不覆盖；
/// 先扫掉同名残留以免新旧现场混淆），未设取证目录时用临时目录。
fn staged_base(tag: &str) -> (Option<tempfile::TempDir>, PathBuf) {
    match std::env::var(EVIDENCE_DIR_ENV) {
        Ok(dir) => {
            let base = PathBuf::from(dir).join("backup-site").join(tag);
            if base.exists() {
                std::fs::remove_dir_all(&base).unwrap();
            }
            std::fs::create_dir_all(&base).unwrap();
            (None, base)
        }
        Err(_) => {
            let guard = tempfile::tempdir().unwrap();
            let base = guard.path().to_path_buf();
            (Some(guard), base)
        }
    }
}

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

/// 跑完 golden 链、做快照、恢复到独立空实例并退役主实例。
fn prepare(tag: &str) -> Site {
    let (guard, base) = staged_base(tag);
    let primary = base.join("primary");
    let backup = base.join("backup");
    let restored = base.join("restored");
    for dir in [&primary, &backup, &restored] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let data_dir = primary.clone();

    let mut e2e = taskflow::e2e::GoldenProjectE2E::try_new(&data_dir)
        .unwrap_or_else(|error| panic!("宿主装配失败，无从取证：{error}"));
    let result = e2e.run();
    assert!(
        result.evidence_count >= 15,
        "默认运行至少应产出 15 份证据，实得 {}",
        result.evidence_count
    );
    let receipt = e2e
        .host()
        .expect("装配成功即可取证")
        .runtime()
        .store()
        .snapshot(&backup)
        .expect("在线快照必须成功");
    assert!(
        receipt.is_recoverable(),
        "快照自身不可恢复：integrity_check={}",
        receipt.integrity_check
    );
    // 快照把 Journal 主记录一并带走（缺口回归防线）。
    let carried = backup.join(phase4_generation::JOURNAL_REL);
    assert!(
        carried.is_file(),
        "快照未携带 Journal 主记录 {}，恢复后生成摘要的权威来源将丢失",
        carried.display()
    );
    let evidence = read_evidence(&data_dir.join("evidence"));
    drop(e2e); // 关闭主实例连接后再移走文件，确保退役后不可能读到活连接

    // 恢复：把快照复制进一个此前完全为空的目录。
    assert!(
        std::fs::read_dir(&restored).unwrap().next().is_none(),
        "恢复目标必须是空实例"
    );
    copy_tree(&backup, &restored);

    // 退役主实例：数据文件整体移走，此后任何读取都不可能回落到原库。
    let retire_dir = data_dir.join("retired");
    std::fs::create_dir_all(&retire_dir).unwrap();
    let mut retired = Vec::new();
    for name in ["repo.db", "repo.db-wal", "repo.db-shm", "content"] {
        let path = data_dir.join(name);
        if path.exists() {
            std::fs::rename(&path, retire_dir.join(name)).unwrap();
            retired.push(name.to_string());
        }
    }
    assert!(
        !data_dir.join("repo.db").exists(),
        "主实例库文件未移走，恢复断言会失真"
    );

    Site {
        _guard: guard,
        primary,
        backup,
        restored,
        receipt,
        evidence,
        retired,
    }
}

fn read_evidence(evidence_dir: &Path) -> Vec<(String, Value)> {
    evidence_audit::EVIDENCE_BASELINE
        .iter()
        .filter_map(|id| {
            let text = std::fs::read_to_string(evidence_dir.join(format!("{id}.json"))).ok()?;
            let parsed: Value = serde_json::from_str(&text).ok()?;
            Some(((*id).to_string(), parsed["content"].clone()))
        })
        .collect()
}

fn content(dump: &[(String, Value)], id: &str) -> Option<Value> {
    dump.iter()
        .find(|(evidence_id, _)| evidence_id == id)
        .map(|(_, content)| content.clone())
}

fn persist(name: &str, value: &Value) {
    let Some(dir) = std::env::var(EVIDENCE_DIR_ENV).ok().map(PathBuf::from) else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(format!("{name}.json")),
        serde_json::to_string_pretty(value).unwrap(),
    )
    .unwrap();
}

/// 主用例：只靠快照恢复的实例必须能解析证据链引用的全部对象。
#[test]
fn restored_from_snapshot_resolves_every_reference_without_the_primary_instance() {
    let site = prepare("restore");
    let restored = site.restored.clone();
    let repo = RepositorySet::open_local(&restored).unwrap();
    let models = repo.models();

    // ── 1. 一致性巡检：恢复实例本身必须干净 ──────────────────────────────
    let inconsistencies = models.detect_inconsistency().unwrap();
    assert!(
        inconsistencies.is_empty(),
        "恢复实例存在不一致：{inconsistencies:?}"
    );

    // ── 2. 证据里的资产坐标逐个回读并复验摘要 ───────────────────────────
    let coords: Vec<_> = site
        .evidence
        .iter()
        .flat_map(|(id, value)| evidence_audit::asset_coordinates(id, value))
        .collect();
    assert!(
        coords.len() > 20,
        "证据链应携带大量坐标，实得 {}",
        coords.len()
    );
    let mut unresolved = Vec::new();
    let mut verified_revisions = 0usize;
    let mut verified_models = 0usize;
    for coord in &coords {
        let outcome = if coord.kind == "model" {
            ModelId::parse(&coord.id)
                .map_err(|error| error.to_string())
                .and_then(|id| models.get(id).map_err(|error| error.to_string()))
                .map(|record| {
                    // 模型行存在不够，head 指向的修订也要能从内容目录读回并复验摘要
                    // （只追 repo.db 不追 content/ 的备份正是死在这里）。
                    record.is_some_and(|record| {
                        record.current_revision.is_some_and(|revision| {
                            models
                                .load_revision(revision)
                                .ok()
                                .flatten()
                                .is_some_and(|loaded| loaded.verify_digest().is_ok())
                        })
                    })
                })
        } else {
            RevisionId::parse(&coord.id)
                .map_err(|error| error.to_string())
                .and_then(|id| models.load_revision(id).map_err(|error| error.to_string()))
                .map(|revision| revision.is_some_and(|revision| revision.verify_digest().is_ok()))
        };
        match outcome {
            Ok(true) => {
                if coord.kind == "model" {
                    verified_models += 1;
                } else {
                    verified_revisions += 1;
                }
            }
            Ok(false) => unresolved.push(format!("{} → 读不到或摘要不符", coord.source)),
            Err(error) => unresolved.push(format!("{} → {error}", coord.source)),
        }
    }
    println!(
        "恢复实例回读：模型 {verified_models}、修订 {verified_revisions}（共 {} 个坐标）",
        coords.len()
    );
    assert!(
        unresolved.is_empty(),
        "快照恢复后证据引用不可解析：{unresolved:?}"
    );

    // ── 3. 生成记录索引 ↔ Journal 主记录（跨 DB 与文件两侧的同一事实）────
    let e13 = content(&site.evidence, "GP-E13").expect("GP-E13 必须已产出");
    let request_id = e13["journal"]["request_id"]
        .as_str()
        .expect("GP-E13 应携带 journal.request_id")
        .to_string();
    let record = repo
        .generations()
        .latest_record_for_request(&request_id)
        .unwrap()
        .unwrap_or_else(|| panic!("恢复实例查不到生成记录 {request_id}"));
    let journal_rel = record
        .journal_ref
        .clone()
        .expect("生成记录必须留下 Journal 主记录指针");
    let journal_path = restored.join(&journal_rel);
    let journal_text = std::fs::read_to_string(&journal_path).unwrap_or_else(|error| {
        panic!(
            "恢复实例读不出 {}（指针 {journal_rel}）：{error}",
            journal_path.display()
        )
    });
    let paths: BTreeSet<String> = journal_text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            serde_json::from_str::<Value>(line)
                .unwrap_or_else(|error| panic!("Journal 行不是 JSON：{error}"))
        })
        .map(|entry| {
            entry["path"]
                .as_str()
                .expect("Journal 条目必须带 path 字段")
                .to_string()
        })
        .collect();
    let missing: Vec<&str> = record
        .written_paths
        .iter()
        .filter(|path| !paths.contains(path.as_str()))
        .map(String::as_str)
        .collect();
    assert!(
        missing.is_empty(),
        "生成记录声称写入 {} 个路径，主记录里查不到：{missing:?}",
        record.written_paths.len()
    );
    // 计划号在 DB 索引与证据两侧必须是同一个值（引用未随恢复漂移）。
    let e12 = content(&site.evidence, "GP-E12").expect("GP-E12 必须已产出");
    assert_eq!(
        record.plan_hash,
        e12["plan_id"].as_str().expect("GP-E12 应携带 plan_id"),
        "恢复后的生成记录计划号与 GP-E12 不一致"
    );
    assert!(record.success, "恢复后的生成记录未标记成功");

    // ── 4. Project Baseline 与追溯边同样可回读 ──────────────────────────
    let e18 = content(&site.evidence, "GP-E18").expect("GP-E18 必须已产出");
    let baseline_id = e18["project_baseline"]["baseline_id"]
        .as_str()
        .expect("GP-E18 应携带 project_baseline.baseline_id")
        .to_string();
    let baseline = repo
        .project_baselines()
        .get(modlattice_model::BaselineId::parse(&baseline_id).unwrap())
        .unwrap()
        .unwrap_or_else(|| panic!("恢复实例查不到 Project Baseline {baseline_id}"));
    assert_eq!(
        baseline.frozen_digest,
        e18["project_baseline"]["frozen_digest"]
            .as_str()
            .expect("GP-E18 应携带 frozen_digest"),
        "恢复实例的冻结摘要与 GP-E18 不符"
    );

    let e17 = content(&site.evidence, "GP-E17").expect("GP-E17 必须已产出");
    let edges = e17["trace_edges"]
        .as_array()
        .expect("GP-E17 应携带 trace_edges");
    assert!(!edges.is_empty(), "GP-E17 的边清单为空，无从验证恢复");
    let mut restored_edges = 0usize;
    for edge in edges {
        // `traces.from_id` 存的是需求资产模型号（`from_model_id`），不是需求号；
        // 拿 `from` 去查只会得到空页，把一次健康的恢复误判成丢边。
        let Some(from) = edge["from_model_id"].as_str() else {
            continue;
        };
        let want_to = edge["to_model_id"].as_str().unwrap_or_default();
        let want_kind = edge["kind"].as_str().unwrap_or_default();
        let page = repo.traces().edges_from(from, None, Page::first()).unwrap();
        if page
            .items
            .iter()
            .any(|stored| stored.to_id == want_to && stored.kind.as_str() == want_kind)
        {
            restored_edges += 1;
        } else {
            println!("恢复实例查不到边 {from} → {want_to}（{want_kind}）");
        }
    }
    println!("追溯边回读 {restored_edges}/{}", edges.len());
    assert_eq!(
        restored_edges,
        edges.len(),
        "证据登记的追溯边必须在恢复实例中逐条查得"
    );

    // ── 5. 反证：同一批坐标在全新空实例里必须读不到 ────────────────────
    let blank = RepositorySet::open_local(&site.primary.join("blank-instance")).unwrap();
    let sample: Vec<_> = coords
        .iter()
        .filter(|coord| coord.kind == "model")
        .take(5)
        .collect();
    assert!(!sample.is_empty(), "至少要有模型坐标可用于空实例反证");
    for coord in &sample {
        let id = ModelId::parse(&coord.id).unwrap();
        assert!(
            blank.models().get(id).unwrap().is_none(),
            "空实例竟然读到了 {}，说明回读并没有真正独立",
            coord.source
        );
    }

    println!(
        "快照目录 {} | 完整性 {} | 快照内不一致 {}",
        site.backup.display(),
        site.receipt.integrity_check,
        site.receipt.inconsistencies
    );
    persist(
        "backup-restore",
        &serde_json::json!({
            "snapshot_dir": site.backup.display().to_string(),
            "real_build": phase5_verification::real_build_enabled(),
            "evidence_count": site.evidence.len(),
            "integrity_check": site.receipt.integrity_check,
            "snapshot_inconsistencies": site.receipt.inconsistencies,
            "restored_dir": restored.display().to_string(),
            "primary_retired": site.retired,
            "coords_total": coords.len(),
            "models_resolved": verified_models,
            "revisions_resolved": verified_revisions,
            "generation_request_id": request_id,
            "journal_ref": journal_rel,
            "journal_paths": paths.len(),
            "written_paths": record.written_paths.len(),
            "plan_hash": record.plan_hash,
            "project_baseline_id": baseline_id,
            "frozen_digest": baseline.frozen_digest,
            "trace_edges_restored": restored_edges,
            "trace_edges_total": edges.len(),
            "blank_instance_reads": sample.len(),
        }),
    );
}

/// 负控：恢复实例的内容对象被改写后，巡检与读路径都必须咬住。
///
/// 没有这一条，上一用例的「巡检为空」与「摘要复验通过」可能只是没人真正比对过字节。
#[test]
fn tampered_content_object_in_the_restored_instance_is_detected() {
    let site = prepare("tamper-negative-control");
    let restored = site.restored.clone();
    let repo = RepositorySet::open_local(&restored).unwrap();

    // 挑 GP-E05 领域模型修订：证据同时给出 revision_id 与 content_digest，可精确算出对象路径。
    let e05 = content(&site.evidence, "GP-E05").expect("GP-E05 必须已产出");
    let revision_id = e05["revision_id"].as_str().unwrap().to_string();
    let digest_hex = e05["content_digest"].as_str().unwrap().to_string();
    let digest = ContentDigest::from_hex(&digest_hex).unwrap();
    let object = ContentDir::new(restored.join("content")).path_for(&digest);
    assert!(
        object.is_file(),
        "恢复实例缺少内容对象 {}",
        object.display()
    );

    // 改写一个字节：摘要与文件名不再自洽。
    let mut bytes = std::fs::read(&object).unwrap();
    bytes.push(b' ');
    std::fs::write(&object, &bytes).unwrap();

    let found = repo
        .models()
        .detect_inconsistency()
        .unwrap()
        .into_iter()
        .find(|item| item.revision_id.to_text() == revision_id)
        .unwrap_or_else(|| panic!("篡改内容对象后巡检仍未报出修订 {revision_id}"));
    assert_eq!(
        found.kind,
        InconsistencyKind::DigestMismatch,
        "篡改应报 DIGEST_MISMATCH，实得 {:?}",
        found.kind
    );
    let read = repo
        .models()
        .load_revision(RevisionId::parse(&revision_id).unwrap());
    assert!(
        read.is_err(),
        "被篡改的修订必须拒绝返回内容，实得 {:?}",
        read.map(|revision| revision.map(|revision| revision.revision_id().to_text()))
    );
    println!(
        "篡改 {revision_id} 的对象 {} → 巡检报出 {}，读路径拒绝",
        object.file_name().unwrap().to_string_lossy(),
        found.kind.as_str()
    );
}
