//! 类型声明 → JSON Schema 2020-12 投影（B05 第 8 条／ADR-024 §Decision 5）。
//!
//! ## 为什么需要这一层
//!
//! MLT-IMPL-05 §2.4 明确「JSON Schema ≠ Modlattice Schema」：`jsonSchema` 字段只是
//! **结构约束载体**，领域引擎才是语义权威。但在此之前项目里根本没有
//! `TypeRef → JSON Schema` 的投影代码，导致「结构层能表达类型全集」只是文档主张。
//! 本模块把它变成可测的事实：
//!
//! - 每个具名类型进入 `$defs`，`TypeRef::Named` 投影为 **内部片段引用** `#/$defs/<key>`；
//! - 组合形态用 JSON Schema 的原生组合关键字表达（`anyOf` / `propertyNames` /
//!   `additionalProperties` / `required`）；
//! - 格式策略用 `format` 关键字表达（`date` / `date-time` / `duration` / `uuid` /
//!   `uri-reference`），不伪造无法保证的正则；
//! - **禁止外部 `$ref`**：投影产物只含内部引用；[`assert_internal_refs_only`] 同时用于
//!   审查外部提供的 `jsonSchema` 载体，阻断网络取值与任意文件读取。
//!
//! ## 已知不等价（诚实口径）
//!
//! JSON Schema 的 `uniqueItems` 按 JSON 值相等判重，与领域引擎的
//! 「按 ADR-017 canonical v1 判等」在 `1` / `1.0` 上结论不同。因此 `set` 的投影同时写
//! `"x-modlattice-unique-on": "canonical-value"` 注记，表明权威判等口径在领域层，
//! 而不是假装两层完全等价。

use serde_json::{Map, Value, json};

use crate::JSON_SCHEMA_DIALECT;
use crate::error::{SchemaFailure, SchemaResult};
use crate::types::{
    ExtendedType, IdentifierRule, PrimitiveType, TypeDefinition, TypeRef, TypeRegistry,
    UnknownFieldPolicy,
};

/// 投影器标识（进 Evidence，便于回溯是哪一版投影产出的结构约束）。
pub const PROJECTION_ENGINE: &str = "modlattice-schema/type-ref-projection";

/// 投影规则版本。语义变化（例如新增变体的映射方式）必须升版本而不是原地改。
pub const PROJECTION_VERSION: &str = "1.1.0";

/// 类型系统语义引擎版本：取本 crate 版本，因为判定逻辑与它同步发布。
pub const TYPE_RULE_ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 投影器：需要注册表才能把 `Named` 展开成 `$defs` 条目。
pub struct JsonSchemaProjector<'a> {
    registry: &'a TypeRegistry,
}

impl<'a> JsonSchemaProjector<'a> {
    /// 绑定具名类型注册表。
    #[must_use]
    pub fn new(registry: &'a TypeRegistry) -> Self {
        Self { registry }
    }

    /// 投影一个具名类型为完整的 2020-12 文档（含 `$defs`）。
    ///
    /// 输出键顺序稳定（`Map` 按插入序 + `$defs` 内部用 `BTreeMap`），
    /// 因此同一输入产出的字节串可复现。
    pub fn project(&self, root: &TypeDefinition) -> SchemaResult<Value> {
        let mut document = Map::new();
        document.insert("$schema".to_string(), json!(JSON_SCHEMA_DIALECT));
        document.extend(self.project_object(root)?);
        let mut defs = Map::new();
        for definition in self.registry.definitions() {
            defs.insert(
                definition.key().as_str().to_string(),
                json!(self.project_object(definition)?),
            );
        }
        if !defs.is_empty() {
            document.insert("$defs".to_string(), Value::Object(defs));
        }
        let produced = Value::Object(document);
        // 自产物流同样过一遍外部引用闸门：这是回归锁，不是客套。
        assert_internal_refs_only(&produced)?;
        Ok(produced)
    }

    /// 单个类型声明的片段（不含 `$schema` / `$defs`）。
    ///
    /// 具名类型（含嵌套在 List/Map/Union 里的）投影为内部片段引用
    /// `#/$defs/<key>`；key 不在注册表里时报错，而不是产出悬空 `$ref`。
    pub fn project_type(&self, type_ref: &TypeRef) -> SchemaResult<Value> {
        fragment(type_ref, Some(self.registry))
    }

