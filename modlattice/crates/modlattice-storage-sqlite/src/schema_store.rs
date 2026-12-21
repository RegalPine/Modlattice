//! `SchemaRepository` 与 `ValidationResultRepository` 的 SQLite 实现
//! （MLT-IMPL-06 §4 表、§5 `schemas` / `validation_results`、§5.1 末条、§12）。
//!
//! ## 定义整体落 JSON，不逐列展开
//!
//! `SchemaDefinition` 是八段结构树（类型/关系/约束/扩展 + JSON Schema 载体），逐列展开会把
//! MLT-IMPL-05 §4 的契约细节固化进库结构，而 §5 末段明确「实际表结构以 Repository 实现设计为准」。
//! 因此 `definition` 列存规范化前的原始 JSON，另存 `content_digest` 作为可寻址凭据：
//! §15 第 7 项「摘要校验」与 §15 第 11 项「损坏内容识别」都据这一列判定，而不是靠重序列化比对。
//!
//! ## 「已发布不可静默覆盖」的判定位置
//!
//! §5.1 末条要求由库承担一部分（唯一索引 `ux_schemas_version`），但「同键改写已发布版本」
//! 不是唯一约束违反——它是**一次成功的 UPSERT**，因此必须显式判定状态列。
//! 判定用 [`SchemaStatus::guards_mutation`]（MLT-IMPL-05 §4.3 的单一口径），本模块不再自行
//! 枚举状态，避免第五处「什么算已发布」的判定。

use modlattice_kernel::{ContentDigest, ModelId, RevisionId, SchemaId, Timestamp, ValidationId};
use modlattice_repository::{
    AssetKind, ConflictKind, Page, PageOf, RepositoryError, RepositoryResult, SchemaRepository,
    SchemaSummary, ValidationResultRepository, ValidationSummary,
};
use modlattice_schema::{SchemaDefinition, SchemaStatus, ValidationResult};
use rusqlite::{OptionalExtension, params};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::store::{
    SqliteStore, count_rows, detached_model_id, is_unique_violation, map_sql, read_model_id,
    read_revision_id, read_schema_id, read_timestamp, read_validation_id, stamp, window,
    window_bounds,
};

/// 规范化摘要文本（键序无关，故同一语义定义永远得到同一值）。
fn canonical_digest<T: Serialize>(value: &T) -> RepositoryResult<String> {
    let json = serde_json::to_value(value)
        .map_err(|error| RepositoryError::serialization(format!("定义转 Value 失败：{error}")))?;
    let canonical = modlattice_kernel::canonical::serialize(&json).map_err(|error| {
        RepositoryError::serialization(format!("规范化序列化失败：{}", error.message))
    })?;
    Ok(ContentDigest::of_canonical(&canonical).to_hex())
}

/// 领域对象 → 列文本。
fn to_text<T: Serialize>(asset: AssetKind, identity: &str, value: &T) -> RepositoryResult<String> {
    serde_json::to_string(value).map_err(|error| {
        RepositoryError::serialization(format!("{} {identity} 序列化：{error}", asset.as_str()))
    })
}

/// 列文本 → 领域对象；不可解析属完整性问题（§9.2：读回的资产必须自洽）。
fn from_text<T: DeserializeOwned>(
    asset: AssetKind,
    identity: &str,
    text: &str,
) -> RepositoryResult<T> {
    serde_json::from_str(text).map_err(|error| {
        RepositoryError::integrity(
            asset,
            identity.to_string(),
            format!("定义/结果 blob 不可解析：{error}"),
        )
    })
}

/// 状态列解析（未知取值不得静默归类）。
fn parse_schema_status(identity: &str, text: &str) -> RepositoryResult<SchemaStatus> {
    SchemaStatus::parse(text).ok_or_else(|| {
        RepositoryError::integrity(
            AssetKind::Schema,
            identity.to_string(),
            format!("status=\"{text}\" 不在 Schema 五态词表内"),
        )
    })
}

