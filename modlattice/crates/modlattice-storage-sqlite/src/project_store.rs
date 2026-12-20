//! `ProjectRepository` 的 SQLite 实现（MLT-ARCH-010 §4）。

use modlattice_kernel::{BaselineId, ModelId, ProjectId, Timestamp, WorkspaceId};
use modlattice_repository::{
    AssetKind, FrozenArtifactRecord, ProjectBaselineRecord, ProjectBaselineRepository,
    ProjectLifecycleStatusRecord, ProjectRecord, ProjectRepository, RepositoryError,
    RepositoryResult,
};
use rusqlite::{OptionalExtension, params};

use crate::store::{
    SqliteStore, map_sql, read_baseline_id, read_model_id, read_project_id, read_timestamp,
    read_workspace_id, stamp,
};

/// 从一行数据重建 `ProjectRecord`。
fn read_project(cells: &[String]) -> RepositoryResult<ProjectRecord> {
    // 列序与 INSERT/SELECT 严格对应。
    Ok(ProjectRecord {
        project_id: read_project_id("project_id", &cells[0])?,
        name: cells[1].clone(),
        description: cells[2].clone(),
        lifecycle_status: parse_lifecycle(&cells[3])?,
        primary_model_id: parse_optional_identity(&cells[4], read_model_id)?,
        active_baseline_id: parse_optional_identity(&cells[5], read_baseline_id)?,
        workspace_id: parse_optional_identity(&cells[6], read_workspace_id)?,
        created_at: read_timestamp(AssetKind::Project, "created_at", &cells[7])?,
        updated_at: read_timestamp(AssetKind::Project, "updated_at", &cells[8])?,
    })
}

/// 解析可选身份列：空字符串 → None，否则经给定解析函数。
fn parse_optional_identity<T>(
    text: &str,
    parser: impl Fn(&str, &str) -> RepositoryResult<T>,
) -> RepositoryResult<Option<T>> {
    if text.is_empty() {
        return Ok(None);
    }
    parser("optional_column", text).map(Some)
}

fn parse_lifecycle(text: &str) -> RepositoryResult<ProjectLifecycleStatusRecord> {
    match text {
        "CREATED" => Ok(ProjectLifecycleStatusRecord::Created),
        "INITIALIZING" => Ok(ProjectLifecycleStatusRecord::Initializing),
        "ACTIVE" => Ok(ProjectLifecycleStatusRecord::Active),
        "ARCHIVED" => Ok(ProjectLifecycleStatusRecord::Archived),
        "DELETED" => Ok(ProjectLifecycleStatusRecord::Deleted),
        other => Err(RepositoryError::integrity(
            AssetKind::Project,
            "lifecycle_status",
            format!("未知生命周期状态：{other}"),
        )),
    }
}

fn lifecycle_text(status: ProjectLifecycleStatusRecord) -> &'static str {
    status.as_str()
}

const SELECT_COLUMNS: &str = "project_id, name, description, lifecycle_status, primary_model_id, \
     active_baseline_id, workspace_id, created_at, updated_at";

fn fetch_project(
    guard: &rusqlite::Connection,
    project_id: ProjectId,
) -> RepositoryResult<Option<ProjectRecord>> {
    let sql = format!("SELECT {SELECT_COLUMNS} FROM projects WHERE project_id = ?1");
    let mut stmt = guard.prepare(&sql).map_err(map_sql)?;
    let row = stmt
        .query_row(params![project_id.to_string()], |row| {
            let mut cells = Vec::with_capacity(9);
            for i in 0..9 {
                cells.push(row.get::<_, String>(i).unwrap_or_default());
            }
            Ok(cells)
        })
        .optional()
        .map_err(map_sql)?;
    match row {
        Some(cells) => read_project(&cells).map(Some),
        None => Ok(None),
    }
}

