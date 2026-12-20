//! `TraceRepository` 的 SQLite 实现（MLT-ARCH-010 的 `TraceEdge` 边表；MLT-IMPL-06 §5）。
//!
//! ## 为什么是边表而不是内嵌数组
//!
//! ADR-010 的结论：追踪关系放进模型内容会让「补一条追踪」变成一次内容修订，
//! 从而污染修订链与摘要。独立成表后，追踪是**旁证**而非模型状态，可单独增删。
//!
//! ## 幂等登记与顺序可复现
//!
//! `link` 对同三元组重复登记一律幂等（`ON CONFLICT DO NOTHING`），因此恢复工具可安全重放。
//! 查询侧一律显式排序并去重，使同一输入永远得到同一输出——追溯链若顺序不稳定，
//! §15 的「可复现」断言就无从写下（MLT-IMPL-06 §12 末段）。
//!
//! ## 端点身份先校验后落库
//!
//! 追溯端点是**跨类别**的文本身份（需求/模型/工件各属不同 newtype），故表存 TEXT。
//! 写入前统一走 [`validate_identity_text`]：非法格式属调用方缺陷，返回 `IntegrityViolation`
//! 而不是把垃圾写进库让后续解析失败。

use modlattice_kernel::RequirementId;
use modlattice_repository::{
    Page, PageOf, RepositoryResult, TraceChain, TraceEdge, TraceKind, TraceOrigin,
    TraceRelationshipStatus, TraceRepository, validate_identity_text,
};
use rusqlite::{OptionalExtension, params};

use crate::store::{SqliteStore, map_sql, single_column, stamp, window, window_bounds};

const TRACE_COLUMNS: &str =
    "from_id, to_id, kind, created_at, relationship_id, status, origin, execution_id, version_ref";

/// 边行 → 领域边（`kind` 未知取值不静默归类）。
fn map_edge(cells: &[String]) -> RepositoryResult<TraceEdge> {
    let kind = TraceKind::from_storage(&cells[2])?.normalized();
    Ok(TraceEdge {
        from_id: cells[0].clone(),
        to_id: cells[1].clone(),
        kind,
        created_at: crate::store::read_timestamp(
            modlattice_repository::AssetKind::Trace,
            "traces.created_at",
            &cells[3],
        )?,
        relationship_id: cells[4].clone(),
        status: if cells[5].is_empty() {
            TraceRelationshipStatus::Active
        } else {
            TraceRelationshipStatus::from_storage(&cells[5])?
        },
        origin: if cells[6].is_empty() {
            TraceOrigin::SystemGenerated
        } else {
            TraceOrigin::from_storage(&cells[6])?
        },
        execution_id: if cells[7].is_empty() {
            None
        } else {
            Some(cells[7].clone())
        },
        version_ref: if cells[8].is_empty() {
            None
        } else {
            Some(cells[8].clone())
        },
    })
}

impl SqliteStore {
    /// 一跳查询（方向 + 可选类型 + 可选状态）。
    fn edges_filtered(
        &self,
        column: &str,
        identity: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        let guard = self.conn()?;
        let order = if column == "from_id" {
            "kind ASC, to_id ASC"
        } else {
            "kind ASC, from_id ASC"
        };
        let (limit, offset) = window_bounds(page);
        let kind_text = kind.map(|value| value.as_str().to_string());
        let status_text = status.map(|value| value.as_str().to_string());
        // 动态构建 WHERE 子句（只拼接已知枚举值，不存在注入面）。
        let mut conditions = vec![format!("{column} = ?1")];
        let mut param_idx = 2;
        if kind_text.is_some() {
            conditions.push(format!("kind = ?{param_idx}"));
            param_idx += 1;
        }
        if status_text.is_some() {
            conditions.push(format!("status = ?{param_idx}"));
            param_idx += 1;
        }
        let where_clause = conditions.join(" AND ");
        let sql = format!(
            "SELECT {TRACE_COLUMNS} FROM traces WHERE {where_clause} \
             ORDER BY {order} LIMIT ?{param_idx} OFFSET ?{}",
            param_idx + 1
        );
        let mut params_vec: Vec<&str> = vec![identity];
        if let Some(ref k) = kind_text {
            params_vec.push(k);
        }
        if let Some(ref s) = status_text {
            params_vec.push(s);
        }
        let limit_str = limit.to_string();
        let offset_str = offset.to_string();
        params_vec.push(&limit_str);
        params_vec.push(&offset_str);
        let dyn_params: Vec<&dyn rusqlite::ToSql> = params_vec
            .iter()
            .map(|s| s as &dyn rusqlite::ToSql)
            .collect();
        let rows = window(&guard, &sql, &dyn_params)?;
        let items = rows
            .iter()
            .map(|cells| map_edge(cells))
            .collect::<RepositoryResult<Vec<TraceEdge>>>()?;
        Ok(PageOf::from_window(items, page))
    }
}

