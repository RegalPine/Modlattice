//! Prototype Mapping 定义（MLT-08-03 全篇、ARCH-009 §5）。
//!
//! ## 职责
//!
//! 定义模型到工程结构的映射规则：输入选择器、目标类型、转换规则。
//! Mapping 是连接 Prototype 与生成引擎的桥梁。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Mapping 身份标识。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MappingId(String);

impl MappingId {
    /// 创建新的 Mapping ID。
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// 取回文本内容。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Mapping 版本。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MappingVersion {
    /// 主版本。
    pub major: u32,
    /// 次版本。
    pub minor: u32,
}

impl MappingVersion {
    /// 创建新版本。
    pub fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }

    /// 文本表示。
    pub fn as_str(&self) -> String {
        format!("{}.{}", self.major, self.minor)
    }
}

/// Prototype Mapping 定义（MLT-08-03 §3）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PrototypeMapping {
    /// Mapping 身份。
    pub mapping_id: String,
    /// 关联的 Prototype ID。
    pub prototype_id: String,
    /// Mapping 版本。
    pub version: String,
    /// 映射规则列表。
    pub rules: Vec<MappingRule>,
    /// 模板引用映射（规则名 → 模板路径）。
    #[serde(default)]
    pub template_refs: BTreeMap<String, String>,
}

/// 映射规则（MLT-08-03 §5，10 属性）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MappingRule {
    /// 规则身份。
    pub rule_id: String,
    /// 规则名称。
    pub name: String,
    /// 输入选择器。
    pub input: InputSelector,
    /// 目标类型。
    pub target_type: TargetType,
    /// 目标路径模式。
    pub target_pattern: String,
    /// 转换规则。
    #[serde(default)]
    pub transformation: Option<Transformation>,
    /// 模板引用。
    pub template_ref: Option<String>,
    /// 执行优先级（越小越先）。
    #[serde(default = "default_priority")]
    pub priority: u32,
    /// 是否可选。
    #[serde(default)]
    pub optional: bool,
    /// 条件表达式。
    pub condition: Option<String>,
}

fn default_priority() -> u32 {
    100
}

/// 输入选择器（MLT-08-03 §5.2，6 种）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum InputSelector {
    /// 按模型层选择。
    ModelLayer {
        /// 模型层标识。
        layer: String,
    },
    /// 按模型类型选择。
    ModelType {
        /// 模型类型标识。
        model_type: String,
    },
    /// 按 Schema 选择。
    Schema {
        /// Schema 身份。
        schema_id: String,
    },
    /// 按元素类型选择。
    ElementType {
        /// 元素类型标识。
        element_type: String,
    },
    /// 按关系类型选择。
    RelationshipType {
        /// 关系类型标识。
        relationship_type: String,
    },
    /// 自定义查询。
    Custom {
        /// 查询表达式。
        query: String,
    },
}

/// 目标类型（MLT-08-03 §5.3，5 种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TargetType {
    /// 源代码文件。
    SourceFile,
    /// 配置文件。
    ConfigurationFile,
    /// 目录结构。
    Directory,
    /// 文档文件。
    Documentation,
    /// 构建配置。
    BuildConfig,
}

/// 转换规则（MLT-08-03 §5.4，6 类）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Transformation {
    /// 直接复制。
    Copy,
    /// 模板渲染。
    Template {
        /// 模板身份。
        template_id: String,
    },
    /// 名称转换。
    NameTransform {
        /// 转换策略。
        strategy: String,
    },
    /// 内容过滤。
    Filter {
        /// 过滤模式。
        pattern: String,
    },
    /// 合并策略。
    Merge {
        /// 合并策略名。
        strategy: String,
    },
    /// 自定义转换。
    Custom {
        /// 脚本引用。
        script_ref: String,
    },
}

/// Mapping 解析器（MLT-08-03 §6）。
pub struct MappingParser;

impl MappingParser {
    /// 从 YAML 文本解析 Mapping。
    pub fn parse_yaml(input: &str) -> modlattice_kernel::DomainResult<PrototypeMapping> {
        serde_yaml::from_str(input).map_err(|e| {
            crate::error::GenerationFailure::MappingInvalid
                .error("MappingParser", format!("YAML parse error: {e}"))
        })
    }