impl ProjectRepository for SqliteStore {
    fn insert(&self, record: &ProjectRecord) -> RepositoryResult<ProjectRecord> {
        let guard = self.conn()?;
        guard
            .execute(
                "INSERT INTO projects (project_id, name, description, lifecycle_status, \
                 primary_model_id, active_baseline_id, workspace_id, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    record.project_id.to_string(),
                    record.name,
                    record.description,
                    lifecycle_text(record.lifecycle_status),
                    record
                        .primary_model_id
                        .map(|id| id.to_string())
                        .unwrap_or_default(),
                    record
                        .active_baseline_id
                        .map(|id| id.to_string())
                        .unwrap_or_default(),
                    record
                        .workspace_id
                        .map(|id| id.to_string())
                        .unwrap_or_default(),
                    stamp(&record.created_at),
                    stamp(&record.updated_at),
                ],
            )
            .map_err(map_sql)?;
        fetch_project(&guard, record.project_id)?
            .ok_or_else(|| RepositoryError::storage("插入后无法读回 Project 记录"))
    }

    fn get(&self, project_id: ProjectId) -> RepositoryResult<Option<ProjectRecord>> {
        let guard = self.conn()?;
        fetch_project(&guard, project_id)
    }

    fn update_lifecycle_status(
        &self,
        project_id: ProjectId,
        status: ProjectLifecycleStatusRecord,
    ) -> RepositoryResult<ProjectRecord> {
        let guard = self.conn()?;
        let now = Timestamp::now_utc();
        guard
            .execute(
                "UPDATE projects SET lifecycle_status = ?1, updated_at = ?2 WHERE project_id = ?3",
                params![lifecycle_text(status), stamp(&now), project_id.to_string()],
            )
            .map_err(map_sql)?;
        fetch_project(&guard, project_id)?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Project,
                project_id.to_string(),
                "更新状态时记录不存在",
            )
        })
    }

    fn update_workspace(
        &self,
        project_id: ProjectId,
        workspace_id: WorkspaceId,
    ) -> RepositoryResult<ProjectRecord> {
        let guard = self.conn()?;
        let now = Timestamp::now_utc();
        guard
            .execute(
                "UPDATE projects SET workspace_id = ?1, updated_at = ?2 WHERE project_id = ?3",
                params![
                    workspace_id.to_string(),
                    stamp(&now),
                    project_id.to_string()
                ],
            )
            .map_err(map_sql)?;
        fetch_project(&guard, project_id)?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Project,
                project_id.to_string(),
                "更新状态时记录不存在",
            )
        })
    }

    fn update_model_binding(
        &self,
        project_id: ProjectId,
        model_id: Option<ModelId>,
        baseline_id: Option<BaselineId>,
    ) -> RepositoryResult<ProjectRecord> {
        let guard = self.conn()?;
        let now = Timestamp::now_utc();
        guard
            .execute(
                "UPDATE projects SET primary_model_id = ?1, active_baseline_id = ?2, \
                 updated_at = ?3 WHERE project_id = ?4",
                params![
                    model_id.map(|id| id.to_string()).unwrap_or_default(),
                    baseline_id.map(|id| id.to_string()).unwrap_or_default(),
                    stamp(&now),
                    project_id.to_string(),
                ],
            )
            .map_err(map_sql)?;
        fetch_project(&guard, project_id)?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Project,
                project_id.to_string(),
                "更新状态时记录不存在",
            )
        })
    }

    fn list_all(&self) -> RepositoryResult<Vec<ProjectRecord>> {
        let guard = self.conn()?;
        let sql = format!("SELECT {SELECT_COLUMNS} FROM projects ORDER BY created_at");
        let rows = crate::store::window(&guard, &sql, &[])?;
        rows.iter().map(|c| read_project(c)).collect()
    }

    fn list_by_status(
        &self,
        status: ProjectLifecycleStatusRecord,
    ) -> RepositoryResult<Vec<ProjectRecord>> {
        let guard = self.conn()?;
        let sql = format!(
            "SELECT {SELECT_COLUMNS} FROM projects WHERE lifecycle_status = ?1 ORDER BY created_at"
        );
        let rows = crate::store::window(
            &guard,
            &sql,
            &[&lifecycle_text(status) as &dyn rusqlite::ToSql],
        )?;
        rows.iter().map(|c| read_project(c)).collect()
    }

    fn delete(&self, project_id: ProjectId) -> RepositoryResult<()> {
        let guard = self.conn()?;
        let now = Timestamp::now_utc();
        guard
            .execute(
                "UPDATE projects SET lifecycle_status = 'DELETED', updated_at = ?1 WHERE project_id = ?2",
                params![stamp(&now), project_id.to_string()],
            )
            .map_err(map_sql)?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// B07 §7：Project Baseline 真冻结落库。
//
// 端口只忠实持久化调用方提交的记录；「仅业务验证通过才建立」由领域层
// `modlattice-workspace::project::baseline` 在进入本端口前把关，存储层再对 `verified`
// 与 `frozen_digest` 做二次一致性校验，拒绝空占位与摘要不符（防旁路写入）。
// ---------------------------------------------------------------------------

/// `project_baselines` 的读取列序（与 INSERT 严格对应）。
const BASELINE_COLUMNS: &str = "baseline_id, project_id, name, requirement_baseline_id, \
    model_baseline_id, prototype_version_ref, generation_record_id, created_at, artifact_digests, \
    build_execution_ref, test_execution_ref, verification_evidence_ids, frozen_digest, verified";

fn is_hex64(text: &str) -> bool {
    text.len() == 64 && text.chars().all(|c| c.is_ascii_hexdigit())
}

fn artifact_json(items: &[FrozenArtifactRecord]) -> RepositoryResult<String> {
    serde_json::to_string(items).map_err(|error| {
        RepositoryError::serialization(format!("Artifact 摘要集合序列化失败：{error}"))
    })
}

fn parse_artifacts(text: &str) -> RepositoryResult<Vec<FrozenArtifactRecord>> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(text).map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Baseline,
            "artifact_digests",
            format!("产物摘要集合不可反序列化：{error}"),
        )
    })
}

