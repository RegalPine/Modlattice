//! 基础类型（MLT-IMPL-05 §5.1 十类）。
//!
//! ## interim 口径（MLT-ADR-018 §Decision 3）
//!
//! 阶段 1 只实现 §5.1 的十类。`MLT-ARCH-004` §5.2 的 Number/Duration/Identifier/URI、
//! §5.4 的 List/Set/Map、§5.6 Domain Type 与 `MLT-04-03` 的 Record/Union/Optional
//! **不在本词表内**，已登记为缺口（RISK-LEDGER R-4 + F4 证据文档）。
//! 本枚举因此是**封闭**的：`TryFrom<&str>` 对表外名字一律返回 `Incompatible`，
//! 不做「近似匹配」（例如把 Number 当成 Decimal）——静默近似会让缺口被误认为已具备。
//!
//! ## 「可扩展」不在这一层
//!
//! 新增类型走 [`crate::TypeDefinition`] + [`crate::TypeRegistry`]（登记一个具名类型，
//! 引用某个 base kind 并附上字段/枚举/元素/约束），而不是往本枚举加变体。
//! 因此 [`crate::TypeResolver`] 与 [`crate::ValidationEngine`] 里**不存在按类型名的分支**，
//! 该性质由 `tests/type_extensibility.rs` 的源码扫描与运行期注册用例锁定
//!（与 F3 `type_registry_extensibility.rs` 同一手法）。

use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};

/// 十类基础类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PrimitiveType {
    /// 文本。
    String,
    /// 整数（不含小数）。
    Integer,
    /// 精确小数（阶段 1 以 JSON number 承载，不引入十进制库，见 F4 证据取舍）。
    Decimal,
    /// 布尔。
    Boolean,
    /// 日历日期（`YYYY-MM-DD`）。
    Date,
    /// 日期时间（RFC 3339 / ISO 8601）。
    DateTime,
    /// 结构对象。
    Object,
    /// 有序集合，元素类型必须声明。
    Array,
    /// 受限取值集合，候选值必须声明。
    Enum,
    /// 指向其它资产的引用（阶段 1 支持 Model / Schema 两类目标，§8）。
    Reference,
}

impl PrimitiveType {
    /// 稳定标识串（进契约文本与 TypeDefinition.base 列值）。
    pub fn as_str(self) -> &'static str {
        match self {
            PrimitiveType::String => "string",
            PrimitiveType::Integer => "integer",
            PrimitiveType::Decimal => "decimal",
            PrimitiveType::Boolean => "boolean",
            PrimitiveType::Date => "date",
            PrimitiveType::DateTime => "datetime",
            PrimitiveType::Object => "object",
            PrimitiveType::Array => "array",
            PrimitiveType::Enum => "enum",
            PrimitiveType::Reference => "reference",
        }
    }

    /// 十类词表（供测试断言未增删）。
    pub const ALL: [PrimitiveType; 10] = [
        PrimitiveType::String,
        PrimitiveType::Integer,
        PrimitiveType::Decimal,
        PrimitiveType::Boolean,
        PrimitiveType::Date,
        PrimitiveType::DateTime,
        PrimitiveType::Object,
        PrimitiveType::Array,
        PrimitiveType::Enum,
        PrimitiveType::Reference,
    ];

    /// 是否需要在 `TypeDefinition` 上附带额外声明才有意义。
    ///
    /// `Array` 要元素类型、`Enum` 要候选值、`Object`/`Reference` 要结构或目标——
    /// 单独出现不足以判定实例是否合法（§7.2「集合元素类型错误」的前提）。
    pub fn requires_declaration(self) -> bool {
        matches!(
            self,
            PrimitiveType::Array
                | PrimitiveType::Enum
                | PrimitiveType::Object
                | PrimitiveType::Reference
        )
    }

    /// 严格解析契约文本；表外类型名返回 `Incompatible`，不近似匹配。
    pub fn parse(text: &str) -> SchemaResult<Self> {
        PrimitiveType::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
            .ok_or_else(|| {
                SchemaFailure::Incompatible.error(
                    "PrimitiveType",
                    format!(
                        "`{text}` 不在阶段 1 的十类基础类型内（未覆盖口径见 ADR-018 §Decision 3）"
                    ),
                )
            })
    }

    /// JSON 值形态是否与本类型兼容（§7.2「类型不匹配」的粗筛层）。
    ///
    /// 只做 `serde_json::Value` 的判别式检查：`Date`/`DateTime`/`Enum`/`Reference`
    /// 的形态都是字符串，它们的**内容**合法性分别由 [`crate::TypeResolver`] 的格式校验
    /// 与 [`crate::ReferenceResolver`] 负责，本函数不越权判定。
    pub fn matches_shape(self, value: &serde_json::Value) -> bool {
        use serde_json::Value as V;
        match self {
            PrimitiveType::String
            | PrimitiveType::Date
            | PrimitiveType::DateTime
            | PrimitiveType::Enum
            | PrimitiveType::Reference => matches!(value, V::String(_)),
            PrimitiveType::Integer => {
                matches!(value, V::Number(n) if n.as_i64().is_some() || n.as_u64().is_some())
            }
            PrimitiveType::Decimal => value.is_number(),
            PrimitiveType::Boolean => value.is_boolean(),
            PrimitiveType::Object => value.is_object(),
            PrimitiveType::Array => value.is_array(),
        }
    }
}

