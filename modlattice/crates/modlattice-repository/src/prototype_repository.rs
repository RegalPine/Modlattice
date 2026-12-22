//! Prototype Registry 持久化端口（ARCH-008 §6~§7、MLT-08-01 §9~§12）。
//!
//! ## 职责
//!
//! 定义 Prototype 注册表的 Port trait：注册、查询、版本管理、生命周期推进。
//! 参考 [`crate::CapabilityRegistryRepository`] 的端口形状纪律。
//!
//! ## 端口签名只出现领域契约类型
//!
//! 入参使用 `modlattice-prototype` 的领域类型，不出现 SQL、Connection 等基础设施类型。

use modlattice_kernel::Timestamp;
use modlattice_prototype::{PrototypeDefinition, PrototypeLifecycleStatus, PrototypeVersion};

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};

/// Prototype 版本记录（ARCH-008 §6.2）。
///
/// 已发布版本**不可原位修改**（§6.2 规则 1）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrototypeVersionRecord {
    /// Prototype ID。
    pub prototype_id: String,
    /// 版本号（SemVer）。
    pub version: PrototypeVersion,
    /// Manifest 引用（Package 内相对路径）。
    pub manifest_ref: String,
    /// Package 引用（资产包路径或 URL）。
    pub package_ref: String,
    /// 包正文的内容寻址指针（`cas:<64-hex>`，指向 `content/` 里的「relpath → 摘要」索引对象）。
    ///
    /// MLT-ADR-014 修订（阶段 2 · C4）：`package_ref` 只指向本地目录副本，把该副本搬走即无从
    /// 复原整包；本字段让「仅凭库行 + 内容存储即可复原整包」成立——逐文件正文与索引都按
    /// SHA-256 落 `content/`，而 `content/` 属 ADR-014 备份一致单元，天然纳入 A6 快照/恢复。
    /// 可空：历史行与未走 CAS 入库的登记为 `None`（向后兼容）。
    pub content_ref: Option<String>,
    /// Package 内容哈希（SHA-256）。
    pub package_hash: String,
    /// 发布状态。
    pub release_status: PrototypeLifecycleStatus,
    /// 发布时间。
    pub published_at: Option<Timestamp>,
    /// 记录创建时间。
    pub created_at: Timestamp,
}

impl PrototypeVersionRecord {
    /// 主键：`(prototype_id, version)`。
    pub fn key(&self) -> (String, String) {
        (self.prototype_id.clone(), self.version.as_str().to_owned())
    }

    /// 是否已发布（只有 Published 可作为生成输入，ARCH-008 §6.3）。
    pub fn is_published(&self) -> bool {
        self.release_status == PrototypeLifecycleStatus::Published
    }
}

/// Prototype 发现请求（ARCH-008 §7.1，10 项筛选维度）。
#[derive(Debug, Clone, Default)]
pub struct DiscoveryRequest {
    /// 目标编程语言。
    pub language: Option<String>,
    /// 目标架构类型。
    pub architecture: Option<String>,
    /// 目标运行环境。
    pub runtime: Option<String>,
    /// 技术栈关键词。
    pub technology: Option<String>,
    /// 目标平台。
    pub platform: Option<String>,
    /// Prototype 分类。
    pub category: Option<String>,
    /// 生命周期状态筛选。
    pub status: Option<PrototypeLifecycleStatus>,
    /// 兼容性要求的模型层。
    pub model_layers: Vec<String>,
    /// 标签筛选。
    pub tags: Vec<String>,
}

/// Prototype 候选描述符（ARCH-008 §7.2 发现流程输出）。
#[derive(Debug, Clone)]
pub struct CandidateDescriptor {
    /// Prototype 定义。
    pub definition: PrototypeDefinition,
    /// 最新版本号。
    pub latest_version: PrototypeVersion,
    /// 兼容性结果（由 CompatibilityChecker 计算）。
    pub compatibility: modlattice_prototype::CompatibilityResult,
    /// 匹配得分（用于排序）。
    pub score: f64,
}

/// Prototype 选择结果（ARCH-008 §7.4）。
#[derive(Debug, Clone)]
pub struct PrototypeSelection {
    /// 选择记录 ID。
    pub selection_id: String,
    /// 关联的项目 ID。
    pub project_id: String,
    /// 选中的 Prototype ID。
    pub prototype_id: String,
    /// 选中的版本。
    pub prototype_version: PrototypeVersion,
    /// 兼容性结论。
    pub compatibility_result: modlattice_prototype::CompatibilityResult,
    /// 选择原因。
    pub selection_reason: String,
    /// 选择者标识（Agent 或用户）。
    pub selected_by: String,
    /// 选择时间。
    pub created_at: Timestamp,
}

