//! MCP Prompts 模块（ARCH-014 §6.5）。
//!
//! 提供工作流引导提示词模板，帮助 Agent 按正确流程操作：
//! - 需求分析工作流
//! - 领域建模工作流
//! - 模型验证工作流
//! - Prototype 选择工作流
//! - 工程生成工作流

use serde::{Deserialize, Serialize};

/// Prompt 定义。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptDefinition {
    /// Prompt 名称（唯一标识）。
    pub name: String,
    /// 人类可读描述。
    pub description: String,
    /// 参数列表。
    pub arguments: Vec<PromptArgument>,
    /// 消息模板。
    pub messages: Vec<PromptMessage>,
}

/// Prompt 参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptArgument {
    /// 参数名。
    pub name: String,
    /// 描述。
    pub description: String,
    /// 是否必需。
    pub required: bool,
}

/// Prompt 消息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptMessage {
    /// 角色（user/assistant）。
    pub role: String,
    /// 内容。
    pub content: String,
}

/// Prompt 目录。
#[derive(Debug, Default)]
pub struct PromptCatalog {
    prompts: Vec<PromptDefinition>,
}

impl PromptCatalog {
    /// 创建包含所有内置 Prompt 的目录。
    #[must_use]
    pub fn with_builtins() -> Self {
        let mut catalog = Self::default();
        catalog.register(requirement_analysis_prompt());
        catalog.register(domain_modeling_prompt());
        catalog.register(model_validation_prompt());
        catalog.register(prototype_selection_prompt());
        catalog.register(engineering_generation_prompt());
        catalog
    }

    /// 注册一个 Prompt。
    pub fn register(&mut self, prompt: PromptDefinition) {
        self.prompts.push(prompt);
    }

    /// 列出所有 Prompt。
    #[must_use]
    pub fn list(&self) -> &[PromptDefinition] {
        &self.prompts
    }

    /// 按名称查找 Prompt。
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&PromptDefinition> {
        self.prompts.iter().find(|p| p.name == name)
    }
}

/// 需求分析工作流 Prompt。
fn requirement_analysis_prompt() -> PromptDefinition {
    PromptDefinition {
        name: "requirement-analysis".to_string(),
        description: "引导 Agent 进行需求分析：从用户描述中提取结构化需求、识别利益相关者、定义验收标准。".to_string(),
        arguments: vec![
            PromptArgument {
                name: "project_description".to_string(),
                description: "项目的自然语言描述".to_string(),
                required: true,
            },
        ],
        messages: vec![
            PromptMessage {
                role: "user".to_string(),
                content: "请分析以下项目需求，提取结构化需求项、识别利益相关者、定义验收标准：\n\n{{project_description}}".to_string(),
            },
        ],
    }
}

/// 领域建模工作流 Prompt。
fn domain_modeling_prompt() -> PromptDefinition {
    PromptDefinition {
        name: "domain-modeling".to_string(),
        description: "引导 Agent 进行领域建模：识别核心实体、关系、业务规则，生成领域模型。".to_string(),
        arguments: vec![
            PromptArgument {
                name: "requirements".to_string(),
                description: "结构化需求列表".to_string(),
                required: true,
            },
            PromptArgument {
                name: "schema_hint".to_string(),
                description: "可选的 Schema 类型提示".to_string(),
                required: false,
            },
        ],
        messages: vec![
            PromptMessage {
                role: "user".to_string(),
                content: "基于以下需求，识别核心领域实体、它们之间的关系、以及关键业务规则：\n\n{{requirements}}".to_string(),
            },
        ],
    }
}

/// 模型验证工作流 Prompt。
fn model_validation_prompt() -> PromptDefinition {
    PromptDefinition {
        name: "model-validation".to_string(),
        description: "引导 Agent 验证领域模型：检查 Schema 一致性、业务规则完整性、命名规范。".to_string(),
        arguments: vec![
            PromptArgument {
                name: "model_id".to_string(),
                description: "要验证的模型 ID".to_string(),
                required: true,
            },
        ],
        messages: vec![
            PromptMessage {
                role: "user".to_string(),
                content: "请验证模型 {{model_id}}：检查 Schema 一致性、业务规则完整性、命名规范，并给出改进建议。".to_string(),
            },
        ],
    }
}

/// Prototype 选择工作流 Prompt。
fn prototype_selection_prompt() -> PromptDefinition {
    PromptDefinition {
        name: "prototype-selection".to_string(),
        description: "引导 Agent 选择最佳 Prototype：根据项目需求、技术栈、性能要求匹配 Prototype。".to_string(),
        arguments: vec![
            PromptArgument {
                name: "project_requirements".to_string(),
                description: "项目需求摘要".to_string(),
                required: true,
            },
            PromptArgument {
                name: "constraints".to_string(),
                description: "技术约束（平台、性能等）".to_string(),
                required: false,
            },
        ],
        messages: vec![
            PromptMessage {
                role: "user".to_string(),
                content: "基于以下项目需求和约束，推荐最匹配的 Prototype 并说明理由：\n\n需求：{{project_requirements}}\n约束：{{constraints}}".to_string(),
            },
        ],
    }
}

/// 工程生成工作流 Prompt。
fn engineering_generation_prompt() -> PromptDefinition {
    PromptDefinition {
        name: "engineering-generation".to_string(),
        description: "引导 Agent 执行工程生成：验证前置条件、选择目标 Prototype、执行生成、审查结果。".to_string(),
        arguments: vec![
            PromptArgument {
                name: "project_id".to_string(),
                description: "目标项目 ID".to_string(),
                required: true,
            },
            PromptArgument {
                name: "prototype_id".to_string(),
                description: "目标 Prototype ID".to_string(),
                required: true,
            },
        ],
        messages: vec![
            PromptMessage {
                role: "user".to_string(),
                content: "为项目 {{project_id}} 执行工程生成，使用 Prototype {{prototype_id}}。请先验证所有前置条件，然后生成代码并报告结果。".to_string(),
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn builtin_catalog_has_five_prompts() {
        let catalog = PromptCatalog::with_builtins();
        assert_eq!(catalog.list().len(), 5);
    }

    #[test]
    fn builtin_prompts_have_unique_names() {
        let catalog = PromptCatalog::with_builtins();
        let names: Vec<&str> = catalog.list().iter().map(|p| p.name.as_str()).collect();
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(names.len(), unique.len());
    }

    #[test]
    fn get_prompt_by_name() {
        let catalog = PromptCatalog::with_builtins();
        let prompt = catalog.get("requirement-analysis");
        assert!(prompt.is_some());
        assert_eq!(prompt.unwrap().name, "requirement-analysis");
    }

    #[test]
    fn get_nonexistent_prompt_returns_none() {
        let catalog = PromptCatalog::with_builtins();
        assert!(catalog.get("nonexistent").is_none());
    }

    #[test]
    fn all_prompts_have_at_least_one_argument() {
        let catalog = PromptCatalog::with_builtins();
        for prompt in catalog.list() {
            assert!(
                !prompt.arguments.is_empty(),
                "Prompt '{}' has no arguments",
                prompt.name
            );
        }
    }

    #[test]
    fn all_prompts_have_at_least_one_message() {
        let catalog = PromptCatalog::with_builtins();
        for prompt in catalog.list() {
            assert!(
                !prompt.messages.is_empty(),
                "Prompt '{}' has no messages",
                prompt.name
            );
        }
    }
}
