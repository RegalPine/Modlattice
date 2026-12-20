//! 工作区变化检测与变更模型（MLT-09-03、ARCH-010 §8）。

use modlattice_kernel::{ProjectId, Timestamp, WorkspaceId};
use serde::{Deserialize, Serialize};

use crate::artifact::WorkspaceFileOwnership;
use crate::snapshot::diff::DiffAnalyzer;
use crate::snapshot::manager::WorkspaceSnapshot;

/// 变更来源（MLT-09-03 §3.1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChangeSource {
    /// 需求变更。
    Requirement,
    /// 模型变更。
    Model,
    /// Schema 变更。
    Schema,
    /// Mapping 变更。
    Mapping,
    /// Prototype 变更。
    Prototype,
    /// 模板变更。
    Template,
    /// 生成器变更。
    Generator,
    /// 依赖变更。
    Dependency,
    /// 配置变更。
    Configuration,
    /// 工程变更。
    Engineering,
    /// 外部系统变更。
    External,
}

/// 变更请求状态（MLT-09-03 §4.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChangeRequestStatus {
    /// 草稿。
    Draft,
    /// 已提交。
    Submitted,
    /// 审核中。
    UnderReview,
    /// 已批准。
    Approved,
    /// 已拒绝。
    Rejected,
    /// 进行中。
    InProgress,
    /// 已完成。
    Completed,
    /// 已取消。
    Cancelled,
}

/// 变更请求（MLT-09-03 §4.1）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeRequest {
    /// 变更请求 ID。
    pub change_request_id: String,
    /// 关联 Project。
    pub project_id: Option<ProjectId>,
    /// 变更来源。
    pub source: ChangeSource,
    /// 变更类型描述。
    pub change_type: String,
    /// 变更描述。
    pub description: String,
    /// 状态。
    pub status: ChangeRequestStatus,
    /// 优先级。
    pub priority: u8,
    /// 风险等级。
    pub risk_level: u8,
    /// 创建时间。
    pub created_at: Timestamp,
}

/// 变更集。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeSet {
    /// 变更集 ID。
    pub change_set_id: String,
    /// 关联变更请求。
    pub change_request_id: String,
    /// 涉及的对象路径。
    pub affected_paths: Vec<String>,
    /// 变更事件列表。
    pub events: Vec<ChangeEvent>,
}

/// 变更事件。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeEvent {
    /// 事件 ID。
    pub event_id: String,
    /// 变更集 ID。
    pub change_set_id: String,
    /// 目标路径。
    pub target_path: String,
    /// 变更操作。
    pub operation: String,
    /// 发生时间。
    pub detected_at: Timestamp,
}

/// 归属判定状态（ARCH-010 §8.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AttributionStatus {
    /// 确认为生成器修改。
    ConfirmedGenerator,
    /// 确认为用户修改。
    ConfirmedUser,
    /// 外部修改。
    External,
    /// 未知来源。
    Unknown,
}

/// 工作区变化记录（ARCH-010 §8.2）。
///
/// `path` 是变化的**明确目标路径字段**：调用方不得从 `change_id` 后缀反推
/// （B07 §1）。重命名时 `path` 为新路径，`renamed_from` 为旧路径。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceChange {
    /// 变化 ID。
    pub change_id: String,
    /// 所属 Project。
    pub project_id: ProjectId,
    /// 所属 Workspace。
    pub workspace_id: WorkspaceId,
    /// 变化的目标相对路径（明确字段，非后缀推断）。
    pub path: String,
    /// 重命名来源路径：仅当 `change_type == RenameCandidate` 时为 `Some`。
    pub renamed_from: Option<String>,
    /// Artifact ID。
    pub artifact_id: Option<String>,
    /// 变化类型。
    pub change_type: crate::snapshot::ChangeType,
    /// 前一次哈希。
    pub previous_hash: Option<String>,
    /// 当前哈希。
    pub current_hash: Option<String>,
    /// 检测时间。
    pub detected_at: Timestamp,
    /// 来源判定。
    pub attribution_status: AttributionStatus,
}