/// Prototype Registry 持久化端口（ARCH-008 §6）。
///
/// 负责注册 Prototype 身份、管理版本记录、索引技术栈、查询可用 Prototype、
/// 解析指定版本、管理发布和弃用状态。
///
/// 不提供删除：Prototype 是审计对象，撤销只能走生命周期状态推进。
pub trait PrototypeRegistryRepository: Send + Sync {
    /// 注册或更新 Prototype 定义。
    ///
    /// - ID 不存在 → 插入。
    /// - ID 已存在且为 Draft → 更新（允许修改元数据）。
    /// - ID 已存在且已发布 → `Conflict(PrototypeState)`（版本不可变，§6.2）。
    fn save_definition(&self, definition: &PrototypeDefinition) -> RepositoryResult<()>;

    /// 精确读取一个 Prototype 定义。
    fn find_definition(&self, prototype_id: &str) -> RepositoryResult<Option<PrototypeDefinition>>;

    /// 列出所有 Prototype 定义，分页。
    fn list_definitions(&self, page: Page) -> RepositoryResult<PageOf<PrototypeDefinition>>;

    /// 保存一个版本记录。
    ///
    /// - 键不存在 → 插入。
    /// - 键已存在 → `AlreadyExists`（§6.2 规则 1：已发布版本不可原位修改）。
    fn save_version(&self, record: &PrototypeVersionRecord) -> RepositoryResult<()>;

    /// 精确读取一个版本记录。
    fn find_version(
        &self,
        prototype_id: &str,
        version: &str,
    ) -> RepositoryResult<Option<PrototypeVersionRecord>>;

    /// 某 Prototype 的全部版本，按语义化版本降序。
    fn list_versions(&self, prototype_id: &str) -> RepositoryResult<Vec<PrototypeVersionRecord>>;

    /// 解析最新已发布版本（§6.2 规则 5：版本解析结果必须可追踪）。
    ///
    /// 若无已发布版本返回 `Ok(None)`。
    fn resolve_latest_published(
        &self,
        prototype_id: &str,
    ) -> RepositoryResult<Option<PrototypeVersionRecord>>;

    /// 发布一个已登记的版本记录：`VALIDATED → PUBLISHED`（ARCH-008 §6.3、
    /// MLT-14-02 §7.7「发布前必须通过正式验证」）。
    ///
    /// 这是版本行进入 `PUBLISHED` 的**唯一入口**：[`Self::save_version`] 只能插入新行
    /// （§6.2 规则 1 已发布版本不可原位修改），所以「发布」必须是显式动作而不能靠
    /// 重写一行。前置条件逐条判定，任一不满足即失败，不得静默降级为成功：
    /// 1. 版本行必须已登记，否则 `NotFound`；
    /// 2. 版本行当前状态必须能经 [`PrototypeLifecycleStatus::transition_to`] 进入
    ///    `Published`：`DRAFT`／`VALIDATING`（验证未通过）与 `Published`（发布重放）
    ///    一律 `Conflict(PrototypeState)`；
    /// 3. 定义聚合的**服务端权威状态**必须已确认验证通过（`VALIDATED` 或 `PUBLISHED`）。
    ///    MLT-08-02 §12.3 明确 Manifest 自述状态不替代服务端权威状态：验证事实没落到
    ///    定义行上，就没有发布资格。
    ///
    /// 成功返回推进后的记录（`release_status = Published`、`published_at = Some(at)`）。
    fn publish_version(
        &self,
        prototype_id: &str,
        version: &str,
        at: Timestamp,
    ) -> RepositoryResult<PrototypeVersionRecord>;

    /// 生命周期状态推进（ARCH-008 §6.3）。
    ///
    /// 实现方必须走 [`PrototypeLifecycleStatus::transition_to`]，非法迁移返回
    /// `Conflict(PrototypeState)`。
    fn update_lifecycle_status(
        &self,
        prototype_id: &str,
        next: PrototypeLifecycleStatus,
        at: Timestamp,
    ) -> RepositoryResult<()>;

