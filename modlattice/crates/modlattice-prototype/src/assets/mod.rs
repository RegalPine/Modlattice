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

use crate::error::PrototypeFailure;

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

/// 版本约束（MLT-08-02 §6.4，5 种）。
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

/// 版本范围分隔符（`min..=max`）。
const RANGE_SEP: &str = "..=";

impl VersionConstraint {
    /// 解析 §6.4 的五种约束写法。
    ///
    /// | 写法 | 结果 |
    /// |---|---|
    /// | `1.82` / `==1.82` | [`Self::Exact`] |
    /// | `>=1.82` | [`Self::Min`]（含下限） |
    /// | `<=1.82` | [`Self::Max`]（含上限） |
    /// | `1.0.0..=2.0.0` | [`Self::Range`] |
    /// | `!1.2.3` | [`Self::Excluded`] |
    ///
    /// 其他写法一律报错而不降级：§6.4 明令「不允许使用含义不明确的自由文本作为
    /// 唯一版本约束」，故 `3.x`、`latest`、strict 的 `>` / `<`（与含端点的
    /// Min/Max 语义不同）均不接受。历史缺陷：转换处把所有文本无条件包成
    /// `Exact(">=1.0.0")`，既不是精确版本也把约束口径丢给了下游比较。
    ///
    /// # Errors
    ///
    /// 写法不在五种之内时返回 `ManifestInvalid`。
    pub fn parse(input: &str) -> modlattice_kernel::DomainResult<Self> {
        let text = input.trim();
        if let Some((min, max)) = text.split_once(RANGE_SEP) {
            return Ok(Self::Range {
                min: checked_version(min, input)?,
                max: checked_version(max, input)?,
            });
        }
        if let Some(rest) = text.strip_prefix(">=") {
            return Ok(Self::Min(checked_version(rest, input)?));
        }
        if let Some(rest) = text.strip_prefix("<=") {
            return Ok(Self::Max(checked_version(rest, input)?));
        }
        if let Some(rest) = text.strip_prefix("==") {
            return Ok(Self::Exact(checked_version(rest, input)?));
        }
        if let Some(rest) = text.strip_prefix('!') {
            return Ok(Self::Excluded(checked_version(rest, input)?));
        }
        if text.chars().any(|c| "<>~^*".contains(c)) {
            return Err(PrototypeFailure::ManifestInvalid.error(
                "VersionConstraint",
                format!(
                    "unsupported constraint '{input}': §6.4 只接受 精确/`>=`/`<=`/`a..=b`/`!v` 五种写法"
                ),
            ));
        }
        Ok(Self::Exact(checked_version(text, input)?))
    }

    /// 约束文本形式（与 [`Self::parse`] 往返一致）。
    pub fn to_text(&self) -> String {
        match self {
            Self::Exact(v) => v.clone(),
            Self::Min(v) => format!(">={v}"),
            Self::Max(v) => format!("<={v}"),
            Self::Range { min, max } => format!("{min}{RANGE_SEP}{max}"),
            Self::Excluded(v) => format!("!{v}"),
        }
    }
}

/// 版本号本体校验：允许 `MAJOR[.MINOR][.PATCH]` 加预发布/构建后缀。
///
/// 核心号段（第一个 `-` / `+` 之前）必须逐段为纯数字，因此 `3.x`、`1.82.x`
/// 这类通配写法会被拒绝——§6.4 的五种约束形态均为确定边界，通配语义不属于其中
/// 任何一种，静默当作 Exact 会伪装出并不存在的精确口径。
fn checked_version(raw: &str, input: &str) -> modlattice_kernel::DomainResult<String> {
    let value = raw.trim().strip_prefix('v').unwrap_or(raw.trim());
    let core = value.split(['-', '+']).next().unwrap_or("");
    let core_ok = !core.is_empty()
        && core
            .split('.')
            .all(|seg| !seg.is_empty() && seg.chars().all(|c| c.is_ascii_digit()));
    let suffix_ok = value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || ".-_+".contains(c));
    if !core_ok || !suffix_ok {
        return Err(PrototypeFailure::ManifestInvalid.error(
            "VersionConstraint",
            format!(
                "invalid version constraint '{input}': §6.4 要求版本段为可识别的版本号（如 `1.82`、`>=1.75`、`1.0.0..=2.0.0`），'{value}' 不是"
            ),
        ));
    }
    Ok(value.to_string())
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
///
/// 历史缺陷：本枚举曾长期标注为 §8.1 却使用 `Required/Optional/Development/Runtime/Build`
/// 取值——那是包管理器的依赖口径，规范 §8.1 定义的是依赖**对象类别**
/// （Prototype / Asset / Technology / External Tool / Generator Capability）。
/// 两者语义不同，混用会让 Manifest 的依赖声明无法被正确解析。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DependencyType {
    /// Prototype 依赖（依赖另一个 Prototype 包）。
    Prototype,
    /// 资产依赖（依赖映射、模板等原型资产）。
    Asset,
    /// 技术依赖（依赖语言、运行时、框架等技术项）。
    Technology,
    /// 外部工具依赖（依赖生成过程调用的外部工具）。
    ExternalTool,
    /// 生成能力依赖（依赖生成器提供的能力）。
    GeneratorCapability,
}