impl SchemaRepository for SqliteStore {
    fn save(&self, definition: &SchemaDefinition) -> RepositoryResult<()> {
        let schema_id = definition.schema_id();
        let version = definition.version().to_string();
        let identity = format!("{}/{}", schema_id.to_text(), version);
        let digest = canonical_digest(definition)?;
        let payload = to_text(AssetKind::Schema, &identity, definition)?;
        let model_type = definition.model_type().as_str().to_string();
        let status = definition.status().as_str().to_string();
        let guard = self.conn()?;
        let existing: Option<(String, String)> = guard
            .query_row(
                "SELECT status, content_digest FROM schemas WHERE schema_id = ?1 AND schema_version = ?2",
                params![schema_id.to_text(), version],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(map_sql)?;
        match existing {
            None => {
                guard
                    .execute(
                        "INSERT INTO schemas(schema_id, schema_version, model_type, status, \
                            content_digest, definition, registered_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        params![
                            schema_id.to_text(),
                            version,
                            model_type,
                            status,
                            digest,
                            payload,
                            stamp(&Timestamp::now_utc())
                        ],
                    )
                    .map_err(|error| {
                        // 并发首次登记：同键已存在属「重复资产」，不是存储故障。
                        if is_unique_violation(&error) {
                            return RepositoryError::already_exists(
                                AssetKind::Schema,
                                identity.clone(),
                                "同 (schema_id, version) 已被并发登记".to_string(),
                            );
                        }
                        map_sql(error)
                    })?;
            }
            Some((stored_status, stored_digest)) => {
                let current = parse_schema_status(&identity, &stored_status)?;
                // §5.1 末条：PUBLISHED / DEPRECATED / ARCHIVED 一律不可原地改写，
                // 即便新内容与其完全相同也以「不得改写已发布资产」表述更准确，
                // 但同摘要的重复登记视为幂等成功（写入方重试是正常路径）。
                if current.guards_mutation() {
                    if stored_digest == digest {
                        return Ok(());
                    }
                    return Err(RepositoryError::conflict(
                        detached_model_id(),
                        None,
                        None,
                        ConflictKind::SchemaPublished,
                    ));
                }
                if stored_digest == digest {
                    return Ok(());
                }
                guard
                    .execute(
                        "UPDATE schemas SET model_type = ?3, status = ?4, content_digest = ?5, \
                            definition = ?6 WHERE schema_id = ?1 AND schema_version = ?2",
                        params![
                            schema_id.to_text(),
                            version,
                            model_type,
                            status,
                            digest,
                            payload
                        ],
                    )
                    .map_err(map_sql)?;
            }
        }
        Ok(())
    }

    fn get(
        &self,
        schema_id: SchemaId,
        version: &str,
    ) -> RepositoryResult<Option<SchemaDefinition>> {
        let guard = self.conn()?;
        let identity = format!("{}/{}", schema_id.to_text(), version);
        guard
            .query_row(
                "SELECT definition FROM schemas WHERE schema_id = ?1 AND schema_version = ?2",
                params![schema_id.to_text(), version],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(map_sql)?
            .as_deref()
            .map(|payload| from_text::<SchemaDefinition>(AssetKind::Schema, &identity, payload))
            .transpose()
    }

    fn versions(&self, schema_id: SchemaId) -> RepositoryResult<Vec<String>> {
        let guard = self.conn()?;
        let mut statement = guard
            .prepare("SELECT schema_version FROM schemas WHERE schema_id = ?1 ORDER BY schema_version ASC")
            .map_err(map_sql)?;
        let rows = statement
            .query_map(params![schema_id.to_text()], |row| row.get::<_, String>(0))
            .map_err(map_sql)?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(map_sql)?);
        }
        Ok(out)
    }

    fn find_by_model_type(
        &self,
        model_type: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<SchemaSummary>> {
        let guard = self.conn()?;
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            "SELECT schema_id, schema_version, model_type, status, content_digest, registered_at \
             FROM schemas WHERE model_type = ?1 ORDER BY schema_id ASC, schema_version ASC \
             LIMIT ?2 OFFSET ?3",
            &[&model_type.to_string(), &limit, &offset],
        )?;
        // 同一 model_type 作用域上数出真实总数（不用 offset + len 推算页码）。
        let total = count_rows(
            &guard,
            "SELECT COUNT(*) FROM schemas WHERE model_type = ?1",
            &[&model_type.to_string() as &dyn rusqlite::ToSql],
        )?;
        let mut items = Vec::with_capacity(rows.len());
        for cells in rows {
            let identity = format!("{}@{}", cells[0], cells[1]);
            items.push(SchemaSummary {
                schema_id: read_schema_id("schemas.schema_id", &cells[0])?,
                version: cells[1].clone(),
                model_type: cells[2].clone(),
                status: parse_schema_status(&identity, &cells[3])?,
                content_digest: cells[4].clone(),
                registered_at: read_timestamp(
                    AssetKind::Schema,
                    "schemas.registered_at",
                    &cells[5],
                )?,
            });
        }
        Ok(PageOf::from_window(items, page).with_total(total))
    }

    fn status_of(
        &self,
        schema_id: SchemaId,
        version: &str,
    ) -> RepositoryResult<Option<SchemaStatus>> {
        let guard = self.conn()?;
        let identity = format!("{}/{}", schema_id.to_text(), version);
        guard
            .query_row(
                "SELECT status FROM schemas WHERE schema_id = ?1 AND schema_version = ?2",
                params![schema_id.to_text(), version],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(map_sql)?
            .as_deref()
            .map(|text| parse_schema_status(&identity, text))
            .transpose()
    }
}

