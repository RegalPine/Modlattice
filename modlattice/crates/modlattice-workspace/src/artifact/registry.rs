//! Artifact Registry（MLT-ARCH-010 §6）。
//!
//! 文件级资产登记，建立文件与工程语义之间的稳定关系。

use std::collections::HashMap;

use modlattice_kernel::{ArtifactId, ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

use super::ownership::WorkspaceFileOwnership;

/// Artifact 记录（ARCH-010 §6.2，12+ 字段）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRecord {
    /// Artifact 身份（不依赖文件路径）。
    pub artifact_id: ArtifactId,
    /// 所属 Project。
    pub project_id: ProjectId,
    /// 所属 Workspace。
    pub workspace_id: WorkspaceId,
    /// 相对路径。
    pub relative_path: String,
    /// Artifact 类型。
    pub artifact_type: ArtifactType,
    /// 归属类型。
    pub ownership: WorkspaceFileOwnership,
    /// 生成状态。
    pub generation_status: GenerationStatus,
    /// 最后生成时的内容哈希。
    pub last_generated_hash: Option<String>,
    /// 最后观测到的内容哈希（磁盘现状）。
    pub last_observed_hash: Option<String>,
    /// 来源模型引用。
    pub source_model_refs: Vec<String>,
    /// Mapping 规则引用。
    pub mapping_rule_refs: Vec<String>,
    /// 最后一次生成 ID。
    pub last_generation_id: Option<String>,
    /// 创建时间。
    pub created_at: Timestamp,
    /// 更新时间。
    pub updated_at: Timestamp,
}

/// Artifact 类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ArtifactType {
    /// 源代码。
    SourceCode,
    /// 配置。
    Configuration,
    /// 文档。
    Documentation,
    /// 测试文件。
    TestFile,
    /// 构建脚本。
    BuildScript,
    /// 依赖文件。
    DependencyFile,
    /// 静态资产。
    StaticAsset,
    /// 部署资源。
    DeploymentResource,
    /// 未知类型。
    Unknown,
}

/// 生成状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GenerationStatus {
    /// 尚未生成。
    NotGenerated,
    /// 已生成且与基线一致。
    UpToDate,
    /// 已过时（模型变化后未重新生成）。
    Stale,
    /// 存在用户修改。
    UserModified,
    /// 存在冲突。
    Conflicted,
}

/// Artifact Registry：文件级资产登记服务。
pub struct ArtifactRegistry {
    /// 按 ArtifactId 索引。
    by_id: HashMap<ArtifactId, ArtifactRecord>,
    /// 按路径索引（快速查找）。
    by_path: HashMap<String, ArtifactId>,
}

impl ArtifactRegistry {
    /// 创建空 Registry。
    pub fn new() -> Self {
        Self {
            by_id: HashMap::new(),
            by_path: HashMap::new(),
        }
    }

    /// 登记 Artifact。
    pub fn register(&mut self, record: ArtifactRecord) -> ArtifactId {
        let id = record.artifact_id;
        let path = record.relative_path.clone();
        self.by_path.insert(path, id);
        self.by_id.insert(id, record);
        id
    }

    /// 按 ID 查找。
    pub fn get(&self, artifact_id: &ArtifactId) -> Option<&ArtifactRecord> {
        self.by_id.get(artifact_id)
    }

    /// 按路径查找。
    pub fn get_by_path(&self, relative_path: &str) -> Option<&ArtifactRecord> {
        self.by_path
            .get(relative_path)
            .and_then(|id| self.by_id.get(id))
    }

    /// 更新观测哈希（磁盘现状）。
    pub fn update_observed_hash(&mut self, artifact_id: &ArtifactId, hash: String) -> Option<()> {
        let record = self.by_id.get_mut(artifact_id)?;
        record.last_observed_hash = Some(hash);
        record.updated_at = Timestamp::now_utc();
        Some(())
    }

    /// 同步 Artifact 的路径元数据（B07 §2：改名后元数据跟随）。
    ///
    /// 身份 `artifact_id` 不依赖路径，故改名只换 `relative_path` 与路径索引，
    /// 保留同一身份。目标路径已被其他 Artifact 占用时拒绝（不制造悬空覆盖）。
    pub fn rename(&mut self, artifact_id: &ArtifactId, new_relative_path: &str) -> bool {
        let Some(record) = self.by_id.get_mut(artifact_id) else {
            return false;
        };
        let old_path = record.relative_path.clone();
        if old_path == new_relative_path {
            return true;
        }
        // 目标路径若已被别的 Artifact 登记 → 拒绝，避免覆盖他人索引。
        if self
            .by_path
            .get(new_relative_path)
            .is_some_and(|existing| existing != artifact_id)
        {
            return false;
        }
        self.by_path.remove(&old_path);
        self.by_path
            .insert(new_relative_path.to_string(), *artifact_id);
        record.relative_path = new_relative_path.to_string();
        record.updated_at = Timestamp::now_utc();
        true
    }

