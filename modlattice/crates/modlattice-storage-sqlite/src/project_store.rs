//! `ProjectRepository` 的 SQLite 实现（MLT-ARCH-010 §4）。

use modlattice_kernel::{BaselineId, ModelId, ProjectId, Timestamp, WorkspaceId};
use modlattice_repository::{
    AssetKind, ProjectLifecycleStatusRecord, ProjectRecord, ProjectRepository, RepositoryError,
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::{ProjectId, Timestamp};

    fn temp_store() -> SqliteStore {
        let dir = std::env::temp_dir().join(format!(
            "modlattice-project-store-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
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

        let fetched = store.get(record.project_id).unwrap().unwrap();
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
        let fetched = store.get(record.project_id).unwrap().unwrap();
        assert_eq!(
            fetched.lifecycle_status,
            ProjectLifecycleStatusRecord::Deleted
        );

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }
}
