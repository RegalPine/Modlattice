//! Project Baseline 真冻结（B07 §7 / MLT-ARCH-010 §4）。
//!
//! ## 要解决的问题
//!
//! 旧路径把 Project Baseline 写成一个随机 `PRJ-BL-<uuid>` 字符串，或直接挪用 Model
//! Baseline 的身份——两者都不能证明「这一刻整条交付链被冻结」。本模块给出真正的领域模型：
//! 冻结**需求基线 / 模型基线 / Prototype 版本 / Generation 记录 / 每个 Artifact 摘要 /
//! Build·Test 执行 / Verification 证据**，并只对这组事实计算一个确定性 `frozen_digest`。
//!
//! ## 硬约束（§7 原文）
//!
//! 1. **仅业务验证通过才建立**：`business_verified == false` 直接拒绝。
//! 2. **不是随机字符串、不是 ModelBaseline 别名**：身份是独立 `BaselineId`，且必须携带
//!    完整且非占位的冻结载荷（需求/模型基线、Prototype 版本、≥1 产物摘要、≥1 验证证据、
//!    Build 与 Test 执行引用）。任一缺失或为空占位即拒绝。
//! 3. **确定性摘要**：`frozen_digest` 由 canonical 序列化（顺序无关）经
//!    `ContentDigest::of_bytes` 计算，同一冻结输入恒得同一摘要（可复现）。

use modlattice_kernel::{BaselineId, ContentDigest, ProjectId, Timestamp};
use modlattice_repository::{FrozenArtifactRecord, ProjectBaselineRecord};

/// 冻结的单个产物摘要输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrozenArtifact {
    /// 产物相对路径（非空）。
    pub path: String,
    /// 内容摘要（64 位小写十六进制）。
    pub content_digest: String,
}

/// 一次 Project Baseline 冻结请求（上游各阶段回读的真实事实）。
#[derive(Debug, Clone)]
pub struct FreezeRequest {
    /// 工程身份。
    pub project_id: ProjectId,
    /// 基线名称（非空）。
    pub name: String,
    /// 冻结的需求基线。
    pub requirement_baseline_id: BaselineId,
    /// 冻结的模型基线。
    pub model_baseline_id: BaselineId,
    /// Prototype 版本引用（非空）。
    pub prototype_version_ref: String,
    /// Generation 执行引用（非空：request_id / plan_hash 等可回读的真实生成事实）。
    pub generation_ref: String,
    /// 可选的 Generation 记录数据库自增引用（仅在存在可链记的 DB 行时给出）。
    pub generation_record_id: Option<i64>,
    /// 冻结产物摘要集合（至少一条）。
    pub artifacts: Vec<FrozenArtifact>,
    /// Build 执行引用（非空）。
    pub build_execution_ref: String,
    /// Test 执行引用（非空）。
    pub test_execution_ref: String,
    /// Verification 证据身份集合（至少一条）。
    pub verification_evidence_ids: Vec<String>,
    /// 业务验证是否通过（§7：仅通过才可建立）。
    pub business_verified: bool,
}

/// 冻结失败原因（与 §7 硬约束一一对应）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BaselineFreezeFailure {
    /// 业务验证未通过，拒绝建立基线。
    NotBusinessVerified,
    /// 必备字段缺失或为空占位（随机串/空串冒充）。
    IncompletePayload(String),
    /// 产物摘要格式非法（非 64 位十六进制）。
    InvalidArtifactDigest(String),
}

impl std::fmt::Display for BaselineFreezeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BaselineFreezeFailure::NotBusinessVerified => {
                write!(f, "B07 §7: 业务验证未通过，禁止建立 Project Baseline")
            }
            BaselineFreezeFailure::IncompletePayload(field) => {
                write!(f, "B07 §7: 冻结载荷不完整或为占位：{field}")
            }
            BaselineFreezeFailure::InvalidArtifactDigest(path) => {
                write!(f, "B07 §7: 产物 '{path}' 摘要不是 64 位十六进制")
            }
        }
    }
}

