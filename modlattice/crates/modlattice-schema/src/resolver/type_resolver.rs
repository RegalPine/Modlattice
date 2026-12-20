//! 类型解析器（MLT-IMPL-05 §7.2 六类识别 + ARCH-004 §5 类型全集语义）。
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
//!
//! ## B05 之后：本模块是类型语义的唯一领域引擎（ADR-024）
//!
//! ARCH-004 §5.2/§5.4 的八类扩展类型与 MLT-04-03 §5.2/§6 的组合类型以前只在
//! `modlattice-runtime::capability::model` 里做「粗筛」（看开头字符、看是否含冒号），
//! 现在全部迁回本模块：能力 Handler 只负责把请求交给 [`TypeResolver`] 并投影结果，
//! 不再自己判定任何类型语义（B05 第 3 条）。递归深度与问题条数有界（B05 第 7 条）。

use serde_json::Value;

use crate::error::SchemaResult;
use crate::types::RuleIdentity;
use crate::types::{ExtendedType, ExtensionDefinition, TypeKey, TypeRef, TypeRegistry};
use crate::validation::{IssueLocation, ValidationIssue};

/// 递归深度上限（B05 第 7 条）：超限返回明确问题，不无限遍历引用环。
pub const DEFAULT_MAX_DEPTH: usize = 64;

/// 问题集合上限（B05 第 7 条）：超限截断并显式标记，不静默丢弃。
pub const DEFAULT_MAX_ISSUES: usize = 1000;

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
    /// B05：集合基数与 Set 去重。
    collection: TypeRule,
    /// B05：Number 声明边界。
    number_bounds: TypeRule,
    /// B05：Record 未知字段策略。
    record_field: TypeRule,
    /// B05：Union 分支匹配。
    union_branch: TypeRule,
    /// B05：Optional 的 null／缺省两轴。
    optional_axis: TypeRule,
    /// B05：递归深度超限。
    depth_limit: TypeRule,
}

impl TypeRules {
    /// 构造并校验全部规则标识。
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
            collection: TypeRule::new(
                "rule.schema.collection.cardinality",
                1,
                code::SCHEMA_VALIDATION_FAILED,
            )?,
            number_bounds: TypeRule::new(
                "rule.schema.number.bounds",
                1,
                code::SCHEMA_VALIDATION_FAILED,
            )?,
            record_field: TypeRule::new(
                "rule.schema.record.unknown_field",
                1,
                code::SCHEMA_VALIDATION_FAILED,
            )?,
            union_branch: TypeRule::new(
                "rule.schema.union.branch",
                1,
                code::SCHEMA_VALIDATION_FAILED,
            )?,
            optional_axis: TypeRule::new(
                "rule.schema.optional.axis",
                1,
                code::SCHEMA_VALIDATION_FAILED,
            )?,
            depth_limit: TypeRule::new(
                "rule.schema.type.depth",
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
    max_depth: usize,
    max_issues: usize,
}

impl<'a> TypeResolver<'a> {
    /// 绑定注册表与扩展清单（深度／条数取默认上限）。
    pub fn new(
        registry: &'a TypeRegistry,
        extensions: &'a [ExtensionDefinition],
    ) -> SchemaResult<Self> {
        Ok(Self {
            registry,
            extensions,
            rules: TypeRules::new()?,
            max_depth: DEFAULT_MAX_DEPTH,
            max_issues: DEFAULT_MAX_ISSUES,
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
            max_depth: DEFAULT_MAX_DEPTH,
            max_issues: DEFAULT_MAX_ISSUES,
        }
    }

    /// 显式收紧深度／问题上限（测试与受限租户入口用）。
    #[must_use]
    pub fn with_limits(mut self, max_depth: usize, max_issues: usize) -> Self {
        self.max_depth = max_depth;
        self.max_issues = max_issues;
        self
    }

    /// 当前生效的深度上限。
    #[must_use]
    pub fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// 当前生效的问题条数上限。
    #[must_use]
    pub fn max_issues(&self) -> usize {
        self.max_issues
    }

    /// 校验一个值是否符合类型引用（递归，返回全部问题）。
    pub fn check(&self, type_ref: &TypeRef, value: &Value, path: &str) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        self.check_at(type_ref, value, path, 0, &mut issues);
        issues
    }

