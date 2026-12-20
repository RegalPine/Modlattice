//! `WorkspaceJournalRepository` 的 SQLite 实现（MLT-ARCH-010 §12）。

use modlattice_kernel::WorkspaceId;
use modlattice_repository::{
    AssetKind, JournalEntryRecord, JournalExecutionStatusRecord, JournalOperationTypeRecord,
    RepositoryError, RepositoryResult, WorkspaceJournalRepository,
};
use rusqlite::params;

use crate::store::{
    SqliteStore, map_sql, read_project_id, read_timestamp, read_workspace_id, stamp, window,
};

fn parse_operation_type(text: &str) -> RepositoryResult<JournalOperationTypeRecord> {
    match text {
        "FILE_WRITE" => Ok(JournalOperationTypeRecord::FileWrite),
        "FILE_DELETE" => Ok(JournalOperationTypeRecord::FileDelete),
        "FILE_MOVE" => Ok(JournalOperationTypeRecord::FileMove),
        "DIRECTORY_CREATE" => Ok(JournalOperationTypeRecord::DirectoryCreate),
        "SYNC_OPERATION" => Ok(JournalOperationTypeRecord::SyncOperation),
        "SNAPSHOT_OPERATION" => Ok(JournalOperationTypeRecord::SnapshotOperation),
        other => Err(RepositoryError::integrity(
            AssetKind::Journal,
            "operation_type",
            format!("未知 Journal 操作类型：{other}"),
        )),
    }
}

fn operation_type_text(op: JournalOperationTypeRecord) -> &'static str {
    match op {
        JournalOperationTypeRecord::FileWrite => "FILE_WRITE",
        JournalOperationTypeRecord::FileDelete => "FILE_DELETE",
        JournalOperationTypeRecord::FileMove => "FILE_MOVE",
        JournalOperationTypeRecord::DirectoryCreate => "DIRECTORY_CREATE",
        JournalOperationTypeRecord::SyncOperation => "SYNC_OPERATION",
        JournalOperationTypeRecord::SnapshotOperation => "SNAPSHOT_OPERATION",
    }
}

fn parse_execution_status(text: &str) -> RepositoryResult<JournalExecutionStatusRecord> {
    match text {
        "STARTED" => Ok(JournalExecutionStatusRecord::Started),
        "COMPLETED" => Ok(JournalExecutionStatusRecord::Completed),
        "FAILED" => Ok(JournalExecutionStatusRecord::Failed),
        other => Err(RepositoryError::integrity(
            AssetKind::Journal,
            "execution_status",
            format!("未知执行状态：{other}"),
        )),
    }
}

fn execution_status_text(s: JournalExecutionStatusRecord) -> &'static str {
    match s {
        JournalExecutionStatusRecord::Started => "STARTED",
        JournalExecutionStatusRecord::Completed => "COMPLETED",
        JournalExecutionStatusRecord::Failed => "FAILED",
    }
}

const JE_COLUMNS: &str = "operation_id, project_id, workspace_id, operation_type, target_paths, \
     execution_status, recorded_at";

fn read_journal_entry(cells: &[String]) -> RepositoryResult<JournalEntryRecord> {
    let target_paths: Vec<String> = serde_json::from_str(&cells[4]).unwrap_or_default();
    Ok(JournalEntryRecord {
        operation_id: cells[0].clone(),
        project_id: read_project_id("project_id", &cells[1])?,
        workspace_id: read_workspace_id("workspace_id", &cells[2])?,
        operation_type: parse_operation_type(&cells[3])?,
        target_paths,
        execution_status: parse_execution_status(&cells[5])?,
        recorded_at: read_timestamp(AssetKind::Journal, "recorded_at", &cells[6])?,
    })
}