impl std::error::Error for BaselineFreezeFailure {}

/// 已冻结的 Project Baseline（不可变事实 + 确定性摘要）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectBaseline {
    /// 独立基线身份（非 ModelBaseline 别名）。
    pub baseline_id: BaselineId,
    /// 所属工程。
    pub project_id: ProjectId,
    /// 基线名称。
    pub name: String,
    /// 需求基线。
    pub requirement_baseline_id: BaselineId,
    /// 模型基线。
    pub model_baseline_id: BaselineId,
    /// Prototype 版本。
    pub prototype_version_ref: String,
    /// Generation 执行引用。
    pub generation_ref: String,
    /// 可选的 Generation 记录数据库自增引用。
    pub generation_record_id: Option<i64>,
    /// 产物摘要（按路径升序，确定性）。
    pub artifacts: Vec<FrozenArtifact>,
    /// Build 执行引用。
    pub build_execution_ref: String,
    /// Test 执行引用。
    pub test_execution_ref: String,
    /// 验证证据（升序，确定性）。
    pub verification_evidence_ids: Vec<String>,
    /// 整体冻结摘要（确定性）。
    pub frozen_digest: String,
    /// 创建时间。
    pub created_at: Timestamp,
}

impl ProjectBaseline {
    /// 执行真冻结：先过 §7 全部硬约束，再计算确定性摘要。
    ///
    /// 任一约束不满足都返回 [`BaselineFreezeFailure`]，绝不产出「看起来像基线」的空壳。
    pub fn freeze(
        request: &FreezeRequest,
        created_at: Timestamp,
    ) -> Result<Self, BaselineFreezeFailure> {
        // 1. 业务验证闸门。
        if !request.business_verified {
            return Err(BaselineFreezeFailure::NotBusinessVerified);
        }
        // 2. 载荷完整性（拒绝空占位）。
        require_non_empty(&request.name, "name")?;
        require_non_empty(&request.prototype_version_ref, "prototype_version_ref")?;
        require_non_empty(&request.generation_ref, "generation_ref")?;
        require_non_empty(&request.build_execution_ref, "build_execution_ref")?;
        require_non_empty(&request.test_execution_ref, "test_execution_ref")?;
        if request.artifacts.is_empty() {
            return Err(BaselineFreezeFailure::IncompletePayload(
                "至少需要一个冻结 Artifact 摘要".into(),
            ));
        }
        if request.verification_evidence_ids.is_empty() {
            return Err(BaselineFreezeFailure::IncompletePayload(
                "至少需要一条 Verification 证据".into(),
            ));
        }
        for artifact in &request.artifacts {
            require_non_empty(&artifact.path, "artifact.path")?;
            if !is_hex64(&artifact.content_digest) {
                return Err(BaselineFreezeFailure::InvalidArtifactDigest(
                    artifact.path.clone(),
                ));
            }
        }
        for evidence in &request.verification_evidence_ids {
            require_non_empty(evidence, "verification_evidence_id")?;
        }

        // 规范化排序，保证确定性（顺序无关）。
        let mut artifacts = request.artifacts.clone();
        artifacts.sort_by(|a, b| a.path.cmp(&b.path));
        let mut evidence = request.verification_evidence_ids.clone();
        evidence.sort();

        let frozen_digest = compute_frozen_digest(
            request.project_id,
            &request.name,
            request.requirement_baseline_id,
            request.model_baseline_id,
            &request.prototype_version_ref,
            &request.generation_ref,
            request.generation_record_id,
            &artifacts,
            &request.build_execution_ref,
            &request.test_execution_ref,
            &evidence,
        );

        Ok(Self {
            baseline_id: BaselineId::generate(),
            project_id: request.project_id,
            name: request.name.clone(),
            requirement_baseline_id: request.requirement_baseline_id,
            model_baseline_id: request.model_baseline_id,
            prototype_version_ref: request.prototype_version_ref.clone(),
            generation_ref: request.generation_ref.clone(),
            generation_record_id: request.generation_record_id,
            artifacts,
            build_execution_ref: request.build_execution_ref.clone(),
            test_execution_ref: request.test_execution_ref.clone(),
            verification_evidence_ids: evidence,
            frozen_digest,
            created_at,
        })
    }

