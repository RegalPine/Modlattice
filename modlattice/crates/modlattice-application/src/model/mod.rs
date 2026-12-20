//! 模型资产用例（完整 P0 收口 B04 §1/§4）。
//!
//! ## 为什么这段逻辑在 application 而不是 runtime
//!
//! 「Schema 注册／版本固定 → Model 创建 → Revision prepare／write_content／commit →
//! 回读」是一条**跨段不变式**：任何一步缺失都会留下「元数据说改过、修订链没有」或
//! 「摘要指向不存在的 Schema 版本」这类断裂资产。计划 B04 §1 明确要求 runtime 不拥有
//! 这段业务逻辑——装配层一旦持有它，CLI／REST／MCP／Desktop 就会各有一套纪律。
//! 因此本模块把该序列收口为唯一入口，Handler 只做契约转换（ADR-005 / IMPL-07 §12）。
//!
//! ## 端口注入
//!
//! 只依赖 [`modlattice_repository`] 的中立端口（`ModelRepository` / `SchemaRepository`），
//! 不出现 SQL／Connection／驱动类型（IMPL-02 §5.2）。SQLite 与 PostgreSQL 用同一用例，
//! 差异全部留在 adapter（B10）。
//!
//! ## 回读是用例的一部分
//!
//! [`ModelAssetService::create`] 与 [`ModelAssetService::append_revision`] 在写入后
//! 必须重新读回并核对「当前指针 == 新修订」且「落库摘要 == 领域摘要」，否则以
//! `INTERNAL_ERROR` 失败。理由：本批次验收标准是「重开数据库能读到 COMMITTED
//! Revision」，只测写入路径等于没测。

use std::sync::Arc;

use modlattice_kernel::{
    ActorId, ContentDigest, DomainError, EntityId, ErrorCategory, ModelId, RevisionId, Timestamp,
    code,
};
use modlattice_model::{
    AuditStamp, Model, ModelContent, ModelIdentity, ModelName, ModelRevision, ModelTypeKey,
    SchemaReference,
};
use modlattice_repository::{
    ModelRepository, Page, PendingRevision, RepositoryError, RevisionState, SchemaRepository,
    SchemaSummary,
};
use modlattice_schema::SchemaDefinition;
use serde_json::Value;

use crate::error::{ApplicationError, ApplicationResult};

/// 模型资产用例：Schema 固定 + 修订链写入 + 回读核对。
pub struct ModelAssetService {
    models: Arc<dyn ModelRepository>,
    schemas: Arc<dyn SchemaRepository>,
}

/// 一次写入的可核对结论（真实身份 + 落库摘要，供调用方直接回读）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetWrite {
    /// 模型身份。
    pub model_id: ModelId,
    /// 本次产生的修订身份。
    pub revision_id: RevisionId,
    /// 落库内容的 canonical 摘要（与领域侧一致，已回读核对）。
    pub content_digest: ContentDigest,
    /// 修订序号（首条为 1）。
    pub revision_number: u64,
}

/// 新建资产入参。
#[derive(Debug, Clone)]
pub struct CreateAsset<'a> {
    /// 写入主体（审计戳，非请求自报角色）。
    pub actor: ActorId,
    /// 模型类型键（点分，≤5 段）。
    pub model_type: &'a str,
    /// 模型名称。
    pub name: &'a str,
    /// 钉定的 Schema 契约版本。
    pub schema_version: &'a str,
    /// 变更说明。
    pub change_summary: &'a str,
    /// 内容载荷。
    pub payload: Value,
}

/// 追加修订入参。
#[derive(Debug, Clone)]
pub struct AppendRevision<'a> {
    /// 写入主体。
    pub actor: ActorId,
    /// 目标模型。
    pub model_id: ModelId,
    /// CAS 比较值：调用方看到的当前修订，必须与库内指针一致。
    pub expected_revision: RevisionId,
    /// 变更说明。
    pub change_summary: &'a str,
    /// 新内容载荷。
    pub payload: Value,
}

impl ModelAssetService {
    /// 以仓储端口构造（由 runtime 装配注入具体 adapter）。
    #[must_use]
    pub fn new(models: Arc<dyn ModelRepository>, schemas: Arc<dyn SchemaRepository>) -> Self {
        Self { models, schemas }
    }

    /// 共享的模型端口（Baseline 用例需要按成员修订回读）。
    #[must_use]
    pub fn models(&self) -> &Arc<dyn ModelRepository> {
        &self.models
    }

