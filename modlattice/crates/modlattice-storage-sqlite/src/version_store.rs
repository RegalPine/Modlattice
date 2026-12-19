//! `VersionRepository` 与 `BaselineRepository` 的 SQLite 实现
//! （MLT-IMPL-06 §7、§8、§9.1「Baseline 创建及成员写入」事务边界）。
//!
//! ## 读回一律经领域构造函数
//!
//! [`ModelVersion::restore`] 会复检「版本引用的修订就是给定修订」「同模型」「摘要相符」，
//! [`ModelBaseline::assign`] 会复检「成员不重复」「非空集合」。适配器若绕过它们直接拼装，
//! §9.2「不存在无效 Version 引用」「不存在不完整 Baseline」在读侧就失去保证。
//! 两者字段均为私有，绕过在编译期也不可行——这是刻意的。
//!
//! ## 版本发布为何要读整条修订（含内容对象）
//!
//! `restore` 内部还会调 `ModelRevision::verify_digest()`，它按修订**内存中的内容**重算摘要。
//! 因此发布与读取都必须先经 `SqliteStore::rebuild_revision` 装载内容对象；
//! 这也让 §15 第 11 项「损坏内容识别」在版本链上同样生效（内容坏了就发不出、读不回）。

use modlattice_kernel::{BaselineId, ModelId, RevisionId, VersionId};
use modlattice_model::{
    AuditStamp, BaselineMember, ModelBaseline, ModelName, ModelVersion, VersionRestore,
};
use modlattice_repository::{
    AssetKind, BaselineRepository, BaselineSummary, ConflictKind, Page, PageOf, RepositoryError,
    RepositoryResult, VersionRepository,
};
use rusqlite::{Connection, OptionalExtension, params};

use crate::model_store::{fetch_revision_row, parse_digest};
use crate::store::{
    SqliteStore, is_unique_violation, map_sql, read_baseline_id, read_model_id, read_revision_id,
    read_timestamp, read_version_id, stamp, window, window_bounds,
};

/// 版本行的原始列值（先取文本，重建交给领域入口）。
#[derive(Debug, Clone)]
struct VersionRow {
    version_id: String,
    model_id: String,
    version_label: String,
    source_revision_id: String,
    content_digest: String,
    release_notes: Option<String>,
    published_at: String,
    published_by: String,
}

const VERSION_COLUMNS: &str = "version_id, model_id, version_label, source_revision_id, \
    content_digest, release_notes, published_at, published_by";

fn map_version_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<VersionRow> {
    Ok(VersionRow {
        version_id: row.get(0)?,
        model_id: row.get(1)?,
        version_label: row.get(2)?,
        source_revision_id: row.get(3)?,
        content_digest: row.get(4)?,
        release_notes: row.get(5)?,
        published_at: row.get(6)?,
        published_by: row.get(7)?,
    })
}

fn fetch_version_row(
    conn: &Connection,
    version_id: VersionId,
) -> RepositoryResult<Option<VersionRow>> {
    conn.query_row(
        &format!("SELECT {VERSION_COLUMNS} FROM model_versions WHERE version_id = ?1"),
        params![version_id.to_text()],
        map_version_row,
    )
    .optional()
    .map_err(map_sql)
}

/// 领域错误 → 完整性错误：列值拼不出合法领域对象即数据不可信（§9.2）。
fn domain_to_integrity(
    asset: AssetKind,
    identity: &str,
    error: modlattice_kernel::DomainError,
) -> RepositoryError {
    RepositoryError::integrity(asset, identity.to_string(), error.message)
}

