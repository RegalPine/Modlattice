//! Version 与 Baseline 端口（MLT-IMPL-06 §7、§8）。
//!
//! ## 端口只锁结构事实，不锁业务规则
//!
//! §7 的发布前置条件里，「指定 Revision 存在」「摘要校验通过」「Version Label 唯一」
//! 属 §5.1 关系约束与 §9.2 一致性原则，是仓储必须自己保证的；
//! 而「当前模型状态允许发布」「必需验证规则通过」「发布主体具备权限」属领域与应用职责
//! （§2「Repository 不拥有领域业务规则」），端口不判定，由 F6/F7 的应用服务在调用前完成。
//!
//! ## 读回必须经领域构造函数
//!
//! [`ModelVersion::restore`] 与 [`ModelBaseline::assign`] 会复检「版本必须引用确定修订」
//! 「基线成员不得重复」等不变量。适配器**不得**绕过它们直接拼装结构体（也拼不出来，
//! 字段是私有的），因此 §9.2「不存在无效 Version 引用」「不存在不完整 Baseline」
//! 在读侧同样成立。

use modlattice_kernel::{BaselineId, ModelId, RevisionId, VersionId};
use modlattice_model::{BaselineMember, ModelBaseline, ModelVersion};

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// 正式发布版本端口（§5 `model_versions` 表）。
pub trait VersionRepository: Send + Sync {
    /// 发布一个版本。
    ///
    /// 仓储侧必须拒绝的情形：
    /// - `source_revision_id` 不存在或不是 `COMMITTED`（§5.1「Version 必须关联有效 Revision」）；
    /// - 该修订的落库摘要与 `version.content_digest()` 不符（§7「Revision 内容摘要校验通过」）；
    /// - 同一模型内 label 已被占用（§7 末段，`Conflict { kind: VersionLabel }`）。
    ///
    /// 已发布版本不可改写：`version_id` 重复一律 `AlreadyExists`（§7 末段）。
    fn publish(&self, version: &ModelVersion) -> RepositoryResult<()>;

    /// 按身份读取（内部会装载其来源修订以完成 `restore` 复检）。
    fn get(&self, version_id: VersionId) -> RepositoryResult<Option<ModelVersion>>;

    /// 按 `(model_id, label)` 读取（§7「同一 Model 的 Version Label 必须具有明确唯一性规则」）。
    fn find_by_label(
        &self,
        model_id: ModelId,
        label: &str,
    ) -> RepositoryResult<Option<ModelVersion>>;

    /// 某模型的版本列表（按发布时间降序、同值按 `version_id` 升序，分页）。
    fn list(&self, model_id: ModelId, page: Page) -> RepositoryResult<PageOf<ModelVersion>>;

    /// 该修订是否已被某版本引用（发布去重与 Baseline 校验复用）。
    fn is_source_revision_published(&self, revision_id: RevisionId) -> RepositoryResult<bool>;
}

/// 基线端口（§5 `model_baselines` + `model_baseline_members`，§8 七步）。
pub trait BaselineRepository: Send + Sync {
    /// 原子创建基线及其全部成员（§9.1「Baseline 创建及成员写入」）。
    ///
    /// §8 的 1-4 步由适配器执行：成员模型存在、成员修订存在且 `COMMITTED`、
    /// 摘要与落库一致、成员身份不重复（[ModelBaseline::assign] 已含第四项）。
    /// 任一步失败 → 整个事务回滚，不留半成员基线（§9.2）。
    fn create(&self, baseline: &ModelBaseline) -> RepositoryResult<()>;

    /// 按身份读取（成员按其 `model_id + revision_id` 升序还原）。
    fn get(&self, baseline_id: BaselineId) -> RepositoryResult<Option<ModelBaseline>>;

    /// 成员明细（§12「查询 Baseline」的展开形态）。
    fn members(&self, baseline_id: BaselineId) -> RepositoryResult<Vec<BaselineMember>>;

    /// 基线列表（按创建时间降序、同值按 `baseline_id` 升序，分页）。
    fn list(&self, page: Page) -> RepositoryResult<PageOf<BaselineSummary>>;

    /// 反向查询：包含某模型的基线身份（升序，供「该模型被哪些基线冻结」审计）。
    fn baselines_containing(&self, model_id: ModelId) -> RepositoryResult<Vec<BaselineId>>;
}

