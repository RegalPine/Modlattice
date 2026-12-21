//! Prototype Manifest 解析与验证（MLT-08-02 全篇、ARCH-008 §4.2/§9）。
//!
//! ## 职责
//!
//! - 定义 [`PrototypeManifest`] 标准结构（11 顶层字段 + 扩展命名空间）。
//! - [`ManifestVersion`] 与 [`PrototypeVersion`] 分离（§4.4）。
//! - YAML 解析（[`ManifestParser`]，`serde_yaml` + `deny_unknown_fields`）。
//! - 字段验证（[`ManifestValidator`]）：路径安全（§9.3）、循环依赖（§8.7）、
//!   版本格式、扩展命名空间。
//! - 安全约束：解析阶段**不执行脚本**（§14）。
//!
//! ## 关键约束
//!
//! - **路径穿越拒绝**（§9.3）：资产路径必须相对于 Prototype 根目录。
//! - **循环依赖失败**（§8.7）：依赖图有环时验证必须失败。
//! - **UNKNOWN ≠ COMPATIBLE**（§7.5）：由 assets 模块保证，Manifest 层传递。
//! - **Manifest Version ≠ Prototype Version**（§4.4）。

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::assets::{
    CompatibilityResult, DependencyDefinition, DependencyType, ModelCompatibility,
    TechnologyProfile, VersionConstraint,
};
use crate::category::PrototypeCategory;
use crate::composition::DependencyGraph;
use crate::error::PrototypeFailure;
use crate::identity::version::PrototypeVersion;
use crate::lifecycle::PrototypeLifecycleStatus;

// ─── Manifest Version ────────────────────────────────────────────────────────

/// Manifest 结构契约版本（MLT-08-02 §4.4）。
///
/// 与 [`PrototypeVersion`] 分离：Manifest 升级不导致 Prototype 业务版本升级。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestVersion {
    /// 主版本（不兼容变化）。
    pub major: u32,
    /// 次版本（向后兼容扩展）。
    pub minor: u32,
}

impl ManifestVersion {
    /// 创建新版本。
    pub fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }

    /// 解析 `"1.0"` 形式。
    ///
    /// # Errors
    ///
    /// 格式不合法时返回 `ManifestInvalid` 错误。
    pub fn parse(s: &str) -> modlattice_kernel::DomainResult<Self> {
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 2 {
            return Err(PrototypeFailure::ManifestInvalid.error(
                "ManifestVersion",
                format!("expected 'MAJOR.MINOR', got '{s}'"),
            ));
        }
        let major = parts[0].parse::<u32>().map_err(|_| {
            PrototypeFailure::ManifestInvalid
                .error("ManifestVersion", format!("invalid major: {}", parts[0]))
        })?;
        let minor = parts[1].parse::<u32>().map_err(|_| {
            PrototypeFailure::ManifestInvalid
                .error("ManifestVersion", format!("invalid minor: {}", parts[1]))
        })?;
        Ok(Self { major, minor })
    }

    /// 文本表示。
    pub fn as_str(&self) -> String {
        format!("{}.{}", self.major, self.minor)
    }

    /// 当前支持的最大 Manifest 版本。
    pub fn current() -> Self {
        Self::new(1, 0)
    }
}

// ─── 顶层结构 ────────────────────────────────────────────────────────────────

/// Prototype Manifest（MLT-08-02 §3，11 顶层字段 + 扩展）。
///
/// 标准文件名 `prototype.yaml`（§2.4）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PrototypeManifest {
    /// Manifest 格式版本（必需）。
    pub manifest_version: String,
    /// 原型身份和基本信息（必需）。
    pub prototype: ManifestPrototypeSection,
    /// 发布者信息（必需）。
    pub publisher: PublisherInfo,
    /// 描述和标签（必需）。
    pub metadata: ManifestMetadata,
    /// 技术栈配置（必需）。
    pub technology: ManifestTechnology,
    /// 模型兼容性（必需）。
    pub compatibility: ManifestCompatibility,
    /// 原型依赖（可选）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<ManifestDependency>,
    /// 资产入口（必需）。
    pub assets: ManifestAssets,
    /// 生成能力声明（必需）。
    pub generation: ManifestGeneration,
    /// 验证配置（必需）。
    pub validation: ManifestValidation,
    /// 生命周期信息（必需）。
    pub lifecycle: ManifestLifecycle,
    /// 扩展命名空间（可选，§13）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extensions: BTreeMap<String, ExtensionNamespace>,
}

impl PrototypeManifest {
    /// 解析后的 Manifest 版本。
    pub fn parsed_manifest_version(&self) -> modlattice_kernel::DomainResult<ManifestVersion> {
        ManifestVersion::parse(&self.manifest_version)
    }

    /// Prototype 版本。
    pub fn prototype_version(&self) -> modlattice_kernel::DomainResult<PrototypeVersion> {
        PrototypeVersion::parse(&self.prototype.version)
    }
}

// ─── 子结构 ──────────────────────────────────────────────────────────────────

/// Manifest 中的 Prototype 身份段（§4）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManifestPrototypeSection {
    /// Prototype ID（反向域名形式，§4.1）。
    pub id: String,
    /// 显示名称（§4.2）。
    pub name: String,
    /// 版本号（SemVer，§4.3）。
    pub version: String,
    /// 描述。
    pub description: String,
    /// 分类（受控词表，§5.2）。
    pub category: String,
}

/// 发布者信息（§4.6）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PublisherInfo {
    /// 发布者 ID（反向域名形式）。
    pub id: String,
    /// 显示名称。
    pub name: String,
}

/// 元数据（§5）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManifestMetadata {
    /// 标签（搜索用，§5.3）。
    #[serde(default)]
    pub tags: Vec<String>,
    /// 许可证（§5.4）。
    pub license: String,
}

/// Manifest 中的技术栈段（§6）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManifestTechnology {
    /// 技术配置名（如 `java-spring-boot`）。
    pub profile: String,
    /// 主语言。§6.2 允许一个 Prototype 同时声明多门语言，完整清单见 [`Self::toolchain`]。
    pub language: TechnologyItem,
    /// 运行时。
    pub runtime: Option<TechnologyItem>,
    /// 框架列表。
    #[serde(default)]
    pub frameworks: Vec<TechnologyItem>,
    /// 构建工具。
    pub build: Option<BuildItem>,
    /// 全量技术项清单（§6.2 八类分类 + §6.3 项结构）。
    ///
    /// `language` / `runtime` / `frameworks` / `build` 是单槽位的便捷入口，只能表达
    /// 「一门语言 + 一个运行时」；多语言工程（如 Rust 后端 + TypeScript 前端）必须走
    /// 本字段，否则第二门语言无处安放（历史缺陷）。
    #[serde(default)]
    pub toolchain: Vec<TechnologyItem>,
}

