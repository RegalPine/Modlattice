//! Task 领域对象（MLT-IMPL-08 §3.2）。
//!
//! ## 引用面为什么同时需要 `project_id` 与 `project_ref`
//!
//! §3.2 把 `project_id` 标为 Reference，但 §4.2 又要求业务身份与资产身份不得混用——
//! 一个 UUID 文本既当业务键又当模型指针是做不到的。于是拆分：
//!
//! * `project_id`：**业务**归属，语义规则 `taskflow.task.has_project`（§3.3-1）
//!   与 `taskflow.task.archived_project`（§3.3-5）按它判定；
//! * `project_ref`：**资产**钉定引用 `model://<model_id>?revision=<revision_id>`，
//!   由引擎 Reference 层与 `ReferenceResolver` 判定可达性（规则键
//!   `taskflow.task.project_known`，§3.3-2）。
//!
//! 两者必须指向同一个项目，这正是 JSON Schema 无法表达的跨字段判定，落成规则键
//! `taskflow.task.project_binding`（§4.2）。规则键一律是点分小写形态，与
//! `domain::rules` 导出的 `RULE_*` 常量同源；与 §3.3 条款号的对账表见
//! [`crate::domain::rules::rule_inventory`]。

use modlattice_kernel::{ModelId, ProjectId, RevisionId, Timestamp};
use serde::{Deserialize, Serialize};

use crate::domain::identity::TaskId;
use crate::error::{TaskFlowError, TaskFlowResult};

/// 模型类型键（§4.1）。
pub const TASK_MODEL_TYPE: &str = "taskflow.task";

/// 任务业务状态（§3.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskStatus {
    /// 待办。
    Todo,
    /// 进行中。
    InProgress,
    /// 已完成。
    Done,
}

impl TaskStatus {
    /// 稳定文本（与 §5 Schema 的 enum 逐项一致）。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "TODO",
            Self::InProgress => "IN_PROGRESS",
            Self::Done => "DONE",
        }
    }

    /// 词表（规则 `taskflow.task.status_enum` 据此判定，不依赖结构层的 enum）。
    pub const ALL: [Self; 3] = [Self::Todo, Self::InProgress, Self::Done];

    /// 由文本还原（大小写敏感：`todo` 不是合法状态，不做宽松归一）。
    pub fn parse(text: &str) -> TaskFlowResult<Self> {
        match text {
            "TODO" => Ok(Self::Todo),
            "IN_PROGRESS" => Ok(Self::InProgress),
            "DONE" => Ok(Self::Done),
            other => Err(TaskFlowError::InvalidInput(format!(
                "status `{other}` 不在 §3.2 枚举 TODO/IN_PROGRESS/DONE 内"
            ))),
        }
    }
}

/// 优先级（§3.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Priority {
    /// 低。
    Low,
    /// 中。
    Medium,
    /// 高。
    High,
}

impl Priority {
    /// 稳定文本。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Medium => "MEDIUM",
            Self::High => "HIGH",
        }
    }

    /// 由文本还原（同样不接受大小写兜底）。
    pub fn parse(text: &str) -> TaskFlowResult<Self> {
        match text {
            "LOW" => Ok(Self::Low),
            "MEDIUM" => Ok(Self::Medium),
            "HIGH" => Ok(Self::High),
            other => Err(TaskFlowError::InvalidInput(format!(
                "priority `{other}` 不在 §3.2 枚举 LOW/MEDIUM/HIGH 内"
            ))),
        }
    }
}

/// 指向 Project 模型资产的钉定引用（已解析形态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectRef {
    /// 被引项目的资产身份。
    pub model_id: ModelId,
    /// 钉定的目标修订（§4.3「Revision 必须关联明确」的引用面）。
    pub revision_id: RevisionId,
}

impl ProjectRef {
    /// 拼装规范化引用文本。
    #[must_use]
    pub fn to_text(model_id: ModelId, revision_id: RevisionId) -> String {
        format!(
            "model://{}?revision={}",
            model_id.to_text(),
            revision_id.to_text()
        )
    }

    /// 解析引用文本（只接受钉定形态；`latest` 等写法在此即失败，不进入验证）。
    pub fn parse(text: &str) -> TaskFlowResult<Self> {
        let rest = text
            .strip_prefix("model://")
            .ok_or_else(|| invalid_ref(text, "缺少 model:// 前缀"))?;
        let (model, revision) = rest
            .split_once("?revision=")
            .ok_or_else(|| invalid_ref(text, "缺少 ?revision= 钉定"))?;
        Ok(Self {
            model_id: ModelId::parse(model).map_err(|_| invalid_ref(text, "model_id 非法"))?,
            revision_id: RevisionId::parse(revision)
                .map_err(|_| invalid_ref(text, "revision_id 非法"))?,
        })
    }
}

fn invalid_ref(text: &str, reason: &str) -> TaskFlowError {
    TaskFlowError::InvalidInput(format!("引用 `{text}` 不是钉定模型引用：{reason}"))
}

