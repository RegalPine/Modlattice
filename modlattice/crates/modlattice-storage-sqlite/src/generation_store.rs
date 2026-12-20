//! `GenerationRepository` 的 SQLite 实现（B06 §10：生成计划/执行记录 DB 索引）。
//!
//! 表结构来自 `migrations/0010_generation_and_project_baseline.sql`。
//! **JSONL 是生成操作的主记录，本 store 只是可重建的关系索引**——与
//! [`crate::journal_store`] 对 Workspace Journal 的定位一致。
//!
//! 幂等口径：`save_plan` 对同一 `request_id` 且 `plan_hash` 相同视为重放（返回 Ok，
//! 不改子行）；`plan_hash` 不同则 `AlreadyExists`（一个请求的确定输入指纹不得漂移）。
//! `save_record` 是追加语义（一次请求可有多次执行尝试）。

use modlattice_kernel::ProjectId;
use modlattice_repository::{
    GenerationArtifactRecord, GenerationPlanRecord, GenerationRecord, GenerationRepository,
    RepositoryError, RepositoryResult,
};
use rusqlite::params;

use crate::store::{SqliteStore, map_sql, read_project_id, read_timestamp, stamp, window};

const PLAN_COLUMNS: &str = "request_id, project_id, prototype_id, prototype_version, \
    baseline_ref, mapping_ref, plan_hash, overwrite_policy, created_at";

const RECORD_COLUMNS: &str = "request_id, project_id, plan_hash, success, written_paths, \
    skipped_paths, errors, journal_ref, recorded_at";

fn bool_text(value: bool) -> &'static str {
    if value { "1" } else { "0" }
}

fn parse_string_list(text: &str) -> Vec<String> {
    serde_json::from_str(text).unwrap_or_default()
}

fn json_list(items: &[String]) -> RepositoryResult<String> {
    serde_json::to_string(items)
        .map_err(|e| RepositoryError::serialization(format!("路径列表序列化失败：{e}")))
}

fn read_plan_row(cells: &[String]) -> RepositoryResult<GenerationPlanRecord> {
    Ok(GenerationPlanRecord {
        request_id: cells[0].clone(),
        project_id: read_project_id("project_id", &cells[1])?,
        prototype_id: cells[2].clone(),
        prototype_version: cells[3].clone(),
        baseline_ref: cells[4].clone(),
        mapping_ref: cells[5].clone(),
        plan_hash: cells[6].clone(),
        overwrite_policy: cells[7].clone(),
        artifacts: Vec::new(),
        created_at: read_timestamp(
            modlattice_repository::AssetKind::Execution,
            "created_at",
            &cells[8],
        )?,
    })
}

fn read_artifact_row(cells: &[String]) -> GenerationArtifactRecord {
    GenerationArtifactRecord {
        request_id: cells[0].clone(),
        artifact_id: cells[1].clone(),
        target_path: cells[2].clone(),
        ownership: cells[3].clone(),
        template_ref: cells[4].clone(),
        depends_on: parse_string_list(&cells[5]),
    }
}

fn read_record_row(cells: &[String]) -> RepositoryResult<GenerationRecord> {
    Ok(GenerationRecord {
        request_id: cells[0].clone(),
        project_id: read_project_id("project_id", &cells[1])?,
        plan_hash: cells[2].clone(),
        success: cells[3] == "1",
        written_paths: parse_string_list(&cells[4]),
        skipped_paths: parse_string_list(&cells[5]),
        errors: parse_string_list(&cells[6]),
        journal_ref: if cells[7].is_empty() {
            None
        } else {
            Some(cells[7].clone())
        },
        recorded_at: read_timestamp(
            modlattice_repository::AssetKind::Execution,
            "recorded_at",
            &cells[8],
        )?,
    })
}

