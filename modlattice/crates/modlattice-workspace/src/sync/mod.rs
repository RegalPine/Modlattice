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
pub use resolver::{ConflictResolver, ResolutionGrant, ResolutionOutcome};

use modlattice_kernel::{ArtifactId, ProjectId, Timestamp, WorkspaceId};

use crate::artifact::{ArtifactRecord, ArtifactRegistry};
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

/// Artifact 元数据同步报告（B07 §2）。
///
/// 只同步**元数据**：改名跟随、删除候选记录、已确认删除才移除。
/// 破坏性动作（真删）必须来自显式 `confirmed_deletions`，引擎不自动删除。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArtifactMetadataSyncReport {
    /// 已同步改名的 Artifact：(artifact_id, 旧路径, 新路径)。
    pub renamed: Vec<(ArtifactId, String, String)>,
    /// 无法定位源元数据或来源不明的改名（不猜测意图）。
    pub unresolved_renames: Vec<String>,
    /// 删除候选：仅记录，不删除（DELETE_CANDIDATE ≠ DELETE）。
    pub deletion_candidates: Vec<(ArtifactId, String)>,
    /// 已确认并移除的 Artifact。
    pub deleted: Vec<ArtifactId>,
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

    /// 登记一个 Artifact 元数据记录（同步引擎持有的注册表写入入口）。
    pub fn register_artifact(&mut self, record: ArtifactRecord) -> ArtifactId {
        self.artifact_registry.register(record)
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
            // B07 §1：按**明确路径字段**匹配变化，绝不从 change_id 后缀推断。
            let change = changes.iter().find(|c| c.path == item.path);

            match (artifact, change.map(|c| c.change_type)) {
                // 重命名候选：旧 Artifact 元数据需同步，新路径按创建处理。
                (_, Some(crate::snapshot::ChangeType::RenameCandidate)) => {
                    builder.add_operation(
                        item.path.clone(),
                        SyncOperationType::Create,
                        "重命名后的新路径（来源路径元数据同步变更）".into(),
                    );
                }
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

    /// 同步已删除／改名 Artifact 的元数据（B07 §2）。
    ///
    /// - 改名（`RenameCandidate` 且带明确 `renamed_from`）→ 旧 Artifact 身份保留、路径
    ///   元数据跟随到新路径；无法识别来源路径的改名进 `unresolved_renames`，不猜意图。
    /// - 删除→ 仅登记为 `deletion_candidates`，**不自动移除**（DELETE_CANDIDATE ≠ DELETE）。
    /// - 真删除只发生在显式 `confirmed_deletions` 传入且能在注册表命中时。
    pub fn apply_artifact_metadata_sync(
        &mut self,
        changes: &[WorkspaceChange],
        confirmed_deletions: &[ArtifactId],
    ) -> ArtifactMetadataSyncReport {
        let mut report = ArtifactMetadataSyncReport::default();

        for change in changes {
            match change.change_type {
                crate::snapshot::ChangeType::RenameCandidate => {
                    match change.renamed_from.as_deref() {
                        Some(from) => match self.artifact_registry.get_by_path(from) {
                            Some(record) => {
                                let id = record.artifact_id;
                                if self.artifact_registry.rename(&id, &change.path) {
                                    report.renamed.push((
                                        id,
                                        from.to_string(),
                                        change.path.clone(),
                                    ));
                                } else {
                                    report.unresolved_renames.push(change.path.clone());
                                }
                            }
                            None => report.unresolved_renames.push(change.path.clone()),
                        },
                        // 无来源路径：不猜测，记为未决。
                        None => report.unresolved_renames.push(change.path.clone()),
                    }
                }
                crate::snapshot::ChangeType::Deleted => {
                    if let Some(record) = self.artifact_registry.get_by_path(&change.path) {
                        report
                            .deletion_candidates
                            .push((record.artifact_id, change.path.clone()));
                    }
                }
                _ => {}
            }
        }

        for artifact_id in confirmed_deletions {
            if self.artifact_registry.remove(artifact_id).is_some() {
                report.deleted.push(*artifact_id);
            }
        }

        report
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

    // ---- B07 §2：已删除／改名 Artifact 元数据同步 ----

    fn change(
        pid: ProjectId,
        wid: WorkspaceId,
        path: &str,
        change_type: crate::snapshot::ChangeType,
        renamed_from: Option<&str>,
    ) -> WorkspaceChange {
        WorkspaceChange {
            change_id: format!("chg-{path}"),
            project_id: pid,
            workspace_id: wid,
            path: path.into(),
            renamed_from: renamed_from.map(Into::into),
            artifact_id: None,
            change_type,
            previous_hash: None,
            current_hash: None,
            detected_at: Timestamp::now_utc(),
            attribution_status: AttributionStatus::Unknown,
        }
    }

    fn register(pid: ProjectId, wid: WorkspaceId, path: &str) -> ArtifactRecord {
        crate::artifact::ArtifactRecordBuilder::new(pid, wid, path.into()).build()
    }

    #[test]
    fn rename_with_explicit_source_syncs_metadata_path() {
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();
        let mut engine = SynchronizationEngine::new(pid, wid, ArtifactRegistry::new());
        let record = register(pid, wid, "src/old.rs");
        let aid = record.artifact_id;
        engine.register_artifact(record);

        let changes = vec![change(
            pid,
            wid,
            "src/new.rs",
            crate::snapshot::ChangeType::RenameCandidate,
            Some("src/old.rs"),
        )];
        let report = engine.apply_artifact_metadata_sync(&changes, &[]);
        assert_eq!(
            report.renamed,
            vec![(aid, "src/old.rs".to_string(), "src/new.rs".to_string())]
        );
        assert!(report.unresolved_renames.is_empty());
        // 身份不变，路径元数据跟随。
        let registry = engine.artifact_registry();
        assert_eq!(registry.get(&aid).unwrap().relative_path, "src/new.rs");
        assert!(registry.get_by_path("src/old.rs").is_none());
        assert!(registry.get_by_path("src/new.rs").is_some());
    }

    #[test]
    fn rename_without_source_is_unresolved_not_guessed() {
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();
        let mut engine = SynchronizationEngine::new(pid, wid, ArtifactRegistry::new());
        let record = register(pid, wid, "src/old.rs");
        let aid = record.artifact_id;
        engine.register_artifact(record);

        let changes = vec![change(
            pid,
            wid,
            "src/new.rs",
            crate::snapshot::ChangeType::RenameCandidate,
            None,
        )];
        let report = engine.apply_artifact_metadata_sync(&changes, &[]);
        assert!(report.renamed.is_empty(), "无来源路径不得猜意图");
        assert_eq!(report.unresolved_renames, vec!["src/new.rs".to_string()]);
        // 旧元数据原封不动。
        assert_eq!(
            engine.artifact_registry().get(&aid).unwrap().relative_path,
            "src/old.rs"
        );
    }

    #[test]
    fn deletion_candidate_is_recorded_not_removed() {
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();
        let mut engine = SynchronizationEngine::new(pid, wid, ArtifactRegistry::new());
        let record = register(pid, wid, "src/gone.rs");
        let aid = record.artifact_id;
        engine.register_artifact(record);

        let changes = vec![change(
            pid,
            wid,
            "src/gone.rs",
            crate::snapshot::ChangeType::Deleted,
            None,
        )];
        let report = engine.apply_artifact_metadata_sync(&changes, &[]);
        assert_eq!(
            report.deletion_candidates,
            vec![(aid, "src/gone.rs".to_string())]
        );
        assert!(report.deleted.is_empty());
        // DELETE_CANDIDATE ≠ DELETE：未经确认不自动移除。
        assert!(engine.artifact_registry().get(&aid).is_some());
    }

    #[test]
    fn confirmed_deletion_removes_metadata() {
        let pid = ProjectId::generate();
        let wid = WorkspaceId::generate();
        let mut engine = SynchronizationEngine::new(pid, wid, ArtifactRegistry::new());
        let record = register(pid, wid, "src/gone.rs");
        let aid = record.artifact_id;
        engine.register_artifact(record);

        let report = engine.apply_artifact_metadata_sync(&[], std::slice::from_ref(&aid));
        assert_eq!(report.deleted, vec![aid]);
        assert!(engine.artifact_registry().get(&aid).is_none());
    }
}
