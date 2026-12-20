//! `WorkspaceRepository` 与 `ArtifactRepository` 的 SQLite 实现（MLT-ARCH-010 §5~§6）。

use modlattice_kernel::{ArtifactId, ProjectId, Timestamp, WorkspaceId};
use modlattice_repository::{
    ArtifactRecord, ArtifactRepository, AssetKind, RepositoryError, RepositoryResult,
    WorkspaceRecord, WorkspaceRepository, WorkspaceTypeRecord,
};
use rusqlite::params;

use crate::store::{
    SqliteStore, map_sql, read_artifact_id, read_project_id, read_timestamp, read_workspace_id,
    stamp, window,
};

fn parse_workspace_type(text: &str) -> RepositoryResult<WorkspaceTypeRecord> {
    match text {
        "LOCAL" => Ok(WorkspaceTypeRecord::Local),
        "TEMPORARY" => Ok(WorkspaceTypeRecord::Temporary),
        other => Err(RepositoryError::integrity(
            AssetKind::Workspace,
            "workspace_type",
            format!("未知 Workspace 类型：{other}"),
        )),
    }
}

fn workspace_type_text(t: WorkspaceTypeRecord) -> &'static str {
    match t {
        WorkspaceTypeRecord::Local => "LOCAL",
        WorkspaceTypeRecord::Temporary => "TEMPORARY",
    }
}

const WS_COLUMNS: &str = "workspace_id, project_id, name, workspace_type, root_path, needs_recovery, created_at, updated_at";

fn read_workspace(cells: &[String]) -> RepositoryResult<WorkspaceRecord> {
    Ok(WorkspaceRecord {
        workspace_id: read_workspace_id("workspace_id", &cells[0])?,
        project_id: read_project_id("project_id", &cells[1])?,
        name: cells[2].clone(),
        workspace_type: parse_workspace_type(&cells[3])?,
        root_path: cells[4].clone(),
        needs_recovery: cells[5] == "1",
        created_at: read_timestamp(AssetKind::Workspace, "created_at", &cells[6])?,
        updated_at: read_timestamp(AssetKind::Workspace, "updated_at", &cells[7])?,
    })
}

fn fetch_workspace(
    guard: &rusqlite::Connection,
    workspace_id: WorkspaceId,
) -> RepositoryResult<Option<WorkspaceRecord>> {
    let sql = format!("SELECT {WS_COLUMNS} FROM workspaces WHERE workspace_id = ?1");
    let rows = window(
        guard,
        &sql,
        &[&workspace_id.to_string() as &dyn rusqlite::ToSql],
    )?;
    match rows.first() {
        Some(cells) => read_workspace(cells).map(Some),
        None => Ok(None),
    }
}

impl WorkspaceRepository for SqliteStore {
    fn insert(&self, record: &WorkspaceRecord) -> RepositoryResult<WorkspaceRecord> {
        let guard = self.conn()?;
        guard
            .execute(
                "INSERT INTO workspaces (workspace_id, project_id, name, workspace_type, \
                 root_path, needs_recovery, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    record.workspace_id.to_string(),
                    record.project_id.to_string(),
                    record.name,
                    workspace_type_text(record.workspace_type),
                    record.root_path,
                    if record.needs_recovery { 1 } else { 0 },
                    stamp(&record.created_at),
                    stamp(&record.updated_at),
                ],
            )
            .map_err(map_sql)?;
        fetch_workspace(&guard, record.workspace_id)?
            .ok_or_else(|| RepositoryError::storage("插入后无法读回 Workspace 记录"))
    }

    fn get(&self, workspace_id: WorkspaceId) -> RepositoryResult<Option<WorkspaceRecord>> {
        let guard = self.conn()?;
        fetch_workspace(&guard, workspace_id)
    }

    fn find_by_project(&self, project_id: ProjectId) -> RepositoryResult<Vec<WorkspaceRecord>> {
        let guard = self.conn()?;
        let sql = format!(
            "SELECT {WS_COLUMNS} FROM workspaces WHERE project_id = ?1 ORDER BY created_at"
        );
        let rows = window(
            &guard,
            &sql,
            &[&project_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        rows.iter().map(|c| read_workspace(c)).collect()
    }

    fn update_recovery_status(
        &self,
        workspace_id: WorkspaceId,
        needs_recovery: bool,
    ) -> RepositoryResult<WorkspaceRecord> {
        let guard = self.conn()?;
        let now = Timestamp::now_utc();
        guard
            .execute(
                "UPDATE workspaces SET needs_recovery = ?1, updated_at = ?2 WHERE workspace_id = ?3",
                params![if needs_recovery { 1 } else { 0 }, stamp(&now), workspace_id.to_string()],
            )
            .map_err(map_sql)?;
        fetch_workspace(&guard, workspace_id)?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Workspace,
                workspace_id.to_string(),
                "更新恢复状态时记录不存在",
            )
        })
    }

    fn list_all(&self) -> RepositoryResult<Vec<WorkspaceRecord>> {
        let guard = self.conn()?;
        let sql = format!("SELECT {WS_COLUMNS} FROM workspaces ORDER BY created_at");
        let rows = window(&guard, &sql, &[])?;
        rows.iter().map(|c| read_workspace(c)).collect()
    }

    fn delete(&self, workspace_id: WorkspaceId) -> RepositoryResult<()> {
        let guard = self.conn()?;
        guard
            .execute(
                "DELETE FROM workspaces WHERE workspace_id = ?1",
                params![workspace_id.to_string()],
            )
            .map_err(map_sql)?;
        Ok(())
    }
}