impl GenerationRepository for SqliteStore {
    fn save_plan(&self, plan: &GenerationPlanRecord) -> RepositoryResult<()> {
        let mut guard = self.conn()?;
        let existing: Vec<Vec<String>> = window(
            &guard,
            &format!("SELECT {PLAN_COLUMNS} FROM generation_plans WHERE request_id = ?1"),
            &[&plan.request_id as &dyn rusqlite::ToSql],
        )?;
        if let Some(cells) = existing.first() {
            if cells[6] == plan.plan_hash {
                // 重放：确定输入指纹一致，视为幂等，不改子行。
                return Ok(());
            }
            return Err(RepositoryError::already_exists(
                modlattice_repository::AssetKind::Execution,
                plan.request_id.clone(),
                format!(
                    "同一 request_id 已存不同 plan_hash（{}≠{}）：确定输入指纹不得漂移",
                    cells[6], plan.plan_hash
                ),
            ));
        }
        let tx = guard.transaction().map_err(map_sql)?;
        tx.execute(
            "INSERT INTO generation_plans (request_id, project_id, prototype_id, \
             prototype_version, baseline_ref, mapping_ref, plan_hash, overwrite_policy, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                plan.request_id,
                plan.project_id.to_string(),
                plan.prototype_id,
                plan.prototype_version,
                plan.baseline_ref,
                plan.mapping_ref,
                plan.plan_hash,
                plan.overwrite_policy,
                stamp(&plan.created_at),
            ],
        )
        .map_err(map_sql)?;
        for artifact in &plan.artifacts {
            let depends_json = json_list(&artifact.depends_on)?;
            tx.execute(
                "INSERT INTO generation_artifacts (request_id, artifact_id, target_path, \
                 ownership, template_ref, depends_on) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    plan.request_id,
                    artifact.artifact_id,
                    artifact.target_path,
                    artifact.ownership,
                    artifact.template_ref,
                    depends_json,
                ],
            )
            .map_err(map_sql)?;
        }
        tx.commit().map_err(map_sql)
    }

    fn find_plan(&self, request_id: &str) -> RepositoryResult<Option<GenerationPlanRecord>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!("SELECT {PLAN_COLUMNS} FROM generation_plans WHERE request_id = ?1"),
            &[&request_id as &dyn rusqlite::ToSql],
        )?;
        let Some(cells) = rows.first() else {
            return Ok(None);
        };
        let mut plan = read_plan_row(cells)?;
        let artifact_rows = window(
            &guard,
            "SELECT request_id, artifact_id, target_path, ownership, template_ref, depends_on \
             FROM generation_artifacts WHERE request_id = ?1 ORDER BY artifact_id ASC",
            &[&request_id as &dyn rusqlite::ToSql],
        )?;
        plan.artifacts = artifact_rows.iter().map(|c| read_artifact_row(c)).collect();
        Ok(Some(plan))
    }

    fn save_record(&self, record: &GenerationRecord) -> RepositoryResult<()> {
        let guard = self.conn()?;
        let written = json_list(&record.written_paths)?;
        let skipped = json_list(&record.skipped_paths)?;
        let errors = json_list(&record.errors)?;
        guard
            .execute(
                "INSERT INTO generation_records (request_id, project_id, plan_hash, success, \
                 written_paths, skipped_paths, errors, journal_ref, recorded_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    record.request_id,
                    record.project_id.to_string(),
                    record.plan_hash,
                    bool_text(record.success),
                    written,
                    skipped,
                    errors,
                    record.journal_ref.clone().unwrap_or_default(),
                    stamp(&record.recorded_at),
                ],
            )
            .map_err(map_sql)?;
        Ok(())
    }

    fn latest_record_for_request(
        &self,
        request_id: &str,
    ) -> RepositoryResult<Option<GenerationRecord>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!(
                "SELECT {RECORD_COLUMNS} FROM generation_records WHERE request_id = ?1 \
                 ORDER BY recorded_at DESC, record_id DESC LIMIT 1"
            ),
            &[&request_id as &dyn rusqlite::ToSql],
        )?;
        match rows.first() {
            Some(cells) => read_record_row(cells).map(Some),
            None => Ok(None),
        }
    }

    fn list_records_for_project(
        &self,
        project_id: ProjectId,
    ) -> RepositoryResult<Vec<GenerationRecord>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!(
                "SELECT {RECORD_COLUMNS} FROM generation_records WHERE project_id = ?1 \
                 ORDER BY recorded_at ASC, record_id ASC"
            ),
            &[&project_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        rows.iter().map(|c| read_record_row(c)).collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::Timestamp;
    use modlattice_repository::{
        GenerationArtifactRecord, ProjectLifecycleStatusRecord, ProjectRecord, ProjectRepository,
        ownership_text,
    };

    fn temp_store() -> (SqliteStore, std::path::PathBuf) {
        let dir = crate::test_util::unique_data_dir("generation-store");
        let store = SqliteStore::open(&dir).unwrap();
        (store, dir)
    }

    fn make_project(store: &SqliteStore) -> ProjectId {
        let now = Timestamp::now_utc();
        let pid = ProjectId::generate();
        let project = ProjectRecord {
            project_id: pid,
            name: "gen-test".into(),
            description: "desc".into(),
            lifecycle_status: ProjectLifecycleStatusRecord::Created,
            primary_model_id: None,
            active_baseline_id: None,
            workspace_id: None,
            created_at: now,
            updated_at: now,
        };
        <SqliteStore as ProjectRepository>::insert(store, &project).unwrap();
        pid
    }

    fn sample_plan(pid: ProjectId) -> GenerationPlanRecord {
        GenerationPlanRecord {
            request_id: "req-001".into(),
            project_id: pid,
            prototype_id: "com.example.test".into(),
            prototype_version: "1.0.0".into(),
            baseline_ref: "baseline-001".into(),
            mapping_ref: "mapping-001".into(),
            plan_hash: "abc123".into(),
            overwrite_policy: "SAFE_UPDATE".into(),
            artifacts: vec![
                GenerationArtifactRecord {
                    request_id: "req-001".into(),
                    artifact_id: "a-1".into(),
                    target_path: "src/main.rs".into(),
                    ownership: ownership_text::GENERATED.into(),
                    template_ref: "main_template".into(),
                    depends_on: vec![],
                },
                GenerationArtifactRecord {
                    request_id: "req-001".into(),
                    artifact_id: "a-2".into(),
                    target_path: "src/lib.rs".into(),
                    ownership: ownership_text::HYBRID.into(),
                    template_ref: "lib_template".into(),
                    depends_on: vec!["a-1".into()],
                },
            ],
            created_at: Timestamp::now_utc(),
        }
    }

    #[test]
    fn save_and_find_plan_roundtrip() {
        let (store, dir) = temp_store();
        let pid = make_project(&store);
        let plan = sample_plan(pid);
        store.save_plan(&plan).unwrap();

        let found = store.find_plan("req-001").unwrap().unwrap();
        assert_eq!(found.plan_hash, "abc123");
        assert_eq!(found.artifacts.len(), 2);
        // 按 artifact_id 稳定序回读。
        assert_eq!(found.artifacts[0].artifact_id, "a-1");
        assert_eq!(found.artifacts[1].depends_on, vec!["a-1".to_string()]);
        assert_eq!(found.artifacts[1].ownership, ownership_text::HYBRID);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_plan_is_idempotent_on_same_hash_and_conflicts_on_drift() {
        let (store, dir) = temp_store();
        let pid = make_project(&store);
        let plan = sample_plan(pid);
        store.save_plan(&plan).unwrap();
        // 相同 hash 重放幂等。
        store.save_plan(&plan).unwrap();
        // 改 hash 必须被拦下。
        let mut drifted = plan.clone();
        drifted.plan_hash = "different".into();
        let err = store
            .save_plan(&drifted)
            .expect_err("确定输入指纹漂移必须报错");
        assert_eq!(err.as_str(), "AlreadyExists");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn record_append_and_latest_and_list() {
        let (store, dir) = temp_store();
        let pid = make_project(&store);
        let now = Timestamp::now_utc();
        let rec = |suffix: &str, written: Vec<String>| GenerationRecord {
            request_id: "req-001".into(),
            project_id: pid,
            plan_hash: "abc123".into(),
            success: true,
            written_paths: written,
            skipped_paths: vec![],
            errors: vec![suffix.into()],
            journal_ref: Some(format!("journal/{suffix}.jsonl")),
            recorded_at: now,
        };
        store
            .save_record(&rec("first", vec!["src/main.rs".into()]))
            .unwrap();
        store
            .save_record(&rec("second", vec!["src/lib.rs".into()]))
            .unwrap();

        let latest = store.latest_record_for_request("req-001").unwrap().unwrap();
        assert_eq!(latest.errors, vec!["second".to_string()]);
        assert_eq!(latest.journal_ref.as_deref(), Some("journal/second.jsonl"));

        let all = store.list_records_for_project(pid).unwrap();
        assert_eq!(all.len(), 2);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