impl WorkspaceJournalRepository for SqliteStore {
    fn append(&self, record: &JournalEntryRecord) -> RepositoryResult<()> {
        let guard = self.conn()?;
        let paths_json = serde_json::to_string(&record.target_paths)
            .map_err(|e| RepositoryError::serialization(format!("target_paths 序列化失败：{e}")))?;
        guard
            .execute(
                "INSERT INTO journal_entries (operation_id, project_id, workspace_id, \
                 operation_type, target_paths, execution_status, recorded_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    record.operation_id,
                    record.project_id.to_string(),
                    record.workspace_id.to_string(),
                    operation_type_text(record.operation_type),
                    paths_json,
                    execution_status_text(record.execution_status),
                    stamp(&record.recorded_at),
                ],
            )
            .map_err(map_sql)?;
        Ok(())
    }

    fn recent_for_workspace(
        &self,
        workspace_id: WorkspaceId,
        limit: usize,
    ) -> RepositoryResult<Vec<JournalEntryRecord>> {
        let guard = self.conn()?;
        let sql = format!(
            "SELECT {JE_COLUMNS} FROM journal_entries WHERE workspace_id = ?1 \
             ORDER BY recorded_at DESC LIMIT ?2"
        );
        let limit_str = limit.to_string();
        let rows = window(
            &guard,
            &sql,
            &[
                &workspace_id.to_string() as &dyn rusqlite::ToSql,
                &limit_str as &dyn rusqlite::ToSql,
            ],
        )?;
        rows.iter().map(|c| read_journal_entry(c)).collect()
    }

    fn find_by_operation_id(
        &self,
        operation_id: &str,
    ) -> RepositoryResult<Option<JournalEntryRecord>> {
        let guard = self.conn()?;
        let sql = format!("SELECT {JE_COLUMNS} FROM journal_entries WHERE operation_id = ?1");
        let rows = window(&guard, &sql, &[&operation_id as &dyn rusqlite::ToSql])?;
        match rows.first() {
            Some(cells) => read_journal_entry(cells).map(Some),
            None => Ok(None),
        }
    }

    fn find_unclosed_operations(
        &self,
        workspace_id: WorkspaceId,
    ) -> RepositoryResult<Vec<JournalEntryRecord>> {
        let guard = self.conn()?;
        let sql = format!(
            "SELECT {JE_COLUMNS} FROM journal_entries \
             WHERE workspace_id = ?1 AND execution_status = 'STARTED' \
             ORDER BY recorded_at"
        );
        let rows = window(
            &guard,
            &sql,
            &[&workspace_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        rows.iter().map(|c| read_journal_entry(c)).collect()
    }

    fn update_execution_status(
        &self,
        operation_id: &str,
        status: JournalExecutionStatusRecord,
    ) -> RepositoryResult<()> {
        let guard = self.conn()?;
        guard
            .execute(
                "UPDATE journal_entries SET execution_status = ?1 WHERE operation_id = ?2",
                params![execution_status_text(status), operation_id],
            )
            .map_err(map_sql)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::needless_borrow)]

    use super::*;
    use modlattice_kernel::{ProjectId, Timestamp, WorkspaceId};
    use modlattice_repository::{ProjectLifecycleStatusRecord, ProjectRecord, ProjectRepository};

    fn temp_store() -> SqliteStore {
        let dir = std::env::temp_dir().join(format!(
            "modlattice-journal-store-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        SqliteStore::open(&dir).unwrap()
    }

    fn make_project_and_workspace(store: &SqliteStore) -> (ProjectId, WorkspaceId) {
        use modlattice_repository::{WorkspaceRecord, WorkspaceRepository, WorkspaceTypeRecord};
        let now = Timestamp::now_utc();
        let pid = ProjectId::generate();
        let project = ProjectRecord {
            project_id: pid,
            name: "test".into(),
            description: "desc".into(),
            lifecycle_status: ProjectLifecycleStatusRecord::Created,
            primary_model_id: None,
            active_baseline_id: None,
            workspace_id: None,
            created_at: now,
            updated_at: now,
        };
        <SqliteStore as ProjectRepository>::insert(&store, &project).unwrap();

        let wid = WorkspaceId::generate();
        let ws = WorkspaceRecord {
            workspace_id: wid,
            project_id: pid,
            name: "ws".into(),
            workspace_type: WorkspaceTypeRecord::Local,
            root_path: "/tmp".into(),
            needs_recovery: false,
            created_at: now,
            updated_at: now,
        };
        <SqliteStore as WorkspaceRepository>::insert(&store, &ws).unwrap();
        (pid, wid)
    }

    #[test]
    fn append_and_find_by_operation_id() {
        let store = temp_store();
        let (pid, wid) = make_project_and_workspace(&store);
        let now = Timestamp::now_utc();

        let entry = JournalEntryRecord {
            operation_id: "op-001".into(),
            project_id: pid,
            workspace_id: wid,
            operation_type: JournalOperationTypeRecord::FileWrite,
            target_paths: vec!["src/main.rs".into()],
            execution_status: JournalExecutionStatusRecord::Started,
            recorded_at: now,
        };
        store.append(&entry).unwrap();

        let found = store.find_by_operation_id("op-001").unwrap().unwrap();
        assert_eq!(found.operation_id, "op-001");
        assert_eq!(found.target_paths, vec!["src/main.rs".to_string()]);

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }

    #[test]
    fn unclosed_operations_detected() {
        let store = temp_store();
        let (pid, wid) = make_project_and_workspace(&store);
        let now = Timestamp::now_utc();

        let entry = JournalEntryRecord {
            operation_id: "op-002".into(),
            project_id: pid,
            workspace_id: wid,
            operation_type: JournalOperationTypeRecord::FileDelete,
            target_paths: vec![],
            execution_status: JournalExecutionStatusRecord::Started,
            recorded_at: now,
        };
        store.append(&entry).unwrap();

        let unclosed = store.find_unclosed_operations(wid).unwrap();
        assert_eq!(unclosed.len(), 1);
        assert_eq!(unclosed[0].operation_id, "op-002");

        // 完成后不再未闭合。
        store
            .update_execution_status("op-002", JournalExecutionStatusRecord::Completed)
            .unwrap();
        let unclosed = store.find_unclosed_operations(wid).unwrap();
        assert!(unclosed.is_empty());

        let _ = std::fs::remove_dir_all(store.database_path().parent().unwrap());
    }
}
