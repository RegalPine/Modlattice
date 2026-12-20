//! 模板引擎抽象与 MiniJinja 适配器（ADR-008 Decision 1/2、PoC-04）。
//!
//! ## 关键约束
//!
//! - **确定性渲染**（ADR-008 Decision 1）：相同输入必须产生字节一致的输出。
//! - **引擎可替换**（ADR-008 Decision 2）：通过 [`TemplateEngine`] trait 抽象。
//! - **引擎无状态**：每次渲染创建独立上下文，不共享可变状态。
//! - **`keep_trailing_newline=true`**：保留模板末尾换行。
//! - **不转义**：生成代码不需要 HTML 转义。

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use minijinja::{Environment, Value};

/// 模板引擎 trait（ADR-008 Decision 2）。
///
/// 实现必须保证**确定性渲染**：相同输入字节一致输出。
pub trait TemplateEngine: Send + Sync {
    /// 注册一个模板。
    ///
    /// # Errors
    ///
    /// 模板语法错误时返回错误。
    fn add_template(&self, name: &str, source: &str) -> modlattice_kernel::DomainResult<()>;

    /// 渲染模板。
    ///
    /// `context` 使用 `BTreeMap` 保证确定性（有序容器）。
    ///
    /// # Errors
    ///
    /// 模板不存在或渲染失败时返回错误。
    fn render(
        &self,
        name: &str,
        context: &BTreeMap<String, serde_json::Value>,
    ) -> modlattice_kernel::DomainResult<String>;

    /// 检查模板是否存在。
    fn has_template(&self, name: &str) -> bool;

    /// 列出所有已注册的模板名。
    fn template_names(&self) -> Vec<String>;
}

/// MiniJinja 模板引擎适配器（PoC-04 选型结论）。
///
/// 配置：
/// - `keep_trailing_newline = true`
/// - 不转义（`auto_escape = None`）
pub struct MiniJinjaEngine {
    env: Arc<RwLock<Environment<'static>>>,
}

impl MiniJinjaEngine {
    /// 创建新的 MiniJinja 引擎。
    pub fn new() -> Self {
        let mut env = Environment::new();
        env.set_keep_trailing_newline(true);
        // 不转义：生成代码不需要 HTML 转义
        env.set_auto_escape_callback(|_| minijinja::AutoEscape::None);
        Self {
            env: Arc::new(RwLock::new(env)),
        }
    }
}

impl Default for MiniJinjaEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TemplateEngine for MiniJinjaEngine {
    fn add_template(&self, name: &str, source: &str) -> modlattice_kernel::DomainResult<()> {
        let mut env = self.env.write().map_err(|_| {
            crate::error::GenerationFailure::TemplateRender
                .error("MiniJinjaEngine", "lock poisoned")
        })?;
        env.add_template_owned(name.to_owned(), source.to_owned())
            .map_err(|e| {
                crate::error::GenerationFailure::TemplateRender.error(
                    "MiniJinjaEngine",
                    format!("failed to add template '{name}': {e}"),
                )
            })
    }

    fn render(
        &self,
        name: &str,
        context: &BTreeMap<String, serde_json::Value>,
    ) -> modlattice_kernel::DomainResult<String> {
        let env = self.env.read().map_err(|_| {
            crate::error::GenerationFailure::TemplateRender
                .error("MiniJinjaEngine", "lock poisoned")
        })?;
        let tmpl = env.get_template(name).map_err(|e| {
            crate::error::GenerationFailure::TemplateRender.error(
                "MiniJinjaEngine",
                format!("template '{name}' not found: {e}"),
            )
        })?;

        // 将 serde_json::Value 转换为 minijinja::Value
        let ctx_value = Value::from_serialize(context);
        tmpl.render(ctx_value).map_err(|e| {
            crate::error::GenerationFailure::TemplateRender.error(
                "MiniJinjaEngine",
                format!("render failed for '{name}': {e}"),
            )
        })
    }

    fn has_template(&self, name: &str) -> bool {
        let Ok(env) = self.env.read() else {
            return false;
        };
        env.get_template(name).is_ok()
    }