impl ValidationResultRepository for SqliteStore {
    fn record(&self, result: &ValidationResult) -> RepositoryResult<()> {
        let identity = result.validation_id.to_text();
        let payload = to_text(AssetKind::Validation, &identity, result)?;
        let status = result.status.as_str().to_string();
        let error_count = i64::try_from(result.error_count()).unwrap_or(i64::MAX);
        let guard = self.conn()?;
        let existing: Option<String> = guard
            .query_row(
                "SELECT payload FROM validation_results WHERE validation_id = ?1",
                params![identity],
                |row| row.get(0),
            )
            .optional()
            .map_err(map_sql)?;
        match existing {
            None => {
                guard
                    .execute(
                        "INSERT INTO validation_results(validation_id, model_id, revision_id, \
                            status, error_count, started_at, completed_at, payload) \
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                        params![
                            identity,
                            result.model_id.to_text(),
                            result.revision_id.to_text(),
                            status,
                            error_count,
                            stamp(&result.started_at),
                            stamp(&result.completed_at),
                            payload
                        ],
                    )
                    .map_err(|error| {
                        if is_unique_violation(&error) {
                            return RepositoryError::already_exists(
                                AssetKind::Validation,
                                identity.clone(),
                                "验证身份已被并发登记".to_string(),
                            );
                        }
                        map_sql(error)
                    })?;
            }
            // 语义比较而非文本比较：同一次验证的重试必须幂等，而证据本身不得被改写。
            Some(stored) => {
                let previous =
                    from_text::<ValidationResult>(AssetKind::Validation, &identity, &stored)?;
                if previous != *result {
                    return Err(RepositoryError::already_exists(
                        AssetKind::Validation,
                        identity,
                        "验证证据不可改写：同身份已存在不同内容的记录".to_string(),
                    ));
                }
            }
        }
        Ok(())
    }

    fn get(&self, validation_id: ValidationId) -> RepositoryResult<Option<ValidationResult>> {
        let guard = self.conn()?;
        let identity = validation_id.to_text();
        guard
            .query_row(
                "SELECT payload FROM validation_results WHERE validation_id = ?1",
                params![identity],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(map_sql)?
            .as_deref()
            .map(|payload| from_text::<ValidationResult>(AssetKind::Validation, &identity, payload))
            .transpose()
    }

    fn latest_for_revision(
        &self,
        model_id: ModelId,
        revision_id: RevisionId,
    ) -> RepositoryResult<Option<ValidationResult>> {
        let guard = self.conn()?;
        let row: Option<(String, String)> = guard
            .query_row(
                "SELECT validation_id, payload FROM validation_results \
                 WHERE model_id = ?1 AND revision_id = ?2 \
                 ORDER BY completed_at DESC, validation_id ASC LIMIT 1",
                params![model_id.to_text(), revision_id.to_text()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(map_sql)?;
        row.as_ref()
            .map(|(identity, payload)| {
                from_text::<ValidationResult>(AssetKind::Validation, identity, payload)
            })
            .transpose()
    }

    fn list_for_revision(
        &self,
        revision_id: RevisionId,
        page: Page,
    ) -> RepositoryResult<PageOf<ValidationSummary>> {
        let guard = self.conn()?;
        let revision = revision_id.to_text();
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            "SELECT validation_id, model_id, revision_id, status, error_count, started_at, \
                completed_at FROM validation_results WHERE revision_id = ?1 \
             ORDER BY completed_at DESC, validation_id ASC LIMIT ?2 OFFSET ?3",
            &[&revision, &limit, &offset],
        )?;
        let mut items = Vec::with_capacity(rows.len());
        for cells in rows {
            items.push(ValidationSummary {
                validation_id: read_validation_id("validation_results.validation_id", &cells[0])?,
                model_id: read_model_id("validation_results.model_id", &cells[1])?,
                revision_id: read_revision_id("validation_results.revision_id", &cells[2])?,
                status: cells[3].clone(),
                error_count: cells[4].parse::<i64>().unwrap_or_default().max(0) as u64,
                started_at: read_timestamp(
                    AssetKind::Validation,
                    "validation_results.started_at",
                    &cells[5],
                )?,
                completed_at: read_timestamp(
                    AssetKind::Validation,
                    "validation_results.completed_at",
                    &cells[6],
                )?,
            });
        }
        Ok(PageOf::from_window(items, page))
    }

    fn count_by_status(&self, model_id: ModelId) -> RepositoryResult<Vec<(String, u64)>> {
        let guard = self.conn()?;
        let mut statement = guard
            .prepare(
                "SELECT status, COUNT(*) FROM validation_results WHERE model_id = ?1 \
                 GROUP BY status ORDER BY status ASC",
            )
            .map_err(map_sql)?;
        let rows = statement
            .query_map(params![model_id.to_text()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(map_sql)?;
        let mut out = Vec::new();
        for item in rows {
            let (status, count) = item.map_err(map_sql)?;
            out.push((status, count.max(0) as u64));
        }
        Ok(out)
    }
}