fn string_list_json(items: &[String]) -> RepositoryResult<String> {
    serde_json::to_string(items)
        .map_err(|error| RepositoryError::serialization(format!("证据集合序列化失败：{error}")))
}

fn parse_string_list(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    serde_json::from_str(text).unwrap_or_default()
}

fn parse_optional_i64(text: &str) -> Option<i64> {
    text.trim().parse::<i64>().ok()
}

/// 从一行重建 `ProjectBaselineRecord`（cells 顺序与 `BASELINE_COLUMNS` 一致）。
fn read_baseline(cells: &[String]) -> RepositoryResult<ProjectBaselineRecord> {
    Ok(ProjectBaselineRecord {
        baseline_id: read_baseline_id("baseline_id", &cells[0])?,
        project_id: read_project_id("project_id", &cells[1])?,
        name: cells[2].clone(),
        requirement_baseline_id: parse_optional_identity(&cells[3], read_baseline_id)?,
        model_baseline_id: parse_optional_identity(&cells[4], read_baseline_id)?,
        prototype_version_ref: cells[5].clone(),
        generation_record_id: parse_optional_i64(&cells[6]),
        created_at: read_timestamp(AssetKind::Baseline, "created_at", &cells[7])?,
        artifact_digests: parse_artifacts(&cells[8])?,
        build_execution_ref: if cells[9].is_empty() {
            None
        } else {
            Some(cells[9].clone())
        },
        test_execution_ref: if cells[10].is_empty() {
            None
        } else {
            Some(cells[10].clone())
        },
        verification_evidence_ids: parse_string_list(&cells[11]),
        frozen_digest: cells[12].clone(),
        verified: cells[13] == "1",
    })
}

fn fetch_baseline(
    guard: &rusqlite::Connection,
    baseline_id: BaselineId,
) -> RepositoryResult<Option<ProjectBaselineRecord>> {
    let sql = format!("SELECT {BASELINE_COLUMNS} FROM project_baselines WHERE baseline_id = ?1");
    // 经 `window` 读取：它把 INTEGER/NULL 统一转成文本，`get::<String>` 无法把
    // `verified`/`generation_record_id` 整型列 coerce 成字符串。
    let rows = crate::store::window(guard, &sql, &[&baseline_id.to_string()])?;
    match rows.first() {
        Some(cells) => read_baseline(cells).map(Some),
        None => Ok(None),
    }
}