impl TraceRepository for SqliteStore {
    fn link(&self, edge: &TraceEdge) -> RepositoryResult<()> {
        validate_identity_text(&edge.from_id)?;
        validate_identity_text(&edge.to_id)?;
        let guard = self.conn()?;
        guard
            .execute(
                "INSERT INTO traces(from_id, kind, to_id, created_at, relationship_id, status, \
                 origin, execution_id, version_ref) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) \
                 ON CONFLICT(relationship_id) DO NOTHING",
                params![
                    edge.from_id,
                    edge.kind.as_str(),
                    edge.to_id,
                    stamp(&edge.created_at),
                    edge.relationship_id,
                    edge.status.as_str(),
                    edge.origin.as_str(),
                    edge.execution_id,
                    edge.version_ref,
                ],
            )
            .map_err(map_sql)?;
        Ok(())
    }

    fn trace_from_requirement(&self, requirement: RequirementId) -> RepositoryResult<TraceChain> {
        let guard = self.conn()?;
        let origin = requirement.to_text();
        // 第一跳：需求 → 模型（兼容旧存储值和新 ARCH-011 类型）。
        let derived = TraceKind::DerivedFrom.as_str().to_string();
        let direct = window(
            &guard,
            "SELECT to_id FROM traces WHERE from_id = ?1 AND kind = ?2 AND status = 'ACTIVE'",
            &[&origin, &derived],
        )?;
        let mut models: Vec<String> = single_column(direct);
        // 第二跳：这些模型 → 下游模型与工件。
        let mut artifacts = Vec::new();
        let mut downstream = Vec::new();
        for model in models.clone() {
            for kind in [TraceKind::GeneratedBy, TraceKind::RefinedFrom] {
                let rows = window(
                    &guard,
                    "SELECT to_id FROM traces WHERE from_id = ?1 AND kind = ?2 AND status = 'ACTIVE'",
                    &[&model, &kind.as_str().to_string()],
                )?;
                for target in single_column(rows) {
                    match kind {
                        TraceKind::GeneratedBy => artifacts.push(target),
                        _ => downstream.push(target),
                    }
                }
            }
        }
        models.extend(downstream);
        models.sort();
        models.dedup();
        artifacts.sort();
        artifacts.dedup();
        Ok(TraceChain { models, artifacts })
    }

    fn edges_from(
        &self,
        from_id: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        validate_identity_text(from_id)?;
        self.edges_filtered("from_id", from_id, kind, None, page)
    }

    fn edges_to(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        validate_identity_text(to_id)?;
        self.edges_filtered("to_id", to_id, kind, None, page)
    }

    fn unlink(&self, edge: &TraceEdge) -> RepositoryResult<usize> {
        validate_identity_text(&edge.from_id)?;
        validate_identity_text(&edge.to_id)?;
        let guard = self.conn()?;
        let present: Option<String> = guard
            .query_row(
                "SELECT relationship_id FROM traces WHERE from_id = ?1 AND kind = ?2 AND to_id = ?3",
                params![edge.from_id, edge.kind.as_str(), edge.to_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(map_sql)?;
        if present.is_none() {
            return Err(modlattice_repository::RepositoryError::not_found(
                modlattice_repository::AssetKind::Trace,
                format!("{}-{}->{}", edge.from_id, edge.kind.as_str(), edge.to_id),
                "被删除的追溯边不存在".to_string(),
            ));
        }
        guard
            .execute(
                "DELETE FROM traces WHERE from_id = ?1 AND kind = ?2 AND to_id = ?3",
                params![edge.from_id, edge.kind.as_str(), edge.to_id],
            )
            .map_err(map_sql)
    }

    fn edges_from_with_status(
        &self,
        from_id: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        validate_identity_text(from_id)?;
        self.edges_filtered("from_id", from_id, kind, status, page)
    }

    fn edges_to_with_status(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        status: Option<TraceRelationshipStatus>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        validate_identity_text(to_id)?;
        self.edges_filtered("to_id", to_id, kind, status, page)
    }

    fn invalidate_relationship(&self, relationship_id: &str) -> RepositoryResult<usize> {
        validate_identity_text(relationship_id)?;
        let guard = self.conn()?;
        let affected = guard
            .execute(
                "UPDATE traces SET status = 'INVALIDATED' WHERE relationship_id = ?1 AND status = 'ACTIVE'",
                params![relationship_id],
            )
            .map_err(map_sql)?;
        if affected == 0 {
            return Err(modlattice_repository::RepositoryError::not_found(
                modlattice_repository::AssetKind::Trace,
                relationship_id.to_string(),
                "指定的追溯关系不存在或已非活跃状态".to_string(),
            ));
        }
        Ok(affected)
    }
}
