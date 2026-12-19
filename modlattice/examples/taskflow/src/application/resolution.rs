//! Schema 解析与引用解析的**仓库侧**实现（MLT-IMPL-05 §6.2、§8；IMPL-08 §8 主链）。
//!
//! ## 为什么这两个实现放在示例工程里
//!
//! IMPL-05 §12 把 Schema Resolver / Reference Resolver 列为「装配层提供的执行组件」，
//! 而 F5 交付的 `modlattice-repository` 只定义了端口与 SQLite Adapter，没有代填装配层
//! （IMPL-02 §4.8 禁止 runtime 变成业务集中地）。Golden Project 要证明的正是「端口能被
//! 真实仓储满足」，所以实现落在这里：它只依赖 `modlattice_repository` 的公开端口方法，
//! 不碰 SQL，也不新增任何核心 crate 依赖。
//!
//! ## §6.2 的确定性纪律
//!
//! [`RepositorySchemaResolver`] 只按 `(schema_id, version)` 二元坐标取定义：坐标不齐
//! 就失败，**不取最新版本、不回退到同 id 的其它版本**。消息里带完整坐标，便于定位。
//!
//! ## §8 五问与端口的一处真实缺口（不粉饰）
//!
//! [`ReferenceResolver::resolve`] 的返回类型只有「解析成功」与「某一问未通过」两态，
//! 而 §8 的五问里**没有「解析器自身不可用」这一问**。因此当 SQLite 查询本身失败时，
//! 本实现选择返回 [`ReferenceProblem::VersionMismatch`]——它的语义是「钉定的版本/修订
//! 不可用」，是六变体里唯一不与「目标不存在」混淆、且此刻确实为真的陈述；同时把原始
//! 依赖失败留存在 [`ModelCatalogReferenceResolver::take_dependency_error`] 供上层核对。
//! **绝不**返回 `Missing`：那会把一次依赖故障伪装成一条业务结论，正是 IMPL-07 §16
//! 与 F6 集成测试禁止的「链路断裂冒充无前次记录」同类缺陷。该端口缺口已写入
//! `docs/implementation/GOLDEN-PROJECT-REPORT.md` 的待评审项。
//!
//! ## Workspace 维度的边界
//!
//! F5 落地的 `models` 表不含 `workspace_id` 列（Workspace 归属记在 `executions` 上），
//! 因此本实现返回 `workspace_id: None`，跨 Workspace 那一问在示例场景里**不参与判定**
//! ——这不是遗漏，而是当前存储模型的客观事实，同样登记在报告里。

use std::sync::{Arc, Mutex};

use modlattice_kernel::ModelId;
use modlattice_model::{ModelReference, PinnedTarget, SchemaReference};
use modlattice_repository::{ModelRepository, RevisionState, SchemaRepository, VersionRepository};
use modlattice_schema::{
    ParsedReference, ReferenceKind, ReferenceOutcome, ReferenceProblem, ReferenceRequest,
    ReferenceResolver, ResolvedTarget, SchemaDefinition, SchemaFailure, SchemaResolver,
    SchemaResult,
};
use modlattice_storage_sqlite::SqliteStore;

/// 从 `schemas` 表按钉定坐标解析 Schema 定义。
pub struct RepositorySchemaResolver {
    store: Arc<SqliteStore>,
}

impl RepositorySchemaResolver {
    /// 绑定真实 SQLite 仓库。
    pub fn new(store: Arc<SqliteStore>) -> Self {
        Self { store }
    }
}

impl SchemaResolver for RepositorySchemaResolver {
    fn resolve(&self, reference: &SchemaReference) -> SchemaResult<SchemaDefinition> {
        let coordinate = (
            reference.schema_id().to_text(),
            reference.version().as_str().to_string(),
        );
        let stored = SchemaRepository::get(
            &*self.store,
            reference.schema_id(),
            reference.version().as_str(),
        )
        .map_err(|error| {
            SchemaFailure::VersionUnavailable.error_at(
                "RepositorySchemaResolver",
                format!(
                    "读取 Schema `{}@{}` 失败：{}",
                    coordinate.0, coordinate.1, error
                ),
                "$.schema",
            )
        })?;
        stored.ok_or_else(|| {
            // §6.2：不做版本回退，消息里给出完整二元坐标以便调用方自查。
            SchemaFailure::VersionUnavailable.error_at(
                "RepositorySchemaResolver",
                format!(
                    "Schema `{}` 的版本 `{}` 未登记，解析器不自动选用其它版本",
                    coordinate.0, coordinate.1
                ),
                "$.schema",
            )
        })
    }
}