    fn template_names(&self) -> Vec<String> {
        let Ok(env) = self.env.read() else {
            return Vec::new();
        };
        env.templates()
            .map(|(name, _tmpl)| name.to_string())
            .collect()
    }
}

/// 模板上下文（有序容器，保证确定性）。
pub type TemplateContext = BTreeMap<String, serde_json::Value>;

/// 创建空的模板上下文。
pub fn empty_context() -> TemplateContext {
    BTreeMap::new()
}

/// 向上下文添加字符串值。
pub fn ctx_str(ctx: &mut TemplateContext, key: impl Into<String>, value: impl Into<String>) {
    ctx.insert(key.into(), serde_json::Value::String(value.into()));
}

/// 向上下文添加 JSON 值。
pub fn ctx_value(ctx: &mut TemplateContext, key: impl Into<String>, value: serde_json::Value) {
    ctx.insert(key.into(), value);
}

/// 模板引用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateReference {
    /// 引用 ID。
    pub ref_id: String,
    /// 模板路径。
    pub template_path: String,
}

/// 模板注册表（管理所有可用模板）。
pub struct TemplateRegistry {
    templates: Vec<TemplateReference>,
}

impl TemplateRegistry {
    /// 创建空注册表。
    pub fn new() -> Self {
        Self {
            templates: Vec::new(),
        }
    }

    /// 注册模板引用。
    pub fn register(&mut self, reference: TemplateReference) {
        self.templates.push(reference);
    }

    /// 查找模板引用。
    pub fn find(&self, ref_id: &str) -> Option<&TemplateReference> {
        self.templates.iter().find(|t| t.ref_id == ref_id)
    }

    /// 列出所有模板引用。
    pub fn all_refs(&self) -> &[TemplateReference] {
        &self.templates
    }

    /// 模板数量。
    pub fn len(&self) -> usize {
        self.templates.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.templates.is_empty()
    }
}

impl Default for TemplateRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 模板验证器。
pub struct TemplateValidator;

impl TemplateValidator {
    /// 验证模板引用一致性（Mapping 中引用的模板必须在 Registry 中存在）。
    pub fn validate_references(
        template_refs: &[String],
        registry: &TemplateRegistry,
    ) -> Vec<String> {
        let mut missing = Vec::new();
        for r in template_refs {
            if registry.find(r).is_none() {
                missing.push(r.clone());
            }
        }
        missing
    }

    /// 验证模板语法（尝试加载到引擎中）。
    pub fn validate_syntax(
        engine: &dyn TemplateEngine,
        name: &str,
        source: &str,
    ) -> Result<(), String> {
        engine
            .add_template(name, source)
            .map_err(|e| format!("template '{name}' syntax error: {e}"))
    }
}

/// 路径解析器（5 种命名策略 + 安全校验）。
pub struct PathResolver;

/// 命名策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamingStrategy {
    /// 保持原名。
    KeepOriginal,
    /// kebab-case。
    KebabCase,
    /// snake_case。
    SnakeCase,
    /// PascalCase。
    PascalCase,
    /// camelCase。
    CamelCase,
}

impl PathResolver {
    /// 应用命名策略。
    pub fn apply_strategy(name: &str, strategy: NamingStrategy) -> String {
        match strategy {
            NamingStrategy::KeepOriginal => name.to_string(),
            NamingStrategy::KebabCase => name
                .chars()
                .map(|c| {
                    if c.is_uppercase() {
                        format!("-{}", c.to_lowercase())
                    } else {
                        c.to_string()
                    }
                })
                .collect::<String>()
                .trim_start_matches('-')
                .to_string(),
            NamingStrategy::SnakeCase => name
                .chars()
                .map(|c| {
                    if c.is_uppercase() {
                        format!("_{}", c.to_lowercase())
                    } else {
                        c.to_string()
                    }
                })
                .collect::<String>()
                .trim_start_matches('_')
                .to_string(),
            NamingStrategy::PascalCase => {
                let mut result = String::new();
                let mut capitalize_next = true;
                for c in name.chars() {
                    if c == '-' || c == '_' {
                        capitalize_next = true;
                    } else if capitalize_next {
                        result.push(c.to_uppercase().next().unwrap_or(c));
                        capitalize_next = false;
                    } else {
                        result.push(c);
                    }
                }
                result
            }
            NamingStrategy::CamelCase => {
                let pascal = Self::apply_strategy(name, NamingStrategy::PascalCase);
                let mut chars = pascal.chars();
                match chars.next() {
                    Some(first) => {
                        let lower = first.to_lowercase().to_string();
                        lower + chars.as_str()
                    }
                    None => String::new(),
                }
            }
        }
    }

