//! `MappingRepository` 的 SQLite 实现（B06 §3：Model / Prototype Mapping 分开持久化）。
//!
//! 表结构来自 `migrations/0011_prototype_and_mapping.sql`，两套 Mapping 分表存放。
//! `mapping` 列存 Mapping 主体的 JSON 全文（单一事实来源），`content_digest` 为调用方
//! 计算的 canonical 摘要——同 ID 内容漂移一律 `AlreadyExists`（可复现性底线）。

use modlattice_repository::{
    AssetKind, MappingRepository, ModelMappingRecord, PrototypeMappingRecord, RepositoryError,
    RepositoryResult,
};
use rusqlite::params;

use crate::store::{SqliteStore, map_sql, read_timestamp, stamp, window};

/// 身份字段非空校验：空身份即拒绝落库，不猜默认。
fn require_non_empty_pub(field: &str, value: &str) -> RepositoryResult<()> {
    if value.trim().is_empty() {
        return Err(RepositoryError::integrity(
            AssetKind::Schema,
            field.to_string(),
            format!("{field} 不得为空"),
        ));
    }
    Ok(())
}

const PROTO_MAPPING_COLUMNS: &str =
    "mapping_id, prototype_id, version, mapping, content_digest, created_at";
const MODEL_MAPPING_COLUMNS: &str =
    "mapping_id, source_model_id, target_model_id, mapping, content_digest, created_at";

fn read_prototype_row(cells: &[String]) -> RepositoryResult<PrototypeMappingRecord> {
    Ok(PrototypeMappingRecord {
        mapping_id: cells[0].clone(),
        prototype_id: cells[1].clone(),
        version: cells[2].clone(),
        mapping: cells[3].clone(),
        content_digest: cells[4].clone(),
        created_at: read_timestamp(AssetKind::Schema, "created_at", &cells[5])?,
    })
}

fn read_model_row(cells: &[String]) -> RepositoryResult<ModelMappingRecord> {
    Ok(ModelMappingRecord {
        mapping_id: cells[0].clone(),
        source_model_id: cells[1].clone(),
        target_model_id: cells[2].clone(),
        mapping: cells[3].clone(),
        content_digest: cells[4].clone(),
        created_at: read_timestamp(AssetKind::Schema, "created_at", &cells[5])?,
    })
}