// ---------- ArtifactRepository ----------

const ART_COLUMNS: &str = "artifact_id, workspace_id, project_id, file_path, ownership, content_hash, \
     source_model_id, source_baseline_id, source_trace_id, last_generated_at, \
     last_observed_hash, created_at, updated_at";

fn read_artifact(cells: &[String]) -> RepositoryResult<ArtifactRecord> {
    Ok(ArtifactRecord {
        artifact_id: read_artifact_id("artifact_id", &cells[0])?,
        workspace_id: read_workspace_id("workspace_id", &cells[1])?,
        project_id: read_project_id("project_id", &cells[2])?,
        file_path: cells[3].clone(),
        ownership: cells[4].clone(),
        content_hash: cells[5].clone(),
        source_model_id: if cells[6].is_empty() {
            None
        } else {
            Some(cells[6].clone())
        },
        source_baseline_id: if cells[7].is_empty() {
            None
        } else {
            Some(cells[7].clone())
        },
        source_trace_id: if cells[8].is_empty() {
            None
        } else {
            Some(cells[8].clone())
        },
        last_generated_at: if cells[9].is_empty() {
            None
        } else {
            Some(read_timestamp(
                AssetKind::Artifact,
                "last_generated_at",
                &cells[9],
            )?)
        },
        last_observed_hash: if cells[10].is_empty() {
            None
        } else {
            Some(cells[10].clone())
        },
        created_at: read_timestamp(AssetKind::Artifact, "created_at", &cells[11])?,
        updated_at: read_timestamp(AssetKind::Artifact, "updated_at", &cells[12])?,
    })
}

fn fetch_artifact(
    guard: &rusqlite::Connection,
    artifact_id: ArtifactId,
) -> RepositoryResult<Option<ArtifactRecord>> {
    let sql = format!("SELECT {ART_COLUMNS} FROM artifacts WHERE artifact_id = ?1");
    let rows = window(
        guard,
        &sql,
        &[&artifact_id.to_string() as &dyn rusqlite::ToSql],
    )?;
    match rows.first() {
        Some(cells) => read_artifact(cells).map(Some),
        None => Ok(None),
    }
}

