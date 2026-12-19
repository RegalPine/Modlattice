//! 类型解析器（MLT-IMPL-05 §7.2 六类识别）。
//!
//! §7.2 要求类型解析必须识别六类问题并**保留字段路径**：
//!
//! | 类别 | 稳定码 | 判定入口 |
//! |---|---|---|
//! | 未知类型 | `RESOURCE_NOT_FOUND` | [`TypeResolver::check`] 解析 `TypeRef::Named` |
//! | 类型不匹配 | `SCHEMA_VALIDATION_FAILED` | JSON 形态 + 数值区间无关的判别式检查 |
//! | 必填字段缺失 | `SCHEMA_VALIDATION_FAILED` | [`TypeResolver::check_object`] |
//! | 非法枚举值 | `SCHEMA_VALIDATION_FAILED` | `TypeDefinition.enum_values` |
//! | 集合元素类型错误 | `SCHEMA_VALIDATION_FAILED` | 递归进入 `array[index]` |
//! | 不支持的类型扩展 | `INCOMPATIBLE_ASSET` | `ExtensionDefinition::requires_support` |
//!
//! 每条问题都带 `rule_reference`（§9.3 可追溯），路径形态与 kernel 的
//! `DomainError::path` 一致（`$.a.b[3]`），因此同一定位串在解析结果、错误与 Evidence 里可比。

use serde_json::Value;

use crate::error::SchemaResult;
use crate::types::RuleIdentity;
use crate::types::{ExtensionDefinition, TypeKey, TypeRef, TypeRegistry};
use crate::validation::{IssueLocation, ValidationIssue};

/// 一条内置识别规则：Rule ID + Version（§9.3）与它产出的稳定码。
///
/// 稳定码必须在这里绑定而不是散落在各处 `as_str` 里：`ValidationIssue.code` 是对外契约，
/// 一条规则对应一个码，才能在 F5 的 `validation_results` 表里被按码聚合。
#[derive(Debug, Clone)]
pub struct TypeRule {
    identity: RuleIdentity,
    code: &'static str,
}

impl TypeRule {
    /// 构造（键与版本按 §9.3 校验）。
    pub fn new(rule_id: &str, version: u32, code: &'static str) -> SchemaResult<Self> {
        Ok(Self {
            identity: RuleIdentity::new(rule_id, version)?,
            code,
        })
    }

    /// 规则标识。
    pub fn identity(&self) -> &RuleIdentity {
        &self.identity
    }
}

/// 六类识别（+ 格式识别）各自的规则。
#[derive(Debug, Clone)]
pub struct TypeRules {
    unknown_type: TypeRule,
    type_mismatch: TypeRule,
    required_field: TypeRule,
    enum_value: TypeRule,
    array_element: TypeRule,
    unsupported_extension: TypeRule,
    text_format: TypeRule,
}

impl TypeRules {
    /// 构造并校验七个规则。
    pub fn new() -> SchemaResult<Self> {
        use modlattice_kernel::error::code;
        Ok(Self {
            unknown_type: TypeRule::new("rule.schema.type.unknown", 1, code::RESOURCE_NOT_FOUND)?,
            type_mismatch: TypeRule::new(
                "rule.schema.type.mismatch",
                1,
                code::SCHEMA_VALIDATION_FAILED,
            )?,
            required_field: TypeRule::new(
                "rule.schema.field.required",
                1,
                code::SCHEMA_VALIDATION_FAILED,
            )?,
            enum_value: TypeRule::new("rule.schema.enum.value", 1, code::SCHEMA_VALIDATION_FAILED)?,
            array_element: TypeRule::new(
                "rule.schema.array.element",
                1,
                code::SCHEMA_VALIDATION_FAILED,
            )?,
            unsupported_extension: TypeRule::new(
                "rule.schema.extension.unsupported",
                1,
                code::INCOMPATIBLE_ASSET,
            )?,
            text_format: TypeRule::new(
                "rule.schema.text.format",
                1,
                code::SCHEMA_VALIDATION_FAILED,
            )?,
        })
    }
}

/// 类型解析器。
pub struct TypeResolver<'a> {
    registry: &'a TypeRegistry,
    extensions: &'a [ExtensionDefinition],
    rules: TypeRules,
}