impl DependencyType {
    /// 全部词表取值。
    pub const ALL: &'static [Self] = &[
        Self::Prototype,
        Self::Asset,
        Self::Technology,
        Self::ExternalTool,
        Self::GeneratorCapability,
    ];

    /// Manifest 文本形式（kebab-case）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Prototype => "prototype",
            Self::Asset => "asset",
            Self::Technology => "technology",
            Self::ExternalTool => "external-tool",
            Self::GeneratorCapability => "generator-capability",
        }
    }

    /// 由文本解析：大小写不敏感，空格、连字符与下划线等价
    /// （`External Tool` == `external-tool` == `EXTERNAL_TOOL`）。
    pub fn parse(input: &str) -> Option<Self> {
        let normalized: String = input
            .trim()
            .to_lowercase()
            .chars()
            .map(|c| if c == '_' || c == ' ' { '-' } else { c })
            .collect();
        Self::ALL.iter().copied().find(|t| t.as_str() == normalized)
    }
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
            DependencyType::Prototype,
            DependencyType::Asset,
            DependencyType::Technology,
            DependencyType::ExternalTool,
            DependencyType::GeneratorCapability,
        ];
        assert_eq!(all.len(), 5);
        for kind in all {
            assert_eq!(DependencyType::parse(kind.as_str()), Some(kind));
            let json = serde_json::to_string(&kind).unwrap();
            let _: DependencyType = serde_json::from_str(&json).unwrap();
        }
        // 分隔符等价（§8.1 表内为 Title Case 短语）
        assert_eq!(
            DependencyType::parse("External Tool"),
            Some(DependencyType::ExternalTool)
        );
        assert_eq!(
            DependencyType::parse("generator_capability"),
            Some(DependencyType::GeneratorCapability)
        );
        assert_eq!(DependencyType::parse("required"), None);
    }

    #[test]
    fn version_constraint_parse_five_forms() {
        let cases = [
            ("1.82", VersionConstraint::Exact("1.82".to_string())),
            ("==1.82", VersionConstraint::Exact("1.82".to_string())),
            (">=1.82", VersionConstraint::Min("1.82".to_string())),
            ("<=2.0.0", VersionConstraint::Max("2.0.0".to_string())),
            (
                "1.0.0..=2.0.0",
                VersionConstraint::Range {
                    min: "1.0.0".to_string(),
                    max: "2.0.0".to_string(),
                },
            ),
            ("!1.2.3", VersionConstraint::Excluded("1.2.3".to_string())),
        ];
        for (input, expected) in cases {
            assert_eq!(
                VersionConstraint::parse(input).unwrap(),
                expected,
                "{input}"
            );
            // 往返一致
            assert_eq!(expected.to_text(), input.replace("==", ""));
        }
    }

    #[test]
    fn version_constraint_rejects_free_text() {
        // §6.4：含义不明确的自由文本不得作为唯一版本约束
        for bad in [
            "3.x", "latest", ">=", "", "  ", "abc", "^1.0", "~1.0", ">1.0",
        ] {
            let err = VersionConstraint::parse(bad);
            assert!(err.is_err(), "'{bad}' 应被拒绝");
        }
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