    /// 检测用户修改：上次生成哈希与当前观测哈希不一致。
    pub fn has_user_modification(&self, artifact_id: &ArtifactId) -> bool {
        if let Some(record) = self.by_id.get(artifact_id) {
            match (&record.last_generated_hash, &record.last_observed_hash) {
                (Some(generated), Some(observed)) => generated != observed,
                _ => false,
            }
        } else {
            false
        }
    }

    /// 列出所有 Artifact。
    pub fn list_all(&self) -> Vec<&ArtifactRecord> {
        self.by_id.values().collect()
    }

    /// 按 Project 过滤。
    pub fn list_by_project(&self, project_id: &ProjectId) -> Vec<&ArtifactRecord> {
        self.by_id
            .values()
            .filter(|r| r.project_id == *project_id)
            .collect()
    }

    /// 移除 Artifact。
    pub fn remove(&mut self, artifact_id: &ArtifactId) -> Option<ArtifactRecord> {
        if let Some(record) = self.by_id.remove(artifact_id) {
            self.by_path.remove(&record.relative_path);
            Some(record)
        } else {
            None
        }
    }

    /// Artifact 数量。
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

impl Default for ArtifactRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 创建新 Artifact 记录的构建器。
pub struct ArtifactRecordBuilder {
    project_id: ProjectId,
    workspace_id: WorkspaceId,
    relative_path: String,
    artifact_type: ArtifactType,
    ownership: WorkspaceFileOwnership,
}

impl ArtifactRecordBuilder {
    /// 创建构建器。
    pub fn new(project_id: ProjectId, workspace_id: WorkspaceId, relative_path: String) -> Self {
        Self {
            project_id,
            workspace_id,
            relative_path,
            artifact_type: ArtifactType::Unknown,
            ownership: WorkspaceFileOwnership::External,
        }
    }

    /// 设置类型。
    pub fn with_type(mut self, artifact_type: ArtifactType) -> Self {
        self.artifact_type = artifact_type;
        self
    }

    /// 设置归属。
    pub fn with_ownership(mut self, ownership: WorkspaceFileOwnership) -> Self {
        self.ownership = ownership;
        self
    }

    /// 构建记录。
    pub fn build(self) -> ArtifactRecord {
        let now = Timestamp::now_utc();
        ArtifactRecord {
            artifact_id: ArtifactId::generate(),
            project_id: self.project_id,
            workspace_id: self.workspace_id,
            relative_path: self.relative_path,
            artifact_type: self.artifact_type,
            ownership: self.ownership,
            generation_status: GenerationStatus::NotGenerated,
            last_generated_hash: None,
            last_observed_hash: None,
            source_model_refs: Vec::new(),
            mapping_rule_refs: Vec::new(),
            last_generation_id: None,
            created_at: now,
            updated_at: now,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn test_ids() -> (ProjectId, WorkspaceId) {
        (ProjectId::generate(), WorkspaceId::generate())
    }

    #[test]
    fn register_and_get_artifact() {
        let (pid, wid) = test_ids();
        let mut registry = ArtifactRegistry::new();
        let record = ArtifactRecordBuilder::new(pid, wid, "src/main.rs".into())
            .with_type(ArtifactType::SourceCode)
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build();
        let id = registry.register(record);

        let fetched = registry.get(&id).unwrap();
        assert_eq!(fetched.relative_path, "src/main.rs");
        assert_eq!(fetched.ownership, WorkspaceFileOwnership::Generated);
    }

    #[test]
    fn get_by_path_works() {
        let (pid, wid) = test_ids();
        let mut registry = ArtifactRegistry::new();
        let record = ArtifactRecordBuilder::new(pid, wid, "src/lib.rs".into())
            .with_type(ArtifactType::SourceCode)
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build();
        registry.register(record);

        let fetched = registry.get_by_path("src/lib.rs").unwrap();
        assert_eq!(fetched.artifact_type, ArtifactType::SourceCode);
    }

    #[test]
    fn detect_user_modification() {
        let (pid, wid) = test_ids();
        let mut registry = ArtifactRegistry::new();
        let mut record = ArtifactRecordBuilder::new(pid, wid, "file.rs".into())
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build();
        record.last_generated_hash = Some("aaa".into());
        record.last_observed_hash = Some("bbb".into());
        let id = registry.register(record);

        assert!(registry.has_user_modification(&id));
    }

    #[test]
    fn no_user_modification_when_hashes_match() {
        let (pid, wid) = test_ids();
        let mut registry = ArtifactRegistry::new();
        let mut record = ArtifactRecordBuilder::new(pid, wid, "file.rs".into())
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build();
        record.last_generated_hash = Some("aaa".into());
        record.last_observed_hash = Some("aaa".into());
        let id = registry.register(record);

        assert!(!registry.has_user_modification(&id));
    }

    #[test]
    fn remove_artifact() {
        let (pid, wid) = test_ids();
        let mut registry = ArtifactRegistry::new();
        let record = ArtifactRecordBuilder::new(pid, wid, "file.rs".into())
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build();
        let id = registry.register(record);
        assert_eq!(registry.len(), 1);

        registry.remove(&id);
        assert!(registry.is_empty());
        assert!(registry.get_by_path("file.rs").is_none());
    }
}
