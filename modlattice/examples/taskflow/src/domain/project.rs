//! Project 领域对象（MLT-IMPL-08 §3.1）。
//!
//! ## 与承载它的 Model 的分工
//!
//! `Project` 只描述业务事实（§3.1 六个属性）；资产事实（Model ID、Revision ID、内容
//! 摘要、Schema 引用）由 [`StoredProject`] 这一侧承载。两者分开是因为 §4.2 要求「业务
//! 实体的变更不应导致 Model ID 随意变化」——若把它们塞进同一个 struct，改一次项目名
//! 就会连带出现「身份字段变了没有」的歧义，测试也无从断言。
//!
//! ## 业务状态 ≠ 模型生命周期
//!
//! [`ProjectStatus`]（ACTIVE / ARCHIVED）是 TaskFlow 的业务枚举；`ModelStatus`
//! （DRAFT/VALIDATING/VALID/PUBLISHED/…）是模型资产的生命周期状态。二者词表不同、
//! 推进规则不同，本模块不做任何映射，避免 F3 已登记的「三词表混用」缺陷在此复发。

use modlattice_kernel::{ModelId, ProjectId, RevisionId, Timestamp};
use serde::{Deserialize, Serialize};

use crate::error::{TaskFlowError, TaskFlowResult};

/// 模型类型键（§4.1）。
pub const PROJECT_MODEL_TYPE: &str = "taskflow.project";

/// 项目业务状态（§3.1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProjectStatus {
    /// 进行中，可接纳新 Task。
    Active,
    /// 已归档，不再接纳新 Task（§3.3 第 5 条）。
    Archived,
}

impl ProjectStatus {
    /// 稳定文本（进 payload 与 Schema 枚举的是同一串）。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Archived => "ARCHIVED",
        }
    }

    /// 是否仍接纳新任务。
    #[must_use]
    pub fn accepts_new_task(self) -> bool {
        matches!(self, Self::Active)
    }
}

/// Project 业务对象。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    /// 业务身份（kernel `ProjectId`，同时用于 `ExecutionContext.project_id`）。
    pub project_id: ProjectId,
    /// 名称。
    pub name: String,
    /// 可选说明。
    pub description: Option<String>,
    /// 业务状态。
    pub status: ProjectStatus,
    /// 创建时间。
    pub created_at: Timestamp,
    /// 最后变更时间。
    pub updated_at: Timestamp,
}

impl Project {
    /// 新建一个处于 ACTIVE 的项目（§3.1 的时间戳由调用方给定时钟，此处不取系统时间，
    /// 以便用例可以复现同一时刻）。
    #[must_use]
    pub fn fresh(
        project_id: ProjectId,
        name: impl Into<String>,
        description: Option<String>,
        at: Timestamp,
    ) -> Self {
        Self {
            project_id,
            name: name.into(),
            description,
            status: ProjectStatus::Active,
            created_at: at,
            updated_at: at,
        }
    }

    /// 归档：状态迁移 + 更新时间前移，业务身份不变。
    pub fn archive(&mut self, at: Timestamp) {
        self.status = ProjectStatus::Archived;
        self.updated_at = at;
    }

    /// 渲染为模型 payload（§3.1 属性 → JSON 字段名逐一对应 schemas/project.schema.json）。
    #[must_use]
    pub fn to_payload(&self) -> serde_json::Value {
        let mut object = serde_json::json!({
            "project_id": self.project_id.to_text(),
            "name": self.name,
            "status": self.status.as_str(),
            "created_at": self.created_at.to_canonical_text(),
            "updated_at": self.updated_at.to_canonical_text(),
        });
        // 可选字段缺席时**不写 key**，而不是写 null：结构载体的 `type: "string"`
        // 会把 null 判成类型不符，写 null 等于让合法实例在 Structural 层假失败。
        if let Some(description) = &self.description {
            object["description"] = serde_json::Value::String(description.clone());
        }
        object
    }

    /// 从模型 payload 还原业务对象（读路径；身份非法即失败，不猜默认值）。
    pub fn from_payload(payload: &serde_json::Value) -> TaskFlowResult<Self> {
        let text = |key: &str| -> TaskFlowResult<String> {
            payload
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| TaskFlowError::InvalidInput(format!("payload.{key} 不是字符串")))
        };
        let status = match text("status")?.as_str() {
            "ACTIVE" => ProjectStatus::Active,
            "ARCHIVED" => ProjectStatus::Archived,
            other => {
                return Err(TaskFlowError::InvalidInput(format!(
                    "payload.status `{other}` 不在 §3.1 枚举内"
                )));
            }
        };
        Ok(Self {
            project_id: ProjectId::parse(&text("project_id")?)?,
            name: text("name")?,
            description: payload
                .get("description")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string),
            status,
            created_at: Timestamp::parse_rfc3339(&text("created_at")?)?,
            updated_at: Timestamp::parse_rfc3339(&text("updated_at")?)?,
        })
    }
}

/// 业务对象 + 承载它的模型资产事实（§4.2 的两面在同一处并列，但不互为别名）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredProject {
    /// 模型资产身份。
    pub model_id: ModelId,
    /// 该视图来自哪一条**确定修订**（不接受「最新」）。
    pub revision_id: RevisionId,
    /// 业务事实。
    pub project: Project,
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    fn sample() -> Project {
        Project::fresh(
            ProjectId::new(EntityId::now_v7()),
            "阶段 1 收口",
            Some("Golden Project".to_string()),
            Timestamp::now_utc(),
        )
    }

    /// payload 往返必须无损：§3.1 的六个属性一个都不能在 JSON 边界上变形。
    #[test]
    fn payload_round_trip_is_lossless() {
        let project = sample();
        let back = Project::from_payload(&project.to_payload()).expect("往返必须可还原");
        assert_eq!(back, project);
    }

    /// 可选说明缺席时不得写成 null（否则结构层会把它判成类型不符）。
    #[test]
    fn absent_description_is_omitted_not_nulled() {
        let mut project = sample();
        project.description = None;
        let payload = project.to_payload();
        assert!(
            payload.get("description").is_none(),
            "缺省可选字段必须整体缺席，§10.5「空值不得伪装成有效值」"
        );
        assert_eq!(Project::from_payload(&payload).unwrap(), project);
    }

    /// 归档只动状态与时间戳，业务身份与创建时间保持不变（§4.2 的稳定身份面）。
    #[test]
    fn archive_keeps_identity_and_creation() {
        let mut project = sample();
        let (id, created) = (project.project_id, project.created_at);
        let later = Timestamp::now_utc();
        project.archive(later);
        assert_eq!(project.project_id, id);
        assert_eq!(project.created_at, created);
        assert_eq!(project.status, ProjectStatus::Archived);
        assert!(!project.status.accepts_new_task());
    }
}