/// Task 业务对象。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// 业务身份（§4.2，与 `ModelId` 不同域）。
    pub task_id: TaskId,
    /// 所属项目的业务身份（§3.3 第 1 条）。
    pub project_id: ProjectId,
    /// 所属项目的资产引用（§3.3 第 2 条的判定输入）。
    pub project_ref: ProjectRef,
    /// 标题。
    pub title: String,
    /// 可选说明。
    pub description: Option<String>,
    /// 业务状态。
    pub status: TaskStatus,
    /// 优先级。
    pub priority: Priority,
    /// 创建时间。
    pub created_at: Timestamp,
    /// 最后变更时间。
    pub updated_at: Timestamp,
}

impl Task {
    /// 新建一个 TODO 任务。
    #[must_use]
    pub fn fresh(
        task_id: TaskId,
        project_id: ProjectId,
        project_ref: ProjectRef,
        title: impl Into<String>,
        description: Option<String>,
        priority: Priority,
        at: Timestamp,
    ) -> Self {
        Self {
            task_id,
            project_id,
            project_ref,
            title: title.into(),
            description,
            status: TaskStatus::Todo,
            priority,
            created_at: at,
            updated_at: at,
        }
    }

    /// 渲染为模型 payload（字段名与 schemas/task.schema.json 一一对应）。
    #[must_use]
    pub fn to_payload(&self) -> serde_json::Value {
        let mut object = serde_json::json!({
            "task_id": self.task_id.to_text(),
            "project_id": self.project_id.to_text(),
            "project_ref": ProjectRef::to_text(self.project_ref.model_id, self.project_ref.revision_id),
            "title": self.title,
            "status": self.status.as_str(),
            "priority": self.priority.as_str(),
            "created_at": self.created_at.to_canonical_text(),
            "updated_at": self.updated_at.to_canonical_text(),
        });
        if let Some(description) = &self.description {
            object["description"] = serde_json::Value::String(description.clone());
        }
        object
    }

    /// 从 payload 还原（引用文本不可解析即失败，不降级为「引用未知」）。
    pub fn from_payload(payload: &serde_json::Value) -> TaskFlowResult<Self> {
        let text = |key: &str| -> TaskFlowResult<String> {
            payload
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| TaskFlowError::InvalidInput(format!("payload.{key} 不是字符串")))
        };
        Ok(Self {
            task_id: TaskId::parse(&text("task_id")?)?,
            project_id: ProjectId::parse(&text("project_id")?)?,
            project_ref: ProjectRef::parse(&text("project_ref")?)?,
            title: text("title")?,
            description: payload
                .get("description")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string),
            status: TaskStatus::parse(&text("status")?)?,
            priority: Priority::parse(&text("priority")?)?,
            created_at: Timestamp::parse_rfc3339(&text("created_at")?)?,
            updated_at: Timestamp::parse_rfc3339(&text("updated_at")?)?,
        })
    }
}

/// 业务对象 + 承载它的模型资产事实。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredTask {
    /// 模型资产身份。
    pub model_id: ModelId,
    /// 该视图来自哪一条确定修订。
    pub revision_id: RevisionId,
    /// 业务事实。
    pub task: Task,
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    fn sample() -> Task {
        Task::fresh(
            TaskId::assign(),
            ProjectId::new(EntityId::now_v7()),
            ProjectRef {
                model_id: ModelId::new(EntityId::now_v7()),
                revision_id: RevisionId::new(EntityId::now_v7()),
            },
            "收口 F7",
            None,
            Priority::High,
            Timestamp::now_utc(),
        )
    }

    /// payload 往返无损，且引用文本与结构载体的 pattern 同源。
    #[test]
    fn payload_round_trip_is_lossless() {
        let task = sample();
        let payload = task.to_payload();
        let back = Task::from_payload(&payload).expect("往返必须可还原");
        assert_eq!(back, task);
        // 引用文本必须是钉定形态，否则引擎 Reference 层扫不到候选。
        let text = payload["project_ref"].as_str().unwrap();
        assert_eq!(ProjectRef::parse(text).unwrap(), task.project_ref);
    }

    /// 未钉定引用必须被拒（§6.2「禁止自动选最新」在示例侧的对齐）。
    #[test]
    fn unpinned_reference_is_rejected() {
        for bad in [
            "model://0180f000-0000-7000-8000-000000000000",
            "model://0180f000-0000-7000-8000-000000000000?revision=latest",
            "project://0180f000-0000-7000-8000-000000000000?revision=0180f000-0000-7000-8000-000000000001",
            "0180f000-0000-7000-8000-000000000000",
        ] {
            assert!(
                ProjectRef::parse(bad).is_err(),
                "引用 `{bad}` 不具备可达判定所需的完整坐标，必须被拒"
            );
        }
    }

    /// 状态与优先级词表不得做大小写宽松归一（否则 §3.3 第 3 条形同虚设）。
    #[test]
    fn vocabulary_is_case_sensitive() {
        assert!(TaskStatus::parse("todo").is_err());
        assert!(TaskStatus::parse("BLOCKED").is_err());
        assert!(Priority::parse("high").is_err());
        assert_eq!(
            TaskStatus::parse("IN_PROGRESS").unwrap(),
            TaskStatus::InProgress
        );
        assert_eq!(TaskStatus::ALL.len(), 3);
    }
}