impl std::fmt::Display for PrimitiveType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};
    use serde_json::json;
    use std::collections::BTreeSet;

    #[test]
    fn vocabulary_is_exactly_the_ten_p0_types() {
        let rendered: BTreeSet<&str> = PrimitiveType::ALL.iter().map(|t| t.as_str()).collect();
        assert_eq!(rendered.len(), 10);
        assert_eq!(
            rendered,
            BTreeSet::from([
                "string",
                "integer",
                "decimal",
                "boolean",
                "date",
                "datetime",
                "object",
                "array",
                "enum",
                "reference"
            ])
        );
    }

    #[test]
    fn uncovered_arch_types_are_rejected_not_approximated() {
        // ARCH-004 §5.2/§5.4 与 MLT-04-03 的口径：登记为缺口，不得静默映射到近邻类型。
        for outside in [
            "number",
            "duration",
            "identifier",
            "uri",
            "list",
            "set",
            "map",
            "record",
            "union",
            "optional",
            "null",
            "",
            "STRING",
        ] {
            let error = PrimitiveType::parse(outside).expect_err("{outside:?} 必须被拒");
            assert_eq!(error.category, ErrorCategory::Compatibility, "{outside}");
            assert_eq!(error.code, code::INCOMPATIBLE_ASSET, "{outside}");
        }
        // 明确的反向确认：Number 不得被当成 Decimal。
        assert!(PrimitiveType::parse("decimal").is_ok());
        assert!(PrimitiveType::parse("number").is_err());
    }

    #[test]
    fn shape_check_separates_the_four_json_discriminants() {
        assert!(PrimitiveType::String.matches_shape(&json!("abc")));
        assert!(!PrimitiveType::String.matches_shape(&json!(1)));
        // Integer 与 Decimal 的分界：带小数点的 JSON number 不是 Integer。
        assert!(PrimitiveType::Integer.matches_shape(&json!(7)));
        assert!(!PrimitiveType::Integer.matches_shape(&json!(7.5)));
        assert!(PrimitiveType::Decimal.matches_shape(&json!(7.5)));
        assert!(PrimitiveType::Decimal.matches_shape(&json!(7)));
        assert!(PrimitiveType::Boolean.matches_shape(&json!(true)));
        assert!(PrimitiveType::Object.matches_shape(&json!({})));
        assert!(PrimitiveType::Array.matches_shape(&json!([])));
        // 形态是 string，内容合法性不在此判定（交给 TypeResolver / ReferenceResolver）。
        assert!(PrimitiveType::Date.matches_shape(&json!("2026-01-31")));
        assert!(PrimitiveType::Enum.matches_shape(&json!("OPEN")));
        assert!(PrimitiveType::Reference.matches_shape(&json!("model://…")));
        assert!(!PrimitiveType::Enum.matches_shape(&json!(1)));
    }

    #[test]
    fn four_types_cannot_stand_alone_without_declaration() {
        for kind in PrimitiveType::ALL {
            assert_eq!(
                kind.requires_declaration(),
                matches!(
                    kind,
                    PrimitiveType::Array
                        | PrimitiveType::Enum
                        | PrimitiveType::Object
                        | PrimitiveType::Reference
                ),
                "{kind} 的声明要求判定不符"
            );
        }
    }

    #[test]
    fn serde_form_is_the_lowercase_contract_string() {
        let value = serde_json::to_value(PrimitiveType::DateTime).unwrap();
        assert_eq!(value, json!("datetime"));
        let back: PrimitiveType = serde_json::from_value(value).unwrap();
        assert_eq!(back, PrimitiveType::DateTime);
        // 表外类型名在反序列化层同样被拒（loader 走这条路）。
        assert!(serde_json::from_value::<PrimitiveType>(json!("duration")).is_err());
    }
}