/// 技术项（§6.3）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TechnologyItem {
    /// 名称。
    pub name: String,
    /// 版本约束（文本形式，解析为 [`VersionConstraint`]）。
    pub version: String,
    /// 技术分类（§6.2 八类词表，文本形式）。
    ///
    /// 缺省表示未分类；一旦填写就必须落在 [`TechnologyRole`] 词表内，否则验证报错。
    #[serde(default)]
    pub role: Option<String>,
    /// 可选性（§6.3 Optionality）。
    ///
    /// 规范只点名该维度而未给出取值词表，故本字段只承载声明不作词表校验。
    #[serde(default)]
    pub optionality: Option<String>,
    /// 兼容性说明（§6.3 Compatibility Notes）。
    #[serde(default)]
    pub compatibility_notes: Option<String>,
}

/// 构建工具项（§6.3）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct BuildItem {
    /// 工具名。
    pub tool: String,
    /// 版本约束。
    pub version: String,
}

/// Manifest 中的兼容性段（§7）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManifestCompatibility {
    /// 支持的模型层（§7.3，首期 4 个）。
    pub model_layers: Vec<String>,
    /// Schema 要求（§7.4）。
    #[serde(default)]
    pub schema_requirements: Vec<ManifestSchemaRequirement>,
    /// 模型类型。
    #[serde(default)]
    pub model_types: Vec<String>,
}

/// Manifest 中的 Schema 要求（§7.4）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManifestSchemaRequirement {
    /// Schema ID。
    pub schema_id: String,
    /// 版本约束。
    pub version_constraint: String,
}

/// Manifest 中的依赖项（§8）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManifestDependency {
    /// 依赖 ID。
    pub id: String,
    /// 依赖类型（§8.1，5 种）。
    pub r#type: String,
    /// 目标 Prototype ID。
    pub target: String,
    /// 版本约束。
    pub version: String,
    /// 是否可选。
    #[serde(default)]
    pub optional: bool,
    /// 作用域。
    #[serde(default = "default_scope")]
    pub scope: String,
}

fn default_scope() -> String {
    "runtime".to_string()
}

/// Manifest 中的资产入口（§9）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManifestAssets {
    /// 映射目录。
    #[serde(default)]
    pub mappings: Option<String>,
    /// 模板目录。
    #[serde(default)]
    pub templates: Option<String>,
    /// 结构目录。
    #[serde(default)]
    pub structures: Option<String>,
    /// 规则目录。
    #[serde(default)]
    pub rules: Option<String>,
    /// 配置目录。
    #[serde(default)]
    pub profiles: Option<String>,
    /// 文档目录。
    #[serde(default)]
    pub documentation: Option<String>,
    /// Schema 目录。
    #[serde(default)]
    pub schemas: Option<String>,
}

/// Manifest 中的生成能力声明（§10）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManifestGeneration {
    /// 生成规则入口文件。
    pub entrypoint: String,
    /// 支持的能力列表（§10.2）。
    #[serde(default)]
    pub capabilities: Vec<String>,
}

/// MLT-08-02 §10.2 生成能力词表（平台侧唯一权威定义）。
///
/// 历史缺陷：`capabilities` 只是 `Vec<String>` 透传，谁都能写任意能力名，
/// 「声明的能力」与「实现的能力」无法对齐（§10.4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationCapability {
    /// 工程生成。
    ProjectGeneration,
    /// 增量生成。
    IncrementalGeneration,
    /// 工程结构生成。
    ProjectStructureGeneration,
    /// 源码生成。
    SourceCodeGeneration,
    /// 配置生成。
    ConfigurationGeneration,
    /// 文档生成。
    DocumentationGeneration,
    /// 测试骨架生成。
    TestScaffolding,
    /// 构建配置生成。
    BuildConfigurationGeneration,
}

impl GenerationCapability {
    /// 全部词表取值。
    pub const ALL: &'static [Self] = &[
        Self::ProjectGeneration,
        Self::IncrementalGeneration,
        Self::ProjectStructureGeneration,
        Self::SourceCodeGeneration,
        Self::ConfigurationGeneration,
        Self::DocumentationGeneration,
        Self::TestScaffolding,
        Self::BuildConfigurationGeneration,
    ];

    /// 规范中的文本形式。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ProjectGeneration => "project-generation",
            Self::IncrementalGeneration => "incremental-generation",
            Self::ProjectStructureGeneration => "project-structure-generation",
            Self::SourceCodeGeneration => "source-code-generation",
            Self::ConfigurationGeneration => "configuration-generation",
            Self::DocumentationGeneration => "documentation-generation",
            Self::TestScaffolding => "test-scaffolding",
            Self::BuildConfigurationGeneration => "build-configuration-generation",
        }
    }

    /// 由文本解析词表取值。
    pub fn parse(input: &str) -> Option<Self> {
        let normalized = input.trim().to_lowercase().replace(' ', "-");
        Self::ALL.iter().copied().find(|c| c.as_str() == normalized)
    }
}

/// MLT-08-02 §6.2 技术分类词表（8 类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TechnologyRole {
    /// 编程语言。
    Language,
    /// 运行时。
    Runtime,
    /// 框架。
    Framework,
    /// 构建工具。
    BuildTool,
    /// 包管理器。
    PackageManager,
    /// 数据库。
    Database,
    /// UI 框架。
    UiFramework,
    /// 部署形态。
    Deployment,
}

impl TechnologyRole {
    /// 全部词表取值。
    pub const ALL: &'static [Self] = &[
        Self::Language,
        Self::Runtime,
        Self::Framework,
        Self::BuildTool,
        Self::PackageManager,
        Self::Database,
        Self::UiFramework,
        Self::Deployment,
    ];

    /// kebab-case 文本形式（与表内 “Build Tool” / “UI Framework” 同名，仅分隔符不同）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Language => "language",
            Self::Runtime => "runtime",
            Self::Framework => "framework",
            Self::BuildTool => "build-tool",
            Self::PackageManager => "package-manager",
            Self::Database => "database",
            Self::UiFramework => "ui-framework",
            Self::Deployment => "deployment",
        }
    }

    /// 由文本解析：大小写不敏感，空格与连字符等价（`Build Tool` == `build-tool`）。
    pub fn parse(input: &str) -> Option<Self> {
        let normalized = input.trim().to_lowercase().replace(' ', "-");
        Self::ALL.iter().copied().find(|r| r.as_str() == normalized)
    }
}

/// Manifest 中的验证配置（§11）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManifestValidation {
    /// 验证规则目录。
    #[serde(default)]
    pub rules: Option<String>,
    /// 必需检查项（§11.2）。
    #[serde(default)]
    pub required_checks: Vec<String>,
}

/// Manifest 中的生命周期信息（§12）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManifestLifecycle {
    /// 生命周期状态。
    pub status: String,
}

/// 扩展命名空间（§13.1）。
///
/// 扩展必须使用唯一命名空间（如 `io.example.organization`），不得改变标准字段语义。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionNamespace {
    /// 扩展内容（自由结构，以 JSON Value 承载）。
    #[serde(flatten)]
    pub content: serde_json::Value,
}

// ─── 解析器 ──────────────────────────────────────────────────────────────────