/// 工作区变化检测器。
///
/// 组合 FileScanner + SnapshotManager，产出 WorkspaceChange 记录。
pub struct WorkspaceChangeDetector;

impl WorkspaceChangeDetector {
    /// 检测当前工作区与上次快照之间的变化。
    pub fn detect_changes(
        project_id: ProjectId,
        workspace_id: WorkspaceId,
        previous_snapshot: &WorkspaceSnapshot,
        current_scan: &[crate::scanner::ScannedFile],
    ) -> Vec<WorkspaceChange> {
        let diff = DiffAnalyzer::diff_with_scan(previous_snapshot, current_scan);
        diff.entries
            .into_iter()
            .map(|entry| {
                let attribution = Self::attribute_change(&entry, previous_snapshot);
                WorkspaceChange {
                    change_id: format!("chg-{}", modlattice_kernel::EntityId::now_v7()),
                    project_id,
                    workspace_id,
                    path: entry.relative_path.clone(),
                    renamed_from: entry.renamed_from.clone(),
                    artifact_id: None,
                    change_type: entry.change_type,
                    previous_hash: entry.previous_hash,
                    current_hash: entry.current_hash,
                    detected_at: Timestamp::now_utc(),
                    attribution_status: attribution,
                }
            })
            .collect()
    }

    /// 判定变化归属。
    fn attribute_change(
        entry: &crate::snapshot::diff::DiffEntry,
        snapshot: &WorkspaceSnapshot,
    ) -> AttributionStatus {
        if let Some(file) = snapshot.find_file(&entry.relative_path) {
            match file.ownership {
                WorkspaceFileOwnership::Generated => {
                    // Generated 文件变化：检查是否为外部编辑。
                    let gen_hash = &file.content_hash;
                    if let Some(cur_hash) = &entry.current_hash {
                        if gen_hash != cur_hash {
                            AttributionStatus::ConfirmedUser
                        } else {
                            AttributionStatus::ConfirmedGenerator
                        }
                    } else {
                        AttributionStatus::Unknown
                    }
                }
                WorkspaceFileOwnership::UserOwned => AttributionStatus::ConfirmedUser,
                _ => AttributionStatus::Unknown,
            }
        } else {
            // 新文件：不在快照中。
            AttributionStatus::External
        }
    }
}

/// 影响等级（MLT-09-03，5 级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImpactLevel {
    /// 无影响。
    I0None,
    /// 微小影响。
    I1Minor,
    /// 局部影响。
    I2Local,
    /// 模块级影响。
    I3Module,
    /// 系统级影响。
    I4System,
}

/// 影响分析方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImpactDirection {
    /// 正向：变更 → 受影响资产。
    Forward,
    /// 反向：受影响资产 → 变更来源。
    Reverse,
    /// 交叉：跨模块依赖。
    Cross,
}

/// 影响条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactItem {
    /// 受影响路径。
    pub path: String,
    /// 影响等级。
    pub level: ImpactLevel,
    /// 影响说明。
    pub description: String,
}

/// 影响分析报告。
#[derive(Debug, Clone)]
pub struct ImpactReport {
    /// 变更请求 ID。
    pub change_request_id: String,
    /// 影响方向。
    pub direction: ImpactDirection,
    /// 影响条目。
    pub items: Vec<ImpactItem>,
}

/// 影响分析器。
pub struct ImpactAnalyzer;