    /// 按 [`ExtendedType`] 判定一个值（B05 第 3 条：从运行粗筛迁回的入口）。
    ///
    /// 八类都有真实规则：`Number` 看有效数值、`Duration` 走完整 ISO-8601、
    /// `Uri` 走 RFC 3986 URI-reference、`Identifier` 至少要求合法 UUID/ULID 文本、
    /// `List`/`Set`/`Map` 判容器形态（去重与键型约束需要声明类型，走 [`TypeResolver::check`]）。
    /// `DomainType` 需要注册表键，无法从裸枚举判定，因此返回一条显式问题而不是默许通过。
    pub fn check_extended(
        &self,
        extended: ExtendedType,
        value: &Value,
        path: &str,
    ) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        let rule = &self.rules.text_format;
        match extended {
            ExtendedType::Number => match value {
                Value::Number(number) if number.as_f64().is_some_and(f64::is_finite) => {}
                Value::String(text) if text.parse::<f64>().is_ok_and(|n| n.is_finite()) => issues
                    .push(self.issue(rule, format!("`{text}` 是数值文本而不是 JSON number"), path)),
                _ => issues.push(self.issue(
                    rule,
                    format!("{} 不是有效的 JSON 数值", describe(value)),
                    path,
                )),
            },
            ExtendedType::Duration => {
                if let Some(text) = value.as_str() {
                    if !is_iso8601_duration(text) {
                        issues.push(self.issue(
                            rule,
                            format!("`{text}` 不是完整的 ISO-8601 时段文本"),
                            path,
                        ));
                    }
                } else {
                    issues.push(self.issue(
                        rule,
                        format!("时段应为文本，实际是 {}", describe(value)),
                        path,
                    ));
                }
            }
            ExtendedType::Identifier => {
                let Some(text) = value.as_str() else {
                    issues.push(self.issue(
                        rule,
                        format!("标识符应为文本，实际是 {}", describe(value)),
                        path,
                    ));
                    return issues;
                };
                // 没声明具体规则的裸枚举只能做到「至少是 UUID 或 ULID」；
                // 要按业务编码判定必须走 `TypeRef::Identifier { rule }`。
                if !is_uuid_text(text) && !is_ulid_text(text) {
                    issues.push(self.issue(
                        rule,
                        format!("`{text}` 既不是合法 UUID 也不是合法 ULID，无法作为标识符"),
                        path,
                    ));
                }
            }
            ExtendedType::Uri => {
                let Some(text) = value.as_str() else {
                    issues.push(self.issue(
                        rule,
                        format!("URI 应为文本，实际是 {}", describe(value)),
                        path,
                    ));
                    return issues;
                };
                if !is_uri_reference(text) {
                    issues.push(self.issue(
                        rule,
                        format!("`{text}` 不满足 RFC 3986 URI-reference"),
                        path,
                    ));
                }
            }
            ExtendedType::List | ExtendedType::Set => {
                if !value.is_array() {
                    issues.push(self.issue(
                        rule,
                        format!("{} 应为数组，实际是 {}", extended.as_str(), describe(value)),
                        path,
                    ));
                }
            }
            ExtendedType::Map => {
                if !value.is_object() {
                    issues.push(self.issue(
                        rule,
                        format!("map 应为 JSON object，实际是 {}", describe(value)),
                        path,
                    ));
                }
            }
            ExtendedType::DomainType => issues.push(self.issue(
                &self.rules.unknown_type,
                "领域类型必须通过 `TypeRef::Named` 指向已注册定义后才能判定，裸枚举不足以定位目标"
                    .to_string(),
                path,
            )),
        }
        issues
    }

