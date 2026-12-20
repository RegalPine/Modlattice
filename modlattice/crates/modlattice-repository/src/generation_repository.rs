//! Generation Plan / Record 持久化端口（MLT-ARCH-009 §7~§8、MLT-08-04 §12、B06 §10）。
//!
//! ## 为什么需要关系索引
//!
//! 生成操作的**主记录**是追加式 JSONL（[`crate`] 的 `GenerationJournal` 落地文件），
//! DB 侧只存**可重建的索引投影**——用于「按 request / project 快速回读一次生成了什么、
//! 是否成功、journal 在哪」，而不必扫描 JSONL 文件。这与 ARCH-010 §12 对 Workspace
//! Journal 的定位一致：**JSONL 是事实来源，DB 索引可从 journal 重建，反之不成立**。
//!
//! ## 端口形状纪律
//!
//! 与 [`crate::WorkspaceJournalRepository`] 一致：方法取 `&self`，只出现领域 newtype
//! 与中立投影记录，不出现 SQL / Connection / 自增主键（MLT-IMPL-02 §3.3、ADR-004）。
//!
//! ## 版本化中立投影
//!
//! [`GenerationPlanRecord`] / [`GenerationRecord`] 是「一次生成请求」的可持久化快照，
//! 独立于 `modlattice-generation` crate 内的运行时类型（`GenerationPlan` 含派生的拓扑序
//! 等非事实字段），只保留可审计、可复现的身份与摘要，因此本端口**不依赖** generation crate。

use modlattice_kernel::{ProjectId, Timestamp};
use serde::{Deserialize, Serialize};

use crate::error::RepositoryResult;

/// 产物归属投影（与 generation crate 的 `WriteOwnership` 对齐的字符串口径）。
///
/// Port 层用字符串而非引入 generation 依赖：仓储层不得反向依赖领域实现 crate
/// （MLT-IMPL-02 §5.2 反向依赖禁令），跨层只经可序列化文本对齐语义。
pub mod ownership_text {
    /// 生成器拥有，可在旧摘要一致时更新。
    pub const GENERATED: &str = "GENERATED";
    /// 用户拥有，默认禁止写。
    pub const USER_OWNED: &str = "USER_OWNED";
    /// 混合：仅更新生成区，保留用户区字节。
    pub const HYBRID: &str = "HYBRID";
}

/// 生成计划中单个产物的持久化投影（ARCH-009 §7）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenerationArtifactRecord {
    /// 所属生成请求。
    pub request_id: String,
    /// 产物身份（渲染结果按此关联，禁止 zip 下标对齐）。
    pub artifact_id: String,
    /// 根内相对目标路径。
    pub target_path: String,
    /// 归属（见 [`ownership_text`]）。
    pub ownership: String,
    /// 模板引用（可空串表示无模板的直出产物）。
    pub template_ref: String,
    /// 依赖的前置产物 ID（拓扑边）。
    pub depends_on: Vec<String>,
}

/// 生成计划的版本化中立投影（ARCH-009 §7、B06 §2 的输入指纹）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenerationPlanRecord {
    /// 生成请求身份。
    pub request_id: String,
    /// 所属 Project（按项目回读的索引键）。
    pub project_id: ProjectId,
    /// 固定的 Prototype ID。
    pub prototype_id: String,
    /// 固定的 Prototype 版本。
    pub prototype_version: String,
    /// 模型基线引用。
    pub baseline_ref: String,
    /// Mapping 引用。
    pub mapping_ref: String,
    /// 计划摘要（`ContentDigest::of_bytes` 口径，确定性可复现）。
    pub plan_hash: String,
    /// 覆盖策略文本。
    pub overwrite_policy: String,
    /// 计划产物（按 artifact_id 稳定序）。
    pub artifacts: Vec<GenerationArtifactRecord>,
    /// 计划创建时间。
    pub created_at: Timestamp,
}

/// 一次生成执行的持久化投影（B06 §10：真实落盘结果 + journal 指针）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenerationRecord {
    /// 生成请求身份。
    pub request_id: String,
    /// 所属 Project。
    pub project_id: ProjectId,
    /// 对应计划摘要（把执行与确定的输入指纹绑定）。
    pub plan_hash: String,
    /// 是否全部产物成功提交。
    pub success: bool,
    /// 真实提交后登记的写入路径。
    pub written_paths: Vec<String>,
    /// 跳过的路径。
    pub skipped_paths: Vec<String>,
    /// 失败信息。
    pub errors: Vec<String>,
    /// JSONL 主记录指针（相对数据目录路径；DB 仅是索引）。
    pub journal_ref: Option<String>,
    /// 记录时间。
    pub recorded_at: Timestamp,
}

/// Generation 持久化端口（B06 §10：计划与执行记录落 DB 索引）。
///
/// 主记录仍是追加式 JSONL（`GenerationJournal`），本端口提供关系侧索引：
/// 保存/回读计划、保存/回读执行记录。适配器必须保证「同一 request_id 的计划重放幂等」。
pub trait GenerationRepository: Send + Sync {
    /// 保存生成计划投影（含产物子行）。同一 `request_id` 重复保存内容一致视为幂等。
    fn save_plan(&self, plan: &GenerationPlanRecord) -> RepositoryResult<()>;

    /// 按 request_id 回读计划（含产物子行）。
    fn find_plan(&self, request_id: &str) -> RepositoryResult<Option<GenerationPlanRecord>>;

    /// 保存一次生成执行记录（DB 索引；journal_ref 指向 JSONL 主记录）。
    fn save_record(&self, record: &GenerationRecord) -> RepositoryResult<()>;

    /// 按 request_id 回读最近一次执行记录。
    fn latest_record_for_request(
        &self,
        request_id: &str,
    ) -> RepositoryResult<Option<GenerationRecord>>;

    /// 按 Project 列出全部执行记录（按记录时间升序，供审计与恢复）。
    fn list_records_for_project(
        &self,
        project_id: ProjectId,
    ) -> RepositoryResult<Vec<GenerationRecord>>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn generation_port_is_object_safe() {
        struct Probe;
        impl GenerationRepository for Probe {
            fn save_plan(&self, _p: &GenerationPlanRecord) -> RepositoryResult<()> {
                unimplemented!()
            }
            fn find_plan(&self, _r: &str) -> RepositoryResult<Option<GenerationPlanRecord>> {
                unimplemented!()
            }
            fn save_record(&self, _r: &GenerationRecord) -> RepositoryResult<()> {
                unimplemented!()
            }
            fn latest_record_for_request(
                &self,
                _r: &str,
            ) -> RepositoryResult<Option<GenerationRecord>> {
                unimplemented!()
            }
            fn list_records_for_project(
                &self,
                _p: ProjectId,
            ) -> RepositoryResult<Vec<GenerationRecord>> {
                unimplemented!()
            }
        }
        let _repo: &dyn GenerationRepository = &Probe;
    }

    #[test]
    fn artifact_record_serde_roundtrip() {
        let artifact = GenerationArtifactRecord {
            request_id: "req-1".into(),
            artifact_id: "a-1".into(),
            target_path: "src/main.rs".into(),
            ownership: ownership_text::GENERATED.into(),
            template_ref: "main_template".into(),
            depends_on: vec!["a-0".into()],
        };
        let json = serde_json::to_string(&artifact).unwrap();
        let back: GenerationArtifactRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(back, artifact);
    }
}