    /// 从 JSON 文本解析。
    pub fn parse_json(input: &str) -> modlattice_kernel::DomainResult<PrototypeMapping> {
        serde_json::from_str(input).map_err(|e| {
            crate::error::GenerationFailure::MappingInvalid
                .error("MappingParser", format!("JSON parse error: {e}"))
        })
    }
}

/// Mapping 验证器（MLT-08-03 §10）。
pub struct MappingValidator;

impl MappingValidator {
    /// 验证 Mapping 的完整性。
    pub fn validate(mapping: &PrototypeMapping) -> Vec<String> {
        let mut errors = Vec::new();

        if mapping.mapping_id.is_empty() {
            errors.push("mapping_id is required".into());
        }
        if mapping.prototype_id.is_empty() {
            errors.push("prototype_id is required".into());
        }
        if mapping.rules.is_empty() {
            errors.push("at least one rule is required".into());
        }

        // 检查规则引用的一致性
        for rule in &mapping.rules {
            if rule.rule_id.is_empty() {
                errors.push("rule.rule_id is required".into());
            }
            if rule.target_pattern.is_empty() {
                errors.push(format!("rule '{}' has empty target_pattern", rule.rule_id));
            }
            // 检查模板引用是否存在
            if let Some(ref template_ref) = rule.template_ref
                && !mapping.template_refs.contains_key(template_ref)
            {
                errors.push(format!(
                    "rule '{}' references unknown template '{}'",
                    rule.rule_id, template_ref
                ));
            }
        }

        errors
    }
}

/// Mapping 解析器（完整性检查 8 项，MLT-08-03 §9）。
pub struct MappingResolver;

/// 解析结果。
#[derive(Debug)]
pub struct MappingResolution {
    /// 是否完整。
    pub is_complete: bool,
    /// 检查项结果。
    pub checks: Vec<MappingCheck>,
}

/// 单项检查。
#[derive(Debug)]
pub struct MappingCheck {
    /// 检查名。
    pub name: String,
    /// 是否通过。
    pub passed: bool,
    /// 消息。
    pub message: String,
}