    /// 具名类型对象：`$defs` 条目与根文档共用同一套映射。
    fn project_object(&self, definition: &TypeDefinition) -> SchemaResult<Map<String, Value>> {
        let mut object = self.project_type_fields(definition)?;
        // 具名类型自身也可能是组合形态（例如 `type: string` 加候选值）。
        if let Some(element) = &definition.element_type {
            object.insert("items".to_string(), self.project_type(element)?);
        }
        Ok(object)
    }

    /// 把声明面（基础类型 + 字段 + 枚举值）翻成 JSON Schema 关键字。
    fn project_type_fields(&self, definition: &TypeDefinition) -> SchemaResult<Map<String, Value>> {
        let mut object = Map::new();
        insert_base(definition.base, &mut object);
        if !definition.enum_values.is_empty() {
            object.insert(
                "enum".to_string(),
                Value::Array(definition.enum_values.iter().map(|v| json!(v)).collect()),
            );
        }
        if definition.base == PrimitiveType::Object && !definition.fields().is_empty() {
            let mut properties = Map::new();
            let mut required: Vec<String> = Vec::new();
            for field in definition.fields() {
                let schema = self.project_type(&field.type_ref)?;
                properties.insert(field.key().to_string(), schema);
                // 两轴口径：字段必填，或类型显式声明「不允许缺省」，都进 `required`。
                if field.required || forbids_absence(&field.type_ref) {
                    required.push(field.key().to_string());
                }
            }
            required.sort();
            object.insert("type".to_string(), json!("object"));
            object.insert("properties".to_string(), Value::Object(properties));
            object.insert(
                "required".to_string(),
                Value::Array(required.into_iter().map(Value::String).collect()),
            );
            object.insert("additionalProperties".to_string(), json!(false));
        }
        if let Some(target) = &definition.reference_target {
            object.insert(
                "x-modlattice-reference-target".to_string(),
                json!(target.as_str()),
            );
        }
        Ok(object)
    }
}

/// 该类型是否显式要求「属性必须出现」。
fn forbids_absence(type_ref: &TypeRef) -> bool {
    matches!(
        type_ref,
        TypeRef::Optional {
            absent_allowed: false,
            ..
        }
    )
}

/// 基础类型的 JSON Schema 形态。
fn insert_base(base: PrimitiveType, object: &mut Map<String, Value>) {
    let (kind, format): (&str, Option<&str>) = match base {
        PrimitiveType::String => ("string", None),
        PrimitiveType::Integer => ("integer", None),
        PrimitiveType::Decimal => ("number", None),
        PrimitiveType::Boolean => ("boolean", None),
        PrimitiveType::Date => ("string", Some("date")),
        PrimitiveType::DateTime => ("string", Some("date-time")),
        PrimitiveType::Object => ("object", None),
        PrimitiveType::Array => ("array", None),
        // 裸 `enum`/`reference` 没有候选值或目标声明：结构层只能表达文本形态，
        // 真实约束由具名类型（`$defs`）或领域引擎承担，不在此虚报。
        PrimitiveType::Enum | PrimitiveType::Reference => ("string", None),
    };
    object.insert("type".to_string(), json!(kind));
    if let Some(format) = format {
        object.insert("format".to_string(), json!(format));
    }
}