    /// 转为持久化记录（供 `ProjectBaselineRepository` 落库）。
    #[must_use]
    pub fn to_record(&self) -> ProjectBaselineRecord {
        ProjectBaselineRecord {
            baseline_id: self.baseline_id,
            project_id: self.project_id,
            name: self.name.clone(),
            requirement_baseline_id: Some(self.requirement_baseline_id),
            model_baseline_id: Some(self.model_baseline_id),
            prototype_version_ref: self.prototype_version_ref.clone(),
            generation_record_id: self.generation_record_id,
            artifact_digests: self
                .artifacts
                .iter()
                .map(|a| FrozenArtifactRecord {
                    path: a.path.clone(),
                    content_digest: a.content_digest.clone(),
                })
                .collect(),
            build_execution_ref: Some(self.build_execution_ref.clone()),
            test_execution_ref: Some(self.test_execution_ref.clone()),
            verification_evidence_ids: self.verification_evidence_ids.clone(),
            frozen_digest: self.frozen_digest.clone(),
            verified: true,
            created_at: self.created_at,
        }
    }
}

/// canonical 冻结摘要：把所有冻结事实按稳定文本拼接后取内容摘要。
#[allow(clippy::too_many_arguments)]
fn compute_frozen_digest(
    project_id: ProjectId,
    name: &str,
    requirement_baseline_id: BaselineId,
    model_baseline_id: BaselineId,
    prototype_version_ref: &str,
    generation_ref: &str,
    generation_record_id: Option<i64>,
    artifacts: &[FrozenArtifact],
    build_execution_ref: &str,
    test_execution_ref: &str,
    evidence: &[String],
) -> String {
    let mut canonical = String::new();
    canonical.push_str("project=");
    canonical.push_str(&project_id.to_text());
    canonical.push_str("\nname=");
    canonical.push_str(name);
    canonical.push_str("\nreq-baseline=");
    canonical.push_str(&requirement_baseline_id.to_text());
    canonical.push_str("\nmodel-baseline=");
    canonical.push_str(&model_baseline_id.to_text());
    canonical.push_str("\nprototype=");
    canonical.push_str(prototype_version_ref);
    canonical.push_str("\ngeneration=");
    canonical.push_str(generation_ref);
    if let Some(record_id) = generation_record_id {
        canonical.push('#');
        canonical.push_str(&record_id.to_string());
    }
    canonical.push_str("\nartifacts=");
    for artifact in artifacts {
        canonical.push_str(&artifact.path);
        canonical.push(':');
        canonical.push_str(&artifact.content_digest);
        canonical.push(';');
    }
    canonical.push_str("\nbuild=");
    canonical.push_str(build_execution_ref);
    canonical.push_str("\ntest=");
    canonical.push_str(test_execution_ref);
    canonical.push_str("\nverify=");
    for ev in evidence {
        canonical.push_str(ev);
        canonical.push(';');
    }
    ContentDigest::of_bytes(canonical.as_bytes()).to_hex()
}

fn require_non_empty(value: &str, field: &str) -> Result<(), BaselineFreezeFailure> {
    if value.trim().is_empty() {
        return Err(BaselineFreezeFailure::IncompletePayload(field.into()));
    }
    Ok(())
}

fn is_hex64(text: &str) -> bool {
    text.len() == 64 && text.chars().all(|c| c.is_ascii_hexdigit())
}
