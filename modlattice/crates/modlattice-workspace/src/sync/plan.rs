//! 同步计划（MLT-ARCH-010 §9.3~§9.5）。

use modlattice_kernel::{BaselineId, ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

/// 同步操作类型（ARCH-010 §9.5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SyncOperationType {
    /// 创建新文件。
    Create,
    /// 更新已有文件。
    Update,
    /// 保留当前文件。
    Keep,
    /// 删除候选（不等于 DELETE，需授权）。
    DeleteCandidate,
    /// 存在冲突。
    Conflict,
    /// 跳过。
    Skip,
}

/// 单个同步操作。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOperation {
    /// 操作 ID。
    pub operation_id: String,
    /// 幂等键。
    pub idempotency_key: String,
    /// 目标路径。
    pub target_path: String,
    /// 操作类型。
    pub operation_type: SyncOperationType,
    /// 来源依据。
    pub source_rationale: String,
    /// 预期内容哈希。
    pub expected_hash: Option<String>,
    /// 当前内容哈希。
    pub current_hash: Option<String>,
}

/// 同步上下文（ARCH-010 §9.3）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynchronizationContext {
    /// 同步 ID。
    pub sync_id: String,
    /// 所属 Project。
    pub project_id: ProjectId,
    /// 所属 Workspace。
    pub workspace_id: WorkspaceId,
    /// 前一基线。
    pub previous_baseline_id: Option<BaselineId>,
    /// 当前基线。
    pub current_baseline_id: Option<BaselineId>,
    /// 前一次生成 ID。
    pub previous_generation_id: Option<String>,
    /// Prototype 版本。
    pub prototype_version: Option<String>,
    /// Mapping 版本。
    pub mapping_version: Option<String>,
    /// Workspace 快照 ID。
    pub workspace_snapshot_id: Option<String>,
    /// 创建时间。
    pub created_at: Timestamp,
}

/// 同步计划（ARCH-010 §9.4）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynchronizationPlan {
    /// 同步 ID。
    pub sync_id: String,
    /// 受影响 Artifact 列表。
    pub affected_artifacts: Vec<String>,
    /// 创建操作。
    pub create_operations: Vec<SyncOperation>,
    /// 更新操作。
    pub update_operations: Vec<SyncOperation>,
    /// 保留操作。
    pub keep_operations: Vec<SyncOperation>,
    /// 删除候选。
    pub delete_candidates: Vec<SyncOperation>,
    /// 冲突。
    pub conflicts: Vec<SyncOperation>,
    /// 跳过。
    pub skipped: Vec<SyncOperation>,
    /// 需要的确认项。
    pub required_confirmations: Vec<String>,
    /// 创建时间。
    pub created_at: Timestamp,
}

impl SynchronizationPlan {
    /// 创建空计划。
    pub fn new(sync_id: String) -> Self {
        Self {
            sync_id,
            affected_artifacts: Vec::new(),
            create_operations: Vec::new(),
            update_operations: Vec::new(),
            keep_operations: Vec::new(),
            delete_candidates: Vec::new(),
            conflicts: Vec::new(),
            skipped: Vec::new(),
            required_confirmations: Vec::new(),
            created_at: Timestamp::now_utc(),
        }
    }

    /// 所有操作总数。
    pub fn total_operations(&self) -> usize {
        self.create_operations.len()
            + self.update_operations.len()
            + self.keep_operations.len()
            + self.delete_candidates.len()
            + self.conflicts.len()
            + self.skipped.len()
    }

    /// 是否存在冲突。
    pub fn has_conflicts(&self) -> bool {
        !self.conflicts.is_empty()
    }

    /// 是否需要确认。
    pub fn needs_confirmation(&self) -> bool {
        !self.required_confirmations.is_empty() || !self.delete_candidates.is_empty()
    }
}

/// 同步计划构建器。
pub struct SyncPlanBuilder {
    plan: SynchronizationPlan,
    op_counter: usize,
}

impl SyncPlanBuilder {
    /// 创建新构建器。
    pub fn new(sync_id: String) -> Self {
        Self {
            plan: SynchronizationPlan::new(sync_id),
            op_counter: 0,
        }
    }

    /// 添加操作。
    pub fn add_operation(
        &mut self,
        target_path: String,
        operation_type: SyncOperationType,
        rationale: String,
    ) {
        self.op_counter += 1;
        let op = SyncOperation {
            operation_id: format!("op-{}", self.op_counter),
            idempotency_key: format!("{}-{}-{}", self.plan.sync_id, target_path, self.op_counter),
            target_path: target_path.clone(),
            operation_type,
            source_rationale: rationale,
            expected_hash: None,
            current_hash: None,
        };

        match operation_type {
            SyncOperationType::Create => self.plan.create_operations.push(op),
            SyncOperationType::Update => self.plan.update_operations.push(op),
            SyncOperationType::Keep => self.plan.keep_operations.push(op),
            SyncOperationType::DeleteCandidate => self.plan.delete_candidates.push(op),
            SyncOperationType::Conflict => self.plan.conflicts.push(op),
            SyncOperationType::Skip => self.plan.skipped.push(op),
        }

        self.plan.affected_artifacts.push(target_path);
    }

    /// 添加确认需求。
    pub fn add_confirmation(&mut self, confirmation: String) {
        self.plan.required_confirmations.push(confirmation);
    }

    /// 构建计划。
    pub fn build(self) -> SynchronizationPlan {
        self.plan
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn empty_plan_has_no_conflicts() {
        let plan = SynchronizationPlan::new("sync-1".into());
        assert!(!plan.has_conflicts());
        assert_eq!(plan.total_operations(), 0);
    }

    #[test]
    fn builder_adds_operations() {
        let mut builder = SyncPlanBuilder::new("sync-1".into());
        builder.add_operation(
            "src/main.rs".into(),
            SyncOperationType::Update,
            "model changed".into(),
        );
        builder.add_operation(
            "src/new.rs".into(),
            SyncOperationType::Create,
            "new element".into(),
        );

        let plan = builder.build();
        assert_eq!(plan.update_operations.len(), 1);
        assert_eq!(plan.create_operations.len(), 1);
        assert_eq!(plan.total_operations(), 2);
    }

    #[test]
    fn delete_candidates_require_confirmation() {
        let mut builder = SyncPlanBuilder::new("sync-1".into());
        builder.add_operation(
            "old_file.rs".into(),
            SyncOperationType::DeleteCandidate,
            "element removed".into(),
        );

        let plan = builder.build();
        assert!(plan.needs_confirmation());
        assert_eq!(plan.delete_candidates.len(), 1);
    }

    #[test]
    fn conflict_detected() {
        let mut builder = SyncPlanBuilder::new("sync-1".into());
        builder.add_operation(
            "shared.rs".into(),
            SyncOperationType::Conflict,
            "user modified".into(),
        );

        let plan = builder.build();
        assert!(plan.has_conflicts());
    }
}