/// 单个 `TypeRef` 的形态映射。
///
/// `defs` 为 `Some` 时具名类型展开为 `#/$defs/<key>` 内部引用；为 `None` 时
/// （没有注册表上下文）拒绝产出悬空引用。
fn fragment(type_ref: &TypeRef, defs: Option<&TypeRegistry>) -> SchemaResult<Value> {
    Ok(match type_ref {
        TypeRef::Base { base } => {
            let mut object = Map::new();
            insert_base(*base, &mut object);
            Value::Object(object)
        }
        TypeRef::Array { of } => json!({ "type": "array", "items": fragment(of, defs)? }),
        TypeRef::Named { key } => {
            let Some(registry) = defs else {
                return Err(SchemaFailure::InvalidDefinition.error(
                    "JsonSchemaProjection",
                    "具名类型的投影需要注册表上下文（`JsonSchemaProjector::project`）",
                ));
            };
            if !registry.contains(key) {
                return Err(SchemaFailure::InvalidDefinition.error_at(
                    "JsonSchemaProjection",
                    format!(
                        "具名类型 `{}` 不在注册表内，投影会产出悬空 `$ref`",
                        key.as_str()
                    ),
                    &format!("$defs.{}", key.as_str()),
                ));
            }
            json!({ "$ref": format!("#/$defs/{}", key.as_str()) })
        }
        TypeRef::Number {
            min,
            max,
            integer_only,
        } => {
            let mut schema = Map::new();
            schema.insert(
                "type".to_string(),
                json!(if *integer_only { "integer" } else { "number" }),
            );
            if let Some(value) = min {
                schema.insert("minimum".to_string(), json!(value.get()));
            }
            if let Some(value) = max {
                schema.insert("maximum".to_string(), json!(value.get()));
            }
            Value::Object(schema)
        }
        TypeRef::Duration => json!({ "type": "string", "format": "duration" }),
        TypeRef::Identifier { rule } => match rule {
            IdentifierRule::Uuid => json!({ "type": "string", "format": "uuid" }),
            IdentifierRule::Ulid => json!({
                "type": "string",
                "pattern": "^[0-7][0-9A-HJKMNP-TV-Z]{25}$"
            }),
            IdentifierRule::BusinessCode {
                prefix,
                min_len,
                max_len,
            } => {
                let mut schema = Map::new();
                let body = match (min_len, max_len) {
                    (Some(min), Some(max)) => format!("{min},{max}"),
                    (Some(min), None) => format!("{min},"),
                    (None, Some(max)) => format!("1,{max}"),
                    (None, None) => "1,".to_string(),
                };
                let pattern = match prefix {
                    Some(text) => {
                        format!("^{}[A-Za-z0-9._-]{{{body}}}$", regex_escape(text.as_str()))
                    }
                    None => format!("^[A-Za-z0-9._-]{{{body}}}$"),
                };
                schema.insert("type".to_string(), json!("string"));
                schema.insert("pattern".to_string(), json!(pattern));
                Value::Object(schema)
            }
        },
        TypeRef::Uri { schemes } => {
            let mut schema = Map::new();
            schema.insert("type".to_string(), json!("string"));
            schema.insert("format".to_string(), json!("uri-reference"));
            if !schemes.is_empty() {
                let joined: Vec<String> = schemes.iter().map(|s| regex_escape(s)).collect();
                schema.insert(
                    "pattern".to_string(),
                    json!(format!("^({}):", joined.join("|"))),
                );
            }
            Value::Object(schema)
        }
        TypeRef::List {
            of,
            min_items,
            max_items,
        } => {
            let mut schema = Map::new();
            schema.insert("type".to_string(), json!("array"));
            schema.insert("items".to_string(), fragment(of, defs)?);
            if let Some(value) = min_items {
                schema.insert("minItems".to_string(), json!(value));
            }
            if let Some(value) = max_items {
                schema.insert("maxItems".to_string(), json!(value));
            }
            Value::Object(schema)
        }
        TypeRef::Set {
            of,
            min_items,
            max_items,
        } => {
            let mut schema = Map::new();
            schema.insert("type".to_string(), json!("array"));
            schema.insert("items".to_string(), fragment(of, defs)?);
            schema.insert("uniqueItems".to_string(), json!(true));
            // 诚实注记：结构层的判等口径与领域层不同，权威判定在引擎。
            schema.insert(
                "x-modlattice-unique-on".to_string(),
                json!("canonical-value"),
            );
            if let Some(value) = min_items {
                schema.insert("minItems".to_string(), json!(value));
            }
            if let Some(value) = max_items {
                schema.insert("maxItems".to_string(), json!(value));
            }
            Value::Object(schema)
        }
        TypeRef::Map { key, value } => {
            let mut schema = Map::new();
            schema.insert("type".to_string(), json!("object"));
            // 键约束用 propertyNames 表达（JSON Schema 原生支持），值走 additionalProperties。
            schema.insert("propertyNames".to_string(), fragment(key, defs)?);
            schema.insert("additionalProperties".to_string(), fragment(value, defs)?);
            Value::Object(schema)
        }
        TypeRef::Record {
            fields,
            unknown_fields,
        } => {
            let mut properties = Map::new();
            let mut required: Vec<String> = Vec::new();
            for field in fields {
                properties.insert(
                    field.key.as_str().to_string(),
                    fragment(&field.type_ref, defs)?,
                );
                if field.required || forbids_absence(&field.type_ref) {
                    required.push(field.key.as_str().to_string());
                }
            }
            required.sort();
            json!({
                "type": "object",
                "properties": Value::Object(properties),
                "required": Value::Array(required.into_iter().map(Value::String).collect()),
                "additionalProperties": match unknown_fields {
                    UnknownFieldPolicy::Reject => json!(false),
                    UnknownFieldPolicy::Allow => json!(true),
                },
            })
        }
        TypeRef::Union {
            branches,
            discriminator,
        } => {
            if branches.is_empty() {
                return Err(SchemaFailure::InvalidDefinition
                    .error("JsonSchemaProjection", "Union 没有分支，无法产出 anyOf"));
            }
            let mut schema = Map::new();
            schema.insert(
                "anyOf".to_string(),
                Value::Array(
                    branches
                        .iter()
                        .map(|branch| fragment(branch, defs))
                        .collect::<SchemaResult<Vec<_>>>()?,
                ),
            );
            if let Some(key) = discriminator {
                schema.insert("x-modlattice-discriminator".to_string(), json!(key));
            }
            Value::Object(schema)
        }
        TypeRef::Optional {
            of,
            nullable,
            absent_allowed: _,
        } => {
            let inner = fragment(of, defs)?;
            if *nullable {
                // 「可为 null」必须显式出现在结构层，否则 null 会被 type 关键字拒。
                json!({ "anyOf": [inner, { "type": "null" }] })
            } else {
                inner
            }
        }
    })
}

