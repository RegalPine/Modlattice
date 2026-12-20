//! 增量同步与冲突处理（MLT-ARCH-010 §9~§10、MLT-09-03~04）。
//!
//! 同步方向首期仅 Model → Project（ARCH-010 §9.2）。
//! 默认冲突策略 KEEP_USER / MANUAL_RESOLUTION（ARCH-010 §10.2）。

pub mod change;
pub mod conflict;
pub mod plan;
pub mod resolver;

pub use change::{
    AttributionStatus, ChangeEvent, ChangeRequest, ChangeRequestStatus, ChangeSet, ChangeSource,
    ImpactAnalyzer, ImpactDirection, ImpactItem, ImpactLevel, ImpactReport, WorkspaceChange,
    WorkspaceChangeDetector,
};
pub use conflict::{
    ConflictType, ResolutionStatus, ResolutionStrategy, SyncConflict, SyncConflictDetector,
};
pub use plan::{
    SyncOperation, SyncOperationType, SyncPlanBuilder, SynchronizationContext, SynchronizationPlan,
};
pub use resolver::ConflictResolver;

use modlattice_kernel::{ProjectId, Timestamp, WorkspaceId};

use crate::artifact::ArtifactRegistry;
use crate::snapshot::manager::WorkspaceSnapshot;

/// 同步引擎：编排完整同步流程（ARCH-010 §9~§10）。
///
/// 方向限定 Model → Project（ARCH-010 §9.2）。
/// 默认冲突策略 KEEP_USER / MANUAL_RESOLUTION（ARCH-010 §10.2）。
pub struct SynchronizationEngine {
    /// 关联 Project。
    project_id: ProjectId,
    /// 关联 Workspace。
    workspace_id: WorkspaceId,
    /// Artifact 注册表。
    artifact_registry: ArtifactRegistry,
}

impl SynchronizationEngine {
    /// 创建同步引擎。
    pub fn new(
        project_id: ProjectId,
        workspace_id: WorkspaceId,
        artifact_registry: ArtifactRegistry,
    ) -> Self {
        Self {
            project_id,
            workspace_id,
            artifact_registry,
        }
    }

    /// 获取 Artifact 注册表引用。
    pub fn artifact_registry(&self) -> &ArtifactRegistry {
        &self.artifact_registry
    }

    /// 获取关联的 Project ID。
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    /// 获取关联的 Workspace ID。
    pub fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    /// 创建同步上下文（ARCH-010 §9.3）。
    pub fn create_context(
        &self,
        sync_id: String,
        previous_baseline_id: Option<modlattice_kernel::BaselineId>,
        current_baseline_id: Option<modlattice_kernel::BaselineId>,
    ) -> SynchronizationContext {
        SynchronizationContext {
            sync_id,
            project_id: self.project_id,
            workspace_id: self.workspace_id,
            previous_baseline_id,
            current_baseline_id,
            previous_generation_id: None,
            prototype_version: None,
            mapping_version: None,
            workspace_snapshot_id: None,
            created_at: Timestamp::now_utc(),
        }
    }

    /// 根据变更路径生成同步计划（ARCH-010 §9.4~§9.5）。
    ///
    /// 流程：变更路径 → 影响分析 → 冲突检测 → 计划生成。
    pub fn build_sync_plan(
        &self,
        context: &SynchronizationContext,
        changed_paths: &[String],
        previous_snapshot: &WorkspaceSnapshot,
        current_scan: &[crate::scanner::ScannedFile],
    ) -> SynchronizationPlan {
        let mut builder = SyncPlanBuilder::new(context.sync_id.clone());

        // 1. 影响分析：确定受影响的路径。
        let impact_report = ImpactAnalyzer::analyze_forward(
            &context.sync_id,
            changed_paths,
            &self.artifact_registry,
        );

        // 2. 变化检测：对比快照与当前扫描。
        let changes = WorkspaceChangeDetector::detect_changes(
            self.project_id,
            self.workspace_id,
            previous_snapshot,
            current_scan,
        );

        // 3. 为每个受影响路径生成操作。
        for item in &impact_report.items {
            let artifact = self.artifact_registry.get_by_path(&item.path);
            let change = changes.iter().find(|c| {
                c.change_type == crate::snapshot::ChangeType::Added
                    && item.path.ends_with(&c.change_id)
            });

            match (artifact, change) {
                // 已登记资产 + 存在变化 → 检查冲突。
                (Some(record), Some(_)) => {
                    let conflict = SyncConflictDetector::detect_user_modified(
                        &item.path,
                        record.ownership,
                        record.last_generated_hash.as_deref(),
                        record.last_observed_hash.as_deref(),
                    );
                    match conflict {
                        Some(_) => {
                            builder.add_operation(
                                item.path.clone(),
                                SyncOperationType::Conflict,
                                "用户修改冲突，需人工处理".into(),
                            );
                        }
                        None => {
                            builder.add_operation(
                                item.path.clone(),
                                SyncOperationType::Update,
                                "模型变更，资产可安全更新".into(),
                            );
                        }
                    }
                }
                // 已登记资产 + 无变化 → 保留。
                (Some(_), None) => {
                    builder.add_operation(
                        item.path.clone(),
                        SyncOperationType::Keep,
                        "资产未受影响".into(),
                    );
                }
                // 未登记 + 新路径 → 创建。
                (None, _) => {
                    builder.add_operation(
                        item.path.clone(),
                        SyncOperationType::Create,
                        "新增文件".into(),
                    );
                }
            }
        }

        // 4. 检测删除候选：快照中存在但当前扫描中不存在的文件。
        for file in &previous_snapshot.file_manifest {
            let still_exists = current_scan
                .iter()
                .any(|f| f.relative_path.display().to_string() == file.relative_path);
            if !still_exists {
                let deletion_conflict = SyncConflictDetector::detect_deletion_conflict(
                    &file.relative_path,
                    file.ownership,
                );
                match deletion_conflict {
                    Some(_) => {
                        builder.add_operation(
                            file.relative_path.clone(),
                            SyncOperationType::Conflict,
                            "删除候选：需授权".into(),
                        );
                        builder.add_confirmation(format!(
                            "删除 {} 需独立安全检查",
                            file.relative_path
                        ));
                    }
                    None => {
                        builder.add_operation(
                            file.relative_path.clone(),
                            SyncOperationType::DeleteCandidate,
                            "文件已不存在于扫描结果".into(),
                        );
                    }
                }
            }
        }

        builder.build()
    }

    /// 对同步计划中的冲突应用默认解决策略。
    pub fn resolve_conflicts(&self, conflicts: &mut [SyncConflict]) {
        ConflictResolver::resolve_all_defaults(conflicts);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn engine_creation() {
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();
        let registry = ArtifactRegistry::new();
        let engine = SynchronizationEngine::new(pid, wid, registry);
        assert_eq!(*engine.project_id(), pid);
        assert_eq!(*engine.workspace_id(), wid);
    }

    #[test]
    fn create_context_has_correct_ids() {
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();
        let engine = SynchronizationEngine::new(pid, wid, ArtifactRegistry::new());
        let ctx = engine.create_context("sync-1".into(), None, None);
        assert_eq!(ctx.sync_id, "sync-1");
        assert_eq!(ctx.project_id, pid);
        assert_eq!(ctx.workspace_id, wid);
    }
}