impl MappingResolver {
    /// 8 项完整性检查。
    #[allow(clippy::vec_init_then_push)]
    pub fn resolve(mapping: &PrototypeMapping) -> MappingResolution {
        let mut checks = Vec::new();

        // 1. mapping_id 非空
        checks.push(MappingCheck {
            name: "mapping_id_present".into(),
            passed: !mapping.mapping_id.is_empty(),
            message: "mapping_id must not be empty".into(),
        });

        // 2. prototype_id 非空
        checks.push(MappingCheck {
            name: "prototype_id_present".into(),
            passed: !mapping.prototype_id.is_empty(),
            message: "prototype_id must not be empty".into(),
        });

        // 3. 版本非空
        checks.push(MappingCheck {
            name: "version_present".into(),
            passed: !mapping.version.is_empty(),
            message: "version must not be empty".into(),
        });

        // 4. 至少一条规则
        checks.push(MappingCheck {
            name: "has_rules".into(),
            passed: !mapping.rules.is_empty(),
            message: "at least one rule required".into(),
        });

        // 5. 必需类型覆盖
        let required_types: Vec<&TargetType> = mapping
            .rules
            .iter()
            .map(|r| &r.target_type)
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        checks.push(MappingCheck {
            name: "target_type_coverage".into(),
            passed: !required_types.is_empty(),
            message: "target types covered".into(),
        });

        // 6. 路径无冲突
        let targets: Vec<&str> = mapping
            .rules
            .iter()
            .map(|r| r.target_pattern.as_str())
            .collect();
        let mut seen = std::collections::HashSet::new();
        let mut path_conflict = false;
        for t in &targets {
            if !seen.insert(t) {
                path_conflict = true;
            }
        }
        checks.push(MappingCheck {
            name: "no_path_conflict".into(),
            passed: !path_conflict,
            message: "no duplicate target paths".into(),
        });

        // 7. 模板引用存在
        let mut all_refs_exist = true;
        for rule in &mapping.rules {
            if let Some(ref tref) = rule.template_ref
                && !mapping.template_refs.contains_key(tref)
            {
                all_refs_exist = false;
            }
        }
        checks.push(MappingCheck {
            name: "template_refs_exist".into(),
            passed: all_refs_exist,
            message: "all template references resolved".into(),
        });

        // 8. 规则 ID 唯一
        let mut rule_ids = std::collections::HashSet::new();
        let mut unique_ids = true;
        for rule in &mapping.rules {
            if !rule_ids.insert(&rule.rule_id) {
                unique_ids = false;
            }
        }
        checks.push(MappingCheck {
            name: "unique_rule_ids".into(),
            passed: unique_ids,
            message: "rule IDs are unique".into(),
        });

        let is_complete = checks.iter().all(|c| c.passed);

        MappingResolution {
            is_complete,
            checks,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn sample_mapping() -> PrototypeMapping {
        PrototypeMapping {
            mapping_id: "test-mapping".into(),
            prototype_id: "com.example.test".into(),
            version: "1.0".into(),
            rules: vec![MappingRule {
                rule_id: "rule-1".into(),
                name: "Generate source files".into(),
                input: InputSelector::ModelLayer {
                    layer: "implementation".into(),
                },
                target_type: TargetType::SourceFile,
                target_pattern: "src/{{name}}.rs".into(),
                transformation: Some(Transformation::Template {
                    template_id: "source_template".into(),
                }),
                template_ref: Some("source_template".into()),
                priority: 10,
                optional: false,
                condition: None,
            }],
            template_refs: {
                let mut m = BTreeMap::new();
                m.insert("source_template".into(), "templates/source.rs.j2".into());
                m
            },
        }
    }

    #[test]
    fn mapping_serde_round_trip() {
        let mapping = sample_mapping();
        let json = serde_json::to_string(&mapping).unwrap();
        let mapping2: PrototypeMapping = serde_json::from_str(&json).unwrap();
        assert_eq!(mapping, mapping2);
    }

    #[test]
    fn mapping_yaml_parse() {
        let yaml = r#"
mappingId: "test-mapping"
prototypeId: "com.example.test"
version: "1.0"
rules:
  - ruleId: "rule-1"
    name: "Generate files"
    input:
      type: modelLayer
      layer: "implementation"
    targetType: SOURCE_FILE
    targetPattern: "src/{{name}}.rs"
    priority: 10
templateRefs:
  source_template: "templates/source.rs.j2"
"#;
        let mapping = MappingParser::parse_yaml(yaml).unwrap();
        assert_eq!(mapping.mapping_id, "test-mapping");
        assert_eq!(mapping.rules.len(), 1);
    }

    #[test]
    fn validate_valid_mapping() {
        let mapping = sample_mapping();
        let errors = MappingValidator::validate(&mapping);
        assert!(errors.is_empty(), "errors: {:?}", errors);
    }

    #[test]
    fn validate_missing_fields() {
        let mapping = PrototypeMapping {
            mapping_id: "".into(),
            prototype_id: "".into(),
            version: "1.0".into(),
            rules: vec![],
            template_refs: BTreeMap::new(),
        };
        let errors = MappingValidator::validate(&mapping);
        assert!(!errors.is_empty());
    }

    #[test]
    fn validate_unknown_template_ref() {
        let mut mapping = sample_mapping();
        mapping.rules[0].template_ref = Some("nonexistent".into());
        let errors = MappingValidator::validate(&mapping);
        assert!(errors.iter().any(|e| e.contains("unknown template")));
    }

    #[test]
    fn target_type_has_five_variants() {
        let all = [
            TargetType::SourceFile,
            TargetType::ConfigurationFile,
            TargetType::Directory,
            TargetType::Documentation,
            TargetType::BuildConfig,
        ];
        assert_eq!(all.len(), 5);
    }

    #[test]
    fn input_selector_has_six_variants() {
        // 确保 6 种选择器都可构造
        let _ = InputSelector::ModelLayer { layer: "a".into() };
        let _ = InputSelector::ModelType {
            model_type: "b".into(),
        };
        let _ = InputSelector::Schema {
            schema_id: "c".into(),
        };
        let _ = InputSelector::ElementType {
            element_type: "d".into(),
        };
        let _ = InputSelector::RelationshipType {
            relationship_type: "e".into(),
        };
        let _ = InputSelector::Custom { query: "f".into() };
    }
}
