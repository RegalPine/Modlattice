//! `CapabilityRegistryRepository` 的 SQLite 实现（MLT-IMPL-07 §15 P0-11「SQLite 持久化适配」；
//! 表结构来自 MLT-IMPL-06 §5 的 `capability_definitions` / `capability_registrations`）。
//!
//! ## 定义体是唯一事实来源
//!
//! `capability_definitions.definition` 存 [`CapabilityDefinition::to_value`] 的 JSON 全文
//! （ADR-017/R-14：只允许一套形态），读回时经 `from_value()` 重新过一遍构造期校验——
//! **库里的字节不是可信输入**。`risk_level` / `enabled` / `state` 三列是查询投影；
//! `find()` 把投影与定义体逐项对账，不符即 `IntegrityViolation`，绝不以投影为准
//! （否则一条被手工改过的列就能悄悄改变能力的风险等级）。
//!
//! ## §4.2「不得静默覆盖」在库里的形状
//!
//! 主键 `(capability_id, version)` 已足以拦住覆盖，但直接把 SQLite 的约束错误串抬上去
//! 会让调用方分不清「完全相同的重放」与「改了已发布的契约」。因此 `save()` 先读既有行：
//! 定义体 + handler + 状态三者一致 → 幂等成功（重启后重复注册不该报错）；
//! 否则 → `AlreadyExists` 带出契约身份。
//!
//! ## 状态迁移的唯一判定处
//!
//! 本模块不写状态机，只调 [`CapabilityStatus::ensure_transition`]（§4.3 五态与迁移表的
//! 唯一定义处在 capability crate，RISK-LEDGER R-1 禁第二套），非法迁移映射为
//! `Conflict` + [`ConflictKind::CapabilityState`]。定义体与两张表的投影在同一事务内更新。

use modlattice_capability::{CapabilityDefinition, CapabilityStatus, HandlerId};
use modlattice_kernel::Timestamp;
use modlattice_repository::{
    AssetKind, CapabilityRegistryRepository, ConflictKind, Page, PageOf, RegisteredCapability,
    RepositoryError, RepositoryResult,
};
use rusqlite::{Connection, OptionalExtension, params};

use crate::store::{
    SqliteStore, detached_model_id, map_sql, read_timestamp, single_column, stamp, window,
    window_bounds,
};

/// 定义行的列序（与 `map_definition_cells` 严格对应）。
const DEFINITION_COLUMNS: &str = "capability_id, version, risk_level, enabled, definition, \
    registered_at";

/// 登记行的列序（与 `fetch_entry` 内的下标严格对应）。
const REGISTRATION_COLUMNS: &str = "capability_id, version, handler_id, state, registered_at, \
    updated_at";

/// 定义体 → 落库文本。
fn definition_text(definition: &CapabilityDefinition) -> RepositoryResult<String> {
    serde_json::to_string(&definition.to_value())
        .map_err(|error| RepositoryError::serialization(format!("能力定义无法序列化：{error}")))
}

/// 落库文本 → 定义体。JSON 不可解析或不再满足构造期校验，都属库内数据不可信。
fn parse_definition(identity: &str, text: &str) -> RepositoryResult<CapabilityDefinition> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Capability,
            identity.to_string(),
            format!("definition 列不是合法 JSON：{error}"),
        )
    })?;
    CapabilityDefinition::from_value(&value).map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Capability,
            identity.to_string(),
            format!("definition 列未通过契约校验：{}", error.message),
        )
    })
}

fn projection_drift(identity: &str, column: &str, expected: &str, actual: &str) -> RepositoryError {
    RepositoryError::integrity(
        AssetKind::Capability,
        identity.to_string(),
        format!("投影列 `{column}`=\"{actual}\" 与定义体声明的 \"{expected}\" 不符"),
    )
}

/// 投影列与定义体对账（模块头「定义体是唯一事实来源」）。
fn ensure_projections_agree(
    identity: &str,
    definition: &CapabilityDefinition,
    definition_cells: &[String],
    state: &str,
) -> RepositoryResult<()> {
    let declared_risk = definition.risk_level().as_str();
    if declared_risk != definition_cells[2] {
        return Err(projection_drift(
            identity,
            "risk_level",
            declared_risk,
            &definition_cells[2],
        ));
    }
    // enabled 是派生投影：仅 DISABLED 关闭对外提供（§4.3）。
    let declared_state = definition.status().as_str();
    if declared_state != state {
        return Err(projection_drift(identity, "state", declared_state, state));
    }
    let expected_enabled = i64::from(definition.status() != CapabilityStatus::Disabled).to_string();
    if expected_enabled != definition_cells[3] {
        return Err(projection_drift(
            identity,
            "enabled",
            &expected_enabled,
            &definition_cells[3],
        ));
    }
    Ok(())
}

