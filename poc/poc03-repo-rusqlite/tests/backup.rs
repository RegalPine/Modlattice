//! 备份/恢复（ARCH-015 §9「备份与恢复」最小可验证面）：
//! `VACUUM INTO` 快照 → 原库损坏 → 从快照重开 → 内容可读且哈希一致、Outbox 状态保留。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::identity::AssetId;
use poc03_repo_port::{
    BackupRepository, EvidenceRecord, EvidenceRepository, ExecutionRecord, ExecutionRepository,
    ExecutionStatus, FsContentStore, ModelRepository, TraceEdge, TraceKind, TraceRepository,
};
use poc03_repo_rusqlite::{Pragma, RusqliteRepo};
use poc03_repo_testkit::build_model;
use std::path::PathBuf;

const PRAGMA: Pragma = Pragma {
    journal_mode: "WAL",
    synchronous: "FULL",
    busy_timeout_ms: 5000,
};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("poc03-backup-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn copy_dir(from: &PathBuf, to: &PathBuf) {
    std::fs::create_dir_all(to).unwrap();
    let Ok(entries) = std::fs::read_dir(from) else {
        return;
    };
    for entry in entries {
        let p = entry.unwrap().path();
        if p.is_dir() {
            copy_dir(&p, &to.join(p.file_name().unwrap()));
        } else {
            std::fs::copy(&p, to.join(p.file_name().unwrap())).unwrap();
        }
    }
}

#[test]
fn snapshot_survives_primary_loss_and_restores_full_state() {
    let dir = scratch("roundtrip");
    let db = dir.join("repo.db");
    let content = dir.join("content");
    let snaps = dir.join("snaps");

    let model = build_model(r#"{"elements":[{"id":"p1","type":"Project"}]}"#);
    let req = AssetId::new();
    let exec_id = "exec-backup-1";
    let snapshot;

    {
        let mut repo = RusqliteRepo::open(&db, PRAGMA, FsContentStore::new(&content)).unwrap();
        let rev = repo.write_model(&model, None).unwrap();
        repo.link(&TraceEdge {
            from: req.clone(),
            to: AssetId::from_uuid(*model.model_id.as_uuid()),
            kind: TraceKind::RequirementToModel,
        })
        .unwrap();
        repo.insert(&ExecutionRecord {
            execution_id: exec_id.to_string(),
            model_id: model.model_id.clone(),
            status: ExecutionStatus::Succeeded,
            evidence: None,
            baseline: None,
            version: None,
        })
        .unwrap();
        repo.register(&EvidenceRecord {
            evidence_id: format!("ev-{exec_id}"),
            execution_id: exec_id.to_string(),
            content_hash: poc03_repo_port::sha256_hex("backup-evidence"),
            uri: format!("report://{exec_id}"),
        })
        .unwrap();
        assert_eq!(
            repo.outbox()
                .unwrap()
                .iter()
                .filter(|e| e.revision_id == rev)
                .count(),
            1
        );
        assert_eq!(repo.integrity_check().unwrap(), "ok");

        snapshot = repo.snapshot(&snaps).unwrap();
        assert!(std::path::Path::new(&snapshot).exists(), "快照文件应产出");
    }

    // 主库"损坏"：仅删除 DB 文件（内容存储仍存活，模拟最常见的元数据层故障）。
    std::fs::remove_file(&db).unwrap();
    for suffix in ["-wal", "-shm"] {
        let _ = std::fs::remove_file(PathBuf::from(format!("{}{suffix}", db.display())));
    }

    // 恢复：快照复制回主库位置 + 内容目录另建（模拟从对象存储回填内容）。
    let restored_db = dir.join("restored.db");
    let restored_content = dir.join("restored-content");
    std::fs::copy(&snapshot, &restored_db).unwrap();
    std::fs::create_dir_all(&restored_content).unwrap();
    // 快照只含 DB，不含内容存储 → 一致性检测必须能检出「元数据 COMMITTED 但内容缺失」。
    {
        let repo = RusqliteRepo::open(&restored_db, PRAGMA, FsContentStore::new(&restored_content))
            .unwrap();
        let missing = repo.detect_inconsistency().unwrap();
        assert_eq!(missing.len(), 1, "仅恢复 DB 时应检出内容缺失（R-007）");
    }
    // 内容存储回填到恢复位后，追溯/执行/证据/Outbox 状态完整可用。
    copy_dir(&content, &restored_content);
    let repo =
        RusqliteRepo::open(&restored_db, PRAGMA, FsContentStore::new(&restored_content)).unwrap();

    let loaded = repo
        .load_committed(&model.model_id)
        .unwrap()
        .expect("恢复后应可读");
    assert_eq!(loaded.content, model.content, "恢复内容应与快照前一致");
    assert_eq!(loaded.content_hash, model.content_hash);
    assert_eq!(
        loaded.revision_id,
        repo.current_revision(&model.model_id).unwrap().unwrap()
    );
    assert!(
        repo.detect_inconsistency().unwrap().is_empty(),
        "回填内容后应无失配"
    );
    assert_eq!(
        repo.outbox().unwrap().len(),
        1,
        "Outbox 待发事件应随快照保留"
    );
    assert_eq!(
        repo.get(exec_id).unwrap().map(|r| r.status),
        Some(ExecutionStatus::Succeeded)
    );
    assert_eq!(
        repo.list_for_execution(exec_id).unwrap().len(),
        1,
        "证据登记应随快照保留"
    );
    // 投递标记可继续（可变部分随库保留）。
    let mut repo = repo;
    let ev = repo.outbox().unwrap();
    repo.mark_delivered(&ev[0].event_id).unwrap();
    assert!(
        repo.outbox().unwrap()[0].delivered,
        "Outbox 投递状态可继续演进"
    );
    let chain = repo.trace_from_requirement(&req).unwrap();
    assert_eq!(chain.models.len(), 1, "追溯链应随快照保留");
    assert_eq!(
        repo.integrity_check().unwrap(),
        "ok",
        "恢复库物理完整性应 ok"
    );
    std::fs::remove_dir_all(&dir).ok();
}