    /// 递归实现：深度计数与问题截断均在此层执行。
    fn check_at(
        &self,
        type_ref: &TypeRef,
        value: &Value,
        path: &str,
        depth: usize,
        issues: &mut Vec<ValidationIssue>,
    ) {
        if issues.len() >= self.max_issues {
            return;
        }
        if depth > self.max_depth {
            issues.push(self.issue(
                &self.rules.depth_limit,
                format!(
                    "类型递归超过上限 {}（路径 {path}），不再向下遍历引用环",
                    self.max_depth
                ),
                path,
            ));
            return;
        }
        match type_ref {
            TypeRef::Base { base } => {
                // 匆名对象没有字段声明：结构由 JSON Schema 载体负责（§2.4），
                // 本层只判定形态，不虚报字段级结论。
                self.check_shape(*base, value, path, issues);
            }
            TypeRef::Array { of } => {
                let Some(items) = value.as_array() else {
                    issues.push(self.issue(
                        &self.rules.type_mismatch,
                        format!("应为数组，实际是 {}", describe(value)),
                        path,
                    ));
                    return;
                };
                for (index, item) in items.iter().enumerate() {
                    // 集合元素类型错误：路径必须落到具体下标（§7.2 尾句）。
                    let element_path = format!("{path}[{index}]");
                    let before = issues.len();
                    self.check_at(of, item, &element_path, depth + 1, issues);
                    if issues.len() > before {
                        issues.insert(
                            before,
                            self.issue(
                                &self.rules.array_element,
                                format!("数组元素类型不符：{}", issues[before].message),
                                &element_path,
                            ),
                        );
                    }
                }
            }
            TypeRef::Named { key } => self.check_named(key, value, path, depth, issues),
            TypeRef::Number {
                min,
                max,
                integer_only,
            } => {
                let Some(number) = value.as_f64() else {
                    issues.push(self.issue(
                        &self.rules.type_mismatch,
                        format!("应为数值，实际是 {}", describe(value)),
                        path,
                    ));
                    return;
                };
                if !number.is_finite() {
                    issues.push(self.issue(
                        &self.rules.number_bounds,
                        format!("{number} 不是有效数值（NaN/无穷不进入契约）"),
                        path,
                    ));
                    return;
                }
                if *integer_only && number.fract() != 0.0 {
                    issues.push(self.issue(
                        &self.rules.number_bounds,
                        format!("{number} 含小数部分，声明为仅整数"),
                        path,
                    ));
                }
                if let Some(bound) = min
                    && number < *bound
                {
                    issues.push(self.issue(
                        &self.rules.number_bounds,
                        format!("{number} 低于声明下界 {bound}"),
                        path,
                    ));
                }
                if let Some(bound) = max
                    && number > *bound
                {
                    issues.push(self.issue(
                        &self.rules.number_bounds,
                        format!("{number} 超过声明上界 {bound}"),
                        path,
                    ));
                }
            }
            TypeRef::Duration => {
                let Some(text) = value.as_str() else {
                    issues.push(self.issue(
                        &self.rules.type_mismatch,
                        format!("时段应为文本，实际是 {}", describe(value)),
                        path,
                    ));
                    return;
                };
                if !is_iso8601_duration(text) {
                    issues.push(self.issue(
                        &self.rules.text_format,
                        format!("`{text}` 不是完整的 ISO-8601 时段文本（ARCH-004 §5.2）"),
                        path,
                    ));
                }
            }
            TypeRef::Identifier { rule } => {
                let Some(text) = value.as_str() else {
                    issues.push(self.issue(
                        &self.rules.type_mismatch,
                        format!("标识符应为文本，实际是 {}", describe(value)),
                        path,
                    ));
                    return;
                };
                if let Some(problem) = check_identifier(rule, text) {
                    issues.push(self.issue(&self.rules.text_format, problem, path));
                }
            }
            TypeRef::Uri { schemes } => {
                let Some(text) = value.as_str() else {
                    issues.push(self.issue(
                        &self.rules.type_mismatch,
                        format!("URI 应为文本，实际是 {}", describe(value)),
                        path,
                    ));
                    return;
                };
                if !is_uri_reference(text) {
                    issues.push(self.issue(
                        &self.rules.text_format,
                        format!("`{text}` 不满足 RFC 3986 URI-reference"),
                        path,
                    ));
                    return;
                }
                if !schemes.is_empty() {
                    let scheme = text.split(':').next().unwrap_or_default().to_lowercase();
                    if !schemes.iter().any(|allowed| allowed == &scheme) {
                        issues.push(self.issue(
                            &self.rules.text_format,
                            format!("scheme `{scheme}` 不在声明的允许集 {schemes:?} 内"),
                            path,
                        ));
                    }
                }
            }
            TypeRef::List {
                of,
                min_items,
                max_items,
            }
            | TypeRef::Set {
                of,
                min_items,
                max_items,
            } => {
                let Some(items) = value.as_array() else {
                    issues.push(self.issue(
                        &self.rules.type_mismatch,
                        format!("应为数组，实际是 {}", describe(value)),
                        path,
                    ));
                    return;
                };
                self.check_cardinality(type_ref, items.len(), *min_items, *max_items, path, issues);
                if matches!(type_ref, TypeRef::Set { .. }) {
                    // Set 基于元素规范化值去重（B05 第 5 条），不拿文本当相等。
                    let mut seen = std::collections::BTreeSet::new();
                    for (index, item) in items.iter().enumerate() {
                        let Some(key) = canonical_element_key(item) else {
                            issues.push(self.issue(
                                &self.rules.collection,
                                format!("set 元素无法规范化，无法判等（下标 {index}）"),
                                &format!("{path}[{index}]"),
                            ));
                            continue;
                        };
                        if !seen.insert(key)
                            && issues.len() < self.max_issues
                        {
                            issues.push(self.issue(
                                &self.rules.collection,
                                format!("set 下标 {index} 与已有元素规范化后相等，集合不得重复"),
                                &format!("{path}[{index}]"),
                            ));
                        }
                    }
                }
                for (index, item) in items.iter().enumerate() {
                    let element_path = format!("{path}[{index}]");
                    self.check_at(of, item, &element_path, depth + 1, issues);
                }
            }
            TypeRef::Map { key, value: value_ref } => {
                let Some(object) = value.as_object() else {
                    issues.push(self.issue(
                        &self.rules.type_mismatch,
                        format!("map 应为 JSON object，实际是 {}", describe(value)),
                        path,
                    ));
                    return;
                };
                // 键类型在定义阶段已保证可表示为字符串（`TypeRef::check_declaration`）；
                // 这里把声明的键类型真的跑上，否则「声明了键类型」只是装样。
                for (name, item) in object {
                    let key_path = format!("{path}{{{name}}}");
                    self.check_at(key, &Value::String(name.clone()), &key_path, depth + 1, issues);
                    let value_path = format!("{path}.{name}");
                    self.check_at(value_ref, item, &value_path, depth + 1, issues);
                }
            }
            TypeRef::Record {
                fields,
                unknown_fields,
            } => {
                let Some(object) = value.as_object() else {
                    issues.push(self.issue(
                        &self.rules.type_mismatch,
                        format!("record 应为 JSON object，实际是 {}", describe(value)),
                        path,
                    ));
                    return;
                };
                let mut declared = std::collections::BTreeSet::new();
                for field in fields {
                    declared.insert(field.key.as_str());
                    let field_path = format!("{}.{}", path, field.key);
                    match object.get(field.key.as_str()) {
                        None if field.required => issues.push(self.issue(
                            &self.rules.required_field,
                            format!("record 缺少必填字段 `{}`", field.key),
                            &field_path,
                        )),
                        None => {}
                        Some(item) => {
                            self.check_at(&field.type_ref, item, &field_path, depth + 1, issues)
                        }
                    }
                }
                if matches!(unknown_fields, crate::types::UnknownFieldPolicy::Reject) {
                    for name in object.keys() {
                        if !declared.contains(name.as_str()) && issues.len() < self.max_issues {
                            issues.push(self.issue(
                                &self.rules.record_field,
                                format!("record 声明为固定结构，不接受未声明属性 `{name}`"),
                                &format!("{path}.{name}"),
                            ));
                        }
                    }
                }
            }
            TypeRef::Union {
                branches,
                discriminator,
            } => self.check_union(branches, discriminator.as_deref(), value, path, depth, issues),
            TypeRef::Optional {
                of,
                nullable,
                absent_allowed,
            } => {
                if value.is_null() {
                    if !nullable {
                        issues.push(self.issue(
                            &self.rules.optional_axis,
                            format!(
                                "声明为 optional 但 nullable=false，不得传显式 null（缺省与否走 absentAllowed：{absent_allowed}）"
                            ),
                            path,
                        ));
                    }
                    return;
                }
                self.check_at(of, value, path, depth + 1, issues);
            }
        }
    }