impl ProjectBaselineRepository for SqliteStore {
    fn save(&self, record: &ProjectBaselineRecord) -> RepositoryResult<ProjectBaselineRecord> {
        // 二次一致性校验：拒绝旁路写入的空壳基线。
        if !record.verified {
            return Err(RepositoryError::integrity(
                AssetKind::Baseline,
                record.baseline_id.to_string(),
                "Project Baseline 仅在业务验证通过后才可建立（verified=false）",
            ));
        }
        if !is_hex64(&record.frozen_digest) {
            return Err(RepositoryError::integrity(
                AssetKind::Baseline,
                record.baseline_id.to_string(),
                "frozen_digest 必须为 64 位十六进制确定性摘要",
            ));
        }
        if record.name.trim().is_empty() {
            return Err(RepositoryError::integrity(
                AssetKind::Baseline,
                record.baseline_id.to_string(),
                "基线名称不得为空占位",
            ));
        }
        if record.artifact_digests.is_empty() || record.verification_evidence_ids.is_empty() {
            return Err(RepositoryError::integrity(
                AssetKind::Baseline,
                record.baseline_id.to_string(),
                "冻结载荷不完整：至少需要一个 Artifact 摘要与一条 Verification 证据",
            ));
        }

        let guard = self.conn()?;
        // 幂等：同 baseline_id 已存在 → 直接返回既有记录（重放不产生新行）。
        if let Some(existing) = fetch_baseline(&guard, record.baseline_id)? {
            return Ok(existing);
        }
        let artifacts = artifact_json(&record.artifact_digests)?;
        let evidence = string_list_json(&record.verification_evidence_ids)?;
        guard
            .execute(
                "INSERT INTO project_baselines (baseline_id, project_id, name, \
                 requirement_baseline_id, model_baseline_id, prototype_version_ref, \
                 generation_record_id, created_at, artifact_digests, build_execution_ref, \
                 test_execution_ref, verification_evidence_ids, frozen_digest, verified) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![
                    record.baseline_id.to_string(),
                    record.project_id.to_string(),
                    record.name,
                    record
                        .requirement_baseline_id
                        .map(|id| id.to_string())
                        .unwrap_or_default(),
                    record
                        .model_baseline_id
                        .map(|id| id.to_string())
                        .unwrap_or_default(),
                    record.prototype_version_ref,
                    record.generation_record_id,
                    stamp(&record.created_at),
                    artifacts,
                    record.build_execution_ref.clone().unwrap_or_default(),
                    record.test_execution_ref.clone().unwrap_or_default(),
                    evidence,
                    record.frozen_digest,
                    if record.verified { 1_i64 } else { 0_i64 },
                ],
            )
            .map_err(map_sql)?;
        fetch_baseline(&guard, record.baseline_id)?
            .ok_or_else(|| RepositoryError::storage("插入后无法读回 Project Baseline 记录"))
    }

    fn get(&self, baseline_id: BaselineId) -> RepositoryResult<Option<ProjectBaselineRecord>> {
        let guard = self.conn()?;
        fetch_baseline(&guard, baseline_id)
    }

    fn list_by_project(
        &self,
        project_id: ProjectId,
    ) -> RepositoryResult<Vec<ProjectBaselineRecord>> {
        let guard = self.conn()?;
        let sql = format!(
            "SELECT {BASELINE_COLUMNS} FROM project_baselines WHERE project_id = ?1 \
             ORDER BY created_at ASC, baseline_id ASC"
        );
        let rows = crate::store::window(&guard, &sql, &[&project_id.to_string()])?;
        rows.iter().map(|c| read_baseline(c)).collect()
    }

    fn latest_for_project(
        &self,
        project_id: ProjectId,
    ) -> RepositoryResult<Option<ProjectBaselineRecord>> {
        let guard = self.conn()?;
        let sql = format!(
            "SELECT {BASELINE_COLUMNS} FROM project_baselines WHERE project_id = ?1 \
             ORDER BY created_at DESC, baseline_id DESC LIMIT 1"
        );
        let rows = crate::store::window(&guard, &sql, &[&project_id.to_string()])?;
        rows.first().map(|c| read_baseline(c)).transpose()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::{ProjectId, Timestamp};

    fn temp_store() -> SqliteStore {
        // 原子序列号防并行碰撞：macOS 上 SystemTime 纳秒粒度有限，多线程 rapid
        // 取样可能得到相同值，仅靠 nanos 不足以保证临时目录唯一。
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "modlattice-project-store-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            serial
        ));
        SqliteStore::open(&dir).unwrap()
    }

    fn sample_record() -> ProjectRecord {
        let now = Timestamp::now_utc();
        ProjectRecord {
            project_id: ProjectId::generate(),
            name: "test-project".into(),
            description: "A test project".into(),
            lifecycle_status: ProjectLifecycleStatusRecord::Created,
            primary_model_id: None,
            active_baseline_id: None,
            workspace_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn insert_and_get_roundtrip() {
        let store = temp_store();
        let record = sample_record();
        let inserted = store.insert(&record).unwrap();
        assert_eq!(inserted.project_id, record.project_id);
        assert_eq!(inserted.name, "test-project");

        let fetched = ProjectRepository::get(&store, record.project_id)
            .unwrap()
            .unwrap();
        assert_eq!(fetched.project_id, record.project_id);
        assert_eq!(
            fetched.lifecycle_status,
            ProjectLifecycleStatusRecord::Created
        );

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn lifecycle_status_update() {
        let store = temp_store();
        let record = sample_record();
        store.insert(&record).unwrap();

        let updated = store
            .update_lifecycle_status(
                record.project_id,
                ProjectLifecycleStatusRecord::Initializing,
            )
            .unwrap();
        assert_eq!(
            updated.lifecycle_status,
            ProjectLifecycleStatusRecord::Initializing
        );

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn list_all_returns_inserted() {
        let store = temp_store();
        store.insert(&sample_record()).unwrap();
        store.insert(&sample_record()).unwrap();

        let all = store.list_all().unwrap();
        assert_eq!(all.len(), 2);

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn delete_marks_as_deleted() {
        let store = temp_store();
        let record = sample_record();
        store.insert(&record).unwrap();

        store.delete(record.project_id).unwrap();
        let fetched = ProjectRepository::get(&store, record.project_id)
            .unwrap()
            .unwrap();
        assert_eq!(
            fetched.lifecycle_status,
            ProjectLifecycleStatusRecord::Deleted
        );

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    // ---- B07 §7：Project Baseline 真冻结落库 ----

    /// 预先插入一个工程与一条生成记录，返回 (project_id, generation_record_id)。
    fn seed_project_and_generation(store: &SqliteStore) -> (ProjectId, i64) {
        let record = sample_record();
        store.insert(&record).unwrap();
        let project_id = record.project_id;
        let now = stamp(&Timestamp::now_utc());
        let guard = store.conn().unwrap();
        guard
            .execute(
                "INSERT INTO generation_records (request_id, project_id, plan_hash, success, recorded_at) \
                 VALUES (?1, ?2, ?3, 1, ?4)",
                params!["req-seed", project_id.to_string(), "hash-seed", now],
            )
            .unwrap();
        let record_id = guard.last_insert_rowid();
        drop(guard);
        (project_id, record_id)
    }

    fn sample_baseline(project_id: ProjectId, generation_record_id: i64) -> ProjectBaselineRecord {
        let now = Timestamp::now_utc();
        ProjectBaselineRecord {
            baseline_id: BaselineId::generate(),
            project_id,
            name: "release-1.0".into(),
            requirement_baseline_id: Some(BaselineId::generate()),
            model_baseline_id: Some(BaselineId::generate()),
            prototype_version_ref: "proto@v1".into(),
            generation_record_id: Some(generation_record_id),
            artifact_digests: vec![
                FrozenArtifactRecord {
                    path: "Cargo.toml".into(),
                    content_digest: "a".repeat(64),
                },
                FrozenArtifactRecord {
                    path: "src/main.rs".into(),
                    content_digest: "b".repeat(64),
                },
            ],
            build_execution_ref: Some("build-123".into()),
            test_execution_ref: Some("test-456".into()),
            verification_evidence_ids: vec!["ev-1".into(), "ev-2".into()],
            frozen_digest: "c".repeat(64),
            verified: true,
            created_at: now,
        }
    }

    #[test]
    fn project_baseline_roundtrip_persists_all_facts() {
        let store = temp_store();
        let (project_id, gen_id) = seed_project_and_generation(&store);
        let baseline = sample_baseline(project_id, gen_id);

        let saved = ProjectBaselineRepository::save(&store, &baseline).unwrap();
        assert_eq!(saved.baseline_id, baseline.baseline_id);
        assert!(saved.verified);
        assert_eq!(saved.generation_record_id, Some(gen_id));
        assert_eq!(saved.artifact_digests, baseline.artifact_digests);
        assert_eq!(
            saved.verification_evidence_ids,
            vec!["ev-1".to_string(), "ev-2".to_string()]
        );
        assert_eq!(saved.prototype_version_ref, "proto@v1");
        assert_eq!(saved.build_execution_ref.as_deref(), Some("build-123"));
        assert_eq!(saved.test_execution_ref.as_deref(), Some("test-456"));
        assert_eq!(
            saved.requirement_baseline_id,
            baseline.requirement_baseline_id
        );
        assert_eq!(saved.model_baseline_id, baseline.model_baseline_id);

        let fetched = ProjectBaselineRepository::get(&store, baseline.baseline_id)
            .unwrap()
            .expect("刚写入的基线必须可读回");
        assert_eq!(fetched.frozen_digest, baseline.frozen_digest);
        assert_eq!(fetched.artifact_digests.len(), 2);

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn project_baseline_save_is_idempotent() {
        let store = temp_store();
        let (project_id, gen_id) = seed_project_and_generation(&store);
        let baseline = sample_baseline(project_id, gen_id);

        ProjectBaselineRepository::save(&store, &baseline).unwrap();
        // 同 baseline_id 重放：不产生新行，幂等返回既有记录。
        let again = ProjectBaselineRepository::save(&store, &baseline).unwrap();
        assert_eq!(again.baseline_id, baseline.baseline_id);
        let all = ProjectBaselineRepository::list_by_project(&store, project_id).unwrap();
        assert_eq!(all.len(), 1, "重放不得产生第二条基线");

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn rejects_unverified_baseline() {
        let store = temp_store();
        let (project_id, gen_id) = seed_project_and_generation(&store);
        let mut baseline = sample_baseline(project_id, gen_id);
        baseline.verified = false;

        let err = ProjectBaselineRepository::save(&store, &baseline).expect_err("未验证必须拒绝");
        assert_eq!(err.as_str(), "IntegrityViolation");

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn rejects_placeholder_or_short_digest() {
        let store = temp_store();
        let (project_id, gen_id) = seed_project_and_generation(&store);

        // 空占位冻结摘要。
        let mut blank = sample_baseline(project_id, gen_id);
        blank.frozen_digest = String::new();
        let err = ProjectBaselineRepository::save(&store, &blank).expect_err("空摘要必须拒绝");
        assert_eq!(err.as_str(), "IntegrityViolation");

        // 非 64 位十六进制。
        let mut short = sample_baseline(project_id, gen_id);
        short.frozen_digest = "abc123".into();
        let err = ProjectBaselineRepository::save(&store, &short).expect_err("短摘要必须拒绝");
        assert_eq!(err.as_str(), "IntegrityViolation");

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn list_and_latest_use_real_created_at_ordering() {
        let store = temp_store();
        let (project_id, gen_id) = seed_project_and_generation(&store);

        let mut older = sample_baseline(project_id, gen_id);
        older.name = "older".into();
        older.created_at = Timestamp::from_unix_nanos(1_700_000_000_000_000_000).unwrap();
        let mut newer = sample_baseline(project_id, gen_id);
        newer.name = "newer".into();
        newer.created_at = Timestamp::from_unix_nanos(1_800_000_000_000_000_000).unwrap();

        // 先写 newer，后写 older：验证排序看 created_at 而非写入序。
        ProjectBaselineRepository::save(&store, &newer).unwrap();
        ProjectBaselineRepository::save(&store, &older).unwrap();

        let all = ProjectBaselineRepository::list_by_project(&store, project_id).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].name, "older");
        assert_eq!(all[1].name, "newer");

        let latest = ProjectBaselineRepository::latest_for_project(&store, project_id)
            .unwrap()
            .expect("存在基线");
        assert_eq!(latest.name, "newer");

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }
}
