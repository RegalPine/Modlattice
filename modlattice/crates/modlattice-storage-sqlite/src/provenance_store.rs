//! `ProvenanceRepository` 的 SQLite 实现（ARCH-011 §8）。
//!
//! 来源记录分两张表存储：`provenance_records`（主记录）+ `provenance_sources`（多来源展开）。
//! 写入时先插主记录再批量插来源行（同事务，由调用方保证原子性）。

use modlattice_repository::{
    AssetKind, Page, PageOf, ProvenanceCompleteness, ProvenanceRecord, ProvenanceRepository,
    ProvenanceType, RepositoryError, RepositoryResult,
};
use rusqlite::{Connection, OptionalExtension, params};

use crate::store::{SqliteStore, map_sql, read_timestamp, stamp, window, window_bounds};

/// 主记录列序。
const PROVENANCE_COLUMNS: &str = "provenance_id, target_asset_ref, transformation_ref, \
    execution_id, provenance_type, created_at";

impl ProvenanceRepository for SqliteStore {
    fn record(&self, provenance: &ProvenanceRecord) -> RepositoryResult<()> {
        let guard = self.conn()?;
        let tx = guard.unchecked_transaction().map_err(map_sql)?;

        tx.execute(
            "INSERT INTO provenance_records(\
                provenance_id, target_asset_ref, transformation_ref, execution_id, \
                provenance_type, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                provenance.provenance_id,
                provenance.target_asset_ref,
                provenance.transformation_ref,
                provenance.execution_id,
                provenance.provenance_type.as_str(),
                stamp(&provenance.created_at),
            ],
        )
        .map_err(|error| {
            if crate::store::is_unique_violation(&error) {
                return RepositoryError::already_exists(
                    AssetKind::Provenance,
                    provenance.provenance_id.clone(),
                    "来源记录身份唯一约束被触发".to_string(),
                );
            }
            map_sql(error)
        })?;

        // 多来源展开行：逐条插入（来源数通常很少，不必为此引入批量绑定）。
        for source_ref in &provenance.source_asset_refs {
            tx.execute(
                "INSERT OR IGNORE INTO provenance_sources(provenance_id, source_asset_ref) \
                 VALUES (?1, ?2)",
                params![provenance.provenance_id, source_ref],
            )
            .map_err(map_sql)?;
        }

        tx.commit().map_err(map_sql)?;
        Ok(())
    }

    fn get(&self, provenance_id: &str) -> RepositoryResult<Option<ProvenanceRecord>> {
        let guard = self.conn()?;
        let cells = window(
            &guard,
            &format!(
                "SELECT {PROVENANCE_COLUMNS} FROM provenance_records WHERE provenance_id = ?1"
            ),
            &[&provenance_id.to_string()],
        )?;
        cells
            .first()
            .map(|row| self.map_provenance_row(&guard, row))
            .transpose()
    }

    fn list_for_asset(
        &self,
        asset_ref: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ProvenanceRecord>> {
        let guard = self.conn()?;
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            &format!(
                "SELECT {PROVENANCE_COLUMNS} FROM provenance_records WHERE target_asset_ref = ?1 \
                 ORDER BY created_at DESC, provenance_id ASC LIMIT ?2 OFFSET ?3"
            ),
            &[&asset_ref.to_string(), &limit, &offset],
        )?;
        let items = rows
            .iter()
            .map(|cells| self.map_provenance_row(&guard, cells))
            .collect::<RepositoryResult<Vec<_>>>()?;
        Ok(PageOf::from_window(items, page))
    }

    fn chain_for_asset(
        &self,
        asset_ref: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ProvenanceRecord>> {
        let guard = self.conn()?;
        let (limit, offset) = window_bounds(page);
        // 来源链查询：找出所有 source_asset_refs 包含目标资产的来源记录。
        // 通过 provenance_sources 展开表 JOIN 实现。
        let rows = window(
            &guard,
            &format!(
                "SELECT {pcol} FROM provenance_records pr \
                 JOIN provenance_sources ps ON pr.provenance_id = ps.provenance_id \
                 WHERE ps.source_asset_ref = ?1 \
                 ORDER BY pr.created_at ASC, pr.provenance_id ASC LIMIT ?2 OFFSET ?3",
                pcol = PROVENANCE_COLUMNS,
            ),
            &[&asset_ref.to_string(), &limit, &offset],
        )?;
        let items = rows
            .iter()
            .map(|cells| self.map_provenance_row(&guard, cells))
            .collect::<RepositoryResult<Vec<_>>>()?;
        Ok(PageOf::from_window(items, page))
    }

    fn check_completeness(&self, asset_ref: &str) -> RepositoryResult<ProvenanceCompleteness> {
        let guard = self.conn()?;
        let count: i64 = guard
            .query_row(
                "SELECT COUNT(*) FROM provenance_records WHERE target_asset_ref = ?1",
                params![asset_ref.to_string()],
                |row| row.get(0),
            )
            .optional()
            .map_err(map_sql)?
            .unwrap_or(0);
        Ok(if count == 0 {
            ProvenanceCompleteness::Untraced
        } else {
            // 简化判定：有来源记录即视为部分追踪。
            // 完整追踪判定需由上层根据预期来源集合比对（S7 覆盖分析中完善）。
            ProvenanceCompleteness::PartiallyTraced
        })
    }
}

impl SqliteStore {
    /// 把一行主记录 + 来源展开行合成 `ProvenanceRecord`。
    fn map_provenance_row(
        &self,
        conn: &Connection,
        cells: &[String],
    ) -> RepositoryResult<ProvenanceRecord> {
        let provenance_id = &cells[0];
        // 查询来源展开行。
        let mut stmt = conn
            .prepare("SELECT source_asset_ref FROM provenance_sources WHERE provenance_id = ?1 ORDER BY source_asset_ref ASC")
            .map_err(map_sql)?;
        let sources: Vec<String> = stmt
            .query_map(params![provenance_id], |row| row.get(0))
            .map_err(map_sql)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(map_sql)?;

        Ok(ProvenanceRecord {
            provenance_id: cells[0].clone(),
            target_asset_ref: cells[1].clone(),
            source_asset_refs: sources,
            transformation_ref: none_if_empty(&cells[2]),
            execution_id: none_if_empty(&cells[3]),
            provenance_type: ProvenanceType::from_storage(&cells[4])?,
            created_at: read_timestamp(
                AssetKind::Provenance,
                "provenance_records.created_at",
                &cells[5],
            )?,
        })
    }
}

fn none_if_empty(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_string())
}