/// 读一条 `(capability_id, version)` 的完整登记项（两张表都必须在场）。
fn fetch_entry(
    conn: &Connection,
    capability_id: &str,
    version: &str,
) -> RepositoryResult<Option<RegisteredCapability>> {
    let by = || -> RepositoryResult<Vec<Vec<String>>> {
        window(
            conn,
            &format!(
                "SELECT {DEFINITION_COLUMNS} FROM capability_definitions \
                 WHERE capability_id = ?1 AND version = ?2"
            ),
            &[&capability_id.to_string(), &version.to_string()],
        )
    };
    let definition_cells = by()?;
    let Some(cells) = definition_cells.first() else {
        return Ok(None);
    };
    let identity = format!("{capability_id}@{version}");
    let definition = parse_definition(&identity, &cells[4])?;

    let registration_cells = window(
        conn,
        &format!(
            "SELECT {REGISTRATION_COLUMNS} FROM capability_registrations \
             WHERE capability_id = ?1 AND version = ?2"
        ),
        &[&capability_id.to_string(), &version.to_string()],
    )?;
    // 定义在而登记缺：§5.1「正式能力必须绑定明确的 Handler」，缺绑定即数据断裂。
    let registration = registration_cells.first().ok_or_else(|| {
        RepositoryError::integrity(
            AssetKind::Capability,
            identity.clone(),
            "有定义无登记行：能力契约缺少绑定的 Handler（§5.1）",
        )
    })?;
    ensure_projections_agree(&identity, &definition, cells, &registration[3])?;
    let handler_id = HandlerId::parse(&registration[2]).map_err(|error| {
        RepositoryError::integrity(
            AssetKind::Capability,
            identity.clone(),
            format!("handler_id 不可解析：{}", error.message),
        )
    })?;
    Ok(Some(RegisteredCapability {
        registered_at: read_timestamp(
            AssetKind::Capability,
            "capability_definitions.registered_at",
            &cells[5],
        )?,
        updated_at: read_timestamp(
            AssetKind::Capability,
            "capability_registrations.updated_at",
            &registration[5],
        )?,
        definition,
        handler_id,
    }))
}

