//! 领域规则层（MLT-IMPL-08 §3.3 + §5 验证分层）。
//!
//! ## 为什么这些判定不放 JSON Schema
//!
//! §3.3 第 7 条本身就是一条要求：「领域规则不能仅依赖 JSON Schema 表达」。逐条看下来，
//! 结构载体（`schemas/*.schema.json`）能表达的只有形态——必填、类型、枚举、正则。剩下
//! 四类它在原理上就表达不了：
//!
//! | §3.3 | 判定 | 为什么 JSON Schema 不行 |
//! |---|---|---|
//! | 2 | Project 不存在时不得建 Task | 需要**跨模型**查询仓库事实 |
//! | 5 | 已归档 Project 不接纳新 Task | 需要**被引用对象**的当前状态 |
//! | 6 | 更新必须保留稳定身份 | 需要**前一分修订**才能判定 |
//! | — | `project_id` 与 `project_ref` 必须同属一项目 | 需要**跨字段一致性**（多依赖关系） |
//!
//! 空白标题（§3.3 第 4 条）也是同类问题：`minLength: 1` 放行 `"   "`。
//!
//! ## 六要素齐备
//!
//! 每条规则都以 [`ValidationRule`] 声明 Rule ID / Rule Type / Severity / Description /
//! Evaluation Strategy / Version（IMPL-05 §9.3），产出的 issue 带 `RuleIdentity`，
//! 因此结论可以反查「是哪条哪一版规则判的」——只有消息文本的断言无法做到这一点。
//!
//! ## Rule ID 的形态
//!
//! `RuleIdentity` 走 IMPL-05 的点分小写稳定键规则（只允许小写字母、数字与下划线），
//! 因此规则键是 `taskflow.task.*` 而不是 `TF-R-001` 这样的报告序号（该写法会被
//! [`modlattice_schema::RuleIdentity::new`] 直接拒绝）。§3.3 的条款号
//! 写在规则的 description 首段（`§3.3-N …`），报告与断言一律以「规则键 + 条款号」双轨
//! 呈现（见 [`rule_inventory`]），既不违反键规则，也不丢失与需求条的对账关系。

use std::collections::BTreeMap;

use modlattice_kernel::ProjectId;
use modlattice_schema::{
    EvaluationStrategy, RuleType, Severity, ValidationRule, ValidationRuleSet, rule_fn,
};

use crate::domain::identity::TaskId;
use crate::domain::task::{ProjectRef, TaskStatus};

/// 规则声明版本（§9.3 要求规则本身可版本化，改判定逻辑必须抬版本号）。
pub const RULE_VERSION: u32 = 1;

/// §3.3 第 1 条：Task 必须属于一个 Project。
pub const RULE_TASK_HAS_PROJECT: &str = "taskflow.task.has_project";
/// §3.3 第 2 条：Project 不存在时不得创建关联 Task（业务身份维度）。
pub const RULE_TASK_PROJECT_KNOWN: &str = "taskflow.task.project_known";
/// §3.3 第 3 条：Task 状态必须属于规定枚举。
pub const RULE_TASK_STATUS_ENUM: &str = "taskflow.task.status_enum";
/// §3.3 第 4 条：Task 标题不能为空（含全空白）。
pub const RULE_TASK_TITLE_NON_EMPTY: &str = "taskflow.task.title_non_empty";
/// §3.3 第 5 条：已归档 Project 不接受新的 Task。
pub const RULE_ARCHIVED_PROJECT_REJECTS_TASK: &str = "taskflow.task.archived_project";
/// §3.3 第 6 条：Task 更新必须保留稳定身份。
pub const RULE_TASK_IDENTITY_STABLE: &str = "taskflow.task.identity_stable";
/// §4.2 派生不变式：`project_id` 与 `project_ref` 必须指向同一个项目。
pub const RULE_TASK_PROJECT_BINDING_CONSISTENT: &str = "taskflow.task.project_binding";

/// 已知 Project 的事实快照（由应用服务从**真实仓库**读出，不是调用方自述）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectFact {
    /// 承载该项目的模型资产身份。
    pub model_id: modlattice_kernel::ModelId,
    /// 钉定的当前修订。
    pub revision_id: modlattice_kernel::RevisionId,
    /// 是否已归档。
    pub archived: bool,
}