/// Manifest 解析器（MLT-08-02 §3.3/§14）。
///
/// 使用 `serde_yaml` 解析 YAML，`deny_unknown_fields` 拒绝未知字段。
/// **解析阶段不执行任何脚本**（§14 第 4 条）。
pub struct ManifestParser;

impl ManifestParser {
    /// 从 YAML 文本解析 Manifest。
    ///
    /// # Errors
    ///
    /// YAML 语法错误、字段缺失、未知字段均返回 `ManifestInvalid`。
    pub fn parse_yaml(input: &str) -> modlattice_kernel::DomainResult<PrototypeManifest> {
        serde_yaml::from_str(input).map_err(|e| {
            PrototypeFailure::ManifestInvalid
                .error("ManifestParser", format!("YAML parse error: {e}"))
        })
    }

    /// 从文件路径解析 Manifest。
    ///
    /// # Errors
    ///
    /// 文件不存在或 YAML 解析失败时返回错误。
    pub fn parse_file(path: &Path) -> modlattice_kernel::DomainResult<PrototypeManifest> {
        let content = std::fs::read_to_string(path).map_err(|e| {
            PrototypeFailure::ManifestInvalid.error(
                "ManifestParser",
                format!("failed to read {}: {e}", path.display()),
            )
        })?;
        Self::parse_yaml(&content)
    }

    /// 从 JSON 文本解析（交换格式，§2.4）。
    pub fn parse_json(input: &str) -> modlattice_kernel::DomainResult<PrototypeManifest> {
        serde_json::from_str(input).map_err(|e| {
            PrototypeFailure::ManifestInvalid
                .error("ManifestParser", format!("JSON parse error: {e}"))
        })
    }
}

// ─── 验证器 ──────────────────────────────────────────────────────────────────

/// Manifest 验证器（MLT-08-02 §3.3/§9.3/§14）。
///
/// 执行多层验证：字段完整性、版本格式、路径安全、扩展命名空间、依赖环检测。
pub struct ManifestValidator;

/// 验证结果。
#[derive(Debug)]
pub struct ValidationReport {
    /// 是否通过所有验证。
    pub is_valid: bool,
    /// 诊断信息。
    pub diagnostics: Vec<ValidationDiagnostic>,
}

/// 单条诊断。
#[derive(Debug)]
pub struct ValidationDiagnostic {
    /// 严重级别。
    pub severity: DiagnosticSeverity,
    /// 字段路径（如 `$.technology.language`）。
    pub path: String,
    /// 诊断消息。
    pub message: String,
}

/// 诊断严重级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    /// 错误（必须修复）。
    Error,
    /// 警告（建议修复）。
    Warning,
}

impl ManifestValidator {
    /// 验证 Manifest 的完整性与安全性。
    pub fn validate(manifest: &PrototypeManifest) -> ValidationReport {
        let mut diagnostics = Vec::new();

        // 1. Manifest 版本验证
        Self::validate_manifest_version(manifest, &mut diagnostics);
        // 2. Prototype 身份验证
        Self::validate_prototype_identity(manifest, &mut diagnostics);
        // 3. 发布者验证
        Self::validate_publisher(manifest, &mut diagnostics);
        // 4. 技术栈验证
        Self::validate_technology(manifest, &mut diagnostics);
        // 5. 兼容性验证
        Self::validate_compatibility(manifest, &mut diagnostics);
        // 6. 资产路径安全验证（§9.3）
        Self::validate_asset_paths(manifest, &mut diagnostics);
        // 7. 依赖验证（§8.7 循环依赖）
        Self::validate_dependencies(manifest, &mut diagnostics);
        // 8. 生命周期验证
        Self::validate_lifecycle(manifest, &mut diagnostics);
        // 9. 生成能力声明验证（§10.1 入口 + §10.2 词表）
        Self::validate_generation(manifest, &mut diagnostics);
        // 10. 扩展命名空间验证（§13）
        Self::validate_extensions(manifest, &mut diagnostics);

        let is_valid = !diagnostics
            .iter()
            .any(|d| d.severity == DiagnosticSeverity::Error);
        ValidationReport {
            is_valid,
            diagnostics,
        }
    }

