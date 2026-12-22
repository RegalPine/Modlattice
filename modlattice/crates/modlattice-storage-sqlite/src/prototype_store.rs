//! `PrototypeRegistryRepository` 的 SQLite 实现（B06 §1：Prototype Registry 权威化）。
//!
//! 表结构来自 `migrations/0011_prototype_and_mapping.sql`。`prototype_definitions.definition`
//! 列存 [`PrototypeDefinition`] 的 JSON 全文（ADR-017：单一形态事实来源），读回时重新过一遍
//! serde——**库里的字节不是可信输入**。status / category / latest_version 是查询投影列，
//! `find_definition` 与定义体对账，不符即 `IntegrityViolation`（否则一条被手改的列就能
//! 悄悄改变 Prototype 的生命周期状态）。
//!
//! 「Repository 是权威、内存最多作可重建缓存」的落点即在此：注册表状态只以数据库为准。

use modlattice_prototype::{PrototypeDefinition, PrototypeLifecycleStatus, PrototypeVersion};
use modlattice_repository::{
    AssetKind, ConflictKind, Page, PageOf, PrototypeRegistryRepository, PrototypeVersionRecord,
    RepositoryError, RepositoryResult,
};
use rusqlite::params;

use crate::store::{
    SqliteStore, count_rows, detached_model_id, map_sql, read_timestamp, stamp, window,
    window_bounds,
};

/// 定义行的列序（与 `map_definition` 严格对应）。
const DEFINITION_COLUMNS: &str =
    "prototype_id, definition, status, category, latest_version, created_at, updated_at";

/// 版本行的列序（与 `map_version` 严格对应）。
const VERSION_COLUMNS: &str = "prototype_id, version, manifest_ref, package_ref, package_hash, \
    release_status, published_at, created_at, content_ref";

fn definition_text(definition: &PrototypeDefinition) -> RepositoryResult<String> {
    serde_json::to_string(definition)
        .map_err(|error| RepositoryError::serialization(format!("定义无法序列化：{error}")))
}

fn parse_definition(identity: &str, text: &str) -> RepositoryResult<PrototypeDefinition> {
    serde_json::from_str::<PrototypeDefinition>(text).map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Prototype,
            identity.to_string(),
            format!("definition 列不再是合法的 PrototypeDefinition：{error}"),
        )
    })
}

fn projection_drift(identity: &str, column: &str, expected: &str, actual: &str) -> RepositoryError {
    RepositoryError::integrity(
        AssetKind::Prototype,
        identity.to_string(),
        format!("投影列 `{column}`=\"{actual}\" 与定义体声明的 \"{expected}\" 不符"),
    )
}

/// 定义体与投影列对账（模块头「定义体是唯一事实来源」）。
fn ensure_projection_agrees(
    identity: &str,
    definition: &PrototypeDefinition,
    cells: &[String],
) -> RepositoryResult<()> {
    if definition.status().as_str() != cells[2] {
        return Err(projection_drift(
            identity,
            "status",
            definition.status().as_str(),
            &cells[2],
        ));
    }
    let declared_version = definition
        .latest_version()
        .map(|v| v.as_str().to_string())
        .unwrap_or_default();
    if declared_version != cells[4] {
        return Err(projection_drift(
            identity,
            "latest_version",
            &declared_version,
            &cells[4],
        ));
    }
    Ok(())
}

fn read_definition(cells: &[String]) -> RepositoryResult<PrototypeDefinition> {
    let identity = cells[0].clone();
    let definition = parse_definition(&identity, &cells[1])?;
    ensure_projection_agrees(&identity, &definition, cells)?;
    Ok(definition)
}