/// 修订行 → 已提交修订，未提交一律拒绝被版本/基线引用（§5.1「Version 必须关联有效 Revision」）。
fn committed_revision_row(
    store: &SqliteStore,
    conn: &Connection,
    revision_id: RevisionId,
    identity: &str,
) -> RepositoryResult<modlattice_model::ModelRevision> {
    let row = fetch_revision_row(conn, revision_id)?.ok_or_else(|| {
        RepositoryError::not_found(
            AssetKind::Revision,
            revision_id.to_text(),
            format!("{identity} 引用的修订不存在"),
        )
    })?;
    if row.write_state != "COMMITTED" {
        return Err(RepositoryError::integrity(
            AssetKind::Version,
            identity.to_string(),
            format!(
                "修订 {} 的写入态是 {}，未提交的修订不得被引用",
                revision_id.to_text(),
                row.write_state
            ),
        ));
    }
    store.rebuild_revision(&row)
}

impl SqliteStore {
    /// 版本行 → 领域 `ModelVersion`（含来源修订复检）。
    fn rebuild_version(
        &self,
        conn: &Connection,
        row: &VersionRow,
    ) -> RepositoryResult<ModelVersion> {
        let version_id = read_version_id("model_versions.version_id", &row.version_id)?;
        let model_id = read_model_id("model_versions.model_id", &row.model_id)?;
        let source =
            read_revision_id("model_versions.source_revision_id", &row.source_revision_id)?;
        let identity = version_id.to_text();
        let revision = committed_revision_row(self, conn, source, &identity)?;
        let digest = parse_digest(AssetKind::Version, &identity, &row.content_digest)?;
        let input = VersionRestore {
            version_id,
            model_id,
            label: row.version_label.clone(),
            source_revision_id: source,
            content_digest: digest,
            release_notes: row.release_notes.clone(),
            published: AuditStamp::new(
                read_actor("model_versions.published_by", &row.published_by)?,
                read_timestamp(
                    AssetKind::Version,
                    "model_versions.published_at",
                    &row.published_at,
                )?,
            ),
        };
        ModelVersion::restore(input, &revision)
            .map_err(|error| domain_to_integrity(AssetKind::Version, &identity, error))
    }
}

/// 主体列解析（版本与基线的审计主体都是 `ActorId`）。
fn read_actor(column: &str, text: &str) -> RepositoryResult<modlattice_kernel::ActorId> {
    modlattice_kernel::ActorId::parse(text).map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Version,
            format!("$.{column}"),
            format!("主体列不可解析（{column}=\"{text}\"）：{}", error.message),
        )
    })
}

