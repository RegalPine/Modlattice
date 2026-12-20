//! B03：真实 SQLite 终态、输出和证据原子提交的正反验收。
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support;

use modlattice_capability::{ExecutionFinalization, ExecutionStatus};
use modlattice_kernel::{ContentDigest, Timestamp};
use modlattice_repository::{EvidenceRecord, EvidenceRepository, ExecutionRepository};
use modlattice_storage_sqlite::SqliteStore;
use std::sync::{Arc, Barrier};
use support::{TempDir, execution};

fn update(id: modlattice_kernel::ExecutionId, digest: ContentDigest) -> ExecutionFinalization {
    ExecutionFinalization {
        execution_id: id,
        expected_from: ExecutionStatus::Running,
        status: ExecutionStatus::Succeeded,
        completed_at: Some(Timestamp::now_utc()),
        error_code: None,
        output_digest: Some(digest),
        handler_id: Some("model.create.handler".into()),
    }
}

fn evidence(
    record: &modlattice_repository::ExecutionRecord,
    digest: ContentDigest,
    suffix: &str,
) -> EvidenceRecord {
    EvidenceRecord {
        evidence_id: format!("{}:{suffix}", record.execution_id),
        evidence_type: "CAPABILITY_EXECUTION".into(),
        execution_id: record.execution_id,
        subject_id: record.capability_id.clone(),
        subject_revision_id: None,
        artifact_reference: format!("content:{}", digest.to_hex()),
        content_digest: digest,
        created_at: Timestamp::now_utc(),
        created_by: record.actor_id,
    }
}

#[test]
fn evidence_failure_rolls_back_status_output_handler_and_all_evidence() {
    let dir = TempDir::new("atomic-failure");
    let store = SqliteStore::open(dir.path()).unwrap();
    let record = execution(ExecutionStatus::Running);
    ExecutionRepository::insert(&store, &record).unwrap();
    let output = serde_json::json!({"ok": true});
    let digest = modlattice_kernel::canonical::digest(&output).unwrap();
    let first = evidence(&record, digest, "first");
    let second = evidence(&record, digest, "second");
    let mut occupied = second.clone();
    occupied.subject_id = "another-subject".into();
    EvidenceRepository::register(&store, &occupied).unwrap();
    assert!(
        store
            .commit_finalization(
                &update(record.execution_id, digest),
                Some(&output),
                &[first.clone(), second]
            )
            .is_err()
    );
    let saved = ExecutionRepository::get(&store, record.execution_id)
        .unwrap()
        .unwrap();
    assert_eq!(saved, record);
    assert!(
        EvidenceRepository::get(&store, &first.evidence_id)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        EvidenceRepository::get(&store, &occupied.evidence_id).unwrap(),
        Some(occupied)
    );
}

#[test]
fn successful_commit_survives_reopen_and_terminal_output_is_immutable() {
    let dir = TempDir::new("atomic-reopen");
    let store = SqliteStore::open(dir.path()).unwrap();
    let record = execution(ExecutionStatus::Running);
    ExecutionRepository::insert(&store, &record).unwrap();
    let output = serde_json::json!({"业务验证": "FAILED"});
    let digest = modlattice_kernel::canonical::digest(&output).unwrap();
    let proof = evidence(&record, digest, "proof");
    let finalization = update(record.execution_id, digest);
    store
        .commit_finalization(&finalization, Some(&output), std::slice::from_ref(&proof))
        .unwrap();
    drop(store);
    let reopened = SqliteStore::open(dir.path()).unwrap();
    let saved = ExecutionRepository::get(&reopened, record.execution_id)
        .unwrap()
        .unwrap();
    assert_eq!(saved.status, ExecutionStatus::Succeeded);
    assert_eq!(saved.output_digest, Some(digest));
    assert_eq!(saved.handler_id, finalization.handler_id);
    assert_eq!(
        EvidenceRepository::get(&reopened, &proof.evidence_id).unwrap(),
        Some(proof)
    );
    let bytes = reopened.content_dir().get(&digest).unwrap().unwrap();
    assert_eq!(ContentDigest::of_bytes(&bytes), digest);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
        output
    );
    assert!(
        reopened
            .commit_finalization(&finalization, Some(&output), &[])
            .is_err()
    );
    assert!(
        reopened
            .attach_output(record.execution_id, ContentDigest::of_bytes(b"changed"))
            .is_err()
    );
    assert_eq!(
        ExecutionRepository::get(&reopened, record.execution_id)
            .unwrap()
            .unwrap(),
        saved
    );
}

#[test]
fn stale_expected_state_and_bad_output_leave_no_terminal_fact() {
    let dir = TempDir::new("atomic-invalid");
    let store = SqliteStore::open(dir.path()).unwrap();
    let record = execution(ExecutionStatus::Running);
    ExecutionRepository::insert(&store, &record).unwrap();
    let output = serde_json::json!({"ok": true});
    let digest = modlattice_kernel::canonical::digest(&output).unwrap();
    let mut stale = update(record.execution_id, digest);
    stale.expected_from = ExecutionStatus::Authorized;
    assert!(
        store
            .commit_finalization(&stale, Some(&output), &[])
            .is_err()
    );
    let wrong = update(record.execution_id, ContentDigest::of_bytes(b"wrong"));
    assert!(
        store
            .commit_finalization(&wrong, Some(&output), &[])
            .is_err()
    );
    assert!(
        store
            .commit_finalization(&update(record.execution_id, digest), None, &[])
            .is_err()
    );
    assert_eq!(
        ExecutionRepository::get(&store, record.execution_id).unwrap(),
        Some(record)
    );
}

#[test]
fn concurrent_finalizers_on_distinct_connections_have_exactly_one_winner() {
    let dir = TempDir::new("atomic-race");
    let first = SqliteStore::open(dir.path()).unwrap();
    let second = SqliteStore::open(dir.path()).unwrap();
    let record = execution(ExecutionStatus::Running);
    ExecutionRepository::insert(&first, &record).unwrap();
    let output = serde_json::json!({"ok": true});
    let digest = modlattice_kernel::canonical::digest(&output).unwrap();
    let barrier = Arc::new(Barrier::new(2));
    let mut tasks = Vec::new();
    for (store, suffix) in [(first, "first"), (second, "second")] {
        let barrier = barrier.clone();
        let output = output.clone();
        let proof = evidence(&record, digest, suffix);
        let finalization = update(record.execution_id, digest);
        tasks.push(std::thread::spawn(move || {
            barrier.wait();
            store
                .commit_finalization(&finalization, Some(&output), &[proof])
                .is_ok()
        }));
    }
    assert_eq!(
        tasks
            .into_iter()
            .filter_map(|task| task.join().ok())
            .filter(|won| *won)
            .count(),
        1
    );
    let reopened = SqliteStore::open(dir.path()).unwrap();
    assert_eq!(
        EvidenceRepository::list_for_execution(&reopened, record.execution_id)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn unknown_persisted_execution_type_is_an_integrity_error() {
    let dir = TempDir::new("atomic-type");
    let store = SqliteStore::open(dir.path()).unwrap();
    let record = execution(ExecutionStatus::Running);
    ExecutionRepository::insert(&store, &record).unwrap();
    let conn = rusqlite::Connection::open(store.database_path()).unwrap();
    conn.execute(
        "UPDATE executions SET execution_type = 'UNKNOWN' WHERE execution_id = ?1",
        [record.execution_id.to_text()],
    )
    .unwrap();
    assert_eq!(
        ExecutionRepository::get(&store, record.execution_id)
            .unwrap_err()
            .as_str(),
        "IntegrityViolation"
    );
}
