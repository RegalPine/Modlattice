//! Prototype 标准资产模型（MLT-08-01 §5、MLT-ARCH-008 §4.2）。
//!
//! 定义 Prototype 内部的标准资产组成：技术配置、模型兼容性声明、项目结构、
//! 文件模板、依赖定义、扩展点与验证规则。
//!
//! ## 15 种资产组成（MLT-08-01 §5.1）
//!
//! 首期 MVP 覆盖全部 15 种中的核心项（§14 首期必须），高级项（Build Profile、
//! Test Profile、Runtime Profile）留 P1。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// 技术配置（MLT-08-01 §5.2、MLT-08-02 §6）。
///
/// 声明 Prototype 使用的技术栈与版本约束。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechnologyProfile {
    /// 主要编程语言。
    pub language: String,
    /// 语言版本约束。
    pub language_version: VersionConstraint,
    /// 运行时（如 `node`、`jvm`）。
    pub runtime: Option<String>,
    /// 运行时版本约束。
    pub runtime_version: Option<VersionConstraint>,
    /// 框架（如 `react`、`spring`）。
    pub framework: Option<String>,
    /// 框架版本约束。
    pub framework_version: Option<VersionConstraint>,
    /// 构建工具（如 `vite`、`gradle`）。
    pub build_tool: Option<String>,
    /// 附加技术项。
    pub additional: BTreeMap<String, String>,
}

/// 版本约束（MLT-08-02 §6.2，5 种）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VersionConstraint {
    /// 精确版本。
    Exact(String),
    /// 最低版本（含）。
    Min(String),
    /// 最高版本（含）。
    Max(String),
    /// 版本范围（`min..=max`）。
    Range {
        /// 最低版本（含）。
        min: String,
        /// 最高版本（含）。
        max: String,
    },
    /// 排除版本。
    Excluded(String),
}

/// 模型兼容性声明（MLT-08-01 §5.3、MLT-08-02 §7）。
///
/// 声明 Prototype 兼容的模型层、模型类型与 Schema 约束。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelCompatibility {
    /// 兼容的模型层（引用 `modlattice_model::ModelLayer` 的标识串）。
    pub model_layers: Vec<String>,
    /// 兼容的模型类型标识。
    pub model_types: Vec<String>,
    /// Schema 要求。
    pub schema_requirements: Vec<SchemaRequirement>,
}

/// Schema 要求（MLT-08-02 §7.3）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaRequirement {
    /// Schema 身份。
    pub schema_id: String,
    /// 要求的 Schema 版本约束。
    pub version_constraint: VersionConstraint,
}

/// 兼容性结果（四值，ARCH-008 §9.3）。
///
/// **`Unknown` 不得视为 `Compatible`**（MLT-08-02 §7.5 约束）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CompatibilityResult {
    /// 完全兼容。
    Compatible,
    /// 兼容但有警告。
    CompatibleWithWarnings,
    /// 不兼容。
    Incompatible,
    /// 无法判定（**不等于兼容**）。
    Unknown,
}

impl CompatibilityResult {
    /// 是否可用于生成（只有 `Compatible` 可以）。
    pub fn allows_generation(self) -> bool {
        self == Self::Compatible
    }

    /// 是否为不确定状态。
    pub fn is_unknown(self) -> bool {
        self == Self::Unknown
    }
}

/// 项目结构定义（MLT-08-01 §5.4）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectStructure {
    /// 根目录名。
    pub root_directory: String,
    /// 子目录定义。
    pub directories: Vec<DirectoryEntry>,
}

/// 目录条目。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryEntry {
    /// 目录路径（相对于根目录）。
    pub path: String,
    /// 用途描述。
    pub purpose: String,
}

/// 文件模板引用（MLT-08-01 §5.5）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileTemplate {
    /// 模板身份。
    pub template_id: String,
    /// 模板文件路径（Prototype Package 内相对路径）。
    pub template_path: String,
    /// 目标文件路径模式（可含变量占位符）。
    pub target_pattern: String,
    /// 文件所有权分类。
    pub ownership: FileOwnership,
}

/// 文件所有权分类（MLT-08-05 §3.1，5 类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FileOwnership {
    /// 完全由生成器管理。
    Generated,
    /// 用户拥有，生成器不修改。
    UserOwned,
    /// 共享（生成器与用户共同维护）。
    Shared,
    /// 配置管理。
    ConfigurationManaged,
    /// 外部资产。
    External,
}