/// 规则集的构造上下文。
///
/// 建成两种形态而不是一个可空结构体，是为了让「更新场景才知道要核对稳定身份」这件事
/// 出现在类型上：新建场景误用 [`RULE_TASK_IDENTITY_STABLE`] 会得到一条永远无法执行的规则，这里直接不给它。
#[derive(Debug, Clone)]
pub enum TaskRuleContext {
    /// 新建 Task：需要项目存在性与归档状态。
    Creation {
        /// 按业务 `project_id` 文本索引的已知项目事实。
        projects: BTreeMap<String, ProjectFact>,
    },
    /// 更新 Task：额外需要前一分修订的业务身份。
    Update {
        /// 按业务 `project_id` 文本索引的已知项目事实。
        projects: BTreeMap<String, ProjectFact>,
        /// 前一分修订里的 `task_id`（[`RULE_TASK_IDENTITY_STABLE`] 的比对基准）。
        prior_task_id: TaskId,
    },
}

impl TaskRuleContext {
    /// 查已知项目。
    #[must_use]
    pub fn project(&self, project_id: &str) -> Option<&ProjectFact> {
        match self {
            Self::Creation { projects } | Self::Update { projects, .. } => projects.get(project_id),
        }
    }

    /// 是否更新场景（[`RULE_ARCHIVED_PROJECT_REJECTS_TASK`] 只在新建时生效）。
    #[must_use]
    pub fn is_update(&self) -> bool {
        matches!(self, Self::Update { .. })
    }

    /// 前一分修订的业务身份（新建为 `None`）。
    #[must_use]
    pub fn prior_task_id(&self) -> Option<TaskId> {
        match self {
            Self::Creation { .. } => None,
            Self::Update { prior_task_id, .. } => Some(*prior_task_id),
        }
    }
}

/// 声明一条规则（六要素集中在此，避免调用点各写一套字面量）。
fn declare(
    rule_id: &str,
    rule_type: RuleType,
    severity: Severity,
    description: &str,
) -> modlattice_schema::SchemaResult<ValidationRule> {
    ValidationRule::new(
        rule_id,
        RULE_VERSION,
        rule_type,
        severity,
        description,
        // 收集全部问题而非命中即停：§11.3 GP-08 要求一次验证给出完整清单。
        EvaluationStrategy::CollectAll,
    )
}