fn parse_version(cells: &[String]) -> RepositoryResult<PrototypeVersionRecord> {
    let version = PrototypeVersion::parse(&cells[1]).map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Prototype,
            cells[0].clone(),
            format!("version 列不可解析：{}", error.message),
        )
    })?;
    let release_status = PrototypeLifecycleStatus::parse(&cells[5]).ok_or_else(|| {
        RepositoryError::integrity(
            AssetKind::Prototype,
            cells[0].clone(),
            format!("release_status 列不可解析：{}", cells[5]),
        )
    })?;
    Ok(PrototypeVersionRecord {
        prototype_id: cells[0].clone(),
        version,
        manifest_ref: cells[2].clone(),
        package_ref: cells[3].clone(),
        package_hash: cells[4].clone(),
        release_status,
        published_at: if cells[6].is_empty() {
            None
        } else {
            Some(read_timestamp(
                AssetKind::Prototype,
                "published_at",
                &cells[6],
            )?)
        },
        created_at: read_timestamp(AssetKind::Prototype, "created_at", &cells[7])?,
        // content_ref 追加在列序末尾（cells[8]），旧行/未走 CAS 入库时为空串→ None。
        content_ref: match cells.get(8) {
            Some(text) if !text.is_empty() => Some(text.clone()),
            _ => None,
        },
    })
}

impl PrototypeRegistryRepository for SqliteStore {
    fn save_definition(&self, definition: &PrototypeDefinition) -> RepositoryResult<()> {
        let identity = definition.prototype_id().to_text();
        let body = definition_text(definition)?;
        let mut guard = self.conn()?;
        let existing = window(
            &guard,
            "SELECT status FROM prototype_definitions WHERE prototype_id = ?1",
            &[&identity as &dyn rusqlite::ToSql],
        )?;
        if let Some(cells) = existing.first() {
            // 已发布及之后的状态不可原位改写元数据（ARCH-008 §6.2）。
            let current = PrototypeLifecycleStatus::parse(&cells[0]).unwrap_or(definition.status());
            if current != PrototypeLifecycleStatus::Draft {
                return Err(RepositoryError::conflict(
                    detached_model_id(),
                    None,
                    None,
                    ConflictKind::PrototypeState,
                ));
            }
        }
        let tx = guard.transaction().map_err(map_sql)?;
        let latest = definition
            .latest_version()
            .map(|v| v.as_str().to_string())
            .unwrap_or_default();
        // UPSERT：Draft 允许更新元数据，新 ID 直接插入。
        tx.execute(
            "INSERT INTO prototype_definitions \
             (prototype_id, definition, status, category, latest_version, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
             ON CONFLICT(prototype_id) DO UPDATE SET definition = ?2, status = ?3, category = ?4, \
             latest_version = ?5, updated_at = ?7",
            params![
                identity,
                body,
                definition.status().as_str(),
                definition.category().as_str(),
                latest,
                stamp(&definition.created_at()),
                stamp(&definition.updated_at()),
            ],
        )
        .map_err(map_sql)?;
        tx.commit().map_err(map_sql)
    }

    fn find_definition(&self, prototype_id: &str) -> RepositoryResult<Option<PrototypeDefinition>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!(
                "SELECT {DEFINITION_COLUMNS} FROM prototype_definitions WHERE prototype_id = ?1"
            ),
            &[&prototype_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        match rows.first() {
            Some(cells) => read_definition(cells).map(Some),
            None => Ok(None),
        }
    }