    fn validate_manifest_version(
        manifest: &PrototypeManifest,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        if manifest.manifest_version.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.manifestVersion".into(),
                message: "manifestVersion is required".into(),
            });
            return;
        }
        if ManifestVersion::parse(&manifest.manifest_version).is_err() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.manifestVersion".into(),
                message: format!(
                    "invalid manifestVersion '{}', expected 'MAJOR.MINOR'",
                    manifest.manifest_version
                ),
            });
        }
    }

    fn validate_prototype_identity(
        manifest: &PrototypeManifest,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        let proto = &manifest.prototype;
        if proto.id.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.prototype.id".into(),
                message: "prototype.id is required".into(),
            });
        }
        if proto.name.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.prototype.name".into(),
                message: "prototype.name is required".into(),
            });
        }
        if PrototypeVersion::parse(&proto.version).is_err() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.prototype.version".into(),
                message: format!("invalid version '{}', expected SemVer", proto.version),
            });
        }
        if proto.category.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.prototype.category".into(),
                message: "prototype.category is required".into(),
            });
        }
    }

    fn validate_publisher(
        manifest: &PrototypeManifest,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        if manifest.publisher.id.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.publisher.id".into(),
                message: "publisher.id is required".into(),
            });
        }
        if manifest.publisher.name.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.publisher.name".into(),
                message: "publisher.name is required".into(),
            });
        }
    }

    fn validate_technology(
        manifest: &PrototypeManifest,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        let tech = &manifest.technology;
        if tech.profile.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.technology.profile".into(),
                message: "technology.profile is required".into(),
            });
        }
        if tech.language.name.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.technology.language.name".into(),
                message: "technology.language.name is required".into(),
            });
        }
        if tech.language.version.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.technology.language.version".into(),
                message: "technology.language.version is required".into(),
            });
        } else {
            Self::check_version_constraint(
                &tech.language.version,
                "$.technology.language.version",
                diagnostics,
            );
        }
        Self::check_technology_item(&tech.language, "$.technology.language", diagnostics);
        if let Some(runtime) = &tech.runtime {
            Self::check_technology_item(runtime, "$.technology.runtime", diagnostics);
        }
        for (idx, framework) in tech.frameworks.iter().enumerate() {
            Self::check_technology_item(
                framework,
                &format!("$.technology.frameworks[{idx}]"),
                diagnostics,
            );
        }
        // §6.2 多语言清单：单槽位表达不了的技术项走 toolchain，同样必须可验证。
        for (idx, item) in tech.toolchain.iter().enumerate() {
            Self::check_technology_item(
                item,
                &format!("$.technology.toolchain[{idx}]"),
                diagnostics,
            );
        }
        if let Some(build) = &tech.build {
            if build.tool.is_empty() {
                diagnostics.push(ValidationDiagnostic {
                    severity: DiagnosticSeverity::Error,
                    path: "$.technology.build.tool".into(),
                    message: "technology.build.tool is required".into(),
                });
            }
            if !build.version.is_empty() {
                Self::check_version_constraint(
                    &build.version,
                    "$.technology.build.version",
                    diagnostics,
                );
            }
        }
    }

    /// 单个技术项校验（MLT-08-02 §6.2 分类词表 + §6.3 项结构）。
    ///
    /// `name` 非空（§6.3）；`role` 一旦填写就必须落在八类词表内——否则“技术分类”
    /// 这个维度形同可任意填的注释，下游无法按语言/运行时/数据库做差异化处理。
    /// `version` 的 §6.4 写法校验由 [`Self::check_version_constraint`] 负责。
    fn check_technology_item(
        item: &TechnologyItem,
        base: &str,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        if item.name.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: format!("{base}.name"),
                message: "technology item name is required (MLT-08-02 §6.3)".into(),
            });
        }
        if item.version.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: format!("{base}.version"),
                message: "technology item version constraint is required (MLT-08-02 §6.3)".into(),
            });
        } else {
            Self::check_version_constraint(&item.version, &format!("{base}.version"), diagnostics);
        }
        if let Some(role) = item.role.as_deref()
            && TechnologyRole::parse(role).is_none()
        {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: format!("{base}.role"),
                message: format!(
                    "技术分类 '{role}' 不在 MLT-08-02 §6.2 词表内（可接受：{}）",
                    Self::role_vocabulary_text()
                ),
            });
        }
    }

    /// §6.4 版本约束写法校验：必须能解析为五种形态之一。
    fn check_version_constraint(
        text: &str,
        path: &str,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        if let Err(err) = VersionConstraint::parse(text) {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: path.into(),
                message: format!("MLT-08-02 §6.4 版本约束不合法：{}", err.message),
            });
        }
    }

    /// §6.2 技术分类词表提示文本。
    fn role_vocabulary_text() -> String {
        TechnologyRole::ALL
            .iter()
            .copied()
            .map(TechnologyRole::as_str)
            .collect::<Vec<_>>()
            .join(" | ")
    }

    /// 生成声明校验（MLT-08-02 §10.1 入口 + §10.2 能力词表）。
    ///
    /// 历史缺陷：`generation.capabilities` 只是 `Vec<String>` 透传，谁都能写任意
    /// 能力名并一路进入报告，导致「声明的能力」与「实现的能力」无法对齐（§10.4）。
    /// 本方法把词表收回平台侧，业务工工程不得再自己维护一份。
    fn validate_generation(
        manifest: &PrototypeManifest,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        if manifest.generation.entrypoint.is_empty() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.generation.entrypoint".into(),
                message: "generation.entrypoint is required (MLT-08-02 §10.1)".into(),
            });
        }
        let mut seen: Vec<&str> = Vec::new();
        for capability in &manifest.generation.capabilities {
            if GenerationCapability::parse(capability).is_none() {
                diagnostics.push(ValidationDiagnostic {
                    severity: DiagnosticSeverity::Error,
                    path: "$.generation.capabilities".into(),
                    message: format!(
                        "生成能力 '{capability}' 不在 MLT-08-02 §10.2 词表内（可接受：{}）",
                        Self::capability_vocabulary_text()
                    ),
                });
            }
            if seen.contains(&capability.as_str()) {
                diagnostics.push(ValidationDiagnostic {
                    severity: DiagnosticSeverity::Warning,
                    path: "$.generation.capabilities".into(),
                    message: format!("duplicate capability '{capability}'"),
                });
            } else {
                seen.push(capability.as_str());
            }
        }
    }

    /// §10.2 能力词表提示文本。
    fn capability_vocabulary_text() -> String {
        GenerationCapability::ALL
            .iter()
            .copied()
            .map(GenerationCapability::as_str)
            .collect::<Vec<_>>()
            .join(" | ")
    }

    fn validate_compatibility(
        manifest: &PrototypeManifest,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        let compat = &manifest.compatibility;
        // §7.3 首期支持 4 个模型层
        let valid_layers = ["requirement", "domain", "software", "implementation"];
        for layer in &compat.model_layers {
            if !valid_layers.contains(&layer.as_str()) {
                diagnostics.push(ValidationDiagnostic {
                    severity: DiagnosticSeverity::Warning,
                    path: "$.compatibility.modelLayers".into(),
                    message: format!("unknown model layer '{layer}'"),
                });
            }
        }
    }

    /// 资产路径安全验证（MLT-08-02 §9.3）。
    ///
    /// 所有路径必须相对于 Prototype 根目录，不允许路径穿越。
    fn validate_asset_paths(
        manifest: &PrototypeManifest,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        let paths_to_check: Vec<(&str, Option<&String>)> = vec![
            ("$.assets.mappings", manifest.assets.mappings.as_ref()),
            ("$.assets.templates", manifest.assets.templates.as_ref()),
            ("$.assets.structures", manifest.assets.structures.as_ref()),
            ("$.assets.rules", manifest.assets.rules.as_ref()),
            ("$.assets.profiles", manifest.assets.profiles.as_ref()),
            (
                "$.assets.documentation",
                manifest.assets.documentation.as_ref(),
            ),
            ("$.assets.schemas", manifest.assets.schemas.as_ref()),
            (
                "$.generation.entrypoint",
                Some(&manifest.generation.entrypoint),
            ),
        ];

        for (json_path, value) in paths_to_check {
            if let Some(path_str) = value
                && !Self::is_safe_path(path_str)
            {
                diagnostics.push(ValidationDiagnostic {
                    severity: DiagnosticSeverity::Error,
                    path: json_path.into(),
                    message: format!(
                        "path traversal detected: '{path_str}' (must be relative, no '..')"
                    ),
                });
            }
        }
    }

    /// 路径安全检查（§9.3）：不允许 `..`、绝对路径、空路径。
    fn is_safe_path(path: &str) -> bool {
        if path.is_empty() {
            return false;
        }
        // 拒绝绝对路径
        if path.starts_with('/') || path.starts_with('\\') {
            return false;
        }
        // 拒绝 Windows 绝对路径
        if path.len() >= 2 && path.as_bytes()[1] == b':' {
            return false;
        }
        // 拒绝路径穿越
        let normalized = path.replace('\\', "/");
        for segment in normalized.split('/') {
            if segment == ".." {
                return false;
            }
        }
        true
    }

    /// 依赖验证（§8.7 循环依赖必须导致验证失败）。
    fn validate_dependencies(
        manifest: &PrototypeManifest,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        if manifest.dependencies.is_empty() {
            return;
        }

        // 构建依赖图
        let mut graph = DependencyGraph::new();
        let self_id = &manifest.prototype.id;
        graph.add_node(self_id.as_str());

        for dep in &manifest.dependencies {
            if dep.id.is_empty() {
                diagnostics.push(ValidationDiagnostic {
                    severity: DiagnosticSeverity::Error,
                    path: "$.dependencies[].id".into(),
                    message: "dependency.id is required".into(),
                });
            }
            if dep.target.is_empty() {
                diagnostics.push(ValidationDiagnostic {
                    severity: DiagnosticSeverity::Error,
                    path: "$.dependencies[].target".into(),
                    message: "dependency.target is required".into(),
                });
            }
            // §8.1 依赖类型词表：不在表内必须报错，不得静默当 Required 处理。
            if DependencyType::parse(&dep.r#type).is_none() {
                diagnostics.push(ValidationDiagnostic {
                    severity: DiagnosticSeverity::Error,
                    path: "$.dependencies[].type".into(),
                    message: format!(
                        "依赖类型 '{}' 不在 MLT-08-02 §8.1 词表内（可接受：{}）",
                        dep.r#type,
                        DependencyType::ALL
                            .iter()
                            .copied()
                            .map(DependencyType::as_str)
                            .collect::<Vec<_>>()
                            .join(" | ")
                    ),
                });
            }
            if dep.version.is_empty() {
                diagnostics.push(ValidationDiagnostic {
                    severity: DiagnosticSeverity::Error,
                    path: "$.dependencies[].version".into(),
                    message: "dependency.version constraint is required (MLT-08-02 §8.2)".into(),
                });
            } else {
                Self::check_version_constraint(
                    &dep.version,
                    "$.dependencies[].version",
                    diagnostics,
                );
            }
            graph.add_edge(self_id.as_str(), dep.target.as_str());
        }

        // §8.7 循环依赖必须导致验证失败
        if let Some(cycle) = graph.detect_cycle() {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Error,
                path: "$.dependencies".into(),
                message: format!(
                    "circular dependency detected (MLT-08-02 §8.7): {}",
                    cycle.join(" → ")
                ),
            });
        }
    }

    fn validate_lifecycle(
        manifest: &PrototypeManifest,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        let status = &manifest.lifecycle.status;
        // 尝试解析为已知的生命周期状态
        let known = [
            "draft",
            "validating",
            "validated",
            "published",
            "deprecated",
            "retired",
        ];
        if !known.contains(&status.as_str()) {
            diagnostics.push(ValidationDiagnostic {
                severity: DiagnosticSeverity::Warning,
                path: "$.lifecycle.status".into(),
                message: format!("unknown lifecycle status '{status}'"),
            });
        }
    }

    /// 扩展命名空间验证（§13.2）。
    ///
    /// 扩展必须使用唯一命名空间（反向域名形式），不得覆盖核心字段。
    fn validate_extensions(
        manifest: &PrototypeManifest,
        diagnostics: &mut Vec<ValidationDiagnostic>,
    ) {
        for ns_key in manifest.extensions.keys() {
            // 扩展命名空间应包含至少一个 `.`（反向域名形式）
            if !ns_key.contains('.') {
                diagnostics.push(ValidationDiagnostic {
                    severity: DiagnosticSeverity::Warning,
                    path: "$.extensions".into(),
                    message: format!(
                        "extension namespace '{ns_key}' should use reverse domain form (e.g. io.example.org)"
                    ),
                });
            }
        }
    }
}