impl ImpactAnalyzer {
    /// 执行正向影响分析：变更 → 受影响资产。
    pub fn analyze_forward(
        change_request_id: &str,
        changed_paths: &[String],
        artifact_registry: &crate::artifact::ArtifactRegistry,
    ) -> ImpactReport {
        let items: Vec<ImpactItem> = changed_paths
            .iter()
            .map(|path| {
                let level = if artifact_registry.get_by_path(path).is_some() {
                    ImpactLevel::I2Local
                } else {
                    ImpactLevel::I1Minor
                };
                ImpactItem {
                    path: path.clone(),
                    level,
                    description: format!("直接受变更影响: {path}"),
                }
            })
            .collect();

        ImpactReport {
            change_request_id: change_request_id.into(),
            direction: ImpactDirection::Forward,
            items,
        }
    }

    /// 执行反向影响分析：受影响资产 → 变更来源。
    ///
    /// 从 Artifact Registry 中找出所有登记资产，反向追溯其来源模型，
    /// 确定哪些变更可能影响了它们（ARCH-010 §11）。
    pub fn analyze_reverse(
        change_request_id: &str,
        artifact_registry: &crate::artifact::ArtifactRegistry,
    ) -> ImpactReport {
        let items: Vec<ImpactItem> = artifact_registry
            .list_all()
            .iter()
            .map(|record| {
                let level = match record.ownership {
                    crate::artifact::WorkspaceFileOwnership::Generated => ImpactLevel::I2Local,
                    crate::artifact::WorkspaceFileOwnership::UserOwned => ImpactLevel::I1Minor,
                    _ => ImpactLevel::I1Minor,
                };
                ImpactItem {
                    path: record.relative_path.clone(),
                    level,
                    description: format!(
                        "反向追溯: {} 来源于模型 {:?}",
                        record.relative_path, record.source_model_refs
                    ),
                }
            })
            .collect();

        ImpactReport {
            change_request_id: change_request_id.into(),
            direction: ImpactDirection::Reverse,
            items,
        }
    }

    /// 执行交叉影响分析：跨模块依赖。
    ///
    /// 识别变更路径与其他模块之间的交叉依赖关系。
    /// 当前 P0 实现为正向分析的扩展，将受影响路径的依赖也纳入分析。
    pub fn analyze_cross(
        change_request_id: &str,
        changed_paths: &[String],
        artifact_registry: &crate::artifact::ArtifactRegistry,
    ) -> ImpactReport {
        // P0：交叉分析 = 正向分析 + 所有已登记资产中未直接变更但可能受影响的。
        let mut items: Vec<ImpactItem> = Vec::new();

        // 直接影响的。
        for path in changed_paths {
            items.push(ImpactItem {
                path: path.clone(),
                level: ImpactLevel::I2Local,
                description: format!("直接受变更影响: {path}"),
            });
        }

        // 间接影响：已登记但不在变更路径中的资产。
        for record in artifact_registry.list_all() {
            if !changed_paths.iter().any(|p| p == &record.relative_path) {
                items.push(ImpactItem {
                    path: record.relative_path.clone(),
                    level: ImpactLevel::I3Module,
                    description: format!(
                        "交叉依赖: {} 与变更路径存在潜在关联",
                        record.relative_path
                    ),
                });
            }
        }

        ImpactReport {
            change_request_id: change_request_id.into(),
            direction: ImpactDirection::Cross,
            items,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn change_request_creation() {
        let cr = ChangeRequest {
            change_request_id: "cr-1".into(),
            project_id: None,
            source: ChangeSource::Model,
            change_type: "element_added".into(),
            description: "Added new Task element".into(),
            status: ChangeRequestStatus::Draft,
            priority: 1,
            risk_level: 2,
            created_at: Timestamp::now_utc(),
        };
        assert_eq!(cr.status, ChangeRequestStatus::Draft);
    }

    #[test]
    fn impact_analyzer_forward() {
        let registry = crate::artifact::ArtifactRegistry::new();
        let report = ImpactAnalyzer::analyze_forward("cr-1", &["src/main.rs".into()], &registry);
        assert_eq!(report.items.len(), 1);
        assert_eq!(report.direction, ImpactDirection::Forward);
    }
}