/// 以模型仓库为事实来源的引用解析器（§8 五问的仓库侧回答）。
pub struct ModelCatalogReferenceResolver {
    store: Arc<SqliteStore>,
    /// 最近一次依赖失败文本（端口无法表达这一维，见模块头）。
    dependency: Mutex<Option<String>>,
}

impl ModelCatalogReferenceResolver {
    /// 绑定真实 SQLite 仓库。
    pub fn new(store: Arc<SqliteStore>) -> Self {
        Self {
            store,
            dependency: Mutex::new(None),
        }
    }

    /// 取出并清空留存的依赖失败文本（供用例核对「不是不存在，是查不动」）。
    pub fn take_dependency_error(&self) -> Option<String> {
        self.dependency
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
    }

    fn note_dependency(&self, stage: &str, error: impl std::fmt::Display) {
        let mut guard = self
            .dependency
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = Some(format!("{stage} 失败：{error}"));
    }

    /// 模型侧判定：资产存在 + 钉定坐标可用。
    fn resolve_model(&self, reference: &ModelReference) -> ReferenceOutcome {
        let model_id: ModelId = reference.model_id();
        let record = match ModelRepository::get(&*self.store, model_id) {
            Ok(record) => record,
            Err(error) => {
                self.note_dependency("读取模型资产", error);
                return ReferenceOutcome::Unresolvable(ReferenceProblem::VersionMismatch);
            }
        };
        if record.is_none() {
            return ReferenceOutcome::Unresolvable(ReferenceProblem::Missing);
        }
        match reference.target() {
            PinnedTarget::Revision(revision_id) => {
                let state = match ModelRepository::revision_state(&*self.store, revision_id) {
                    Ok(state) => state,
                    Err(error) => {
                        self.note_dependency("读取修订状态", error);
                        return ReferenceOutcome::Unresolvable(ReferenceProblem::VersionMismatch);
                    }
                };
                match state {
                    // PREPARED / FAILED 都不是可引用的确定状态：钉定不成立，而非目标不存在。
                    Some(RevisionState::Committed) => ReferenceOutcome::Resolved(ResolvedTarget {
                        kind: ReferenceKind::Model,
                        identity: model_id.to_text(),
                        workspace_id: None,
                    }),
                    Some(RevisionState::Prepared) | Some(RevisionState::Failed) | None => {
                        ReferenceOutcome::Unresolvable(ReferenceProblem::VersionMismatch)
                    }
                }
            }
            PinnedTarget::Version(version_id) => {
                let published = match VersionRepository::get(&*self.store, version_id) {
                    Ok(version) => version.is_some_and(|version| version.model_id() == model_id),
                    Err(error) => {
                        self.note_dependency("读取版本", error);
                        return ReferenceOutcome::Unresolvable(ReferenceProblem::VersionMismatch);
                    }
                };
                if published {
                    ReferenceOutcome::Resolved(ResolvedTarget {
                        kind: ReferenceKind::Model,
                        identity: model_id.to_text(),
                        workspace_id: None,
                    })
                } else {
                    ReferenceOutcome::Unresolvable(ReferenceProblem::VersionMismatch)
                }
            }
        }
    }
}

impl ReferenceResolver for ModelCatalogReferenceResolver {
    fn resolve(&self, request: &ReferenceRequest) -> ReferenceOutcome {
        match &request.reference {
            ParsedReference::Model(reference) => self.resolve_model(reference),
            ParsedReference::Schema(reference) => {
                match SchemaRepository::get(
                    &*self.store,
                    reference.schema_id(),
                    reference.version().as_str(),
                ) {
                    Ok(Some(_)) => ReferenceOutcome::Resolved(ResolvedTarget {
                        kind: ReferenceKind::Schema,
                        identity: reference.schema_id().to_text(),
                        workspace_id: None,
                    }),
                    Ok(None) => ReferenceOutcome::Unresolvable(ReferenceProblem::Missing),
                    Err(error) => {
                        self.note_dependency("读取 Schema", error);
                        ReferenceOutcome::Unresolvable(ReferenceProblem::VersionMismatch)
                    }
                }
            }
            // 词表内但阶段 1 不解析的类别（Requirement / Prototype / Project）。
            ParsedReference::Unsupported { .. } => {
                ReferenceOutcome::Unresolvable(ReferenceProblem::UnsupportedKind)
            }
        }
    }
}