impl CapabilityRegistryRepository for SqliteStore {
    fn save(&self, entry: &RegisteredCapability) -> RepositoryResult<()> {
        let (capability_id, version) = entry.contract_key();
        let identity = format!("{capability_id}@{version}");
        let body = definition_text(&entry.definition)?;
        // 单份连接守卫：同一线程上重复获取 `MutexGuard` 会直接死锁，
        // 因此读取与写事务必须复用同一个 guard。
        let mut guard = self.conn()?;

        // 先判定再插入：把「重放」与「改写已发布契约」分成两种可诊断结论。
        let existing: Option<(String, String, String)> = guard
            .query_row(
                "SELECT d.definition, r.handler_id, r.state \
                 FROM capability_definitions d \
                 JOIN capability_registrations r \
                   ON r.capability_id = d.capability_id AND r.version = d.version \
                 WHERE d.capability_id = ?1 AND d.version = ?2",
                params![capability_id, version],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(map_sql)?;
        if let Some((stored_body, stored_handler, stored_state)) = existing {
            let replayed = stored_body == body
                && stored_handler == entry.handler_id.as_str()
                && stored_state == entry.definition.status().as_str();
            if replayed {
                return Ok(());
            }
            return Err(RepositoryError::already_exists(
                AssetKind::Capability,
                identity,
                "同一契约版本已登记且内容不同（§4.2 不得静默覆盖）：\
                 请发布新版本，或走 update_status 显式变更状态"
                    .to_string(),
            ));
        }

        let tx = guard.transaction().map_err(map_sql)?;
        tx.execute(
            "INSERT INTO capability_definitions \
             (capability_id, version, risk_level, enabled, definition, registered_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                capability_id,
                version,
                entry.definition.risk_level().as_str(),
                i64::from(entry.is_enabled()),
                body,
                stamp(&entry.registered_at),
            ],
        )
        .map_err(map_sql)?;
        let inserted = tx
            .execute(
                "INSERT INTO capability_registrations \
                 (capability_id, version, handler_id, state, registered_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    capability_id,
                    version,
                    entry.handler_id.as_str(),
                    entry.definition.status().as_str(),
                    stamp(&entry.registered_at),
                    stamp(&entry.updated_at),
                ],
            )
            .map_err(map_sql)?;
        // 两条 INSERT 同事务：任何一条没落地都必须整体回滚，
        // 否则留下「有定义无 Handler」的半截登记（§5.1）。
        if inserted != 1 {
            return Err(RepositoryError::integrity(
                AssetKind::Capability,
                identity,
                format!("登记行插入影响行数异常（registrations={inserted}）"),
            ));
        }
        tx.commit().map_err(map_sql)
    }

    fn find(
        &self,
        capability_id: &str,
        version: &str,
    ) -> RepositoryResult<Option<RegisteredCapability>> {
        let guard = self.conn()?;
        fetch_entry(&guard, capability_id, version)
    }

    fn list_versions(&self, capability_id: &str) -> RepositoryResult<Vec<String>> {
        let guard = self.conn()?;
        let rows = window(
            &guard,
            "SELECT version FROM capability_definitions WHERE capability_id = ?1",
            &[&capability_id.to_string()],
        )?;
        let mut versions = single_column(rows);
        // 语义化版本排序放在 Rust 侧：SQL 词法序会把 1.10.0 排到 1.9.0 之前。
        versions.sort_by(|left, right| {
            match (left.parse::<VersionKey>(), right.parse::<VersionKey>()) {
                (Ok(a), Ok(b)) => b.cmp(&a),
                // 不可解析的版本串既不丢弃也不冒充可比较项，退化为词法降序。
                _ => right.cmp(left),
            }
        });
        Ok(versions)
    }

    fn list(&self, page: Page) -> RepositoryResult<PageOf<RegisteredCapability>> {
        let (limit, offset) = window_bounds(page);
        let guard = self.conn()?;
        let rows = window(
            &guard,
            "SELECT capability_id, version FROM capability_definitions \
             ORDER BY capability_id ASC, registered_at DESC, version ASC \
             LIMIT ?1 OFFSET ?2",
            &[&limit, &offset],
        )?;
        let mut items = Vec::with_capacity(rows.len());
        for cells in rows {
            // 定义行按主键必然唯一，`find` 里的对账同样适用于列表路径（不放过漂移）。
            if let Some(entry) = fetch_entry(&guard, &cells[0], &cells[1])? {
                items.push(entry);
            }
        }
        Ok(PageOf::from_window(items, page))
    }

    fn update_status(
        &self,
        capability_id: &str,
        version: &str,
        next: CapabilityStatus,
        at: Timestamp,
    ) -> RepositoryResult<()> {
        let current: Option<String> = {
            let guard = self.conn()?;
            guard
                .query_row(
                    "SELECT definition FROM capability_definitions \
                     WHERE capability_id = ?1 AND version = ?2",
                    params![capability_id, version],
                    |row| row.get(0),
                )
                .optional()
                .map_err(map_sql)?
        };
        let body = current.ok_or_else(|| {
            RepositoryError::not_found(
                AssetKind::Capability,
                format!("{capability_id}@{version}"),
                "契约版本未登记（§4.2：不提供按 ID 取最新的回落）",
            )
        })?;
        let identity = format!("{capability_id}@{version}");
        let definition = parse_definition(&identity, &body)?;
        // 五态迁移判定唯一入口（§4.3）。自迁移同样非法：状态推进必须是显式动作。
        if definition.status().ensure_transition(next).is_err() {
            return Err(RepositoryError::conflict(
                detached_model_id(),
                None,
                None,
                ConflictKind::CapabilityState,
            ));
        }
        // 改写定义体而不是另设一列：读路径永远只看 definition（单一事实来源）。
        let mut value = definition.to_value();
        value["status"] = serde_json::Value::String(next.as_str().to_string());
        let updated = CapabilityDefinition::from_value(&value).map_err(|error| {
            RepositoryError::integrity(
                AssetKind::Capability,
                identity.clone(),
                format!("状态推进后的定义体不再自洽：{}", error.message),
            )
        })?;
        let text = definition_text(&updated)?;

        let mut guard = self.conn()?;
        let tx = guard.transaction().map_err(map_sql)?;
        let changed = tx
            .execute(
                "UPDATE capability_definitions SET definition = ?3, risk_level = ?4, enabled = ?5 \
                 WHERE capability_id = ?1 AND version = ?2",
                params![
                    capability_id,
                    version,
                    text,
                    updated.risk_level().as_str(),
                    i64::from(updated.status() != CapabilityStatus::Disabled),
                ],
            )
            .map_err(map_sql)?;
        let stamped = tx
            .execute(
                "UPDATE capability_registrations SET state = ?3, updated_at = ?4 \
                 WHERE capability_id = ?1 AND version = ?2",
                params![capability_id, version, next.as_str(), stamp(&at)],
            )
            .map_err(map_sql)?;
        // 登记行缺失时上面影响 0 行：必须当场失败，
        // 不能留下「定义改了但没有登记行」的半截状态（§5.1）。
        if changed != 1 || stamped != 1 {
            return Err(RepositoryError::integrity(
                AssetKind::Capability,
                identity,
                format!("状态推进影响行数异常（definitions={changed}, registrations={stamped}）"),
            ));
        }
        tx.commit().map_err(map_sql)
    }
}

/// 语义化版本排序键。
///
/// 为什么不引 `semver` crate：它不在 workspace 依赖白名单内（IMPL-02 §6 依赖审查），
/// 而 `CapabilityVersion` 的解析在 capability crate 内且刻意不实现 `Ord`
/// （排序属展示关注点，不该污染契约类型）。这里只做「数值三元组」比较，
/// **仅用于列表展示排序**，不参与任何契约判定或版本选择。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VersionKey {
    major: u64,
    minor: u64,
    patch: u64,
}

impl std::str::FromStr for VersionKey {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut parts = text.split('.');
        let mut next = || parts.next().and_then(|value| value.parse::<u64>().ok());
        Ok(VersionKey {
            major: next().ok_or(())?,
            minor: next().ok_or(())?,
            patch: next().ok_or(())?,
        })
    }
}

impl Ord for VersionKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch))
    }
}

impl PartialOrd for VersionKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