    /// 确保 `(model_type, schema_version)` 有登记契约，返回可钉定的引用。
    ///
    /// 已存在时**复用库内身份**，不另铸 `SchemaId`：否则同一类型会出现两份并行契约，
    /// 「版本固定」就失去意义。缺失时以 DRAFT 登记后再读回。
    pub fn ensure_schema(
        &self,
        model_type: &str,
        title: &str,
        schema_version: &str,
    ) -> ApplicationResult<SchemaReference> {
        let page = self
            .schemas
            .find_by_model_type(model_type, Page::first())
            .map_err(lift_repo)?;
        if let Some(summary) = page
            .items
            .iter()
            .find(|item| item.version == schema_version)
            .cloned()
        {
            return self.reference_of(&summary);
        }
        let definition = SchemaDefinition::draft(model_type, title, schema_version)
            .map_err(|err| use_case(err, "ensure_schema"))?;
        self.schemas.save(&definition).map_err(lift_repo)?;
        let summary = SchemaSummary {
            schema_id: definition.identity().schema_id(),
            version: schema_version.to_string(),
            model_type: model_type.to_string(),
            status: definition.status(),
            content_digest: String::new(),
            registered_at: Timestamp::now_utc(),
        };
        // 登记后必须能从库里读回，否则钉定的引用指向不存在的契约。
        let stored = self
            .schemas
            .get(summary.schema_id, schema_version)
            .map_err(lift_repo)?
            .ok_or_else(|| {
                ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Internal,
                        code::INTERNAL_ERROR,
                        format!("Schema `{model_type}@{schema_version}` 登记后不可回读"),
                    ),
                    "ensure_schema",
                )
            })?;
        Ok(stored.reference())
    }

    fn reference_of(&self, summary: &SchemaSummary) -> ApplicationResult<SchemaReference> {
        let stored = self
            .schemas
            .get(summary.schema_id, &summary.version)
            .map_err(lift_repo)?
            .ok_or_else(|| {
                ApplicationError::new(not_found("Schema", &summary.model_type), "ensure_schema")
            })?;
        Ok(stored.reference())
    }

    /// 新建资产：`establish` + 首条修订 + 原子 `insert` + 回读核对。
    ///
    /// 走 [`ModelRepository::insert`] 而非三步协议，因为「模型创建 + 首条修订」是
    /// 一个原子操作；三步协议只用于追加修订。
    pub fn create(&self, cmd: CreateAsset<'_>) -> ApplicationResult<AssetWrite> {
        let reference = self.ensure_schema(cmd.model_type, cmd.name, cmd.schema_version)?;
        let content = ModelContent::new(reference, cmd.payload)
            .map_err(|err| use_case(err, "create_asset"))?;
        let model_id = ModelId::new(EntityId::now_v7());
        let stamp = AuditStamp::new(cmd.actor, Timestamp::now_utc());
        let model = Model::establish(
            ModelIdentity::from_model_id(model_id),
            ModelName::new(cmd.name).map_err(|err| use_case(err, "create_asset"))?,
            ModelTypeKey::new(cmd.model_type).map_err(|err| use_case(err, "create_asset"))?,
            content,
            stamp,
        )
        .map_err(|err| use_case(err, "create_asset"))?;
        let first = model
            .revise(None, cmd.change_summary, stamp)
            .map_err(|err| use_case(err, "create_asset"))?;
        self.models.insert(&model, &first).map_err(lift_repo)?;
        self.confirm(model_id, first.revision_id(), first.content_digest(), 1)
    }

    /// 追加修订：CAS → 两阶段写入 → 回读核对。
    pub fn append_revision(&self, cmd: AppendRevision<'_>) -> ApplicationResult<AssetWrite> {
        let record = self
            .models
            .get(cmd.model_id)
            .map_err(lift_repo)?
            .ok_or_else(|| {
                ApplicationError::new(
                    not_found("Model", &cmd.model_id.to_text()),
                    "append_revision",
                )
            })?;
        if record.current_revision != Some(cmd.expected_revision) {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Conflict,
                    code::REVISION_CONFLICT,
                    format!(
                        "expected_revision {} 与当前 head {:?} 不一致",
                        cmd.expected_revision.to_text(),
                        record.current_revision.map(|id| id.to_text())
                    ),
                ),
                "append_revision",
            ));
        }
        let previous = self
            .models
            .load_revision(cmd.expected_revision)
            .map_err(lift_repo)?
            .ok_or_else(|| {
                ApplicationError::new(
                    not_found("Revision", &cmd.expected_revision.to_text()),
                    "append_revision",
                )
            })?;
        let stamp = AuditStamp::new(cmd.actor, Timestamp::now_utc());
        let content = ModelContent::new(previous.schema_reference().clone(), cmd.payload)
            .map_err(|err| use_case(err, "append_revision"))?;
        let mut model = record.model.clone();
        model
            .replace_content(content, stamp)
            .map_err(|err| use_case(err, "append_revision"))?;
        let revision = model
            .revise(Some(&previous), cmd.change_summary, stamp)
            .map_err(|err| use_case(err, "append_revision"))?;
        let number = revision.revision_number().get();
        let pending = PendingRevision::after(cmd.expected_revision, revision.clone());
        self.models.prepare(&pending).map_err(lift_repo)?;
        self.models.write_content(&pending).map_err(lift_repo)?;
        let receipt = self.models.commit(&pending).map_err(lift_repo)?;
        self.confirm(
            cmd.model_id,
            receipt.revision_id,
            revision.content_digest(),
            number,
        )
    }

    /// 读取某模型当前已提交修订的内容载荷。
    pub fn read_payload(
        &self,
        model_id: ModelId,
    ) -> ApplicationResult<Option<(RevisionId, Value)>> {
        let Some(revision) = self.models.load_committed(model_id).map_err(lift_repo)? else {
            return Ok(None);
        };
        Ok(Some((
            revision.revision_id(),
            revision.content().payload().clone(),
        )))
    }

    /// 按修订身份读取（跨资源校验用：调用方只能拿到自己有权的模型上的修订）。
    pub fn load_revision(
        &self,
        revision_id: RevisionId,
    ) -> ApplicationResult<Option<ModelRevision>> {
        self.models.load_revision(revision_id).map_err(lift_repo)
    }

    /// 修订在库内的写入状态（Baseline 成员必须是 `COMMITTED`）。
    pub fn revision_state(
        &self,
        revision_id: RevisionId,
    ) -> ApplicationResult<Option<RevisionState>> {
        self.models.revision_state(revision_id).map_err(lift_repo)
    }

    /// 写入后的回读核对：指针、摘要两项都必须与领域事实一致。
    fn confirm(
        &self,
        model_id: ModelId,
        revision_id: RevisionId,
        digest: ContentDigest,
        number: u64,
    ) -> ApplicationResult<AssetWrite> {
        let record = self
            .models
            .get(model_id)
            .map_err(lift_repo)?
            .ok_or_else(|| {
                ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Internal,
                        code::INTERNAL_ERROR,
                        format!("模型 {} 写入后不可回读", model_id.to_text()),
                    ),
                    "confirm_write",
                )
            })?;
        if record.current_revision != Some(revision_id) {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Internal,
                    code::INTERNAL_ERROR,
                    format!(
                        "模型 {} 的当前指针不是刚提交的修订 {}",
                        model_id.to_text(),
                        revision_id.to_text()
                    ),
                ),
                "confirm_write",
            ));
        }
        let stored = self
            .models
            .load_revision(revision_id)
            .map_err(lift_repo)?
            .ok_or_else(|| {
                ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Internal,
                        code::INTERNAL_ERROR,
                        format!("修订 {} 写入后不可回读", revision_id.to_text()),
                    ),
                    "confirm_write",
                )
            })?;
        if stored.content_digest() != digest {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Internal,
                    code::INTERNAL_ERROR,
                    format!("修订 {} 的落库摘要与领域摘要不符", revision_id.to_text()),
                ),
                "confirm_write",
            ));
        }
        Ok(AssetWrite {
            model_id,
            revision_id,
            content_digest: digest,
            revision_number: number,
        })
    }
}