// ─── 转换辅助 ────────────────────────────────────────────────────────────────

impl PrototypeManifest {
    /// 将 Manifest 中的技术栈转换为领域 [`TechnologyProfile`]。
    ///
    /// 版本约束走 [`VersionConstraint::parse`]（§6.4 五种形态），不再无条件包成
    /// `Exact`——历史缺陷会把 `">=1.0.0"` 变成 `Exact(">=1.0.0")`，既不是精确版本
    /// 又把约束口径带给了下游比较逻辑。
    ///
    /// §6.2 允许一个 Prototype 声明多门语言，而 [`TechnologyProfile`] 的
    /// `language/runtime/framework` 是单槽位；因此 `toolchain` 全量清单与多余的
    /// frameworks / build 版本按 `<分类>/<名称>` 折叠进 `additional`，不丢信息。
    ///
    /// # Errors
    ///
    /// 任一已填写的版本约束写法不合法时返回 `ManifestInvalid`。
    pub fn to_technology_profile(&self) -> modlattice_kernel::DomainResult<TechnologyProfile> {
        let tech = &self.technology;
        let mut additional = BTreeMap::new();

        for item in &tech.toolchain {
            let constraint = VersionConstraint::parse(&item.version)?;
            let role = item.role.as_deref().map(|r| {
                TechnologyRole::parse(r).map_or_else(
                    || r.trim().to_lowercase(),
                    |parsed| parsed.as_str().to_string(),
                )
            });
            let key = match role {
                Some(role) => format!("{role}/{}", item.name),
                None => format!("toolchain/{}", item.name),
            };
            additional.insert(key.clone(), constraint.to_text());
            if let Some(optionality) = &item.optionality {
                additional.insert(format!("{key}!optionality"), optionality.clone());
            }
            if let Some(notes) = &item.compatibility_notes {
                additional.insert(format!("{key}!compatibility"), notes.clone());
            }
        }
        for framework in tech.frameworks.iter().skip(1) {
            let constraint = VersionConstraint::parse(&framework.version)?;
            additional.insert(
                format!("framework/{}", framework.name),
                constraint.to_text(),
            );
        }
        if let Some(build) = &tech.build
            && !build.version.is_empty()
        {
            let constraint = VersionConstraint::parse(&build.version)?;
            additional.insert(format!("build/{}", build.tool), constraint.to_text());
        }

        Ok(TechnologyProfile {
            language: tech.language.name.clone(),
            language_version: VersionConstraint::parse(&tech.language.version)?,
            runtime: tech.runtime.as_ref().map(|r| r.name.clone()),
            runtime_version: tech
                .runtime
                .as_ref()
                .map(|r| VersionConstraint::parse(&r.version))
                .transpose()?,
            framework: tech.frameworks.first().map(|f| f.name.clone()),
            framework_version: tech
                .frameworks
                .first()
                .map(|f| VersionConstraint::parse(&f.version))
                .transpose()?,
            build_tool: tech.build.as_ref().map(|b| b.tool.clone()),
            additional,
        })
    }

    /// 将 Manifest 中的兼容性声明转换为领域 [`ModelCompatibility`]。
    ///
    /// # Errors
    ///
    /// Schema 版本约束写法不合法时返回 `ManifestInvalid`。
    pub fn to_model_compatibility(&self) -> modlattice_kernel::DomainResult<ModelCompatibility> {
        let mut schema_requirements =
            Vec::with_capacity(self.compatibility.schema_requirements.len());
        for sr in &self.compatibility.schema_requirements {
            schema_requirements.push(crate::assets::SchemaRequirement {
                schema_id: sr.schema_id.clone(),
                version_constraint: VersionConstraint::parse(&sr.version_constraint)?,
            });
        }
        Ok(ModelCompatibility {
            model_layers: self.compatibility.model_layers.clone(),
            model_types: self.compatibility.model_types.clone(),
            schema_requirements,
        })
    }