    /// 具名类型（= `ExtendedType::DomainType`）：解析定义并执行其约束与引用门。
    fn check_named(
        &self,
        key: &TypeKey,
        value: &Value,
        path: &str,
        depth: usize,
        issues: &mut Vec<ValidationIssue>,
    ) {
        let Ok(definition) = self.registry.resolve(key) else {
            issues.push(self.issue(
                &self.rules.unknown_type,
                format!("未知类型 `{key}`"),
                path,
            ));
            return;
        };
        // 扩展承载判定：首段为 `ext` 的类型键必须在 extensionDefinitions 里
        // 同名登记（§7.2「不支持的类型扩展」）。登记制而不是硬编码白名单，
        // 因此新增一类扩展只改定义、不改本函数。
        if self.extension_gate_needed(key)
            && ExtensionDefinition::requires_support(key.as_str(), self.extensions).is_err()
        {
            issues.push(self.issue(
                &self.rules.unsupported_extension,
                format!("类型 `{key}` 依赖未声明的扩展"),
                path,
            ));
            return;
        }
        let before = issues.len();
        self.check_shape(definition.base, value, path, issues);
        if issues.len() > before {
            // 形态已经不对，继续走字段级检查只会产出噪音。
            return;
        }
        match definition.base {
            crate::types::PrimitiveType::Object if value.is_object() => {
                // 字段级检查走同一个递归入口：深度计数必须连续，否则嵌套对象会重置上限。
                self.check_object_at(key, value, path, depth, issues);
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
                    self.check_at(&reference, value, path, depth + 1, issues);
                }
            }
            _ => {}
        }
    }

    fn check_cardinality(
        &self,
        type_ref: &TypeRef,
        actual: usize,
        min_items: Option<usize>,
        max_items: Option<usize>,
        path: &str,
        issues: &mut Vec<ValidationIssue>,
    ) {
        if let Some(bound) = min_items
            && actual < bound
        {
            issues.push(self.issue(
                &self.rules.collection,
                format!("{} 元素不足：{actual} < {bound}", type_ref.describe()),
                path,
            ));
        }
        if let Some(bound) = max_items
            && actual > bound
        {
            issues.push(self.issue(
                &self.rules.collection,
                format!("{} 元素过多：{actual} > {bound}", type_ref.describe()),
                path,
            ));
        }
    }

    /// Union：必须命中至少一个明确分支，并把各分支问题一并报告（MLT-04-03 §6.3）。
    fn check_union(
        &self,
        branches: &[TypeRef],
        discriminator: Option<&str>,
        value: &Value,
        path: &str,
        depth: usize,
        issues: &mut Vec<ValidationIssue>,
    ) {
        // 带判别器时先按判别器选分支（“明确识别实际采用的成员类型”）。
        if let Some(key) = discriminator
            && let Some(text) = value.get(key).and_then(Value::as_str)
        {
            for (index, branch) in branches.iter().enumerate() {
                if branch.describe().contains(text) || format!("branch-{index}") == text {
                    let branch_path = format!("{path}[union#{index}]");
                    self.check_at(branch, value, &branch_path, depth + 1, issues);
                    return;
                }
            }
            issues.push(self.issue(
                &self.rules.union_branch,
                format!("判别器 `{key}={text}` 没有对应分支（共 {} 个候选）", branches.len()),
                path,
            ));
            return;
        }
        let mut matched = Vec::new();
        let mut branch_reports: Vec<Value> = Vec::new();
        for (index, branch) in branches.iter().enumerate() {
            let branch_path = format!("{path}[union#{index}]");
            let found = self.check_at_collect(branch, value, &branch_path, depth + 1);
            if found.is_empty() {
                matched.push(index);
            } else {
                branch_reports.push(serde_json::json!({
                    "branch": index,
                    "type": branch.describe(),
                    "problems": found.iter().map(|issue| issue.message.clone()).collect::<Vec<_>>(),
                }));
            }
        }
        if matched.is_empty() {
            issues.push(self.issue(
                &self.rules.union_branch,
                format!(
                    "不匹配任何分支（已报告 {} 个分支的失败原因）",
                    branch_reports.len()
                ),
                path,
            ));
            for report in branch_reports {
                for problem in report["problems"].as_array().into_iter().flatten() {
                    if issues.len() >= self.max_issues {
                        return;
                    }
                    issues.push(self.issue(
                        &self.rules.union_branch,
                        format!(
                            "分支 #{} ({})：{}",
                            report["branch"].as_u64().unwrap_or_default(),
                            report["type"].as_str().unwrap_or_default(),
                            problem.as_str().unwrap_or_default()
                        ),
                        &report["branch"].as_str().unwrap_or_default().to_string(),
                    ));
                }
            }
            return;
        }
        if matched.len() > 1 {
            issues.push(self.issue(
                &self.rules.union_branch,
                format!(
                    "同时命中分支 {matched:?}，无法确定实际采用的成员类型（请声明 discriminator）",
                ),
                path,
            ));
        }
    }

    /// 独立收集一个分支的问题（不写回主集合，供 Union 尝试使用）。
    fn check_at_collect(
        &self,
        type_ref: &TypeRef,
        value: &Value,
        path: &str,
        depth: usize,
    ) -> Vec<ValidationIssue> {
        let mut scoped = Vec::new();
        self.check_at(type_ref, value, path, depth, &mut scoped);
        scoped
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
