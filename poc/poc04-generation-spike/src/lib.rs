//! POC-04 预研 spike：模型 → 工程产物的**生成前置机制**可行性（ARCH-015 §10）。
//!
//! 范围纪律（IMPL-01 §10.2 / 计划 §C1）：本 crate **不实现生成引擎**，只做三件事——
//! 1. 证明候选模板引擎（minijinja / handlebars / tera）可产出**确定性字节**（同输入必同输出）；
//! 2. 解析 Generation Manifest（声明「用哪个模板产出哪个文件、归谁所有」）；
//! 3. Dry Run：渲染到内存并给出计划，**零副作用**（不落盘、不触碰用户文件）。
//!
//! 引擎经 [`TemplateEngine`] trait 封装，三者可互换——刻意不在此固化选型（ADR-008 保持 PROPOSED）。

use poc01_domain_core::error::{DomainError, ErrorCategory};
use serde::Deserialize;
use std::collections::BTreeMap;

/// 模板渲染上下文：只用有序容器（`BTreeMap`）+ JSON 值，避免哈希序影响输出字节。
pub type Context = serde_json::Map<String, serde_json::Value>;

/// 模板引擎抽象（可替换点，呼应 R-009 不焊死选型）。
pub trait TemplateEngine {
    /// 引擎名，用于选型矩阵与日志。
    fn name(&self) -> &'static str;
    /// 以 `template` 源码 + `ctx` 渲染到字符串。实现必须无隐式状态、不读文件系统。
    fn render(&self, template: &str, ctx: &Context) -> Result<String, DomainError>;
}

/// handlebars 实现：需注册 `join` 风格逻辑，故用 `{{#each}}` + `@last` 表达。
pub struct HandlebarsEngine(handlebars::Handlebars<'static>);

impl TemplateEngine for HandlebarsEngine {
    fn name(&self) -> &'static str {
        "handlebars"
    }

    fn render(&self, template: &str, ctx: &Context) -> Result<String, DomainError> {
        self.0
            .render_template(template, ctx)
            .map_err(|e| render_err("handlebars", e))
    }
}

impl Default for HandlebarsEngine {
    fn default() -> Self {
        let mut hb = handlebars::Handlebars::new();
        // 关闭 HTML 转义：生成的是源码而非 HTML，默认转义会破坏 `<`/`&`。
        hb.register_escape_fn(handlebars::no_escape);
        Self(hb)
    }
}

/// minijinja 实现：每次渲染新建 env（无跨次状态），确保确定性。
pub struct MiniJinjaEngine;

impl TemplateEngine for MiniJinjaEngine {
    fn name(&self) -> &'static str {
        "minijinja"
    }

    fn render(&self, template: &str, ctx: &Context) -> Result<String, DomainError> {
        // 每次新建 Environment：无跨次缓存/状态，输出仅由 (template, ctx) 决定。
        let mut env = minijinja::Environment::new();
        // minijinja 默认沿用 Python Jinja 行为，吃掉模板末尾换行（POC-04 实测差异，
        // 见报告 §4.3）；生成源码产物时必须保留行尾，否则产物不满足 POSIX 文本约定。
        env.set_keep_trailing_newline(true);
        env.render_named_str(
            "<inline>",
            template,
            minijinja::value::Value::from_serialize(ctx),
        )
        .map_err(|e| render_err("minijinja", e))
    }
}

/// tera 实现：用 `Tera::default()`（零模板源）避免 `Tera::new(glob)` 触碰文件系统。
pub struct TeraEngine;

impl TemplateEngine for TeraEngine {
    fn name(&self) -> &'static str {
        "tera"
    }

    fn render(&self, template: &str, ctx: &Context) -> Result<String, DomainError> {
        // Tera::default() 不加载任何文件源（`Tera::new(glob)` 才会触碰文件系统）。
        let mut tera = tera::Tera::default();
        let mut terms = BTreeMap::new();
        for (k, v) in ctx {
            terms.insert(k.clone(), v.clone());
        }
        let ctx = tera::Context::from_serialize(terms).map_err(|e| render_err("tera", e))?;
        tera.render_str(template, &ctx)
            .map_err(|e| render_err("tera", e))
    }
}