    fn list_definitions(&self, page: Page) -> RepositoryResult<PageOf<PrototypeDefinition>> {
        let (limit, offset) = window_bounds(page);
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!(
                "SELECT {DEFINITION_COLUMNS} FROM prototype_definitions \
                 ORDER BY created_at ASC, prototype_id ASC LIMIT ?1 OFFSET ?2"
            ),
            &[&limit, &offset],
        )?;
        // 定义表无额外过滤条件，总数就是表内行数（真实 COUNT，不用 offset + len 推算）。
        let total = count_rows(&guard, "SELECT COUNT(*) FROM prototype_definitions", &[])?;
        let mut items = Vec::with_capacity(rows.len());
        for cells in &rows {
            items.push(read_definition(cells)?);
        }
        Ok(PageOf::from_window(items, page).with_total(total))
    }

    fn save_version(&self, record: &PrototypeVersionRecord) -> RepositoryResult<()> {
        let mut guard = self.conn()?;
        let existing = window(
            &guard,
            "SELECT version FROM prototype_versions WHERE prototype_id = ?1 AND version = ?2",
            &[
                &record.prototype_id as &dyn rusqlite::ToSql,
                &record.version.as_str().to_string() as &dyn rusqlite::ToSql,
            ],
        )?;
        // §6.2 规则 1：已发布版本不可原位修改，重复保存即冲突。
        if !existing.is_empty() {
            return Err(RepositoryError::already_exists(
                AssetKind::Prototype,
                format!("{}@{}", record.prototype_id, record.version.as_str()),
                "版本记录已存在，不可原位覆盖（ARCH-008 §6.2 规则 1）".to_string(),
            ));
        }
        let tx = guard.transaction().map_err(map_sql)?;
        tx.execute(
            "INSERT INTO prototype_versions (prototype_id, version, manifest_ref, package_ref, \
             package_hash, release_status, published_at, created_at, content_ref) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                record.prototype_id,
                record.version.as_str(),
                record.manifest_ref,
                record.package_ref,
                record.package_hash,
                record.release_status.as_str(),
                record.published_at.as_ref().map(stamp),
                stamp(&record.created_at),
                record.content_ref.as_deref(),
            ],
        )
        .map_err(map_sql)?;
        tx.commit().map_err(map_sql)
    }

    fn find_version(
        &self,
        prototype_id: &str,
        version: &str,
    ) -> RepositoryResult<Option<PrototypeVersionRecord>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!(
                "SELECT {VERSION_COLUMNS} FROM prototype_versions \
                 WHERE prototype_id = ?1 AND version = ?2"
            ),
            &[
                &prototype_id.to_string() as &dyn rusqlite::ToSql,
                &version.to_string() as &dyn rusqlite::ToSql,
            ],
        )?;
        match rows.first() {
            Some(cells) => parse_version(cells).map(Some),
            None => Ok(None),
        }
    }

    fn list_versions(&self, prototype_id: &str) -> RepositoryResult<Vec<PrototypeVersionRecord>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            &format!("SELECT {VERSION_COLUMNS} FROM prototype_versions WHERE prototype_id = ?1"),
            &[&prototype_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        let mut versions: Vec<PrototypeVersionRecord> = rows
            .iter()
            .map(|cells| parse_version(cells))
            .collect::<RepositoryResult<_>>()?;
        // 语义化版本降序：SQL 词法序会把 1.10.0 排到 1.9.0 之前。
        versions.sort_by_key(|record| std::cmp::Reverse(record.version));
        Ok(versions)
    }

    fn resolve_latest_published(
        &self,
        prototype_id: &str,
    ) -> RepositoryResult<Option<PrototypeVersionRecord>> {
        let versions = self.list_versions(prototype_id)?;
        Ok(versions
            .into_iter()
            .find(PrototypeVersionRecord::is_published))
    }

    fn publish_version(
        &self,
        prototype_id: &str,
        version: &str,
        at: modlattice_kernel::Timestamp,
    ) -> RepositoryResult<PrototypeVersionRecord> {
        let mut guard = self.conn()?;
        let rows = window(
            &guard,
            &format!(
                "SELECT {VERSION_COLUMNS} FROM prototype_versions \
                 WHERE prototype_id = ?1 AND version = ?2"
            ),
            &[
                &prototype_id.to_string() as &dyn rusqlite::ToSql,
                &version.to_string() as &dyn rusqlite::ToSql,
            ],
        )?;
        let cells = rows.first().ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Prototype,
                format!("{prototype_id}@{version}"),
                "版本记录未登记，无从发布",
            )
        })?;
        let record = parse_version(cells)?;
        // 迁移判定唯一入口（ARCH-008 §6.3）：起点不是 VALIDATED 即冲突，
        // 已 PUBLISHED 的发布重放同样冲突——发布不是幂等覆盖。
        let mut next = record.release_status;
        if next
            .transition_to(PrototypeLifecycleStatus::Published)
            .is_err()
        {
            return Err(RepositoryError::conflict(
                detached_model_id(),
                None,
                None,
                ConflictKind::PrototypeState,
            ));
        }
        // 权威前置（MLT-08-02 §12.3）：定义行才是验证事实的落点，它没走到
        // VALIDATED 就说明服务端验证未成立，此时发布版本行等于绕过权威判定。
        // 读定义走 `read_definition`：库里的字节不是可信输入，投影列不符即 Integrity。
        let definitions = window(
            &guard,
            &format!(
                "SELECT {DEFINITION_COLUMNS} FROM prototype_definitions WHERE prototype_id = ?1"
            ),
            &[&prototype_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        let authority = match definitions.first() {
            Some(cells) => read_definition(cells)?,
            None => {
                return Err(RepositoryError::not_found(
                    AssetKind::Prototype,
                    prototype_id.to_string(),
                    "Prototype 未登记",
                ));
            }
        };
        if !matches!(
            authority.status(),
            PrototypeLifecycleStatus::Validated | PrototypeLifecycleStatus::Published
        ) {
            return Err(RepositoryError::conflict(
                detached_model_id(),
                None,
                None,
                ConflictKind::PrototypeState,
            ));
        }
        let tx = guard.transaction().map_err(map_sql)?;
        // 条件里钉住原状态：并发下两个发布者只有一个能改到行，另一个得到行数异常
        // 而不是「重复发布成功」。
        let changed = tx
            .execute(
                "UPDATE prototype_versions SET release_status = ?3, published_at = ?4 \
                 WHERE prototype_id = ?1 AND version = ?2 AND release_status = ?5",
                params![
                    prototype_id,
                    version,
                    next.as_str(),
                    stamp(&at),
                    record.release_status.as_str(),
                ],
            )
            .map_err(map_sql)?;
        if changed != 1 {
            return Err(RepositoryError::integrity(
                AssetKind::Prototype,
                format!("{prototype_id}@{version}"),
                format!("发布影响行数异常（{changed}）"),
            ));
        }
        tx.commit().map_err(map_sql)?;
        Ok(PrototypeVersionRecord {
            release_status: next,
            published_at: Some(at),
            ..record
        })
    }

    fn update_lifecycle_status(
        &self,
        prototype_id: &str,
        next: PrototypeLifecycleStatus,
        at: modlattice_kernel::Timestamp,
    ) -> RepositoryResult<()> {
        let mut guard = self.conn()?;
        let rows = window(
            &guard,
            &format!(
                "SELECT {DEFINITION_COLUMNS} FROM prototype_definitions WHERE prototype_id = ?1"
            ),
            &[&prototype_id.to_string() as &dyn rusqlite::ToSql],
        )?;
        let cells = rows.first().ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Prototype,
                prototype_id.to_string(),
                "Prototype 未登记",
            )
        })?;
        let mut definition = read_definition(cells)?;
        // 迁移判定唯一入口（ARCH-008 §6.3），非法迁移→ Conflict(PrototypeState)。
        if definition.transition_to(next, at).is_err() {
            return Err(RepositoryError::conflict(
                detached_model_id(),
                None,
                None,
                ConflictKind::PrototypeState,
            ));
        }
        let body = definition_text(&definition)?;
        let tx = guard.transaction().map_err(map_sql)?;
        let latest = definition
            .latest_version()
            .map(|v| v.as_str().to_string())
            .unwrap_or_default();
        let changed = tx
            .execute(
                "UPDATE prototype_definitions SET definition = ?2, status = ?3, category = ?4, \
                 latest_version = ?5, updated_at = ?6 WHERE prototype_id = ?1",
                params![
                    prototype_id,
                    body,
                    definition.status().as_str(),
                    definition.category().as_str(),
                    latest,
                    stamp(&definition.updated_at()),
                ],
            )
            .map_err(map_sql)?;
        if changed != 1 {
            return Err(RepositoryError::integrity(
                AssetKind::Prototype,
                prototype_id.to_string(),
                format!("状态推进影响行数异常（{changed}）"),
            ));
        }
        tx.commit().map_err(map_sql)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::{PrototypeId, Timestamp};
    use modlattice_prototype::category::PrototypeCategory;
    use modlattice_prototype::identity::definition::PrototypeName;
    use modlattice_repository::Page;

    fn temp_store() -> (SqliteStore, std::path::PathBuf) {
        let dir = crate::test_util::unique_data_dir("proto-store");
        let store = SqliteStore::open(&dir).unwrap();
        (store, dir)
    }

    fn version_record(
        prototype_id: &str,
        version: &str,
        status: PrototypeLifecycleStatus,
    ) -> PrototypeVersionRecord {
        PrototypeVersionRecord {
            prototype_id: prototype_id.to_string(),
            version: PrototypeVersion::parse(version).unwrap(),
            manifest_ref: "manifest.yaml".into(),
            package_ref: "package".into(),
            content_ref: None,
            package_hash: format!("hash-{version}"),
            release_status: status,
            published_at: matches!(status, PrototypeLifecycleStatus::Published)
                .then(Timestamp::now_utc),
            created_at: Timestamp::now_utc(),
        }
    }

    /// 把定义行推到 VALIDATED：服务端验证事实的唯一落点（MLT-08-02 §12.3）。
    fn advance_to_validated(store: &SqliteStore, id: &str) {
        for next in [
            PrototypeLifecycleStatus::Validating,
            PrototypeLifecycleStatus::Validated,
        ] {
            store
                .update_lifecycle_status(id, next, Timestamp::now_utc())
                .unwrap();
        }
    }

    fn make_definition(id_text: &str) -> PrototypeDefinition {
        let now = Timestamp::now_utc();
        PrototypeDefinition::create(
            PrototypeId::generate(),
            PrototypeName::new(id_text).unwrap(),
            "test prototype",
            PrototypeCategory::Application,
            now,
        )
    }

    #[test]
    fn save_and_find_definition_roundtrip() {
        let (store, dir) = temp_store();
        let def = make_definition("com.example.web").with_tag("rust");
        let id = def.prototype_id().to_text();
        store.save_definition(&def).unwrap();
        let found = store.find_definition(&id).unwrap().unwrap();
        assert_eq!(found.prototype_id(), def.prototype_id());
        assert_eq!(found.name().as_str(), "com.example.web");
        assert_eq!(found.status(), PrototypeLifecycleStatus::Draft);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn draft_can_update_but_published_cannot() {
        let (store, dir) = temp_store();
        let def = make_definition("com.example.web");
        let id = def.prototype_id().to_text();
        store.save_definition(&def).unwrap();
        // Draft 下改名可更新。
        let renamed = PrototypeDefinition::create(
            def.prototype_id(),
            PrototypeName::new("Renamed").unwrap(),
            "updated",
            PrototypeCategory::Application,
            def.created_at(),
        );
        store.save_definition(&renamed).unwrap();
        assert_eq!(
            store.find_definition(&id).unwrap().unwrap().name().as_str(),
            "Renamed"
        );
        // 推进到 Published 后不得原位改写。
        store
            .update_lifecycle_status(
                &id,
                PrototypeLifecycleStatus::Validating,
                Timestamp::now_utc(),
            )
            .unwrap();
        store
            .update_lifecycle_status(
                &id,
                PrototypeLifecycleStatus::Validated,
                Timestamp::now_utc(),
            )
            .unwrap();
        store
            .update_lifecycle_status(
                &id,
                PrototypeLifecycleStatus::Published,
                Timestamp::now_utc(),
            )
            .unwrap();
        let err = store
            .save_definition(&renamed)
            .expect_err("已发布不可原位改写");
        assert_eq!(err.as_str(), "Conflict");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn illegal_lifecycle_transition_rejected() {
        let (store, dir) = temp_store();
        let def = make_definition("com.example.web");
        let id = def.prototype_id().to_text();
        store.save_definition(&def).unwrap();
        // Draft → Published 非法。
        let err = store
            .update_lifecycle_status(
                &id,
                PrototypeLifecycleStatus::Published,
                Timestamp::now_utc(),
            )
            .expect_err("非法迁移必须拒绝");
        assert_eq!(err.as_str(), "Conflict");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn version_records_are_immutable_and_resolve_latest_published() {
        let (store, dir) = temp_store();
        let def = make_definition("com.example.web");
        let id = def.prototype_id().to_text();
        store.save_definition(&def).unwrap();
        let mk = |v: &str, published: bool| PrototypeVersionRecord {
            prototype_id: id.clone(),
            version: PrototypeVersion::parse(v).unwrap(),
            manifest_ref: "prototype.yaml".into(),
            package_ref: "package/".into(),
            content_ref: None,
            package_hash: format!("hash-{v}"),
            release_status: if published {
                PrototypeLifecycleStatus::Published
            } else {
                PrototypeLifecycleStatus::Validated
            },
            published_at: published.then(Timestamp::now_utc),
            created_at: Timestamp::now_utc(),
        };
        store.save_version(&mk("1.0.0", true)).unwrap();
        store.save_version(&mk("1.2.0", true)).unwrap();
        // 重复保存同版本冲突。
        assert!(store.save_version(&mk("1.0.0", true)).is_err());
        let latest = store.resolve_latest_published(&id).unwrap().unwrap();
        // 语义版本最高者胜出（1.10 若存在也应胜过 1.9，这里验证 1.2.0 > 1.0.0）。
        assert_eq!(latest.version.as_str(), "1.2.0");
        let listed = store.list_definitions(Page::first()).unwrap();
        assert_eq!(listed.items.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 正常发布路径：VALIDATED 版本行 → PUBLISHED，并重放拦截与重启回读。
    #[test]
    fn publish_version_advances_row_and_rejects_replay() {
        let (store, dir) = temp_store();
        let def = make_definition("com.example.web");
        let id = def.prototype_id().to_text();
        store.save_definition(&def).unwrap();
        advance_to_validated(&store, &id);
        store
            .save_version(&version_record(
                &id,
                "1.0.0",
                PrototypeLifecycleStatus::Validated,
            ))
            .unwrap();
        let published = store
            .publish_version(&id, "1.0.0", Timestamp::now_utc())
            .unwrap();
        assert_eq!(
            published.release_status,
            PrototypeLifecycleStatus::Published
        );
        assert!(published.published_at.is_some());
        // 回读以库为准，不是以返回值内存态为准。
        assert_eq!(
            store
                .find_version(&id, "1.0.0")
                .unwrap()
                .unwrap()
                .release_status,
            PrototypeLifecycleStatus::Published
        );
        assert!(store.resolve_latest_published(&id).unwrap().is_some());
        // 发布重放不能被评为成功（已发布行不可原位改动）。
        let err = store
            .publish_version(&id, "1.0.0", Timestamp::now_utc())
            .expect_err("已发布的版本不得重复发布");
        assert_eq!(err.as_str(), "Conflict");
        // Registry 是权威：重开库后发布状态仍在。
        drop(store);
        let reopened = SqliteStore::open(&dir).unwrap();
        assert_eq!(
            reopened
                .find_version(&id, "1.0.0")
                .unwrap()
                .unwrap()
                .release_status,
            PrototypeLifecycleStatus::Published
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 负例：未通过验证就没有发布资格，且「未登记」与「不可发布」在错码上可区分。
    #[test]
    fn publish_version_refuses_unvalidated_authority() {
        let (store, dir) = temp_store();
        let def = make_definition("com.example.api");
        let id = def.prototype_id().to_text();
        store.save_definition(&def).unwrap();
        // 定义行仍是 DRAFT：即使版本行自称 VALIDATED 也不能发布。
        store
            .save_version(&version_record(
                &id,
                "1.0.0",
                PrototypeLifecycleStatus::Validated,
            ))
            .unwrap();
        let err = store
            .publish_version(&id, "1.0.0", Timestamp::now_utc())
            .expect_err("服务端验证未成立不得发布");
        assert_eq!(err.as_str(), "Conflict");
        // 定义行已 VALIDATED，但版本行停在 VALIDATING：迁移判定仍拒。
        advance_to_validated(&store, &id);
        store
            .save_version(&version_record(
                &id,
                "2.0.0",
                PrototypeLifecycleStatus::Validating,
            ))
            .unwrap();
        let err = store
            .publish_version(&id, "2.0.0", Timestamp::now_utc())
            .expect_err("未通过验证的版本行不得发布");
        assert_eq!(err.as_str(), "Conflict");
        // 未登记的版本行：NotFound 而非 Conflict，两类事实不得混为一份证据。
        let err = store
            .publish_version(&id, "9.9.9", Timestamp::now_utc())
            .expect_err("未登记的版本无从发布");
        assert_eq!(err.as_str(), "NotFound");
        // 发布未成功就不能留下“已发布”的假象。
        assert!(store.resolve_latest_published(&id).unwrap().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