    /// 将 Manifest 中的依赖转换为领域 [`DependencyDefinition`]。
    ///
    /// # Errors
    ///
    /// 依赖类型不在 §8.1 词表内、或版本约束写法不合法时返回 `DependencyResolution`。
    /// 原先的 `_ => DependencyType::Required` 静默默认已删除：把未知类型当成必需依赖
    /// 会让本可跳过的可选资产变成硬失败，反之也一样。
    pub fn to_dependency_definitions(
        &self,
    ) -> modlattice_kernel::DomainResult<Vec<DependencyDefinition>> {
        self.dependencies
            .iter()
            .map(|d| {
                let dependency_type = DependencyType::parse(&d.r#type).ok_or_else(|| {
                    PrototypeFailure::DependencyResolution.error(
                        "to_dependency_definitions",
                        format!(
                            "依赖 '{}' 的类型 '{}' 不在 MLT-08-02 §8.1 词表内",
                            d.id, d.r#type
                        ),
                    )
                })?;
                Ok(DependencyDefinition {
                    prototype_id: d.target.clone(),
                    version_constraint: VersionConstraint::parse(&d.version)?,
                    dependency_type,
                    optional: d.optional,
                })
            })
            .collect()
    }

    /// 构建依赖图（用于环检测和拓扑排序）。
    pub fn build_dependency_graph(&self) -> DependencyGraph {
        let mut graph = DependencyGraph::new();
        graph.add_node(self.prototype.id.as_str());
        for dep in &self.dependencies {
            graph.add_edge(self.prototype.id.as_str(), dep.target.as_str());
        }
        graph
    }

    /// 解析生命周期状态。
    pub fn lifecycle_status(&self) -> Option<PrototypeLifecycleStatus> {
        match self.lifecycle.status.as_str() {
            "draft" => Some(PrototypeLifecycleStatus::Draft),
            "validating" => Some(PrototypeLifecycleStatus::Validating),
            "validated" => Some(PrototypeLifecycleStatus::Validated),
            "published" => Some(PrototypeLifecycleStatus::Published),
            "deprecated" => Some(PrototypeLifecycleStatus::Deprecated),
            "retired" => Some(PrototypeLifecycleStatus::Retired),
            _ => None,
        }
    }

    /// 解析分类（MLT-08-02 §5.2 命名 → [`PrototypeCategory`]）。
    ///
    /// 同时支持 MLT-08-02 §5.2 的 kebab-case 名称和 `PrototypeCategory::as_str()` 的
    /// SCREAMING_SNAKE_CASE 标识。
    pub fn prototype_category(&self) -> Option<PrototypeCategory> {
        let cat = &self.prototype.category;
        // 先尝试直接匹配 SCREAMING_SNAKE_CASE 标识
        if let Some(c) = PrototypeCategory::parse(cat) {
            return Some(c);
        }
        // 再匹配 MLT-08-02 §5.2 的 kebab-case 名称
        match cat.as_str() {
            "backend-service" => Some(PrototypeCategory::Service),
            "frontend-application" | "frontend" => Some(PrototypeCategory::Frontend),
            "web-application" | "application" => Some(PrototypeCategory::Application),
            "desktop-application" => Some(PrototypeCategory::Desktop),
            "cli-application" | "cli" => Some(PrototypeCategory::Cli),
            "library" => Some(PrototypeCategory::Library),
            "sdk" | "integration" => Some(PrototypeCategory::Integration),
            "mcp-server" => Some(PrototypeCategory::Service),
            "data-application" | "data-pipeline" => Some(PrototypeCategory::DataPipeline),
            "full-stack-application" => Some(PrototypeCategory::Application),
            _ => None,
        }
    }

    /// 检查兼容性结果（简化版：基于模型层匹配）。
    pub fn check_compatibility(&self, required_layers: &[&str]) -> CompatibilityResult {
        if self.compatibility.model_layers.is_empty() {
            return CompatibilityResult::Unknown;
        }
        let all_match = required_layers
            .iter()
            .all(|layer| self.compatibility.model_layers.iter().any(|l| l == layer));
        if all_match {
            CompatibilityResult::Compatible
        } else {
            CompatibilityResult::Incompatible
        }
    }
}

// ─── 测试 ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// 最小合法 Manifest YAML。
    fn minimal_yaml() -> &'static str {
        r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.test-proto"
  name: "Test Prototype"
  version: "1.0.0"
  description: "A test prototype"
  category: "backend-service"
publisher:
  id: "com.example"
  name: "Example Org"
metadata:
  tags:
    - test
  license: "Apache-2.0"
technology:
  profile: "rust-axum"
  language:
    name: "Rust"
    version: "1.75"
compatibility:
  modelLayers:
    - "implementation"
  schemaRequirements: []
  modelTypes: []
dependencies: []
assets:
  mappings: "mappings/"
  templates: "templates/"
generation:
  entrypoint: "generation/plan.yaml"
  capabilities:
    - "project-generation"
validation:
  requiredChecks:
    - "manifest"
lifecycle:
  status: "draft"