/// 「对象不存在」的稳定构造（复用 kernel 码表，不新增第五种写法）。
pub(crate) fn not_found(what: &str, identity: &str) -> DomainError {
    DomainError::new(
        ErrorCategory::NotFound,
        code::RESOURCE_NOT_FOUND,
        format!("未找到 {what} `{identity}`"),
    )
}

/// 仓储错误 → 应用错误：分类与稳定码由 `RepositoryError::to_domain_error` 决定。
pub(crate) fn lift_repo(err: RepositoryError) -> ApplicationError {
    ApplicationError::from(err.to_domain_error())
}

/// 领域错误挂用例上下文。
pub(crate) fn use_case(err: DomainError, use_case: &'static str) -> ApplicationError {
    ApplicationError::new(err, use_case)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn not_found_keeps_not_found_category() {
        let err = not_found("Model", "m-1");
        assert_eq!(err.category, ErrorCategory::NotFound);
        assert_eq!(err.code, code::RESOURCE_NOT_FOUND);
    }

    #[test]
    fn use_case_wraps_without_losing_stable_code() {
        let lifted = use_case(
            DomainError::new(ErrorCategory::Conflict, code::REVISION_CONFLICT, "CAS"),
            "append_revision",
        );
        assert_eq!(lifted.code(), code::REVISION_CONFLICT);
        assert_eq!(lifted.use_case, Some("append_revision"));
    }
}
