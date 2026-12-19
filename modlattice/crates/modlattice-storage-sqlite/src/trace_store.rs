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
    Page, PageOf, RepositoryResult, TraceChain, TraceEdge, TraceKind, TraceRepository,
    validate_identity_text,
};
use rusqlite::{OptionalExtension, params};

use crate::store::{SqliteStore, map_sql, single_column, stamp, window, window_bounds};

const TRACE_COLUMNS: &str = "from_id, to_id, kind, created_at";

/// 边行 → 领域边（`kind` 未知取值不静默归类）。
fn map_edge(cells: &[String]) -> RepositoryResult<TraceEdge> {
    Ok(TraceEdge {
        from_id: cells[0].clone(),
        to_id: cells[1].clone(),
        kind: TraceKind::from_storage(&cells[2])?,
        created_at: crate::store::read_timestamp(
            modlattice_repository::AssetKind::Trace,
            "traces.created_at",
            &cells[3],
        )?,
    })
}

impl SqliteStore {
    /// 一跳查询（方向 + 可选类型）。
    fn edges(
        &self,
        column: &str,
        identity: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        let guard = self.conn()?;
        // 列名与排序键均来自本模块的穷举分支（不取入参拼接），不存在注入面。
        // 排序把「另一侧身份」作为同 kind 内的次级键，使分页稳定可复现。
        let order = if column == "from_id" {
            "kind ASC, to_id ASC"
        } else {
            "kind ASC, from_id ASC"
        };
        let (limit, offset) = window_bounds(page);
        let kind_text = kind.map(|value| value.as_str().to_string());
        let sql = match kind_text {
            Some(_) => format!(
                "SELECT {TRACE_COLUMNS} FROM traces WHERE {column} = ?1 AND kind = ?2 \
                 ORDER BY {order} LIMIT ?3 OFFSET ?4"
            ),
            None => format!(
                "SELECT {TRACE_COLUMNS} FROM traces WHERE {column} = ?1 ORDER BY {order} LIMIT ?2 OFFSET ?3"
            ),
        };
        let rows = match &kind_text {
            Some(text) => window(
                &guard,
                &sql,
                &[&identity.to_string(), text, &limit, &offset],
            )?,
            None => window(&guard, &sql, &[&identity.to_string(), &limit, &offset])?,
        };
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
                "INSERT INTO traces(from_id, kind, to_id, created_at) VALUES (?1, ?2, ?3, ?4) \
                 ON CONFLICT(from_id, kind, to_id) DO NOTHING",
                params![
                    edge.from_id,
                    edge.kind.as_str(),
                    edge.to_id,
                    stamp(&edge.created_at)
                ],
            )
            .map_err(map_sql)?;
        Ok(())
    }

    fn trace_from_requirement(&self, requirement: RequirementId) -> RepositoryResult<TraceChain> {
        let guard = self.conn()?;
        let origin = requirement.to_text();
        // 第一跳：需求 → 模型。
        let direct = window(
            &guard,
            "SELECT to_id FROM traces WHERE from_id = ?1 AND kind = ?2",
            &[&origin, &TraceKind::RequirementToModel.as_str().to_string()],
        )?;
        let mut models: Vec<String> = single_column(direct);
        // 第二跳：这些模型 → 下游模型与工件。深度固定为二跳，阶段 1 不做递归闭包
        // （递归需要传递闭包查询与环检测，属 P1；本方法的语义已在端口文档锁定为「满足该需求的
        // 模型 + 这些模型产出的工件」）。
        let mut artifacts = Vec::new();
        let mut downstream = Vec::new();
        for model in models.clone() {
            for kind in [TraceKind::ModelToArtifact, TraceKind::ModelToModel] {
                let rows = window(
                    &guard,
                    "SELECT to_id FROM traces WHERE from_id = ?1 AND kind = ?2",
                    &[&model, &kind.as_str().to_string()],
                )?;
                for target in single_column(rows) {
                    match kind {
                        TraceKind::ModelToArtifact => artifacts.push(target),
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
        self.edges("from_id", from_id, kind, page)
    }

    fn edges_to(
        &self,
        to_id: &str,
        kind: Option<TraceKind>,
        page: Page,
    ) -> RepositoryResult<PageOf<TraceEdge>> {
        validate_identity_text(to_id)?;
        self.edges("to_id", to_id, kind, page)
    }

    fn unlink(&self, edge: &TraceEdge) -> RepositoryResult<usize> {
        validate_identity_text(&edge.from_id)?;
        validate_identity_text(&edge.to_id)?;
        let guard = self.conn()?;
        // 存在性先判定：删不存在的边属调用方前提错误，不应静默返回 0。
        let present: Option<String> = guard
            .query_row(
                "SELECT kind FROM traces WHERE from_id = ?1 AND kind = ?2 AND to_id = ?3",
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
}