/// 构造本场景适用的规则集（语义层 + 引用层）。
///
/// 引用可达性的**资产维度**由装配层注入的 `ReferenceResolver` 回答（见
/// `application::resolution::ModelCatalogReferenceResolver`），这里只登记**业务维度**
/// 的引用规则：[`RULE_TASK_PROJECT_KNOWN`] 判 `project_id` 是否对得上已知项目，两者互不替代。
pub fn task_rules(
    context: TaskRuleContext,
) -> Result<ValidationRuleSet, modlattice_kernel::DomainError> {
    let mut set = ValidationRuleSet::new();

    // —— 归属项目：Task 必须属于一个 Project ——
    let rule = declare(
        RULE_TASK_HAS_PROJECT,
        RuleType::DomainInvariant,
        Severity::Error,
        "§3.3-1 Task 必须属于一个 Project：project_id 必填且为合法业务身份文本",
    )?;
    let declared = rule.clone();
    set.register(rule_fn(rule, move |instance, path| {
        let Some(text) = instance
            .get("project_id")
            .and_then(serde_json::Value::as_str)
        else {
            return vec![declared.issue(
                "载荷缺少 project_id（§3.3 第 1 条：Task 必须属于一个 Project）",
                &format!("{path}.project_id"),
            )];
        };
        if text.trim().is_empty() {
            return vec![declared.issue(
                "project_id 为空白串，不构成有效归属",
                &format!("{path}.project_id"),
            )];
        }
        if ProjectId::parse(text).is_err() {
            return vec![declared.issue(
                format!("project_id `{text}` 不是合法的 Project 业务身份"),
                &format!("{path}.project_id"),
            )];
        }
        Vec::new()
    }))?;

    // —— 项目已知：Project 不存在时不得创建关联 Task ——
    let projects: BTreeMap<String, ProjectFact> = match &context {
        TaskRuleContext::Creation { projects } | TaskRuleContext::Update { projects, .. } => {
            projects.clone()
        }
    };
    // 已知集合需要同时服务于归属一致规则，因此在移入闭包前先取一份副本。
    let known_projects = projects.clone();
    let rule = declare(
        RULE_TASK_PROJECT_KNOWN,
        RuleType::Reference,
        Severity::Error,
        "§3.3-2 Project 不存在时不能创建关联 Task：project_id 必须命中本 Workspace 已知项目",
    )?;
    set.register(rule_fn(rule.clone(), move |instance, path| {
        let Some(text) = instance
            .get("project_id")
            .and_then(serde_json::Value::as_str)
        else {
            return Vec::new();
        };
        if known_projects.contains_key(text) {
            return Vec::new();
        }
        vec![rule.issue(
            format!("引用的 Project `{text}` 不存在（§3.3 第 2 条）"),
            &format!("{path}.project_id"),
        )]
    }))?;

    // —— 状态词表：状态必须属于规定枚举 ——
    let rule = declare(
        RULE_TASK_STATUS_ENUM,
        RuleType::ValueConstraint,
        Severity::Error,
        "§3.3-3 Task 状态必须属于 TODO/IN_PROGRESS/DONE",
    )?;
    set.register(rule_fn(rule.clone(), move |instance, path| {
        let Some(text) = instance.get("status").and_then(serde_json::Value::as_str) else {
            return Vec::new();
        };
        if TaskStatus::parse(text).is_ok() {
            return Vec::new();
        }
        vec![rule.issue(
            format!("status `{text}` 越出 §3.2 状态词表"),
            &format!("{path}.status"),
        )]
    }))?;

    // —— 标题非空：去空白后仍须有内容（结构层 minLength 挡不住全空白） ——
    let rule = declare(
        RULE_TASK_TITLE_NON_EMPTY,
        RuleType::ValueConstraint,
        Severity::Error,
        "§3.3-4 Task 标题不能为空：去首尾空白后仍须有内容",
    )?;
    set.register(rule_fn(rule.clone(), move |instance, path| {
        let Some(text) = instance.get("title").and_then(serde_json::Value::as_str) else {
            return Vec::new();
        };
        if !text.trim().is_empty() {
            return Vec::new();
        }
        vec![rule.issue(
            format!(
                "title 只含空白字符（长度 {}），§3.3 第 4 条要求非空标题",
                text.chars().count()
            ),
            &format!("{path}.title"),
        )]
    }))?;

    // —— 归档拒新：已归档 Project 不接受新 Task ——
    let archived_projects: BTreeMap<String, ProjectFact> = projects
        .iter()
        .filter(|(_, fact)| fact.archived)
        .map(|(key, fact)| (key.clone(), *fact))
        .collect();
    let reject_creation = !context.is_update();
    let rule = declare(
        RULE_ARCHIVED_PROJECT_REJECTS_TASK,
        RuleType::DomainInvariant,
        Severity::Error,
        "§3.3-5 已归档 Project 不接受新的 Task",
    )?;
    set.register(rule_fn(rule.clone(), move |instance, path| {
        // 更新场景不产生「新 Task」，本条不参与判定（不是跳过记录，而是不登记判定）。
        if !reject_creation {
            return Vec::new();
        }
        let Some(text) = instance
            .get("project_id")
            .and_then(serde_json::Value::as_str)
        else {
            return Vec::new();
        };
        if archived_projects.contains_key(text) {
            return vec![rule.issue(
                format!("Project `{text}` 已归档，§3.3 第 5 条不接受新 Task"),
                &format!("{path}.project_id"),
            )];
        }
        Vec::new()
    }))?;

    // —— 身份稳定：更新必须保留稳定身份 ——
    if let Some(prior) = context.prior_task_id() {
        let rule = declare(
            RULE_TASK_IDENTITY_STABLE,
            RuleType::DomainInvariant,
            Severity::Error,
            "§3.3-6 Task 更新必须保留稳定身份：新修订的 task_id 必须与前一分修订一致",
        )?;
        set.register(rule_fn(rule.clone(), move |instance, path| {
            let Some(text) = instance.get("task_id").and_then(serde_json::Value::as_str) else {
                return vec![rule.issue(
                    "更新载荷缺少 task_id，无法证明身份稳定",
                    &format!("{path}.task_id"),
                )];
            };
            if text == prior.to_text() {
                return Vec::new();
            }
            vec![rule.issue(
                format!(
                    "更新把业务身份从 {} 改成了 {text}，§3.3 第 6 条禁止",
                    prior.to_text()
                ),
                &format!("{path}.task_id"),
            )]
        }))?;
    }

    // —— 归属一致：业务归属与资产引用必须同属一个 Project ——
    let rule = declare(
        RULE_TASK_PROJECT_BINDING_CONSISTENT,
        RuleType::DomainInvariant,
        Severity::Error,
        "§4.2 派生：project_id 与 project_ref 必须指向同一个项目资产",
    )?;
    let binding = projects.clone();
    set.register(rule_fn(rule.clone(), move |instance, path| {
        let business = instance
            .get("project_id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        let Some(reference) = instance
            .get("project_ref")
            .and_then(serde_json::Value::as_str)
        else {
            return Vec::new();
        };
        let Ok(parsed) = ProjectRef::parse(reference) else {
            // 形态问题由结构层与引擎 Reference 层负责，本条不重复报。
            return Vec::new();
        };
        match binding.get(business) {
            // 业务身份本身未知时由 RULE_TASK_PROJECT_KNOWN 定性，这里不再叠加结论。
            None => Vec::new(),
            Some(fact) if fact.model_id != parsed.model_id => vec![rule.issue(
                format!(
                    "project_id `{business}` 绑定的资产是 {}，但 project_ref 指向 {}",
                    fact.model_id.to_text(),
                    parsed.model_id.to_text()
                ),
                &format!("{path}.project_ref"),
            )],
            Some(fact) if fact.revision_id != parsed.revision_id => vec![rule.issue(
                format!(
                    "project_ref 钉定的修订与该项目当前修订不符（期望 {}）",
                    fact.revision_id.to_text()
                ),
                &format!("{path}.project_ref"),
            )],
            Some(_) => Vec::new(),
        }
    }))?;

    Ok(set)
}

/// 供报告与断言使用的规则清单（Rule ID → §条款号 / 归属层）。
///
/// 三列并列是为了让「规则键」与「需求条款号」在报告里可以对上：规则键受点分小写
/// 约束（见模块头），条款号只出现在这里与规则描述中。
pub fn rule_inventory() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        (RULE_TASK_HAS_PROJECT, "§3.3-1", "SEMANTIC"),
        (RULE_TASK_PROJECT_KNOWN, "§3.3-2", "REFERENCE"),
        (RULE_TASK_STATUS_ENUM, "§3.3-3", "SEMANTIC"),
        (RULE_TASK_TITLE_NON_EMPTY, "§3.3-4", "SEMANTIC"),
        (RULE_ARCHIVED_PROJECT_REJECTS_TASK, "§3.3-5", "SEMANTIC"),
        (RULE_TASK_IDENTITY_STABLE, "§3.3-6", "SEMANTIC"),
        (RULE_TASK_PROJECT_BINDING_CONSISTENT, "§4.2", "SEMANTIC"),
    ]
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;
    use modlattice_schema::ValidationLayer;

    fn fact(archived: bool) -> ProjectFact {
        ProjectFact {
            model_id: modlattice_kernel::ModelId::new(EntityId::now_v7()),
            revision_id: modlattice_kernel::RevisionId::new(EntityId::now_v7()),
            archived,
        }
    }

    fn projects(archived: bool) -> BTreeMap<String, ProjectFact> {
        [(
            "0180f000-0000-7000-8000-000000000000".to_string(),
            fact(archived),
        )]
        .into_iter()
        .collect()
    }

    /// 七条规则全部可登记，且各归其层（项目已知落 Reference，其余落 Semantic）。
    #[test]
    fn all_rules_register_and_split_by_layer() {
        let set = task_rules(TaskRuleContext::Creation {
            projects: projects(false),
        })
        .expect("规则集必然可构造");
        let semantic = set.for_layer(ValidationLayer::Semantic);
        let reference = set.for_layer(ValidationLayer::Reference);
        let ids: Vec<&str> = semantic
            .iter()
            .map(|r| r.definition().rule_id())
            .chain(reference.iter().map(|r| r.definition().rule_id()))
            .collect();
        assert_eq!(ids.len(), 6, "新建场景登记 6 条（身份稳定属更新场景）");
        assert!(ids.contains(&RULE_TASK_HAS_PROJECT));
        assert!(ids.contains(&RULE_TASK_PROJECT_KNOWN));
        assert!(ids.contains(&RULE_TASK_PROJECT_BINDING_CONSISTENT));
        assert!(set.find(RULE_TASK_IDENTITY_STABLE).is_none());
    }

    /// 更新场景额外登记身份稳定规则，并且不再拒绝归档项目里的更新。
    #[test]
    fn update_context_adds_identity_rule() {
        let set = task_rules(TaskRuleContext::Update {
            projects: projects(true),
            prior_task_id: TaskId::assign(),
        })
        .unwrap();
        assert!(set.find(RULE_TASK_IDENTITY_STABLE).is_some());
        assert_eq!(set.len(), 7);
    }

    /// 规则声明必须带版本号（版本 0 的规则无法参与结论追溯）。
    #[test]
    fn every_rule_carries_a_positive_version() {
        let set = task_rules(TaskRuleContext::Creation {
            projects: projects(false),
        })
        .unwrap();
        for layer in [ValidationLayer::Semantic, ValidationLayer::Reference] {
            for implementation in set.for_layer(layer) {
                let definition = implementation.definition();
                assert_eq!(definition.version(), RULE_VERSION);
                assert!(!definition.rule_id().is_empty());
            }
        }
    }
}