impl ArtifactRepository for SqliteStore {
    fn insert(&self, record: &ArtifactRecord) -> RepositoryResult<ArtifactRecord> {
        let guard = self.conn()?;
        guard
            .execute(
                "INSERT INTO artifacts (artifact_id, workspace_id, project_id, file_path, \
                 ownership, content_hash, source_model_id, source_baseline_id, source_trace_id, \
                 last_generated_at, last_observed_hash, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    record.artifact_id.to_string(),
                    record.workspace_id.to_string(),
                    record.project_id.to_string(),
                    record.file_path,
                    record.ownership,
                    record.content_hash,
                    record.source_model_id.as_deref().unwrap_or_default(),
                    record.source_baseline_id.as_deref().unwrap_or_default(),
                    record.source_trace_id.as_deref().unwrap_or_default(),
                    record
                        .last_generated_at
                        .as_ref()
                        .map(stamp)
                        .unwrap_or_default(),
                    record.last_observed_hash.as_deref().unwrap_or_default(),
                    stamp(&record.created_at),
                    stamp(&record.updated_at),
                ],
            )
            .map_err(map_sql)?;
        fetch_artifact(&guard, record.artifact_id)?
            .ok_or_else(|| RepositoryError::storage("插入后无法读回 Artifact 记录"))
    }

    fn get(&self, artifact_id: ArtifactId) -> RepositoryResult<Option<ArtifactRecord>> {
        let guard = self.conn()?;
        fetch_artifact(&guard, artifact_id)
    }

    fn find_by_path(
        &self,
        workspace_id: WorkspaceId,
        file_path: &str,
    ) -> RepositoryResult<Option<ArtifactRecord>> {
        let guard = self.conn()?;
        let sql = format!(
            "SELECT {ART_COLUMNS} FROM artifacts WHERE workspace_id = ?1 AND file_path = ?2"
        );
        let rows = window(
            &guard,
            &sql,
            &[
                &workspace_id.to_string() as &dyn rusqlite::ToSql,
                &file_path as &dyn rusqlite::ToSql,
            ],
        )?;
        match rows.first() {
            Some(cells) => read_artifact(cells).map(Some),
            None => Ok(None),
        }
    }

    fn list_by_workspace(
        &self,
        workspace_id: WorkspaceId,
    ) -> RepositoryResult<Vec<ArtifactRecord>> {
        let guard = self.conn()?;
        let sql = format!(
            "SELECT {ART_COLUMNS} FROM artifacts WHERE workspace_id = ?1 ORDER BY created_at"
        );
        let rows = window(
            &guard,
            &sql,
            &[&workspace_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        rows.iter().map(|c| read_artifact(c)).collect()
    }

    fn update_observed_hash(
        &self,
        artifact_id: ArtifactId,
        observed_hash: &str,
    ) -> RepositoryResult<ArtifactRecord> {
        let guard = self.conn()?;
        let now = Timestamp::now_utc();
        guard
            .execute(
                "UPDATE artifacts SET last_observed_hash = ?1, updated_at = ?2 WHERE artifact_id = ?3",
                params![observed_hash, stamp(&now), artifact_id.to_string()],
            )
            .map_err(map_sql)?;
        fetch_artifact(&guard, artifact_id)?.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Artifact,
                artifact_id.to_string(),
                "更新观测哈希时记录不存在",
            )
        })
    }

    fn delete(&self, artifact_id: ArtifactId) -> RepositoryResult<()> {
        let guard = self.conn()?;
        guard
            .execute(
                "DELETE FROM artifacts WHERE artifact_id = ?1",
                params![artifact_id.to_string()],
            )
            .map_err(map_sql)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::needless_borrow)]

    use super::*;
    use modlattice_kernel::{ArtifactId, ProjectId, Timestamp, WorkspaceId};

    fn temp_store() -> SqliteStore {
        let dir = std::env::temp_dir().join(format!(
            "modlattice-ws-store-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        SqliteStore::open(&dir).unwrap()
    }

    fn make_project(store: &SqliteStore) -> ProjectId {
        use modlattice_repository::{
            ProjectLifecycleStatusRecord, ProjectRecord, ProjectRepository,
        };
        let now = Timestamp::now_utc();
        let record = ProjectRecord {
            project_id: ProjectId::generate(),
            name: "test".into(),
            description: "desc".into(),
            lifecycle_status: ProjectLifecycleStatusRecord::Created,
            primary_model_id: None,
            active_baseline_id: None,
            workspace_id: None,
            created_at: now,
            updated_at: now,
        };
        <SqliteStore as ProjectRepository>::insert(&store, &record).unwrap();
        record.project_id
    }

    #[test]
    fn workspace_insert_and_get() {
        let store = temp_store();
        let pid = make_project(&store);
        let now = Timestamp::now_utc();
        let ws = WorkspaceRecord {
            workspace_id: WorkspaceId::generate(),
            project_id: pid,
            name: "local-ws".into(),
            workspace_type: WorkspaceTypeRecord::Local,
            root_path: "/tmp/test".into(),
            needs_recovery: false,
            created_at: now,
            updated_at: now,
        };
        <SqliteStore as WorkspaceRepository>::insert(&store, &ws).unwrap();
        let fetched = <SqliteStore as WorkspaceRepository>::get(&store, ws.workspace_id)
            .unwrap()
            .unwrap();
        assert_eq!(fetched.name, "local-ws");
        assert!(!fetched.needs_recovery);

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn artifact_insert_find_by_path() {
        let store = temp_store();
        let pid = make_project(&store);
        let now = Timestamp::now_utc();

        let ws_id = WorkspaceId::generate();
        let ws = WorkspaceRecord {
            workspace_id: ws_id,
            project_id: pid,
            name: "ws".into(),
            workspace_type: WorkspaceTypeRecord::Local,
            root_path: "/tmp".into(),
            needs_recovery: false,
            created_at: now,
            updated_at: now,
        };
        <SqliteStore as WorkspaceRepository>::insert(&store, &ws).unwrap();

        let art = ArtifactRecord {
            artifact_id: ArtifactId::generate(),
            workspace_id: ws_id,
            project_id: pid,
            file_path: "src/main.rs".into(),
            ownership: "GENERATED".into(),
            content_hash: "abc123".into(),
            source_model_id: None,
            source_baseline_id: None,
            source_trace_id: None,
            last_generated_at: None,
            last_observed_hash: None,
            created_at: now,
            updated_at: now,
        };
        <SqliteStore as ArtifactRepository>::insert(&store, &art).unwrap();

        let found = store.find_by_path(ws_id, "src/main.rs").unwrap().unwrap();
        assert_eq!(found.artifact_id, art.artifact_id);

        let by_ws = store.list_by_workspace(ws_id).unwrap();
        assert_eq!(by_ws.len(), 1);

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }
}