"#
    }

    #[test]
    fn parse_minimal_yaml() {
        let manifest = ManifestParser::parse_yaml(minimal_yaml()).unwrap();
        assert_eq!(manifest.manifest_version, "1.0");
        assert_eq!(manifest.prototype.id, "com.example.test-proto");
        assert_eq!(manifest.prototype.version, "1.0.0");
    }

    #[test]
    fn manifest_version_parse() {
        let v = ManifestVersion::parse("1.0").unwrap();
        assert_eq!(v.major, 1);
        assert_eq!(v.minor, 0);
        assert_eq!(v.as_str(), "1.0");
    }

    #[test]
    fn manifest_version_invalid() {
        assert!(ManifestVersion::parse("1").is_err());
        assert!(ManifestVersion::parse("1.0.0").is_err());
        assert!(ManifestVersion::parse("abc").is_err());
    }

    #[test]
    fn manifest_version_separate_from_prototype_version() {
        // §4.4: Manifest Version 与 Prototype Version 必须分离
        let manifest = ManifestParser::parse_yaml(minimal_yaml()).unwrap();
        let mv = manifest.parsed_manifest_version().unwrap();
        let pv = manifest.prototype_version().unwrap();
        assert_eq!(mv.as_str(), "1.0");
        assert_eq!(pv.as_str(), "1.0.0");
        // 两者是不同类型
        assert_ne!(mv.as_str(), pv.as_str());
    }

    #[test]
    fn unknown_fields_rejected() {
        // §3.3: 拒绝未知的关键字段
        let yaml = r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.test"
  name: "Test"
  version: "1.0.0"
  description: "desc"
  category: "library"
  unknownField: true
publisher:
  id: "com.example"
  name: "Org"
metadata:
  tags: []
  license: "MIT"
technology:
  profile: "test"
  language:
    name: "Rust"
    version: "1.0"
compatibility:
  modelLayers: []
assets:
generation:
  entrypoint: "gen.yaml"
validation:
lifecycle:
  status: "draft"
"#;
        let result = ManifestParser::parse_yaml(yaml);
        assert!(result.is_err(), "unknown fields should be rejected");
    }

    #[test]
    fn path_traversal_rejected() {
        // §9.3: 路径穿越拒绝
        assert!(!ManifestValidator::is_safe_path("../../../etc/passwd"));
        assert!(!ManifestValidator::is_safe_path("/absolute/path"));
        assert!(!ManifestValidator::is_safe_path(""));
        assert!(ManifestValidator::is_safe_path("mappings/"));
        assert!(ManifestValidator::is_safe_path("templates/src/main.rs"));
    }

    #[test]
    fn validate_path_traversal_in_assets() {
        let yaml = r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.test"
  name: "Test"
  version: "1.0.0"
  description: "desc"
  category: "library"
publisher:
  id: "com.example"
  name: "Org"
metadata:
  tags: []
  license: "MIT"
technology:
  profile: "test"
  language:
    name: "Rust"
    version: "1.0"
compatibility:
  modelLayers: []
assets:
  mappings: "../../../etc/passwd"
generation:
  entrypoint: "gen.yaml"
validation:
lifecycle:
  status: "draft"
"#;
        let manifest = ManifestParser::parse_yaml(yaml).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(!report.is_valid, "path traversal should fail validation");
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains("path traversal"))
        );
    }

    #[test]
    fn circular_dependency_detected() {
        // §8.7: 循环依赖必须导致验证失败
        let yaml = r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.a"
  name: "A"
  version: "1.0.0"
  description: "desc"
  category: "library"
publisher:
  id: "com.example"
  name: "Org"
metadata:
  tags: []
  license: "MIT"
technology:
  profile: "test"
  language:
    name: "Rust"
    version: "1.0"
compatibility:
  modelLayers: []
dependencies:
  - id: "dep-b"
    type: "prototype"
    target: "com.example.b"
    version: "1.0.0"
assets:
generation:
  entrypoint: "gen.yaml"
validation:
lifecycle:
  status: "draft"
"#;
        let manifest = ManifestParser::parse_yaml(yaml).unwrap();
        // 单条依赖不构成环
        let report = ManifestValidator::validate(&manifest);
        assert!(report.is_valid);

        // 构造环：A → B → A（通过直接构建图测试）
        let mut graph = DependencyGraph::new();
        graph.add_edge("com.example.a", "com.example.b");
        graph.add_edge("com.example.b", "com.example.a");
        assert!(graph.detect_cycle().is_some());
    }

    #[test]
    fn validate_valid_manifest() {
        let manifest = ManifestParser::parse_yaml(minimal_yaml()).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(
            report.is_valid,
            "valid manifest should pass: {:?}",
            report
                .diagnostics
                .iter()
                .map(|d| &d.message)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn to_technology_profile_conversion() {
        let manifest = ManifestParser::parse_yaml(minimal_yaml()).unwrap();
        let profile = manifest.to_technology_profile().unwrap();
        assert_eq!(profile.language, "Rust");
        assert_eq!(
            profile.language_version,
            VersionConstraint::Exact("1.75".into())
        );
        // 单槽位之外的技术项必须靠 toolchain 承载，否则 §6.2 多语言无处安放。
        assert!(profile.additional.is_empty());
    }

    #[test]
    fn to_technology_profile_keeps_min_constraint() {
        // §6.4：`>=` 写法不得被伪装成 Exact（历史缺陷）。
        let yaml = minimal_yaml().replace("version: \"1.75\"", "version: \">=1.75\"");
        let manifest = ManifestParser::parse_yaml(&yaml).unwrap();
        let profile = manifest.to_technology_profile().unwrap();
        assert_eq!(
            profile.language_version,
            VersionConstraint::Min("1.75".into())
        );
    }

    #[test]
    fn to_technology_profile_rejects_free_text_version() {
        let yaml = minimal_yaml().replace("version: \"1.75\"", "version: \"1.x\"");
        let manifest = ManifestParser::parse_yaml(&yaml).unwrap();
        let err = manifest
            .to_technology_profile()
            .expect_err("通配版本应被 §6.4 拒绝");
        assert!(
            err.message.contains("§6.4"),
            "错误应指明 §6.4 依据: {}",
            err.message
        );
    }

    #[test]
    fn toolchain_folds_into_additional() {
        let yaml = minimal_yaml().replace(
            r#"  language:
    name: "Rust"
    version: "1.75""#,
            r#"  language:
    name: "Rust"
    version: "1.75"
  toolchain:
    - name: "TypeScript"
      version: ">=5.6"
      role: "Language"
      optionality: "optional"
      compatibilityNotes: "仅前端需要""#,
        );
        let manifest = ManifestParser::parse_yaml(&yaml).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(
            report.is_valid,
            "合法 toolchain 不应报错: {:?}",
            report
                .diagnostics
                .iter()
                .map(|d| &d.message)
                .collect::<Vec<_>>()
        );
        let profile = manifest.to_technology_profile().unwrap();
        assert_eq!(profile.additional["language/TypeScript"], ">=5.6");
        assert_eq!(
            profile.additional["language/TypeScript!optionality"],
            "optional"
        );
        assert_eq!(
            profile.additional["language/TypeScript!compatibility"],
            "仅前端需要"
        );
    }

    #[test]
    fn unknown_technology_role_is_error() {
        let yaml = minimal_yaml().replace(
            r#"  language:
    name: "Rust"
    version: "1.75""#,
            r#"  language:
    name: "Rust"
    version: "1.75"
  toolchain:
    - name: "PostgreSQL"
      version: ">=14"
      role: "storage-engine""#,
        );
        let manifest = ManifestParser::parse_yaml(&yaml).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(!report.is_valid, "§6.2 词外 role 必须报 Error");
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.path.contains("toolchain[0].role") && d.message.contains("§6.2"))
        );
    }

    #[test]
    fn off_vocabulary_capability_is_error() {
        // §10.2：自造能力名不得进入平台（原先平台完全不校验）。
        let yaml = minimal_yaml().replace(
            "    - \"project-generation\"",
            "    - \"project-generation\"\n    - \"ai-code-autofix\"",
        );
        let manifest = ManifestParser::parse_yaml(&yaml).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(!report.is_valid, "词外能力必须报 Error");
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.path == "$.generation.capabilities" && d.message.contains("§10.2")),
            "应给出 §10.2 依据: {:?}",
            report
                .diagnostics
                .iter()
                .map(|d| &d.message)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn empty_generation_entrypoint_is_error() {
        let yaml = minimal_yaml().replace(
            "  entrypoint: \"generation/plan.yaml\"",
            "  entrypoint: \"\"",
        );
        let manifest = ManifestParser::parse_yaml(&yaml).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(!report.is_valid);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.path == "$.generation.entrypoint")
        );
    }

    #[test]
    fn off_vocabulary_dependency_type_is_error() {
        // §8.1：包管理器口径（required/optional）不是规范依赖类型。
        let yaml = minimal_yaml().replace(
            "dependencies: []",
            "dependencies:\n  - id: \"dep-b\"\n    type: \"required\"\n    target: \"com.example.b\"\n    version: \"1.0.0\"",
        );
        let manifest = ManifestParser::parse_yaml(&yaml).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(!report.is_valid, "§8.1 词外依赖类型必须报 Error");
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains("§8.1")),
            "应给出 §8.1 依据"
        );
        let err = manifest
            .to_dependency_definitions()
            .expect_err("转换侧同样不得静默默认");
        assert!(err.message.contains("§8.1"));
    }

    #[test]
    fn to_model_compatibility_conversion() {
        let manifest = ManifestParser::parse_yaml(minimal_yaml()).unwrap();
        let compat = manifest.to_model_compatibility().unwrap();
        assert_eq!(compat.model_layers, vec!["implementation"]);
    }

    #[test]
    fn lifecycle_status_parse() {
        let manifest = ManifestParser::parse_yaml(minimal_yaml()).unwrap();
        assert_eq!(
            manifest.lifecycle_status(),
            Some(PrototypeLifecycleStatus::Draft)
        );
    }

    #[test]
    fn category_parse() {
        let manifest = ManifestParser::parse_yaml(minimal_yaml()).unwrap();
        let cat = manifest.prototype_category();
        assert!(cat.is_some());
    }

    #[test]
    fn unknown_compatibility_not_compatible() {
        // §7.5: UNKNOWN ≠ COMPATIBLE
        let yaml = r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.test"
  name: "Test"
  version: "1.0.0"
  description: "desc"
  category: "library"
publisher:
  id: "com.example"
  name: "Org"
metadata:
  tags: []
  license: "MIT"
technology:
  profile: "test"
  language:
    name: "Rust"
    version: "1.0"
compatibility:
  modelLayers: []
assets:
generation:
  entrypoint: "gen.yaml"
validation:
lifecycle:
  status: "draft"
"#;
        let manifest = ManifestParser::parse_yaml(yaml).unwrap();
        let result = manifest.check_compatibility(&["implementation"]);
        // 空 model_layers → Unknown
        assert_eq!(result, CompatibilityResult::Unknown);
        assert!(!result.allows_generation());
    }

    #[test]
    fn extensions_with_namespace() {
        let yaml = r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.test"
  name: "Test"
  version: "1.0.0"
  description: "desc"
  category: "library"
publisher:
  id: "com.example"
  name: "Org"
metadata:
  tags: []
  license: "MIT"
technology:
  profile: "test"
  language:
    name: "Rust"
    version: "1.0"
compatibility:
  modelLayers: []
assets:
generation:
  entrypoint: "gen.yaml"
validation:
lifecycle:
  status: "draft"
extensions:
  io.example.custom:
    codingStandard: "standard-01"
"#;
        let manifest = ManifestParser::parse_yaml(yaml).unwrap();
        assert!(manifest.extensions.contains_key("io.example.custom"));
        let report = ManifestValidator::validate(&manifest);
        // io.example.custom 含有点，不应产生警告
        assert!(
            !report
                .diagnostics
                .iter()
                .any(|d| d.message.contains("extension namespace"))
        );
    }

    #[test]
    fn extension_without_dot_warns() {
        let yaml = r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.test"
  name: "Test"
  version: "1.0.0"
  description: "desc"
  category: "library"
publisher:
  id: "com.example"
  name: "Org"
metadata:
  tags: []
  license: "MIT"
technology:
  profile: "test"
  language:
    name: "Rust"
    version: "1.0"
compatibility:
  modelLayers: []
assets:
generation:
  entrypoint: "gen.yaml"
validation:
lifecycle:
  status: "draft"
extensions:
  simplekey:
    value: 42
"#;
        let manifest = ManifestParser::parse_yaml(yaml).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains("reverse domain form"))
        );
    }

    #[test]
    fn json_parse_round_trip() {
        let manifest = ManifestParser::parse_yaml(minimal_yaml()).unwrap();
        let json = serde_json::to_string_pretty(&manifest).unwrap();
        let manifest2 = ManifestParser::parse_json(&json).unwrap();
        assert_eq!(manifest, manifest2);
    }

    #[test]
    fn missing_required_field_fails() {
        let yaml = r#"
manifestVersion: "1.0"
prototype:
  id: ""
  name: "Test"
  version: "1.0.0"
  description: "desc"
  category: "library"
publisher:
  id: "com.example"
  name: "Org"
metadata:
  tags: []
  license: "MIT"
technology:
  profile: "test"
  language:
    name: "Rust"
    version: "1.0"
compatibility:
  modelLayers: []
assets:
generation:
  entrypoint: "gen.yaml"
validation:
lifecycle:
  status: "draft"
"#;
        let manifest = ManifestParser::parse_yaml(yaml).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(!report.is_valid);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.path.contains("prototype.id"))
        );
    }

    #[test]
    fn invalid_prototype_version_fails() {
        let yaml = r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.test"
  name: "Test"
  version: "not-a-version"
  description: "desc"
  category: "library"
publisher:
  id: "com.example"
  name: "Org"
metadata:
  tags: []
  license: "MIT"
technology:
  profile: "test"
  language:
    name: "Rust"
    version: "1.0"
compatibility:
  modelLayers: []
assets:
generation:
  entrypoint: "gen.yaml"
validation:
lifecycle:
  status: "draft"
"#;
        let manifest = ManifestParser::parse_yaml(yaml).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(!report.is_valid);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.path.contains("prototype.version"))
        );
    }

    #[test]
    fn dependency_graph_building() {
        let yaml = r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.a"
  name: "A"
  version: "1.0.0"
  description: "desc"
  category: "library"
publisher:
  id: "com.example"
  name: "Org"
metadata:
  tags: []
  license: "MIT"
technology:
  profile: "test"
  language:
    name: "Rust"
    version: "1.0"
compatibility:
  modelLayers: []
dependencies:
  - id: "dep-b"
    type: "prototype"
    target: "com.example.b"
    version: "1.0.0"
  - id: "dep-c"
    type: "asset"
    target: "com.example.c"
    version: "2.0.0"
    optional: true
assets:
generation:
  entrypoint: "gen.yaml"
validation:
lifecycle:
  status: "draft"
"#;
        let manifest = ManifestParser::parse_yaml(yaml).unwrap();
        let graph = manifest.build_dependency_graph();
        assert_eq!(graph.node_count(), 3);
        assert_eq!(graph.edge_count(), 2);
        assert!(graph.detect_cycle().is_none());

        let deps = manifest.to_dependency_definitions().unwrap();
        assert_eq!(deps.len(), 2);
        assert_eq!(deps[0].prototype_id, "com.example.b");
        assert_eq!(deps[0].dependency_type, DependencyType::Prototype);
        assert!(deps[1].optional);
    }

    #[test]
    fn parse_does_not_execute_scripts() {
        // §14 第 4 条：禁止在解析阶段执行脚本
        // YAML 中的脚本式内容应被当作纯文本，不执行
        let yaml = r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.test"
  name: "Test"
  version: "1.0.0"
  description: "desc with {{template}} and ${var}"
  category: "library"
publisher:
  id: "com.example"
  name: "Org"
metadata:
  tags: []
  license: "MIT"
technology:
  profile: "test"
  language:
    name: "Rust"
    version: "1.0"
compatibility:
  modelLayers: []
assets:
generation:
  entrypoint: "gen.yaml"
validation:
lifecycle:
  status: "draft"
"#;
        let manifest = ManifestParser::parse_yaml(yaml).unwrap();
        // 模板语法应被当作纯文本
        assert_eq!(
            manifest.prototype.description,
            "desc with {{template}} and ${var}"
        );
    }
}
