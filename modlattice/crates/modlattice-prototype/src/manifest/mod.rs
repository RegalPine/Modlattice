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
    CompatibilityResult, DependencyDefinition, ModelCompatibility, TechnologyProfile,
    VersionConstraint,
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
    /// 语言。
    pub language: TechnologyItem,
    /// 运行时。
    pub runtime: Option<TechnologyItem>,
    /// 框架列表。
    #[serde(default)]
    pub frameworks: Vec<TechnologyItem>,
    /// 构建工具。
    pub build: Option<BuildItem>,
}

/// 技术项（§6.3）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TechnologyItem {
    /// 名称。
    pub name: String,
    /// 版本约束（文本形式，解析为 [`VersionConstraint`]）。
    pub version: String,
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
        // 9. 扩展命名空间验证（§13）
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
        }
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
    pub fn to_technology_profile(&self) -> TechnologyProfile {
        let parse_constraint = |v: &str| -> VersionConstraint {
            // 简单文本 → VersionConstraint：首期按 Exact 处理
            VersionConstraint::Exact(v.to_string())
        };

        TechnologyProfile {
            language: self.technology.language.name.clone(),
            language_version: parse_constraint(&self.technology.language.version),
            runtime: self.technology.runtime.as_ref().map(|r| r.name.clone()),
            runtime_version: self
                .technology
                .runtime
                .as_ref()
                .map(|r| parse_constraint(&r.version)),
            framework: self.technology.frameworks.first().map(|f| f.name.clone()),
            framework_version: self
                .technology
                .frameworks
                .first()
                .map(|f| parse_constraint(&f.version)),
            build_tool: self.technology.build.as_ref().map(|b| b.tool.clone()),
            additional: BTreeMap::new(),
        }
    }

    /// 将 Manifest 中的兼容性声明转换为领域 [`ModelCompatibility`]。
    pub fn to_model_compatibility(&self) -> ModelCompatibility {
        ModelCompatibility {
            model_layers: self.compatibility.model_layers.clone(),
            model_types: self.compatibility.model_types.clone(),
            schema_requirements: self
                .compatibility
                .schema_requirements
                .iter()
                .map(|sr| crate::assets::SchemaRequirement {
                    schema_id: sr.schema_id.clone(),
                    version_constraint: VersionConstraint::Exact(sr.version_constraint.clone()),
                })
                .collect(),
        }
    }

    /// 将 Manifest 中的依赖转换为领域 [`DependencyDefinition`]。
    pub fn to_dependency_definitions(&self) -> Vec<DependencyDefinition> {
        self.dependencies
            .iter()
            .map(|d| DependencyDefinition {
                prototype_id: d.target.clone(),
                version_constraint: VersionConstraint::Exact(d.version.clone()),
                dependency_type: match d.r#type.as_str() {
                    "required" => crate::assets::DependencyType::Required,
                    "optional" => crate::assets::DependencyType::Optional,
                    "development" => crate::assets::DependencyType::Development,
                    "runtime" => crate::assets::DependencyType::Runtime,
                    "build" => crate::assets::DependencyType::Build,
                    _ => crate::assets::DependencyType::Required,
                },
                optional: d.optional,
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
    type: "required"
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
        let profile = manifest.to_technology_profile();
        assert_eq!(profile.language, "Rust");
    }

    #[test]
    fn to_model_compatibility_conversion() {
        let manifest = ManifestParser::parse_yaml(minimal_yaml()).unwrap();
        let compat = manifest.to_model_compatibility();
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
    type: "required"
    target: "com.example.b"
    version: "1.0.0"
  - id: "dep-c"
    type: "optional"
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

        let deps = manifest.to_dependency_definitions();
        assert_eq!(deps.len(), 2);
        assert_eq!(deps[0].prototype_id, "com.example.b");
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