    /// 安全校验：拒绝路径穿越。
    pub fn validate_safety(path: &str) -> Result<(), String> {
        if path.is_empty() {
            return Err("empty path".into());
        }
        if path.starts_with('/') {
            return Err("absolute path not allowed".into());
        }
        if path.contains("..") {
            return Err("path traversal not allowed".into());
        }
        Ok(())
    }

    /// 解析目标路径（策略 + 安全校验）。
    pub fn resolve(base: &str, name: &str, strategy: NamingStrategy) -> Result<String, String> {
        let resolved_name = Self::apply_strategy(name, strategy);
        let full_path = format!("{base}/{resolved_name}");
        Self::validate_safety(&full_path)?;
        Ok(full_path)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn minijinja_basic_render() {
        let engine = MiniJinjaEngine::new();
        engine.add_template("hello", "Hello, {{ name }}!").unwrap();
        let mut ctx = empty_context();
        ctx_str(&mut ctx, "name", "World");
        let result = engine.render("hello", &ctx).unwrap();
        assert_eq!(result, "Hello, World!");
    }

    #[test]
    fn deterministic_render() {
        // ADR-008 Decision 1: 相同输入字节一致输出
        let engine = MiniJinjaEngine::new();
        engine.add_template("det", "{{ a }}-{{ b }}").unwrap();
        let mut ctx = empty_context();
        ctx_str(&mut ctx, "a", "X");
        ctx_str(&mut ctx, "b", "Y");
        let r1 = engine.render("det", &ctx).unwrap();
        let r2 = engine.render("det", &ctx).unwrap();
        assert_eq!(r1, r2);
    }

    #[test]
    fn keep_trailing_newline() {
        let engine = MiniJinjaEngine::new();
        engine.add_template("nl", "line\n").unwrap();
        let ctx = empty_context();
        let result = engine.render("nl", &ctx).unwrap();
        assert_eq!(result, "line\n");
    }

    #[test]
    fn no_html_escape() {
        let engine = MiniJinjaEngine::new();
        engine.add_template("esc", "{{ val }}").unwrap();
        let mut ctx = empty_context();
        ctx_str(&mut ctx, "val", "<div>test</div>");
        let result = engine.render("esc", &ctx).unwrap();
        // 不转义
        assert_eq!(result, "<div>test</div>");
    }

    #[test]
    fn missing_template_error() {
        let engine = MiniJinjaEngine::new();
        let ctx = empty_context();
        assert!(engine.render("nonexistent", &ctx).is_err());
    }

    #[test]
    fn invalid_template_syntax() {
        let engine = MiniJinjaEngine::new();
        assert!(engine.add_template("bad", "{{ unclosed").is_err());
    }

    #[test]
    fn has_template_and_names() {
        let engine = MiniJinjaEngine::new();
        engine.add_template("a", "A").unwrap();
        engine.add_template("b", "B").unwrap();
        assert!(engine.has_template("a"));
        assert!(engine.has_template("b"));
        assert!(!engine.has_template("c"));
        let names = engine.template_names();
        assert_eq!(names.len(), 2);
    }

    #[test]
    fn trait_is_object_safe() {
        let engine: Box<dyn TemplateEngine> = Box::new(MiniJinjaEngine::new());
        engine.add_template("t", "content").unwrap();
        assert!(engine.has_template("t"));
    }

    #[test]
    fn json_context_values() {
        let engine = MiniJinjaEngine::new();
        engine.add_template("json", "{{ items | length }}").unwrap();
        let mut ctx = empty_context();
        ctx_value(&mut ctx, "items", serde_json::json!(["a", "b", "c"]));
        let result = engine.render("json", &ctx).unwrap();
        assert_eq!(result, "3");
    }
}