/// 正则元字符转义（用于把声明文本安全地嵌进 `pattern`）。
fn regex_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if matches!(
            ch,
            '.' | '+'
                | '-'
                | '*'
                | '?'
                | '('
                | ')'
                | '['
                | ']'
                | '{'
                | '}'
                | '|'
                | '^'
                | '$'
                | '\\'
        ) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

/// 递归检查 JSON Schema 里的所有 `$ref`：只允许内部片段。
///
/// 计划 §F8 第 8 条把这条话说死了：**禁止网络／任意文件外部 `$ref`**。
/// 结构验证引擎会按 `$ref` 取值，因此外部引用等于把「验证一份契约」变成
/// 「发起一次网络请求或读一个本地文件」，这是可达成的 SSRF/任意文件读入口。
pub fn assert_internal_refs_only(schema: &Value) -> SchemaResult<()> {
    let mut pending: Vec<&Value> = vec![schema];
    let mut visited = 0usize;
    while let Some(node) = pending.pop() {
        // 防御性上限：外部载体可能极深（`jsonSchema` 自身没有深度约束）。
        visited += 1;
        if visited > 10_000 {
            return Err(SchemaFailure::InvalidDefinition.error(
                "JsonSchema",
                "$ref 检查超过 10000 个节点，载体过大或存在构造性膨胀",
            ));
        }
        match node {
            Value::Array(items) => pending.extend(items.iter()),
            Value::Object(map) => {
                for (key, value) in map {
                    if key == "$ref" {
                        let Some(text) = value.as_str() else {
                            return Err(SchemaFailure::InvalidDefinition
                                .error("JsonSchema", "`$ref` 必须是字符串"));
                        };
                        if !text.starts_with('#') {
                            return Err(SchemaFailure::InvalidDefinition.error(
                                "JsonSchema",
                                format!(
                                    "`$ref` 只允许内部片段引用（以 `#` 开头），实际 `{text}`：外部引用会触发网络或本地文件取值"
                                ),
                            ));
                        }
                        continue;
                    }
                    pending.push(value);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// 扩展类型（ARCH-004 §5.2 八类）对应的结构层提示——仅用于文档化输出，
/// 不参与判定（判定在 [`crate::TypeResolver`]）。
#[must_use]
pub fn extended_hint(extended: ExtendedType) -> Value {
    let (kind, format): (&str, Option<&str>) = match extended {
        ExtendedType::Number => ("number", None),
        ExtendedType::Duration => ("string", Some("duration")),
        ExtendedType::Identifier => ("string", Some("uuid")),
        ExtendedType::Uri => ("string", Some("uri-reference")),
        ExtendedType::List | ExtendedType::Set => ("array", None),
        ExtendedType::Map => ("object", None),
        // 领域类型的形态由注册表里的定义决定，裸枚举只能给 object 提示。
        ExtendedType::DomainType => ("object", None),
    };
    let mut map = Map::new();
    map.insert("type".to_string(), Value::String(kind.to_string()));
    if let Some(format) = format {
        map.insert("format".to_string(), Value::String(format.to_string()));
    }
    Value::Object(map)
}