    /// 按发现请求筛选候选 Prototype（ARCH-008 §7.2）。
    ///
    /// 默认实现基于 `list_definitions` 做内存过滤；适配器可覆盖为 SQL 查询。
    fn discover(&self, request: &DiscoveryRequest) -> RepositoryResult<Vec<CandidateDescriptor>> {
        let page = Page::first();
        let page_of = self.list_definitions(page)?;
        let candidates: Vec<CandidateDescriptor> = page_of
            .items
            .into_iter()
            .filter(|def| {
                // 状态筛选
                if let Some(ref status) = request.status
                    && def.status() != *status
                {
                    return false;
                }
                // 分类筛选
                if let Some(ref cat) = request.category
                    && def.category().as_str() != cat.as_str()
                {
                    return false;
                }
                // 标签筛选
                if !request.tags.is_empty() {
                    let has_all = request
                        .tags
                        .iter()
                        .all(|t| def.tags().iter().any(|dt| dt == t));
                    if !has_all {
                        return false;
                    }
                }
                true
            })
            .filter_map(|def| {
                let version = def.latest_version()?;
                Some(CandidateDescriptor {
                    definition: def,
                    latest_version: version,
                    compatibility: modlattice_prototype::CompatibilityResult::Unknown,
                    score: 0.0,
                })
            })
            .collect();
        Ok(candidates)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::error::{AssetKind, ConflictKind, RepositoryError};

    #[test]
    fn port_is_object_safe() {
        struct Probe;
        impl PrototypeRegistryRepository for Probe {
            fn save_definition(&self, _def: &PrototypeDefinition) -> RepositoryResult<()> {
                Err(RepositoryError::storage("probe"))
            }
            fn find_definition(&self, _id: &str) -> RepositoryResult<Option<PrototypeDefinition>> {
                Ok(None)
            }
            fn list_definitions(
                &self,
                page: Page,
            ) -> RepositoryResult<PageOf<PrototypeDefinition>> {
                Ok(PageOf::empty(page))
            }
            fn save_version(&self, _rec: &PrototypeVersionRecord) -> RepositoryResult<()> {
                Err(RepositoryError::storage("probe"))
            }
            fn find_version(
                &self,
                _id: &str,
                _ver: &str,
            ) -> RepositoryResult<Option<PrototypeVersionRecord>> {
                Ok(None)
            }
            fn list_versions(&self, _id: &str) -> RepositoryResult<Vec<PrototypeVersionRecord>> {
                Ok(Vec::new())
            }
            fn resolve_latest_published(
                &self,
                _id: &str,
            ) -> RepositoryResult<Option<PrototypeVersionRecord>> {
                Ok(None)
            }
            fn publish_version(
                &self,
                _id: &str,
                _ver: &str,
                _at: Timestamp,
            ) -> RepositoryResult<PrototypeVersionRecord> {
                Err(RepositoryError::storage("probe"))
            }
            fn update_lifecycle_status(
                &self,
                _id: &str,
                _next: PrototypeLifecycleStatus,
                _at: Timestamp,
            ) -> RepositoryResult<()> {
                Ok(())
            }
        }

        let registry: &dyn PrototypeRegistryRepository = &Probe;
        let page = Page::first();
        assert!(registry.list_definitions(page).unwrap().is_empty());
        assert!(registry.find_definition("test").unwrap().is_none());
    }

    #[test]
    fn version_record_key_and_published_check() {
        let record = PrototypeVersionRecord {
            prototype_id: "com.example.test".to_string(),
            version: PrototypeVersion::parse("1.0.0").unwrap(),
            manifest_ref: "prototype.yaml".to_string(),
            package_ref: "package/".to_string(),
            content_ref: None,
            package_hash: "abc123".to_string(),
            release_status: PrototypeLifecycleStatus::Published,
            published_at: Some(Timestamp::now_utc()),
            created_at: Timestamp::now_utc(),
        };
        assert_eq!(
            record.key(),
            ("com.example.test".to_string(), "1.0.0".to_string())
        );
        assert!(record.is_published());
    }

    #[test]
    fn asset_vocabulary_has_prototype() {
        assert!(AssetKind::ALL.contains(&AssetKind::Prototype));
        assert_eq!(AssetKind::Prototype.as_str(), "Prototype");
    }

    #[test]
    fn conflict_vocabulary_has_prototype_state() {
        assert!(ConflictKind::ALL.contains(&ConflictKind::PrototypeState));
        assert_eq!(ConflictKind::PrototypeState.as_str(), "PrototypeState");
    }

    #[test]
    fn discovery_request_default_is_empty() {
        let req = DiscoveryRequest::default();
        assert!(req.language.is_none());
        assert!(req.tags.is_empty());
    }
}