impl VersionRepository for SqliteStore {
    fn publish(&self, version: &ModelVersion) -> RepositoryResult<()> {
        let guard = self.conn()?;
        let tx = guard.unchecked_transaction().map_err(map_sql)?;
        let identity = version.version_id().to_text();
        let source = version.source_revision_id();
        let revision = committed_revision_row(self, &tx, source, &identity)?;
        // §7「Revision 内容摘要校验通过」：版本记录的摘要必须与落库修订一致。
        if revision.content_digest() != version.content_digest() {
            return Err(RepositoryError::integrity(
                AssetKind::Version,
                identity,
                format!(
                    "版本摘要 {} 与来源修订摘要 {} 不符",
                    version.content_digest().to_hex(),
                    revision.content_digest().to_hex()
                ),
            ));
        }
        // §7 末段「同一 Model 的 Version Label 唯一性」：先判定再插入，
        // 才能让冲突携带可诊断的 kind（唯一索引只是兜底，不是语义来源）。
        let clash: Option<String> = tx
            .query_row(
                "SELECT version_id FROM model_versions WHERE model_id = ?1 AND version_label = ?2",
                params![version.model_id().to_text(), version.label().as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(map_sql)?;
        if clash.is_some() {
            // 同 label 已被占用：无论是不是自己的身份，发布都是重放（已发布版本不可改写）。
            return Err(RepositoryError::conflict(
                version.model_id(),
                None,
                None,
                ConflictKind::VersionLabel,
            ));
        }
        if fetch_version_row(&tx, version.version_id())?.is_some() {
            // 已发布版本不可改写（§7 末段）。
            return Err(RepositoryError::already_exists(
                AssetKind::Version,
                identity,
                "已发布版本不可改写".to_string(),
            ));
        }
        tx.execute(
            "INSERT INTO model_versions(version_id, model_id, version_label, source_revision_id, \
                content_digest, release_notes, published_at, published_by) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                identity,
                version.model_id().to_text(),
                version.label().as_str(),
                source.to_text(),
                version.content_digest().to_hex(),
                version.release_notes(),
                stamp(&version.published_at()),
                version.published_by().to_text(),
            ],
        )
        .map_err(|error| {
            if is_unique_violation(&error) {
                return RepositoryError::already_exists(
                    AssetKind::Version,
                    version.version_id().to_text(),
                    "版本身份或 (model, label) 唯一约束被触发".to_string(),
                );
            }
            map_sql(error)
        })?;
        tx.commit().map_err(map_sql)
    }

    fn get(&self, version_id: VersionId) -> RepositoryResult<Option<ModelVersion>> {
        let guard = self.conn()?;
        let Some(row) = fetch_version_row(&guard, version_id)? else {
            return Ok(None);
        };
        self.rebuild_version(&guard, &row).map(Some)
    }

    fn find_by_label(
        &self,
        model_id: ModelId,
        label: &str,
    ) -> RepositoryResult<Option<ModelVersion>> {
        let guard = self.conn()?;
        let row: Option<VersionRow> = guard
            .query_row(
                &format!(
                    "SELECT {VERSION_COLUMNS} FROM model_versions WHERE model_id = ?1 AND version_label = ?2"
                ),
                params![model_id.to_text(), label],
                map_version_row,
            )
            .optional()
            .map_err(map_sql)?;
        row.as_ref()
            .map(|row| self.rebuild_version(&guard, row))
            .transpose()
    }

    fn list(&self, model_id: ModelId, page: Page) -> RepositoryResult<PageOf<ModelVersion>> {
        let guard = self.conn()?;
        let model = model_id.to_text();
        let (limit, offset) = window_bounds(page);
        let mut statement = guard
            .prepare(&format!(
                "SELECT {VERSION_COLUMNS} FROM model_versions WHERE model_id = ?1 \
                 ORDER BY published_at DESC, version_id ASC LIMIT ?2 OFFSET ?3"
            ))
            .map_err(map_sql)?;
        let rows = statement
            .query_map(params![model, limit, offset], map_version_row)
            .map_err(map_sql)?;
        let mut collected = Vec::new();
        for item in rows {
            collected.push(item.map_err(map_sql)?);
        }
        drop(statement);
        let items = collected
            .iter()
            .map(|row| self.rebuild_version(&guard, row))
            .collect::<RepositoryResult<Vec<ModelVersion>>>()?;
        Ok(PageOf::from_window(items, page))
    }

    fn is_source_revision_published(&self, revision_id: RevisionId) -> RepositoryResult<bool> {
        let guard = self.conn()?;
        Ok(guard
            .query_row(
                "SELECT COUNT(*) FROM model_versions WHERE source_revision_id = ?1",
                params![revision_id.to_text()],
                |row| row.get::<_, i64>(0),
            )
            .map_err(map_sql)?
            > 0)
    }
}

/// 基线成员行。
#[derive(Debug, Clone)]
struct MemberRow {
    model_id: String,
    revision_id: String,
    version_id: Option<String>,
    content_digest: String,
}

const MEMBER_COLUMNS: &str = "model_id, revision_id, version_id, content_digest";

fn map_member_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MemberRow> {
    Ok(MemberRow {
        model_id: row.get(0)?,
        revision_id: row.get(1)?,
        version_id: row.get(2)?,
        content_digest: row.get(3)?,
    })
}

/// 成员行 → 领域 `BaselineMember`（有版本身份即走 `published`，否则 `at_revision`）。
fn rebuild_member(row: &MemberRow) -> RepositoryResult<BaselineMember> {
    let model_id = read_model_id("model_baseline_members.model_id", &row.model_id)?;
    let revision_id = read_revision_id("model_baseline_members.revision_id", &row.revision_id)?;
    let digest = parse_digest(AssetKind::Baseline, &row.revision_id, &row.content_digest)?;
    match row.version_id.as_deref() {
        None => BaselineMember::at_revision(model_id, revision_id, digest),
        Some(text) => BaselineMember::published(
            model_id,
            revision_id,
            read_version_id("model_baseline_members.version_id", text)?,
            digest,
        ),
    }
    .map_err(|error| domain_to_integrity(AssetKind::Baseline, &row.revision_id, error))
}

impl BaselineRepository for SqliteStore {
    fn create(&self, baseline: &ModelBaseline) -> RepositoryResult<()> {
        let guard = self.conn()?;
        let tx = guard.unchecked_transaction().map_err(map_sql)?;
        let identity = baseline.baseline_id().to_text();
        tx.execute(
            "INSERT INTO model_baselines(baseline_id, name, description, members_digest, \
                created_at, created_by) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                identity,
                baseline.name().as_str(),
                baseline.description(),
                baseline.digest().to_hex(),
                stamp(&baseline.created_at()),
                baseline.created_by().to_text(),
            ],
        )
        .map_err(|error| {
            if is_unique_violation(&error) {
                return RepositoryError::already_exists(
                    AssetKind::Baseline,
                    identity.clone(),
                    "基线身份已存在，成员集合不得被静默替换".to_string(),
                );
            }
            map_sql(error)
        })?;
        // §8 步骤 1-4：成员模型存在、修订存在且已提交、摘要与落库一致。
        for member in baseline.members() {
            let model_present: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM models WHERE model_id = ?1",
                    params![member.model_id().to_text()],
                    |row| row.get(0),
                )
                .map_err(map_sql)?;
            if model_present == 0 {
                return Err(RepositoryError::not_found(
                    AssetKind::Model,
                    member.model_id().to_text(),
                    format!("基线 {identity} 引用的模型不存在"),
                ));
            }
            let row = fetch_revision_row(&tx, member.revision_id())?.ok_or_else(|| {
                RepositoryError::not_found(
                    AssetKind::Revision,
                    member.revision_id().to_text(),
                    format!("基线 {identity} 引用的修订不存在"),
                )
            })?;
            if row.write_state != "COMMITTED"
                || row.content_digest != member.content_digest().to_hex()
            {
                return Err(RepositoryError::integrity(
                    AssetKind::Baseline,
                    identity.clone(),
                    format!(
                        "成员修订 {} 不可冻结（写入态 {}，摘要一致 {}）",
                        member.revision_id().to_text(),
                        row.write_state,
                        row.content_digest == member.content_digest().to_hex()
                    ),
                ));
            }
            tx.execute(
                "INSERT INTO model_baseline_members(baseline_id, model_id, revision_id, \
                    version_id, content_digest) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    identity,
                    member.model_id().to_text(),
                    member.revision_id().to_text(),
                    member.version_id().map(|id| id.to_text()),
                    member.content_digest().to_hex(),
                ],
            )
            .map_err(|error| {
                if is_unique_violation(&error) {
                    return RepositoryError::integrity(
                        AssetKind::Baseline,
                        identity.clone(),
                        format!("同一模型在基线里出现多次：{}", member.model_id().to_text()),
                    );
                }
                map_sql(error)
            })?;
        }
        // 任一步失败即整个事务回滚，不留半成员基线（§9.2）。
        tx.commit().map_err(map_sql)
    }

    fn get(&self, baseline_id: BaselineId) -> RepositoryResult<Option<ModelBaseline>> {
        let guard = self.conn()?;
        let header: Option<(String, Option<String>, String, String, String)> = guard
            .query_row(
                "SELECT name, description, members_digest, created_at, created_by \
                 FROM model_baselines WHERE baseline_id = ?1",
                params![baseline_id.to_text()],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .optional()
            .map_err(map_sql)?;
        let Some((name, description, digest, created_at, created_by)) = header else {
            return Ok(None);
        };
        let identity = baseline_id.to_text();
        // 摘要列仅作诊断对照：`ModelBaseline::assign` 会按成员重算，不可能与内容脱节。
        let _ = digest;
        let members = self.read_members(&guard, &identity)?;
        let created = AuditStamp::new(
            read_actor("model_baselines.created_by", &created_by)?,
            read_timestamp(
                AssetKind::Baseline,
                "model_baselines.created_at",
                &created_at,
            )?,
        );
        let model_name = ModelName::new(&name)
            .map_err(|error| domain_to_integrity(AssetKind::Baseline, &identity, error))?;
        ModelBaseline::assign(
            baseline_id,
            model_name,
            description.as_deref(),
            members,
            created,
        )
        .map(Some)
        .map_err(|error| domain_to_integrity(AssetKind::Baseline, &identity, error))
    }

    fn members(&self, baseline_id: BaselineId) -> RepositoryResult<Vec<BaselineMember>> {
        let guard = self.conn()?;
        let identity = baseline_id.to_text();
        self.read_members(&guard, &identity)
    }

    fn list(&self, page: Page) -> RepositoryResult<PageOf<BaselineSummary>> {
        let guard = self.conn()?;
        let (limit, offset) = window_bounds(page);
        let rows = window(
            &guard,
            "SELECT b.baseline_id, b.name, \
                (SELECT COUNT(*) FROM model_baseline_members m WHERE m.baseline_id = b.baseline_id), \
                b.members_digest, b.created_at, b.created_by \
             FROM model_baselines b ORDER BY b.created_at DESC, b.baseline_id ASC \
             LIMIT ?1 OFFSET ?2",
            &[&limit, &offset],
        )?;
        let mut items = Vec::with_capacity(rows.len());
        for cells in rows {
            items.push(BaselineSummary {
                baseline_id: read_baseline_id("model_baselines.baseline_id", &cells[0])?,
                name: cells[1].clone(),
                member_count: cells[2].parse::<i64>().unwrap_or_default().max(0) as u64,
                digest: cells[3].clone(),
                created: (
                    read_timestamp(AssetKind::Baseline, "model_baselines.created_at", &cells[4])?,
                    cells[5].clone(),
                ),
            });
        }
        Ok(PageOf::from_window(items, page))
    }

    fn baselines_containing(&self, model_id: ModelId) -> RepositoryResult<Vec<BaselineId>> {
        let guard = self.conn()?;
        let mut statement = guard
            .prepare("SELECT baseline_id FROM model_baseline_members WHERE model_id = ?1 ORDER BY baseline_id ASC")
            .map_err(map_sql)?;
        let rows = statement
            .query_map(params![model_id.to_text()], |row| row.get::<_, String>(0))
            .map_err(map_sql)?;
        let mut out = Vec::new();
        for item in rows {
            let text = item.map_err(map_sql)?;
            out.push(read_baseline_id(
                "model_baseline_members.baseline_id",
                &text,
            )?);
        }
        Ok(out)
    }
}

impl SqliteStore {
    /// 成员明细（按 `model_id` + `revision_id` 升序，保证还原顺序可复现）。
    fn read_members(
        &self,
        conn: &Connection,
        baseline_id: &str,
    ) -> RepositoryResult<Vec<BaselineMember>> {
        let mut statement = conn
            .prepare(&format!(
                "SELECT {MEMBER_COLUMNS} FROM model_baseline_members WHERE baseline_id = ?1 \
                 ORDER BY model_id ASC, revision_id ASC"
            ))
            .map_err(map_sql)?;
        let rows = statement
            .query_map(params![baseline_id], map_member_row)
            .map_err(map_sql)?;
        let mut collected = Vec::new();
        for item in rows {
            collected.push(item.map_err(map_sql)?);
        }
        drop(statement);
        collected.iter().map(rebuild_member).collect()
    }
}