fn render_err(engine: &str, e: impl std::fmt::Display) -> DomainError {
    DomainError::new(
        ErrorCategory::Dependency,
        "TEMPLATE_RENDER_FAILED",
        format!("{engine} 渲染失败: {e}"),
    )
}

/// Generation Manifest：声明产出物（阶段 0 最小形状，字段对齐 ARCH-015 §10.2 语义）。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub manifest_version: u32,
    /// 产出清单。
    pub outputs: Vec<OutputSpec>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputSpec {
    /// 模板标识（PoC 内即模板源码本身；阶段 4 改为包内路径）。
    pub template: String,
    /// 目标相对路径（Dry Run 阶段仅用于计划展示，绝不写盘）。
    pub target: String,
    /// 文件所有权：`USER_OWNED` 的产出必须跳过（R-006 缓解方向）。
    pub ownership: Ownership,
    /// 该产出的上下文补丁，覆盖模型派生上下文。
    #[serde(default)]
    pub context: Context,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Ownership {
    Generated,
    UserOwned,
}

impl Manifest {
    /// 解析并校验 Manifest。非法输入映射为 Validation，携带可定位 path。
    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        let m: Manifest = serde_json::from_str(raw).map_err(|e| {
            DomainError::new(ErrorCategory::Validation, "MANIFEST_INVALID", e.to_string())
                .with_path("manifest")
        })?;
        if m.manifest_version == 0 {
            return Err(DomainError::new(
                ErrorCategory::Validation,
                "MANIFEST_VERSION_UNSUPPORTED",
                "manifest_version 必须 >= 1",
            ));
        }
        if m.outputs.is_empty() {
            return Err(DomainError::new(
                ErrorCategory::Validation,
                "MANIFEST_EMPTY",
                "Manifest 未声明任何产出",
            )
            .with_path("outputs"));
        }
        for (i, o) in m.outputs.iter().enumerate() {
            if o.target.starts_with('/') || o.target.contains("..") {
                // 越界目标在 Dry Run 阶段即拒绝（与 POC-06 路径逃逸结论一致）。
                return Err(DomainError::new(
                    ErrorCategory::Validation,
                    "MANIFEST_TARGET_ESCAPE",
                    format!("产出目标必须为工程内相对路径: {}", o.target),
                )
                .with_path(format!("outputs[{i}].target")));
            }
        }
        Ok(m)
    }
}

/// Dry Run 计划项：内存产物 + 内容摘要，无任何副作用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedOutput {
    pub target: String,
    pub content: String,
    pub content_hash: String,
    /// `USER_OWNED` → true：计划阶段就标记为跳过，不生成内容。
    pub skipped: bool,
}

/// 生成计划（不落盘）。`base` 为模型派生的公共上下文。
pub fn dry_run(
    engine: &dyn TemplateEngine,
    manifest: &Manifest,
    base: &Context,
) -> Result<Vec<PlannedOutput>, DomainError> {
    let mut plan = Vec::with_capacity(manifest.outputs.len());
    for (i, o) in manifest.outputs.iter().enumerate() {
        if o.ownership == Ownership::UserOwned {
            plan.push(PlannedOutput {
                target: o.target.clone(),
                content: String::new(),
                content_hash: String::new(),
                skipped: true,
            });
            continue;
        }
        let mut ctx = base.clone();
        for (k, v) in &o.context {
            ctx.insert(k.clone(), v.clone());
        }
        let content = engine
            .render(&o.template, &ctx)
            .map_err(|e| e.with_path(format!("outputs[{i}].template")))?;
        plan.push(PlannedOutput {
            target: o.target.clone(),
            content_hash: poc03_hash(&content),
            content,
            skipped: false,
        });
    }
    Ok(plan)
}

/// 内容摘要直接复用 POC-03 端口层的共用实现（同一算法贯穿身份/存储/生成证据）。
pub fn poc03_hash(content: &str) -> String {
    poc03_repo_port::sha256_hex(content)
}