impl<'a> TypeResolver<'a> {
    /// 绑定注册表与扩展清单。
    pub fn new(
        registry: &'a TypeRegistry,
        extensions: &'a [ExtensionDefinition],
    ) -> SchemaResult<Self> {
        Ok(Self {
            registry,
            extensions,
            rules: TypeRules::new()?,
        })
    }

    /// 带自定义规则标识构造（规则升级时换版本号，不动解析逻辑）。
    pub fn with_rules(
        registry: &'a TypeRegistry,
        extensions: &'a [ExtensionDefinition],
        rules: TypeRules,
    ) -> Self {
        Self {
            registry,
            extensions,
            rules,
        }
    }

    /// 校验一个值是否符合类型引用（递归，返回全部问题）。
    pub fn check(&self, type_ref: &TypeRef, value: &Value, path: &str) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        match type_ref {
            TypeRef::Base { base } => {
                // 匿名对象没有字段声明：结构由 JSON Schema 载体负责（§2.4），
                // 本层只判定形态，不虚报字段级结论。
                self.check_shape(*base, value, path, &mut issues);
            }
            TypeRef::Array { of } => {
                let Some(items) = value.as_array() else {
                    issues.push(self.issue(
                        &self.rules.type_mismatch,
                        format!("应为数组，实际是 {}", describe(value)),
                        path,
                    ));
                    return issues;
                };
                for (index, item) in items.iter().enumerate() {
                    // 集合元素类型错误：路径必须落到具体下标（§7.2 尾句）。
                    let element_path = format!("{path}[{index}]");
                    let nested = self.check(of, item, &element_path);
                    if nested.is_empty() {
                        continue;
                    }
                    issues.push(self.issue(
                        &self.rules.array_element,
                        format!("数组元素类型不符：{}", nested[0].message),
                        &element_path,
                    ));
                    issues.extend(nested);
                }
            }
            TypeRef::Named { key } => {
                match self.registry.resolve(key) {
                    Ok(definition) => {
                        // 扩展承载判定：首段为 `ext` 的类型键必须在 extensionDefinitions 里
                        // 同名登记（§7.2「不支持的类型扩展」）。登记制而不是硬编码白名单，
                        // 因此新增一类扩展只改定义、不改本函数。
                        if self.extension_gate_needed(key)
                            && ExtensionDefinition::requires_support(key.as_str(), self.extensions)
                                .is_err()
                        {
                            issues.push(self.issue(
                                &self.rules.unsupported_extension,
                                format!("类型 `{}` 依赖未声明的扩展", key),
                                path,
                            ));
                            return issues;
                        }
                        self.check_shape(definition.base, value, path, &mut issues);
                        if !issues.is_empty() {
                            // 形态已经不对，继续走字段级检查只会产出噪音。
                            return issues;
                        }
                        match definition.base {
                            crate::types::PrimitiveType::Object if value.is_object() => {
                                issues.extend(self.check_object(definition.key(), value, path));
                            }
                            crate::types::PrimitiveType::Enum => {
                                if let Some(text) = value.as_str()
                                    && !definition.enum_values.iter().any(|v| v == text)
                                {
                                    issues.push(self.issue(
                                        &self.rules.enum_value,
                                        format!(
                                            "`{text}` 不在类型 `{}` 的候选值内（{:?}）",
                                            definition.key(),
                                            definition.enum_values
                                        ),
                                        path,
                                    ));
                                }
                            }
                            crate::types::PrimitiveType::Array => {
                                // 借道 `TypeRef::Array` 分支，元素下标路径只有一处实现
                                // （§7.2 尾句要求集合错误落到具体下标）。
                                if let Some(of) = &definition.element_type {
                                    let reference = crate::types::TypeRef::array(of.clone());
                                    issues.extend(self.check(&reference, value, path));
                                }
                            }
                            _ => {}
                        }
                    }
                    Err(_) => issues.push(self.issue(
                        &self.rules.unknown_type,
                        format!("未知类型 `{key}`"),
                        path,
                    )),
                }
            }
        }
        issues
    }

    /// 该类型键是否属于「扩展承载」（首段为 `ext`）。
    fn extension_gate_needed(&self, key: &TypeKey) -> bool {
        key.as_str().split('.').next() == Some("ext")
    }

    /// 校验一个对象是否满足具名类型的字段声明（必填 + 逐字段类型）。
    pub fn check_object(&self, key: &TypeKey, object: &Value, path: &str) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        let Ok(definition) = self.registry.resolve(key) else {
            return vec![self.issue(&self.rules.unknown_type, format!("未知类型 `{key}`"), path)];
        };
        let Some(map) = object.as_object() else {
            return issues;
        };
        for field in definition.fields() {
            let field_path = format!("{}.{}", path, field.key());
            match map.get(field.key()) {
                None if field.required => issues.push(
                    self.issue(
                        &self.rules.required_field,
                        format!("缺少必填字段 `{}`", field.key()),
                        &field_path,
                    )
                    .with_field(field.identity()),
                ),
                None => {}
                Some(value) => {
                    issues.extend(
                        self.check(&field.type_ref, value, &field_path)
                            .into_iter()
                            .map(|issue| issue.with_field(field.identity())),
                    );
                }
            }
        }
        issues
    }

    /// 形态判定 + 日期/时间格式（§7.2 的「类型不匹配」含格式不符）。
    fn check_shape(
        &self,
        base: crate::types::PrimitiveType,
        value: &Value,
        path: &str,
        issues: &mut Vec<ValidationIssue>,
    ) {
        use crate::types::PrimitiveType;
        if !base.matches_shape(value) {
            issues.push(self.issue(
                &self.rules.type_mismatch,
                format!("应为 {}，实际是 {}", base.as_str(), describe(value)),
                path,
            ));
            return;
        }
        match base {
            PrimitiveType::Date => {
                if let Some(text) = value.as_str()
                    && !is_calendar_date(text)
                {
                    issues.push(self.issue(
                        &self.rules.text_format,
                        format!("`{text}` 不是 `YYYY-MM-DD` 形式的日历日期"),
                        path,
                    ));
                }
            }
            PrimitiveType::DateTime => {
                if let Some(text) = value.as_str()
                    && modlattice_kernel::Timestamp::parse_rfc3339(text).is_err()
                {
                    issues.push(self.issue(
                        &self.rules.text_format,
                        format!("`{text}` 不是可解析的 RFC 3339 日期时间"),
                        path,
                    ));
                }
            }
            _ => {}
        }
    }

    fn issue(&self, rule: &TypeRule, message: impl Into<String>, path: &str) -> ValidationIssue {
        ValidationIssue::new(
            rule.code.to_string(),
            crate::validation::Severity::Error,
            message,
            IssueLocation::instance(path),
            Some(rule.identity().clone()),
        )
    }
}

