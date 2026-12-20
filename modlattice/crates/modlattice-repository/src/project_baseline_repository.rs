//! Project Baseline 持久化端口（B07 §7 / MLT-ARCH-010 §4）。
//!
//! ## 为什么不是 ModelBaseline 的别名
//!
//! [`crate::BaselineRepository`] 冻结的是**模型集合**（成员是 Model/Revision）。
//! Project Baseline 冻结的是**整条工程交付事实**：需求基线、模型基线、Prototype 版本、
//! Generation 记录、每个 Artifact 的内容摘要、Build/Test 执行引用与 Verification 证据集合，
//! 并对整体计算一个确定性 `frozen_digest`。两者身份空间与语义都不同，故独立端口。
//!
//! ## 真冻结纪律
//!
//! 端口只忠实落库调用方提交的记录；「仅业务验证通过才建立」由领域层
//! （`modlattice-workspace::project::baseline`）在进入本端口之前把关，存储层对
//! `verified` 与 `frozen_digest` 做二次一致性校验，拒绝空占位与摘要不符。

use modlattice_kernel::{BaselineId, ProjectId, Timestamp};
use serde::{Deserialize, Serialize};

use crate::error::RepositoryResult;

/// 冻结的单个产物摘要（路径 + 64 位十六进制内容哈希）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrozenArtifactRecord {
    /// 产物相对路径。
    pub path: String,
    /// 内容摘要（小写十六进制）。
    pub content_digest: String,
}

/// Project Baseline 持久化记录（B07 §7 全量冻结事实）。
#[derive(Debug, Clone)]
pub struct ProjectBaselineRecord {
    /// Project Baseline 身份（独立于 Model Baseline）。
    pub baseline_id: BaselineId,
    /// 所属工程。
    pub project_id: ProjectId,
    /// 基线名称。
    pub name: String,
    /// 冻结的需求基线身份。
    pub requirement_baseline_id: Option<BaselineId>,
    /// 冻结的模型基线身份。
    pub model_baseline_id: Option<BaselineId>,
    /// Prototype 版本引用。
    pub prototype_version_ref: String,
    /// 关联 Generation 记录（可空：整型自增引用）。
    pub generation_record_id: Option<i64>,
    /// 冻结的产物摘要集合。
    pub artifact_digests: Vec<FrozenArtifactRecord>,
    /// Build 执行引用。
    pub build_execution_ref: Option<String>,
    /// Test 执行引用。
    pub test_execution_ref: Option<String>,
    /// Verification 证据身份集合。
    pub verification_evidence_ids: Vec<String>,
    /// 整体冻结摘要（确定性、顺序无关）。
    pub frozen_digest: String,
    /// 业务验证是否通过（仅通过才可建立）。
    pub verified: bool,
    /// 创建时间。
    pub created_at: Timestamp,
}

/// Project Baseline 仓库端口（MLT-ARCH-010 §4）。
pub trait ProjectBaselineRepository: Send + Sync {
    /// 保存一条冻结基线（同 `baseline_id` 重复 → 幂等成功）。
    fn save(&self, record: &ProjectBaselineRecord) -> RepositoryResult<ProjectBaselineRecord>;

    /// 按身份读取。
    fn get(&self, baseline_id: BaselineId) -> RepositoryResult<Option<ProjectBaselineRecord>>;

    /// 列出某工程的全部 Project Baseline（按创建时间升序）。
    fn list_by_project(
        &self,
        project_id: ProjectId,
    ) -> RepositoryResult<Vec<ProjectBaselineRecord>>;

    /// 某工程最新一条（按 created_at + baseline_id 稳定排序）。
    fn latest_for_project(
        &self,
        project_id: ProjectId,
    ) -> RepositoryResult<Option<ProjectBaselineRecord>>;
}
