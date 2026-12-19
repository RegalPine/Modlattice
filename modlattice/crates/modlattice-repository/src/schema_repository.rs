//! Schema 与验证结果端口（MLT-IMPL-06 §4 表的最后两类持久化对象）。
//!
//! ## 为什么这两个端口放在 repository 而不是 schema
//!
//! MLT-IMPL-06 §4 把 `Schema Definition` 与 `Validation Result` 列为持久化对象，
//! §14 又把 `schema_repository.rs` 画在 `modlattice-repository` 内；同时 §4 末段允许
//! 「Validation Result 是否与模型资产使用相同存储模块，可根据实际实现拆分」。
//! `modlattice-schema` 是领域 crate（MLT-IMPL-02 §5.3 第 2 条禁止它依赖基础设施），
//! 因此持久化契约只能落在端口层。端口在这里**复用** schema 的类型而不是复制它们：
//! 复制 `ValidationResult` 的九个字段会造出第五套验证词表，违反 MLT-IMPL-05 §9.4
//! 与 F4 已锁定的跨词表纪律（见 `modlattice-runtime/tests/architecture.rs`）。
//!
//! ## 依赖偏离已显式记录
//!
//! MLT-IMPL-02 §5.2 给 repository 行的允许依赖写的是「kernel、model 的必要契约」，
//! 本模块额外引入 `modlattice-schema`（以及 `execution_repository` 引入 `modlattice-capability`
//! 的执行状态词表）。理由与影响记录在 `docs/implementation/F5-evidence.md`：
//! 端口必须表达 Schema/Validation/Execution 三类领域契约，而这三类的**唯一定义处**
//! 分别在 schema 与 capability；不引入就只能复制，复制即造词表。依赖方向仍是单向向下，
//! 不产生环，也不触碰 SQLite。

use modlattice_kernel::{ModelId, RevisionId, SchemaId, Timestamp, ValidationId};
use modlattice_schema::{SchemaDefinition, SchemaStatus, ValidationResult};

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// Schema 定义的注册与读取（§5 `schemas` 表 + §5.1「同一 Schema 的正式版本不能被原地覆盖」）。
pub trait SchemaRepository: Send + Sync {
    /// 保存一个 Schema 定义。
    ///
    /// 语义按状态分档：
    /// - `DRAFT` / `VALIDATING`：同一 `(schema_id, version)` 允许覆盖（草稿仍在演进）；
    /// - `PUBLISHED` 及之后：**不得原地覆盖**，同键再次写入返回
    ///   `Conflict { kind: SchemaPublished }`（§5.1 末条）；
    /// - 已发布过的 `(schema_id, version)` 之后任何状态都不允许改写它。
    fn save(&self, definition: &SchemaDefinition) -> RepositoryResult<()>;

    /// 按身份 + 版本精确读取（MLT-IMPL-05 §6.2：解析必须确定性，不得自动选最新）。
    fn get(&self, schema_id: SchemaId, version: &str)
    -> RepositoryResult<Option<SchemaDefinition>>;

    /// 某 Schema 的全部已登记版本（升序，供「版本不存在」诊断列出候选）。
    fn versions(&self, schema_id: SchemaId) -> RepositoryResult<Vec<String>>;

    /// 按模型类型列出 Schema（分页，`schema_id + version` 升序）。
    fn find_by_model_type(
        &self,
        model_type: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<SchemaSummary>>;

    /// 只读状态列（Resolver 判定「版本存在但未发布」与「版本不存在」是两件事）。
    fn status_of(
        &self,
        schema_id: SchemaId,
        version: &str,
    ) -> RepositoryResult<Option<SchemaStatus>>;
}

/// Schema 列表投影。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaSummary {
    /// Schema 身份。
    pub schema_id: SchemaId,
    /// 版本文本。
    pub version: String,
    /// 模型类型键。
    pub model_type: String,
    /// 状态列值。
    pub status: SchemaStatus,
    /// 定义摘要文本。
    pub content_digest: String,
    /// 登记时间。
    pub registered_at: Timestamp,
}

/// 验证结果端口（§4 表「Validation Result：模型验证证据」）。
///
/// §4 末段要求「必须保持可追踪关系」→ 记录恒带 `model_id` 与 `revision_id`
/// （MLT-IMPL-05 §9.4 的 `ValidationResult` 已把修订设为必填，端口不放宽）。
pub trait ValidationResultRepository: Send + Sync {
    /// 落库一次验证结果。
    ///
    /// 同一 `validation_id` 重复写入且内容一致 → 幂等成功；内容不一致 →
    /// `AlreadyExists`（验证证据不得被改写，IMPL-05 §9.4）。
    fn record(&self, result: &ValidationResult) -> RepositoryResult<()>;

