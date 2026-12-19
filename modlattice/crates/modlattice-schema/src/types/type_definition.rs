//! 类型定义与类型引用（MLT-IMPL-05 §4 / §5.1 / §7.2）。
//!
//! [`TypeRef`] 是「字段指向什么类型」的唯一表达，三种形态互斥：
//!
//! - [`TypeRef::Base`]：直接指向十类基础类型之一。
//! - [`TypeRef::Array`]：必须带元素类型——否则 §7.2 的「集合元素类型错误」无法识别。
//! - [`TypeRef::Named`]：指向 [`crate::TypeRegistry`] 中登记的具名类型，这是**可扩展点**。
//!
//! 把 Array 单列为一个变体而不是 `Base(PrimitiveType::Array)`，是为了让
//! 「声明了 array 却没声明元素类型」在类型层就不可能出现（而不是等到运行期发现漏判）。

use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};
use crate::text::validate_dotted_key;
use crate::types::{ConstraintKey, FieldDefinition, PrimitiveType};

/// 具名类型的键（点分小写，≤5 段，≤128 字节）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeKey(String);

impl TypeKey {
    /// 受控构造。
    pub fn new(text: &str) -> SchemaResult<Self> {
        Ok(Self(validate_dotted_key("TypeKey", "key", text, 5, 128)?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for TypeKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for TypeKey {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for TypeKey {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 字段/元素指向的类型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum TypeRef {
    /// 基础类型。
    Base {
        /// 十类之一。
        base: PrimitiveType,
    },
    /// 数组：元素类型必填。
    Array {
        /// 元素类型。
        of: Box<TypeRef>,
    },
    /// 具名类型（可扩展点）。
    Named {
        /// 注册表键。
        key: TypeKey,
    },
}

impl TypeRef {
    /// 基础类型引用。
    pub fn base(kind: PrimitiveType) -> Self {
        TypeRef::Base { base: kind }
    }

    /// 数组引用。
    pub fn array(of: TypeRef) -> Self {
        TypeRef::Array { of: Box::new(of) }
    }

    /// 具名类型引用。
    pub fn named(key: TypeKey) -> Self {
        TypeRef::Named { key }
    }

    /// 是否是数组形态。
    pub fn is_array(&self) -> bool {
        matches!(self, TypeRef::Array { .. })
    }

    /// 引用可读文本（进 `ValidationIssue.message`，不进契约）。
    pub fn describe(&self) -> String {
        match self {
            TypeRef::Base { base } => base.as_str().to_string(),
            TypeRef::Array { of } => format!("array<{}>", of.describe()),
            TypeRef::Named { key } => format!("type:{}", key),
        }
    }
}

/// 具名类型定义（§5.1「复杂领域类型可以在基础类型上扩展」的落点）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TypeDefinition {
    /// 类型键（稳定标识）。
    pub key: TypeKey,
    /// 基础类型（决定 JSON 形态判定）。
    pub base: PrimitiveType,
    /// 显示名称（人读，可改）。
    pub name: String,
    /// 说明。
    pub description: String,
    /// 对象字段（仅 `base == Object` 时有意义）。
    pub fields: Vec<FieldDefinition>,
    /// 枚举候选值（仅 `base == Enum` 时必填）。
    pub enum_values: Vec<String>,
    /// 数组元素类型（仅 `base == Array` 时必填）。
    pub element_type: Option<TypeRef>,
    /// 引用目标类型键（仅 `base == Reference` 时有意义）。
    pub reference_target: Option<TypeKey>,
    /// 附加约束。
    pub constraints: Vec<ConstraintKey>,
}

impl TypeDefinition {
    /// 显示名称上限。
    pub const NAME_MAX_CHARS: usize = 200;

    /// 构造并校验「基础类型 ↔ 附带声明」的一致性。
    ///
    /// 九个入参就是 §5.1/§5.2 的九项声明面（键、基础类、名称、说明、字段、枚举候选、
    /// 元素类型、引用目标、约束）。改成 builder 会让「Array 忘了 element_type」这类
    /// 不完整声明在调用点看不出来，而 §7.2 的集合元素判定正好依赖它。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        key: &str,
        base: PrimitiveType,
        name: &str,
        description: &str,
        fields: Vec<FieldDefinition>,
        enum_values: Vec<String>,
        element_type: Option<TypeRef>,
        reference_target: Option<TypeKey>,
        constraints: Vec<ConstraintKey>,
    ) -> SchemaResult<Self> {
        let subject = "TypeDefinition";
        let definition = Self {
            key: crate::types::TypeKey::new(key)?,
            base,
            name: crate::text::validate_display_text(subject, "name", name, Self::NAME_MAX_CHARS)?,
            description: description.to_string(),
            fields,
            enum_values,
            element_type,
            reference_target,
            constraints,
        };
        definition.check_shape()?;
        Ok(definition)
    }

    /// 一个纯标量具名类型（最常见的扩展形态）。
    pub fn scalar(key: &str, base: PrimitiveType, name: &str) -> SchemaResult<Self> {
        Self::new(
            key,
            base,
            name,
            "",
            Vec::new(),
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
    }

    /// 类型键文本。
    pub fn key(&self) -> &TypeKey {
        &self.key
    }

    /// 字段列表。
    pub fn fields(&self) -> &[FieldDefinition] {
        &self.fields
    }

    /// 按属性键查找字段。
    pub fn field(&self, key: &str) -> Option<&FieldDefinition> {
        self.fields.iter().find(|f| f.key() == key)
    }

    /// 不变式：`base` 与附带声明必须自洽（§7.2 的「不支持的类型扩展」在此层先拦一道）。
    fn check_shape(&self) -> SchemaResult<()> {
        let failure = SchemaFailure::InvalidDefinition;
        match self.base {
            PrimitiveType::Enum => {
                if self.enum_values.is_empty() {
                    return Err(failure.error(
                        "TypeDefinition",
                        format!("枚举类型 `{}` 未声明候选值", self.key),
                    ));
                }
                if self
                    .enum_values
                    .iter()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
                    != self.enum_values.len()
                {
                    return Err(failure.error(
                        "TypeDefinition",
                        format!("枚举类型 `{}` 的候选值重复", self.key),
                    ));
                }
            }
            PrimitiveType::Array => {
                if self.element_type.is_none() {
                    return Err(failure.error(
                        "TypeDefinition",
                        format!("数组类型 `{}` 未声明元素类型", self.key),
                    ));
                }
            }
            PrimitiveType::String
            | PrimitiveType::Integer
            | PrimitiveType::Decimal
            | PrimitiveType::Boolean
            | PrimitiveType::Date
            | PrimitiveType::DateTime => {
                if !self.fields.is_empty() || self.element_type.is_some() {
                    return Err(failure.error(
                        "TypeDefinition",
                        format!("标量类型 `{}` 不得携带字段或元素类型", self.key),
                    ));
                }
            }
            PrimitiveType::Object => {
                if self.element_type.is_some() {
                    return Err(failure.error(
                        "TypeDefinition",
                        format!("对象类型 `{}` 不得声明元素类型", self.key),
                    ));
                }
            }
            PrimitiveType::Reference => {
                if !self.fields.is_empty() || self.element_type.is_some() {
                    return Err(failure.error(
                        "TypeDefinition",
                        format!("引用类型 `{}` 不得携带字段或元素类型", self.key),
                    ));
                }
            }
        }
        // 同类型内属性键不得重复（否则解析出的实例无法确定映射到哪个字段身份）。
        let mut seen = std::collections::BTreeSet::new();
        for field in &self.fields {
            if !seen.insert(field.key()) {
                return Err(failure.error(
                    "TypeDefinition",
                    format!("类型 `{}` 内属性键 `{}` 重复", self.key, field.key()),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::SchemaId;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn field(type_key: &str, key: &str) -> FieldDefinition {
        FieldDefinition::new(
            SchemaId::parse("00000001-0000-4000-8000-000000000000").unwrap(),
            type_key,
            key,
            key,
            TypeRef::base(PrimitiveType::String),
            false,
            "",
            Vec::new(),
        )
        .unwrap()
    }

    #[test]
    fn type_key_uses_the_dotted_key_grammar() {
        assert_eq!(
            TypeKey::new("taskflow.priority").unwrap().as_str(),
            "taskflow.priority"
        );
        for bad in ["", "Taskflow", "task-flow", "1task", "a.b.c.d.e.f"] {
            let error = TypeKey::new(bad).expect_err("{bad:?} 必须被拒");
            assert_eq!(error.code, code::INVALID_ARGUMENT);
        }
    }

    #[test]
    fn array_ref_cannot_lose_its_element_type() {
        let reference = TypeRef::array(TypeRef::base(PrimitiveType::Integer));
        assert!(reference.is_array());
        assert_eq!(reference.describe(), "array<integer>");
        // 嵌套数组可表达，但没有「无元素类型的 array」这一形态。
        let nested = TypeRef::array(reference.clone());
        assert_eq!(nested.describe(), "array<array<integer>>");
        assert_eq!(TypeRef::base(PrimitiveType::String).describe(), "string");
        assert_eq!(
            TypeRef::named(TypeKey::new("taskflow.priority").unwrap()).describe(),
            "type:taskflow.priority"
        );
    }

    #[test]
    fn base_and_declaration_must_be_consistent() {
        let key = "00000001-0000-4000-8000-000000000000";
        let schema_id = SchemaId::parse(key).unwrap();
        // Enum 无候选值 → 拒。
        let error = TypeDefinition::new(
            "task.state",
            PrimitiveType::Enum,
            "状态",
            "",
            Vec::new(),
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .expect_err("枚举缺候选值必须被拒");
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::INVALID_ARGUMENT);
        // Array 无元素类型 → 拒。
        assert!(
            TypeDefinition::new(
                "task.labels",
                PrimitiveType::Array,
                "标签",
                "",
                Vec::new(),
                Vec::new(),
                None,
                None,
                Vec::new(),
            )
            .is_err()
        );
        // 标量带字段 → 拒。
        assert!(
            TypeDefinition::new(
                "task.title",
                PrimitiveType::String,
                "标题",
                "",
                vec![field("task.title", "inner")],
                Vec::new(),
                None,
                None,
                Vec::new(),
            )
            .is_err()
        );
        // 合法形态：枚举、数组、对象各自补齐声明。
        assert!(
            TypeDefinition::new(
                "task.state",
                PrimitiveType::Enum,
                "状态",
                "",
                Vec::new(),
                vec!["OPEN".into(), "DONE".into()],
                None,
                None,
                Vec::new(),
            )
            .is_ok()
        );
        assert!(
            TypeDefinition::new(
                "task.labels",
                PrimitiveType::Array,
                "标签",
                "",
                Vec::new(),
                Vec::new(),
                Some(TypeRef::base(PrimitiveType::String)),
                None,
                Vec::new(),
            )
            .is_ok()
        );
        assert!(TypeDefinition::scalar("task.title", PrimitiveType::String, "标题").is_ok());
        let object = TypeDefinition::new(
            "task.body",
            PrimitiveType::Object,
            "正文",
            "",
            vec![field("task.body", "title")],
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .unwrap();
        assert!(object.field("title").is_some());
        assert!(object.field("missing").is_none());
        assert_eq!(object.key().as_str(), "task.body");
        assert_eq!(schema_id.to_text(), key);
    }

    #[test]
    fn duplicate_property_keys_inside_one_type_are_refused() {
        let error = TypeDefinition::new(
            "task.duplicate",
            PrimitiveType::Object,
            "重复键",
            "",
            vec![
                field("task.duplicate", "title"),
                field("task.duplicate", "title"),
            ],
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .expect_err("同类型内重复属性键必须被拒");
        assert_eq!(error.code, code::INVALID_ARGUMENT);
        assert!(error.message.contains("重复"), "{}", error.message);
    }

    #[test]
    fn duplicate_enum_values_are_refused() {
        assert!(
            TypeDefinition::new(
                "task.state.dup",
                PrimitiveType::Enum,
                "状态",
                "",
                Vec::new(),
                vec!["OPEN".into(), "OPEN".into()],
                None,
                None,
                Vec::new(),
            )
            .is_err()
        );
    }

    #[test]
    fn type_ref_serde_rejects_ambiguous_shapes() {
        // 只有 base / arrayOf / named 三种形态；其它键一律拒（防「自动猜测」）。
        for bad in [
            serde_json::json!({ "primitive": "string" }),
            serde_json::json!({ "base": "duration" }),
            serde_json::json!({ "base": "array" }),
        ] {
            assert!(
                serde_json::from_value::<TypeRef>(bad.clone()).is_err(),
                "{bad} 必须被拒"
            );
        }
        // 外部标签枚举：变体名是外层键，变体字段是内层键。
        let value = serde_json::json!({ "array": { "of": { "base": { "base": "integer" } } } });
        let back: TypeRef = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(back, TypeRef::array(TypeRef::base(PrimitiveType::Integer)));
        assert_eq!(serde_json::to_value(&back).unwrap(), value);
    }
}