/// 值的类型名（诊断消息用，不区分 integer/decimal 的 JSON 细节）。
fn describe(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// `YYYY-MM-DD` 的日历校验（含闰年与大小月）。
fn is_calendar_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
    {
        return false;
    }
    let Ok(year) = text[0..4].parse::<i32>() else {
        return false;
    };
    let Ok(month) = text[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = text[8..10].parse::<u32>() else {
        return false;
    };
    if !(1..=12).contains(&month) {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if leap => 29,
        _ => 28,
    };
    (1..=days).contains(&day)
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::types::{
        ExtensionDefinition, ExtensionPayload, FieldDefinition, PrimitiveType, TypeDefinition,
    };
    use modlattice_kernel::SchemaId;
    use serde_json::json;

    fn schema_id() -> SchemaId {
        SchemaId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    fn field(type_key: &str, key: &str, reference: TypeRef, required: bool) -> FieldDefinition {
        FieldDefinition::new(
            schema_id(),
            type_key,
            key,
            key,
            reference,
            required,
            "",
            Vec::new(),
        )
        .unwrap()
    }

    fn registry() -> TypeRegistry {
        let state = TypeDefinition::new(
            "taskflow.state",
            PrimitiveType::Enum,
            "状态",
            "",
            Vec::new(),
            vec!["OPEN".into(), "DONE".into()],
            None,
            None,
            Vec::new(),
        )
        .unwrap();
        let labels = TypeDefinition::new(
            "taskflow.labels",
            PrimitiveType::Array,
            "标签",
            "",
            Vec::new(),
            Vec::new(),
            Some(TypeRef::base(PrimitiveType::String)),
            None,
            Vec::new(),
        )
        .unwrap();
        let task = TypeDefinition::new(
            "taskflow.task",
            PrimitiveType::Object,
            "任务",
            "",
            vec![
                field(
                    "taskflow.task",
                    "title",
                    TypeRef::base(PrimitiveType::String),
                    true,
                ),
                field(
                    "taskflow.task",
                    "state",
                    TypeRef::named(TypeKey::new("taskflow.state").unwrap()),
                    true,
                ),
                field(
                    "taskflow.task",
                    "dueDate",
                    TypeRef::base(PrimitiveType::Date),
                    false,
                ),
                field(
                    "taskflow.task",
                    "labels",
                    TypeRef::named(TypeKey::new("taskflow.labels").unwrap()),
                    false,
                ),
            ],
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .unwrap();
        TypeRegistry::from_definitions([state, labels, task]).unwrap()
    }

    fn resolver<'x>(registry: &'x TypeRegistry) -> TypeResolver<'x> {
        TypeResolver::new(registry, &[]).unwrap()
    }

    fn task_type() -> TypeKey {
        TypeKey::new("taskflow.task").unwrap()
    }

    #[test]
    fn unknown_type_is_named_not_guessed() {
        let registry = TypeRegistry::new();
        let issues = resolver(&registry).check(
            &TypeRef::named(TypeKey::new("nope.type").unwrap()),
            &json!("任意值"),
            "$.value",
        );
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].code, "RESOURCE_NOT_FOUND");
        assert_eq!(
            issues[0].rule_reference.as_ref().unwrap().rule_id,
            "rule.schema.type.unknown"
        );
        assert!(
            issues[0].message.contains("nope.type"),
            "{}",
            issues[0].message
        );
    }

    #[test]
    fn type_mismatch_keeps_the_field_path() {
        let registry = registry();
        let issues = resolver(&registry).check_object(
            &task_type(),
            &json!({"title": 42, "state": "OPEN"}),
            "$",
        );
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].location.instance_path, "$.title");
        assert_eq!(issues[0].code, "SCHEMA_VALIDATION_FAILED");
        assert!(
            issues[0].message.contains("应为 string"),
            "{}",
            issues[0].message
        );
        // 字段身份被带上（改名后仍可追溯）。
        assert!(issues[0].location.field_identity.is_some());
    }

    #[test]
    fn missing_required_field_is_reported_and_optional_is_not() {
        let registry = registry();
        let issues = resolver(&registry).check_object(&task_type(), &json!({"state": "OPEN"}), "$");
        assert_eq!(issues.len(), 1);
        assert_eq!(
            issues[0].rule_reference.as_ref().unwrap().rule_id,
            "rule.schema.field.required"
        );
        assert_eq!(issues[0].location.instance_path, "$.title");
        // 可选字段缺席不产出问题。
        assert!(
            resolver(&registry)
                .check_object(&task_type(), &json!({"title": "t", "state": "OPEN"}), "$")
                .is_empty()
        );
    }

    #[test]
    fn illegal_enum_value_is_listed_against_declared_candidates() {
        let registry = registry();
        let issues = resolver(&registry).check_object(
            &task_type(),
            &json!({"title": "t", "state": "CLOSED"}),
            "$",
        );
        assert_eq!(issues.len(), 1);
        assert_eq!(
            issues[0].rule_reference.as_ref().unwrap().rule_id,
            "rule.schema.enum.value"
        );
        assert!(issues[0].message.contains("OPEN"), "{}", issues[0].message);
        assert!(
            issues[0].message.contains("CLOSED"),
            "{}",
            issues[0].message
        );
    }

    #[test]
    fn array_element_errors_point_at_the_offending_index() {
        let registry = registry();
        let issues = resolver(&registry).check_object(
            &task_type(),
            &json!({"title": "t", "state": "OPEN", "labels": ["a", 7, "c"]}),
            "$",
        );
        let paths: Vec<&str> = issues
            .iter()
            .map(|i| i.location.instance_path.as_str())
            .collect();
        assert!(paths.contains(&"$.labels[1]"), "{paths:?}");
        assert!(
            issues
                .iter()
                .any(|i| i.rule_reference.as_ref().unwrap().rule_id == "rule.schema.array.element")
        );
        // 合法数组不产出问题。
        assert!(
            resolver(&registry)
                .check_object(
                    &task_type(),
                    &json!({"title": "t", "state": "OPEN", "labels": ["a", "c"]}),
                    "$"
                )
                .is_empty()
        );
    }

    #[test]
    fn date_and_datetime_formats_are_checked_by_value_not_by_shape() {
        let registry = registry();
        let cases = [
            ("2026-02-30", true),  // 二月三十
            ("2024-02-29", false), // 闰年合法
            ("2026-1-31", true),   // 未补零
            ("2026-13-01", true),  // 月份越界
            ("", true),
        ];
        for (text, should_fail) in cases {
            let issues = resolver(&registry).check_object(
                &task_type(),
                &json!({"title": "t", "state": "OPEN", "dueDate": text}),
                "$",
            );
            assert_eq!(!issues.is_empty(), should_fail, "{text:?} -> {issues:?}");
            if should_fail {
                assert_eq!(
                    issues[0].rule_reference.as_ref().unwrap().rule_id,
                    "rule.schema.text.format"
                );
            }
        }
        let issues = resolver(&registry).check(
            &TypeRef::base(PrimitiveType::DateTime),
            &json!("2026-01-31T10:00:00Z"),
            "$.at",
        );
        assert!(issues.is_empty(), "{issues:?}");
        let issues = resolver(&registry).check(
            &TypeRef::base(PrimitiveType::DateTime),
            &json!("昨天下午"),
            "$.at",
        );
        assert_eq!(issues.len(), 1);
    }

    #[test]
    fn undeclared_extension_backed_type_is_incompatible() {
        // `ext.` 前缀的类型必须由 extensionDefinitions 声明，否则判「不支持的类型扩展」。
        let mut registry = registry();
        registry
            .register(
                TypeDefinition::scalar("ext.ai.summary", PrimitiveType::String, "AI 摘要").unwrap(),
            )
            .unwrap();
        let issues = resolver(&registry).check(
            &TypeRef::named(TypeKey::new("ext.ai.summary").unwrap()),
            &json!("一段摘要"),
            "$.summary",
        );
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].code, "INCOMPATIBLE_ASSET");
        assert_eq!(
            issues[0].rule_reference.as_ref().unwrap().rule_id,
            "rule.schema.extension.unsupported"
        );
        // 声明之后同一实例即通过（扩展是登记制，不是硬编码白名单）。
        let declared = vec![
            ExtensionDefinition::new(
                "ext.ai.summary",
                "AI 摘要",
                Some(TypeKey::new("ext.ai.summary").unwrap()),
                ExtensionPayload::Attributes,
                json!({"owner": "agent"}),
                "允许 AI 生成的摘要字段",
            )
            .unwrap(),
        ];
        let with_extension = TypeResolver::new(&registry, &declared).unwrap();
        assert!(
            with_extension
                .check(
                    &TypeRef::named(TypeKey::new("ext.ai.summary").unwrap()),
                    &json!("一段摘要"),
                    "$.summary"
                )
                .is_empty()
        );
    }

    #[test]
    fn calendar_dates_are_astronomically_correct() {
        assert!(is_calendar_date("2026-01-31"));
        assert!(is_calendar_date("1900-02-28"));
        assert!(!is_calendar_date("1900-02-29")); // 百年不闰
        assert!(is_calendar_date("2000-02-29")); // 四百年再闰
        assert!(!is_calendar_date("2026-04-31"));
        assert!(!is_calendar_date("20260131"));
        assert!(!is_calendar_date("2026-01-31T00:00:00Z"));
    }

    #[test]
    fn anonymous_object_only_gets_a_shape_verdict() {
        let registry = registry();
        // 匿名对象（`TypeRef::Base{Object}`）不因缺字段被误判——字段声明在具名类型里。
        assert!(
            resolver(&registry)
                .check(
                    &TypeRef::base(PrimitiveType::Object),
                    &json!({}),
                    "$.payload"
                )
                .is_empty()
        );
        assert!(
            resolver(&registry)
                .check(
                    &TypeRef::base(PrimitiveType::Object),
                    &json!([]),
                    "$.payload"
                )
                .len()
                == 1
        );
    }
}