    /// 按验证身份读取。
    fn get(&self, validation_id: ValidationId) -> RepositoryResult<Option<ValidationResult>>;

    /// 某修订的最新验证结果（按 `completed_at` 降序取第一条；同值时按 `validation_id`）。
    fn latest_for_revision(
        &self,
        model_id: ModelId,
        revision_id: RevisionId,
    ) -> RepositoryResult<Option<ValidationResult>>;

    /// 某修订的全部验证结果（分页，`completed_at` 降序）。
    fn list_for_revision(
        &self,
        revision_id: RevisionId,
        page: Page,
    ) -> RepositoryResult<PageOf<ValidationSummary>>;

    /// 按验证状态统计某模型的记录数（供巡检报告，避免把整表读进内存）。
    fn count_by_status(&self, model_id: ModelId) -> RepositoryResult<Vec<(String, u64)>>;
}

/// 验证结果的轻量投影（列表页不反序列化完整 blob）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationSummary {
    /// 验证身份。
    pub validation_id: ValidationId,
    /// 被验证模型。
    pub model_id: ModelId,
    /// 被验证修订。
    pub revision_id: RevisionId,
    /// 状态列值（`PASSED` / `FAILED` / `PARTIAL` / `NOT_EXECUTED`，取自 schema 词表）。
    pub status: String,
    /// ERROR 级问题数。
    pub error_count: u64,
    /// 起止时间。
    pub started_at: Timestamp,
    /// 完成时间。
    pub completed_at: Timestamp,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::error::RepositoryError;
    use modlattice_kernel::EntityId;

    /// 形状探针：证明两个端口对象安全，且状态语义分档在端口层可见。
    struct Probe;

    impl SchemaRepository for Probe {
        fn save(&self, _definition: &SchemaDefinition) -> RepositoryResult<()> {
            Err(RepositoryError::storage("probe"))
        }

        fn get(&self, _id: SchemaId, _version: &str) -> RepositoryResult<Option<SchemaDefinition>> {
            Ok(None)
        }

        fn versions(&self, _id: SchemaId) -> RepositoryResult<Vec<String>> {
            Ok(Vec::new())
        }

        fn find_by_model_type(
            &self,
            _model_type: &str,
            page: Page,
        ) -> RepositoryResult<PageOf<SchemaSummary>> {
            Ok(PageOf::empty(page))
        }

        fn status_of(
            &self,
            _id: SchemaId,
            _version: &str,
        ) -> RepositoryResult<Option<SchemaStatus>> {
            Ok(None)
        }
    }

    impl ValidationResultRepository for Probe {
        fn record(&self, _result: &ValidationResult) -> RepositoryResult<()> {
            Ok(())
        }

        fn get(&self, _validation_id: ValidationId) -> RepositoryResult<Option<ValidationResult>> {
            Ok(None)
        }

        fn latest_for_revision(
            &self,
            _model_id: ModelId,
            _revision_id: RevisionId,
        ) -> RepositoryResult<Option<ValidationResult>> {
            Ok(None)
        }

        fn list_for_revision(
            &self,
            _revision_id: RevisionId,
            page: Page,
        ) -> RepositoryResult<PageOf<ValidationSummary>> {
            Ok(PageOf::empty(page))
        }

        fn count_by_status(&self, _model_id: ModelId) -> RepositoryResult<Vec<(String, u64)>> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn both_ports_are_object_safe() {
        let schema: &dyn SchemaRepository = &Probe;
        let validation: &dyn ValidationResultRepository = &Probe;
        let page = Page::new(0, 10).unwrap();
        assert!(
            schema
                .find_by_model_type("taskflow.task", page)
                .unwrap()
                .is_empty()
        );
        assert!(
            validation
                .get(ValidationId::new(EntityId::now_v7()))
                .unwrap()
                .is_none()
        );
        assert_eq!(
            schema
                .save(&SchemaDefinition::draft("taskflow.task", "probe", "1.0.0").unwrap())
                .expect_err("probe 不落库")
                .as_str(),
            "StorageFailure"
        );
    }

    #[test]
    fn published_schema_conflict_projects_to_compatibility() {
        // §5.1 末条的冲突形态必须能在端口词表里表达，且不得退化成 NotFound。
        let error = RepositoryError::conflict(
            ModelId::new(EntityId::now_v7()),
            None,
            None,
            crate::error::ConflictKind::SchemaPublished,
        );
        assert_eq!(error.code(), modlattice_kernel::code::INCOMPATIBLE_ASSET);
        assert_eq!(error.category(), modlattice_kernel::ErrorCategory::Conflict);
    }
}