/// Prototype 依赖定义（MLT-08-02 §8）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyDefinition {
    /// 依赖的 Prototype ID。
    pub prototype_id: String,
    /// 版本约束。
    pub version_constraint: VersionConstraint,
    /// 依赖类型。
    pub dependency_type: DependencyType,
    /// 是否可选。
    pub optional: bool,
}

/// 依赖类型（MLT-08-02 §8.1，5 种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DependencyType {
    /// 必须依赖。
    Required,
    /// 可选依赖。
    Optional,
    /// 开发依赖。
    Development,
    /// 运行时依赖。
    Runtime,
    /// 构建依赖。
    Build,
}

/// 扩展点定义（MLT-08-01 §5.10）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionPoint {
    /// 扩展点身份。
    pub point_id: String,
    /// 扩展点名称。
    pub name: String,
    /// 扩展类型。
    pub extension_type: String,
    /// 是否必须实现。
    pub required: bool,
}

/// 验证规则（MLT-08-01 §5.11）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationRule {
    /// 规则身份。
    pub rule_id: String,
    /// 规则名称。
    pub name: String,
    /// 验证范围。
    pub scope: ValidationScope,
    /// 严重级别。
    pub severity: Severity,
}

/// 验证范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValidationScope {
    /// Manifest 验证。
    Manifest,
    /// Package 完整性。
    Package,
    /// 兼容性验证。
    Compatibility,
    /// 生成冒烟测试。
    SmokeTest,
}

/// 严重级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Severity {
    /// 错误（必须修复）。
    Error,
    /// 警告（建议修复）。
    Warning,
    /// 信息。
    Info,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn technology_profile_serde_round_trip() {
        let profile = TechnologyProfile {
            language: "typescript".to_string(),
            language_version: VersionConstraint::Min("5.0".to_string()),
            runtime: Some("node".to_string()),
            runtime_version: Some(VersionConstraint::Min("20".to_string())),
            framework: Some("react".to_string()),
            framework_version: Some(VersionConstraint::Min("18".to_string())),
            build_tool: Some("vite".to_string()),
            additional: BTreeMap::new(),
        };
        let json = serde_json::to_string(&profile).unwrap();
        let profile2: TechnologyProfile = serde_json::from_str(&json).unwrap();
        assert_eq!(profile, profile2);
    }

    #[test]
    fn unknown_compatibility_does_not_allow_generation() {
        // MLT-08-02 §7.5 约束：UNKNOWN ≠ COMPATIBLE
        assert!(!CompatibilityResult::Unknown.allows_generation());
        assert!(CompatibilityResult::Unknown.is_unknown());
        assert!(CompatibilityResult::Compatible.allows_generation());
        assert!(!CompatibilityResult::Incompatible.allows_generation());
        assert!(!CompatibilityResult::CompatibleWithWarnings.allows_generation());
    }

    #[test]
    fn file_ownership_has_five_variants() {
        let all = [
            FileOwnership::Generated,
            FileOwnership::UserOwned,
            FileOwnership::Shared,
            FileOwnership::ConfigurationManaged,
            FileOwnership::External,
        ];
        assert_eq!(all.len(), 5);
        // 确保 serde 不重名
        for ownership in all {
            let json = serde_json::to_string(&ownership).unwrap();
            let _: FileOwnership = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn dependency_type_has_five_variants() {
        let all = [
            DependencyType::Required,
            DependencyType::Optional,
            DependencyType::Development,
            DependencyType::Runtime,
            DependencyType::Build,
        ];
        assert_eq!(all.len(), 5);
    }

    #[test]
    fn version_constraint_variants() {
        let exact = VersionConstraint::Exact("1.0.0".to_string());
        let json = serde_json::to_string(&exact).unwrap();
        let _: VersionConstraint = serde_json::from_str(&json).unwrap();

        let range = VersionConstraint::Range {
            min: "1.0.0".to_string(),
            max: "2.0.0".to_string(),
        };
        let json = serde_json::to_string(&range).unwrap();
        let _: VersionConstraint = serde_json::from_str(&json).unwrap();
    }

    #[test]
    fn model_compatibility_serde() {
        let compat = ModelCompatibility {
            model_layers: vec!["IMPLEMENTATION".to_string()],
            model_types: vec!["software.application".to_string()],
            schema_requirements: vec![SchemaRequirement {
                schema_id: "schema-1".to_string(),
                version_constraint: VersionConstraint::Min("1.0.0".to_string()),
            }],
        };
        let json = serde_json::to_string(&compat).unwrap();
        let compat2: ModelCompatibility = serde_json::from_str(&json).unwrap();
        assert_eq!(compat, compat2);
    }
}