/// 基线列表投影（不把成员 blob 读进内存）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaselineSummary {
    /// 基线身份。
    pub baseline_id: BaselineId,
    /// 名称。
    pub name: String,
    /// 成员数量。
    pub member_count: u64,
    /// 成员集合摘要文本。
    pub digest: String,
    /// 创建时间与主体（主体文本）。
    pub created: (modlattice_kernel::Timestamp, String),
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::error::RepositoryError;
    use modlattice_kernel::{ActorId, EntityId, Timestamp};
    use modlattice_model::{
        AuditStamp, Model, ModelContent, ModelIdentity, ModelName, ModelRevision, ModelTypeKey,
        SchemaReference, SchemaVersion, VersionLabel,
    };

    struct Probe;

    impl VersionRepository for Probe {
        fn publish(&self, _version: &ModelVersion) -> RepositoryResult<()> {
            Err(RepositoryError::storage("probe"))
        }

        fn get(&self, _version_id: VersionId) -> RepositoryResult<Option<ModelVersion>> {
            Ok(None)
        }

        fn find_by_label(
            &self,
            _model_id: ModelId,
            _label: &str,
        ) -> RepositoryResult<Option<ModelVersion>> {
            Ok(None)
        }

        fn list(&self, _model_id: ModelId, page: Page) -> RepositoryResult<PageOf<ModelVersion>> {
            Ok(PageOf::empty(page))
        }

        fn is_source_revision_published(&self, _revision_id: RevisionId) -> RepositoryResult<bool> {
            Ok(false)
        }
    }

    impl BaselineRepository for Probe {
        fn create(&self, _baseline: &ModelBaseline) -> RepositoryResult<()> {
            Ok(())
        }

        fn get(&self, _baseline_id: BaselineId) -> RepositoryResult<Option<ModelBaseline>> {
            Ok(None)
        }

        fn members(&self, _baseline_id: BaselineId) -> RepositoryResult<Vec<BaselineMember>> {
            Ok(Vec::new())
        }

        fn list(&self, page: Page) -> RepositoryResult<PageOf<BaselineSummary>> {
            Ok(PageOf::empty(page))
        }

        fn baselines_containing(&self, _model_id: ModelId) -> RepositoryResult<Vec<BaselineId>> {
            Ok(Vec::new())
        }
    }

    fn revision() -> ModelRevision {
        let reference = SchemaReference::new(
            modlattice_kernel::SchemaId::new(EntityId::now_v7()),
            SchemaVersion::new("1.0.0").unwrap(),
        );
        let content =
            ModelContent::new(reference, serde_json::json!({ "title": "port probe" })).unwrap();
        let stamp = AuditStamp::new(ActorId::new(EntityId::now_v7()), Timestamp::now_utc());
        let model = Model::establish(
            ModelIdentity::from_model_id(ModelId::new(EntityId::now_v7())),
            ModelName::new("port probe").unwrap(),
            ModelTypeKey::new("probe.type").unwrap(),
            content,
            stamp,
        )
        .unwrap();
        model.revise(None, "首次修订", stamp).unwrap()
    }

    #[test]
    fn both_ports_are_object_safe() {
        let versions: &dyn VersionRepository = &Probe;
        let baselines: &dyn BaselineRepository = &Probe;
        let page = Page::first();
        assert!(
            versions
                .list(ModelId::new(EntityId::now_v7()), page)
                .unwrap()
                .is_empty()
        );
        assert!(
            baselines
                .get(BaselineId::new(EntityId::now_v7()))
                .unwrap()
                .is_none()
        );

        let revision = revision();
        let version = ModelVersion::publish(
            &revision,
            "1.0.0",
            None,
            AuditStamp::new(ActorId::new(EntityId::now_v7()), Timestamp::now_utc()),
        )
        .unwrap();
        assert_eq!(version.label(), &VersionLabel::new("1.0.0").unwrap());
        assert_eq!(
            versions
                .publish(&version)
                .expect_err("probe 不落库")
                .as_str(),
            "StorageFailure"
        );
    }

    #[test]
    fn baseline_members_are_frozen_by_revision_identity_not_version_text() {
        // §8 步骤 3：成员引用的是确定修订与摘要；是否附带版本身份是另一个维度。
        let revision = revision();
        let version = ModelVersion::publish(
            &revision,
            "2.0.0",
            None,
            AuditStamp::new(ActorId::new(EntityId::now_v7()), Timestamp::now_utc()),
        )
        .unwrap();
        let at_revision = BaselineMember::from_revision(&revision);
        let published = BaselineMember::from_version(&version);
        // 同一条修订的两种冻结方式：修订与摘要必须相同，版本身份才不同。
        assert_eq!(at_revision.revision_id(), published.revision_id());
        assert_eq!(at_revision.content_digest(), published.content_digest());
        assert_eq!(at_revision.version_id(), None);
        assert_eq!(published.version_id(), Some(version.version_id()));
    }
}