impl MappingRepository for SqliteStore {
    fn save_prototype_mapping(&self, record: &PrototypeMappingRecord) -> RepositoryResult<()> {
        require_non_empty_pub("mapping_id", &record.mapping_id)?;
        require_non_empty_pub("content_digest", &record.content_digest)?;
        let guard = self.conn()?;
        let existing = window(
            &guard,
            "SELECT content_digest FROM prototype_mappings WHERE mapping_id = ?1",
            &[&record.mapping_id as &dyn rusqlite::ToSql],
        )?;
        if let Some(cells) = existing.first() {
            if cells[0] == record.content_digest {
                return Ok(());
            }
            return Err(RepositoryError::already_exists(
                AssetKind::Schema,
                record.mapping_id.clone(),
                format!(
                    "同一 mapping_id 已存不同内容摘要（{}≠{}）：确定输入指纹不得漂移",
                    cells[0], record.content_digest
                ),
            ));
        }
        guard
            .execute(
                "INSERT INTO prototype_mappings (mapping_id, prototype_id, version, mapping, \
                 content_digest, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    record.mapping_id,
                    record.prototype_id,
                    record.version,
                    record.mapping,
                    record.content_digest,
                    stamp(&record.created_at),
                ],
            )
            .map_err(map_sql)?;
        Ok(())
    }

    fn find_prototype_mapping(
        &self,
        mapping_id: &str,
    ) -> RepositoryResult<Option<PrototypeMappingRecord>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!(
                "SELECT {PROTO_MAPPING_COLUMNS} FROM prototype_mappings WHERE mapping_id = ?1"
            ),
            &[&mapping_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        match rows.first() {
            Some(cells) => read_prototype_row(cells).map(Some),
            None => Ok(None),
        }
    }

    fn list_prototype_mappings(
        &self,
        prototype_id: &str,
    ) -> RepositoryResult<Vec<PrototypeMappingRecord>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!(
                "SELECT {PROTO_MAPPING_COLUMNS} FROM prototype_mappings WHERE prototype_id = ?1 \
                 ORDER BY mapping_id ASC"
            ),
            &[&prototype_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        rows.iter().map(|cells| read_prototype_row(cells)).collect()
    }

    fn save_model_mapping(&self, record: &ModelMappingRecord) -> RepositoryResult<()> {
        require_non_empty_pub("mapping_id", &record.mapping_id)?;
        require_non_empty_pub("content_digest", &record.content_digest)?;
        let guard = self.conn()?;
        let existing = window(
            &guard,
            "SELECT content_digest FROM model_mappings WHERE mapping_id = ?1",
            &[&record.mapping_id as &dyn rusqlite::ToSql],
        )?;
        if let Some(cells) = existing.first() {
            if cells[0] == record.content_digest {
                return Ok(());
            }
            return Err(RepositoryError::already_exists(
                AssetKind::Schema,
                record.mapping_id.clone(),
                format!(
                    "同一 model mapping_id 已存不同内容摘要（{}≠{}）",
                    cells[0], record.content_digest
                ),
            ));
        }
        guard
            .execute(
                "INSERT INTO model_mappings (mapping_id, source_model_id, target_model_id, \
                 mapping, content_digest, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    record.mapping_id,
                    record.source_model_id,
                    record.target_model_id,
                    record.mapping,
                    record.content_digest,
                    stamp(&record.created_at),
                ],
            )
            .map_err(map_sql)?;
        Ok(())
    }

    fn find_model_mapping(&self, mapping_id: &str) -> RepositoryResult<Option<ModelMappingRecord>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!("SELECT {MODEL_MAPPING_COLUMNS} FROM model_mappings WHERE mapping_id = ?1"),
            &[&mapping_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        match rows.first() {
            Some(cells) => read_model_row(cells).map(Some),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::Timestamp;

    fn temp_store() -> (SqliteStore, std::path::PathBuf) {
        let dir = crate::test_util::unique_data_dir("mapping-store");
        let store = SqliteStore::open(&dir).unwrap();
        (store, dir)
    }

    #[test]
    fn prototype_and_model_mapping_are_separately_persisted() {
        let (store, dir) = temp_store();
        let now = Timestamp::now_utc();
        let proto = PrototypeMappingRecord {
            mapping_id: "proto-map-1".into(),
            prototype_id: "com.example.web".into(),
            version: "1.0".into(),
            mapping: "{\"rules\":[]}".into(),
            content_digest: "digest-proto".into(),
            created_at: now,
        };
        let model = ModelMappingRecord {
            mapping_id: "proto-map-1".into(), // 同名不同表互不冲突
            source_model_id: "m-src".into(),
            target_model_id: "m-dst".into(),
            mapping: "{\"kind\":\"RENAME\"}".into(),
            content_digest: "digest-model".into(),
            created_at: now,
        };
        store.save_prototype_mapping(&proto).unwrap();
        store.save_model_mapping(&model).unwrap();

        let found_proto = store
            .find_prototype_mapping("proto-map-1")
            .unwrap()
            .unwrap();
        assert_eq!(found_proto.content_digest, "digest-proto");
        let found_model = store.find_model_mapping("proto-map-1").unwrap().unwrap();
        assert_eq!(found_model.target_model_id, "m-dst");

        let listed = store.list_prototype_mappings("com.example.web").unwrap();
        assert_eq!(listed.len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_mapping_is_idempotent_and_rejects_drift() {
        let (store, dir) = temp_store();
        let now = Timestamp::now_utc();
        let proto = PrototypeMappingRecord {
            mapping_id: "p-1".into(),
            prototype_id: "pid".into(),
            version: "1.0".into(),
            mapping: "{}".into(),
            content_digest: "same".into(),
            created_at: now,
        };
        store.save_prototype_mapping(&proto).unwrap();
        // 相同摘要重放幂等。
        store.save_prototype_mapping(&proto).unwrap();
        // 改摘要必须被拦下。
        let drifted = PrototypeMappingRecord {
            content_digest: "different".into(),
            ..proto.clone()
        };
        let err = store
            .save_prototype_mapping(&drifted)
            .expect_err("内容漂移必须报错");
        assert_eq!(err.as_str(), "AlreadyExists");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn blank_identity_is_rejected() {
        let (store, dir) = temp_store();
        let now = Timestamp::now_utc();
        let bad = ModelMappingRecord {
            mapping_id: "   ".into(),
            source_model_id: "s".into(),
            target_model_id: "t".into(),
            mapping: "{}".into(),
            content_digest: "d".into(),
            created_at: now,
        };
        assert!(store.save_model_mapping(&bad).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
