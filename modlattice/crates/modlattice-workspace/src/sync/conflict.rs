//! 冲突检测与解决（MLT-ARCH-010 §10）。

use serde::{Deserialize, Serialize};

use crate::artifact::WorkspaceFileOwnership;

/// 冲突类型（ARCH-010 §10.1，8 类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConflictType {
    /// 模型变化导致工程更新。
    ModelChanged,
    /// 目标文件存在人工修改。
    UserModified,
    /// 映射规则发生变化。
    MappingChanged,
    /// 原型版本发生变化。
    PrototypeChanged,
    /// 多个产物指向相同路径。
    PathCollision,
    /// 文件归属无法确认。
    OwnershipUnknown,
    /// 删除操作可能影响人工资产。
    DeletionConflict,
    /// 外部工具修改了目标文件。
    ExternalChange,
}

/// 冲突解决策略（ARCH-010 §10.2）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ResolutionStrategy {
    /// 保留用户文件。
    #[default]
    KeepUser,
    /// 明确授权后重新生成。
    Regenerate,
    /// 使用合并策略。
    Merge,
    /// 跳过当前文件。
    Skip,
    /// 要求人工处理。
    ManualResolution,
}

/// 冲突解决状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ResolutionStatus {
    /// 未解决。
    Unresolved,
    /// 已解决。
    Resolved,
    /// 需要人工处理。
    NeedsManual,
}

/// 同步冲突记录（ARCH-010 §10.3）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConflict {
    /// 冲突 ID。
    pub conflict_id: String,
    /// 同步 ID。
    pub sync_id: String,
    /// Artifact ID。
    pub artifact_id: Option<String>,
    /// 冲突类型。
    pub conflict_type: ConflictType,
    /// 目标路径。
    pub target_path: String,
    /// 预期哈希。
    pub expected_hash: Option<String>,
    /// 实际哈希。
    pub actual_hash: Option<String>,
    /// 文件归属。
    pub ownership: Option<WorkspaceFileOwnership>,
    /// 建议解决策略。
    pub proposed_resolution: ResolutionStrategy,
    /// 解决状态。
    pub resolution_status: ResolutionStatus,
    /// 解决者。
    pub resolved_by: Option<String>,
}

/// 冲突检测器。
pub struct SyncConflictDetector;

impl SyncConflictDetector {
    /// 检测文件是否存在用户修改冲突。
    ///
    /// 当文件归属为 Generated 但内容与上次生成哈希不一致时，
    /// 视为存在用户修改冲突（ARCH-010 §8.3）。
    pub fn detect_user_modified(
        path: &str,
        ownership: WorkspaceFileOwnership,
        last_generated_hash: Option<&str>,
        current_hash: Option<&str>,
    ) -> Option<SyncConflict> {
        match (ownership, last_generated_hash, current_hash) {
            // Generated 文件但内容变化 → 用户修改冲突。
            (WorkspaceFileOwnership::Generated, Some(generated), Some(current))
                if generated != current =>
            {
                Some(SyncConflict {
                    conflict_id: format!("conflict-{}", path.replace('/', "-")),
                    sync_id: String::new(),
                    artifact_id: None,
                    conflict_type: ConflictType::UserModified,
                    target_path: path.into(),
                    expected_hash: Some(generated.into()),
                    actual_hash: Some(current.into()),
                    ownership: Some(ownership),
                    proposed_resolution: ResolutionStrategy::KeepUser,
                    resolution_status: ResolutionStatus::Unresolved,
                    resolved_by: None,
                })
            }
            // UserOwned 文件 → 不可覆盖。
            (WorkspaceFileOwnership::UserOwned, _, _) => Some(SyncConflict {
                conflict_id: format!("conflict-{}", path.replace('/', "-")),
                sync_id: String::new(),
                artifact_id: None,
                conflict_type: ConflictType::UserModified,
                target_path: path.into(),
                expected_hash: last_generated_hash.map(Into::into),
                actual_hash: current_hash.map(Into::into),
                ownership: Some(ownership),
                proposed_resolution: ResolutionStrategy::KeepUser,
                resolution_status: ResolutionStatus::Unresolved,
                resolved_by: None,
            }),
            _ => None,
        }
    }

    /// 检测删除冲突。
    pub fn detect_deletion_conflict(
        path: &str,
        ownership: WorkspaceFileOwnership,
    ) -> Option<SyncConflict> {
        if ownership.requires_user_confirmation() {
            Some(SyncConflict {
                conflict_id: format!("conflict-del-{}", path.replace('/', "-")),
                sync_id: String::new(),
                artifact_id: None,
                conflict_type: ConflictType::DeletionConflict,
                target_path: path.into(),
                expected_hash: None,
                actual_hash: None,
                ownership: Some(ownership),
                proposed_resolution: ResolutionStrategy::ManualResolution,
                resolution_status: ResolutionStatus::NeedsManual,
                resolved_by: None,
            })
        } else {
            None
        }
    }
}

// ConflictResolver 已迁移至 resolver.rs（计划 §2.1 指定位置）。
pub use super::resolver::ConflictResolver;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn detect_user_modified_conflict() {
        let conflict = SyncConflictDetector::detect_user_modified(
            "src/main.rs",
            WorkspaceFileOwnership::Generated,
            Some("hash_gen"),
            Some("hash_user"),
        );
        assert!(conflict.is_some());
        let c = conflict.unwrap();
        assert_eq!(c.conflict_type, ConflictType::UserModified);
        assert_eq!(c.proposed_resolution, ResolutionStrategy::KeepUser);
    }

    #[test]
    fn no_conflict_when_hashes_match() {
        let conflict = SyncConflictDetector::detect_user_modified(
            "src/main.rs",
            WorkspaceFileOwnership::Generated,
            Some("hash_same"),
            Some("hash_same"),
        );
        assert!(conflict.is_none());
    }

    #[test]
    fn user_owned_always_conflicts() {
        let conflict = SyncConflictDetector::detect_user_modified(
            "notes.txt",
            WorkspaceFileOwnership::UserOwned,
            None,
            None,
        );
        assert!(conflict.is_some());
    }

    #[test]
    fn deletion_conflict_for_user_owned() {
        let conflict = SyncConflictDetector::detect_deletion_conflict(
            "user_file.txt",
            WorkspaceFileOwnership::UserOwned,
        );
        assert!(conflict.is_some());
        assert_eq!(
            conflict.unwrap().proposed_resolution,
            ResolutionStrategy::ManualResolution
        );
    }

    #[test]
    fn no_deletion_conflict_for_generated() {
        let conflict = SyncConflictDetector::detect_deletion_conflict(
            "generated.rs",
            WorkspaceFileOwnership::Generated,
        );
        assert!(conflict.is_none());
    }

    #[test]
    fn default_strategy_for_user_modified() {
        let strategy = ConflictResolver::default_strategy(
            ConflictType::UserModified,
            Some(WorkspaceFileOwnership::Generated),
        );
        assert_eq!(strategy, ResolutionStrategy::KeepUser);
    }
}
