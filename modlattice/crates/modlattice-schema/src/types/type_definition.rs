//! 类型定义与类型引用（MLT-IMPL-05 §4 / §5.1 / §7.2，类型全集语义见 ADR-024）。
//!
//! [`TypeRef`] 是「字段指向什么类型」的唯一表达。阶段 1 只有三种形态：
//!
//! - [`TypeRef::Base`]：直接指向十类基础类型之一。
//! - [`TypeRef::Array`]：必须带元素类型——否则 §7.2 的「集合元素类型错误」无法识别。
//! - [`TypeRef::Named`]：指向 [`crate::TypeRegistry`] 中登记的具名类型，这是**可扩展点**。
//!
//! 把 Array 单列为一个变体而不是 `Base(PrimitiveType::Array)`，是为了让
//! 「声明了 array 却没声明元素类型」在类型层就不可能出现（而不是等到运行期发现漏判）。
//!
//! ## B05 追加的十种形态（ADR-024）
//!
//! MLT-ARCH-004 §5.2 的 Number/Duration/Identifier/URI、§5.4 的 List/Set/Map 与
//! MLT-04-03 §5.2/§6 的 Record/Union/Optional 过去只登记为缺口（ADR-018 §Decision 3），
//! 现在各自有**带结构参数的声明形态**，语义判定由 [`crate::TypeResolver`] 执行：
//!
//! | 形态 | 结构参数 | 缺了会怎样 |
//! |---|---|---|
//! | `Number` | `min`／`max`／`integer_only` | 无法判定「声明边界」（§5.2 Number） |
//! | `Identifier` | [`IdentifierRule`] | 退化为「非空文本」，正是 §5.2 禁止的近似 |
//! | `Uri` | `schemes` | 无法限制允许的 scheme |
//! | `List`／`Set` | `of` + `min_items`／`max_items` | MLT-04-03 §5.2「必须明确元素类型和基数约束」 |
//! | `Map` | `key` + `value` | 键类型不可表示为字符串时在**定义阶段**即拒（B05 第 5 条） |
//! | `Record` | `fields` + [`UnknownFieldPolicy`] | 未知字段策略缺省即静默放行 |
//! | `Union` | `branches` + `discriminator` | 无法「明确识别实际采用的成员类型」（§6.3） |
//! | `Optional` | `of` + `nullable` + `absent_allowed` | 把「允许 null」与「可以缺省」混成一个开关（§6.4） |
//!
//! `DomainType` 不新增变体：它就是 [`TypeRef::Named`]，语义是「解析已注册定义**并执行其
//! 约束**」（§5.6），因此 [`ExtendedType::DomainType`] 由引擎映射到 `Named`。
//!
//! **向后兼容**：外部标签枚举的新变体只新增外层键，`Base`／`Array`／`Named` 的既有
//! 线形态逐字不变，因此已落盘契约的字节与 canonical 摘要不受影响（金标回归
//! `tests/canonical_serialization.rs` 锁住这一点，B05 第 9 条）。

use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};
use crate::text::validate_dotted_key;
use crate::types::{ConstraintKey, FieldDefinition, FieldKey, PrimitiveType};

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

/// serde 辅助：`false` 不落键（B05 第 9 条「default ＋ 空值跳过」）。
///
/// 只在新增变体的可选参数上使用：旧 `Base`/`Array`/`Named` 的字节形式逐字不变，
/// 因此已落盘契约的内容摘要不会漂（ADR-017）。
fn is_false(value: &bool) -> bool {
    !*value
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
    /// 具名类型（可扩展点；`ExtendedType::DomainType` 即此形态，§5.6）。
    Named {
        /// 注册表键。
        key: TypeKey,
    },
    /// 通用数值（ARCH-004 §5.2 Number：覆盖 integer + decimal + 科学计数）。
    #[serde(rename_all = "camelCase")]
    Number {
        /// 下界（含）。缺省与空值都不落键（B05 第 9 条：default ＋ 空值跳过）。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<NumberBound>,
        /// 上界（含）。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<NumberBound>,
        /// 仅接受整数形态（JSON number 无小数部分）。
        #[serde(default, skip_serializing_if = "is_false")]
        integer_only: bool,
    },
    /// 时段（ARCH-004 §5.2 Duration）：完整 ISO-8601 语法，含周形与分数秒。
    Duration,
    /// 标识符（ARCH-004 §5.2 Identifier）：必须声明具体规则，不以非空文本代替。
    #[serde(rename_all = "camelCase")]
    Identifier {
        /// 校验规则。
        rule: IdentifierRule,
    },
    /// URI 定位符（ARCH-004 §5.2 Uri）：RFC 3986 URI-reference，绝对与相对均合法。
    #[serde(rename_all = "camelCase")]
    Uri {
        /// 允许的 scheme；空表示不限制（相对引用仍合法）。空值不落键。
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        schemes: Vec<String>,
    },
    /// 有序可重复集合（MLT-04-03 §5.2 List）。
    #[serde(rename_all = "camelCase")]
    List {
        /// 元素类型。
        of: Box<TypeRef>,
        /// 基数下界（含）。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_items: Option<usize>,
        /// 基数上界（含）。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_items: Option<usize>,
    },
    /// 去重集合（MLT-04-03 §5.2 Set）：按元素规范化值去重，不是文本去重。
    #[serde(rename_all = "camelCase")]
    Set {
        /// 元素类型。
        of: Box<TypeRef>,
        /// 基数下界（含）。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_items: Option<usize>,
        /// 基数上界（含）。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_items: Option<usize>,
    },
    /// 键值映射（MLT-04-03 §5.2 Map）：键与值都必须声明类型。
    #[serde(rename_all = "camelCase")]
    Map {
        /// 键类型（必须可表示为字符串，否则定义阶段即拒）。
        key: Box<TypeRef>,
        /// 值类型。
        value: Box<TypeRef>,
    },
    /// 固定结构记录（MLT-04-03 §6.2 Record）：字段与未知字段策略都是必填声明。
    #[serde(rename_all = "camelCase")]
    Record {
        /// 字段声明（属性键不得重复）。
        fields: Vec<RecordField>,
        /// 未知字段策略。
        unknown_fields: UnknownFieldPolicy,
    },
    /// 分支类型（MLT-04-03 §6.3 Union）：必须能识别实际命中的分支并报告各分支问题。
    #[serde(rename_all = "camelCase")]
    Union {
        /// 候选分支（至少两个；单分支在定义阶段拒）。
        branches: Vec<TypeRef>,
        /// 判别器属性键；`None` 表示按结构推断（引擎仍必须给出命中分支结论）。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        discriminator: Option<String>,
    },
    /// 可缺省／可空声明（MLT-04-03 §6.4 Optional）。
    ///
    /// 两个轴**各自显式**：`nullable` 管「值可以是 `null`」，`absent_allowed` 管
    /// 「属性可以不提供」。缺省一个开关不得推出另一个——引擎不会因为声明了
    /// `Optional` 就放宽 [`FieldDefinition::required`]。
    #[serde(rename_all = "camelCase")]
    Optional {
        /// 内层类型。
        of: Box<TypeRef>,
        /// 允许显式 `null`。
        nullable: bool,
        /// 允许缺省该属性。
        absent_allowed: bool,
    },
}

/// [`TypeRef::Number`] 的边界值。
///
/// 不直接用裸 `f64`：`TypeRef` 参与 `Eq` 与资产摘要（ADR-017 要求摘要输入可判等），
/// 而 `f64` 的 `NaN` 破坏全等价关系。因此在这里收口，反序列化阶段就拒 NaN/无穷。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumberBound(f64);

// `f64` 本身不能 `Eq`/`Ord`/`Hash`，但本类型已在构造与反序列化两道排除 NaN/无穷，
// 剩下的是全序有限值，因此这些实例是安全的（ADR-017 摘要输入可判等）。
//
// `PartialOrd` 不用 derive：derive 出来的偏序按 `f64::partial_cmp` 走，而下面的 `Ord`
// 是全序。两者若不互派生，`a < b` 与 `a.cmp(b)` 可能在同一对值上给出不同答案
// （clippy `derive_ord_xor_partial_ord` 拦的就是这个）。
impl Eq for NumberBound {}

impl Ord for NumberBound {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // 有限值上 `partial_cmp` 必为 `Some`；`unwrap_or(Equal)` 只是防御性收口。
        self.0
            .partial_cmp(&other.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl PartialOrd for NumberBound {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::hash::Hash for NumberBound {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // `==` 认为 `0.0 == -0.0`，而两者的位模式不同。不归一就会让相等的边界
        // 落进不同桶（违反 `Eq`/`Hash` 一致性）。
        let normalized = if self.0 == 0.0 { 0.0f64 } else { self.0 };
        state.write(&normalized.to_bits().to_le_bytes());
    }
}

impl std::fmt::Display for NumberBound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl NumberBound {
    /// 从数值构造；非有限值返回 `None`。
    #[must_use]
    pub fn new(value: f64) -> Option<Self> {
        if value.is_finite() {
            Some(Self(value))
        } else {
            None
        }
    }

    /// 取回数值。
    #[must_use]
    pub fn get(self) -> f64 {
        self.0
    }
}

impl Serialize for NumberBound {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f64(self.0)
    }
}

impl<'de> Deserialize<'de> for NumberBound {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = f64::deserialize(deserializer)?;
        Self::new(value).ok_or_else(|| {
            serde::de::Error::custom("Number 边界必须是有限数值（NaN/无穷不进契约）")
        })
    }
}

/// [`TypeRef::Identifier`] 的声明规则（ARCH-004 §5.2：不以非空文本代替）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum IdentifierRule {
    /// UUID（RFC 9562 规范文本形态：8-4-4-4-12 十六进制，大小写均可）。
    Uuid,
    /// ULID（26 位 Crockford Base32，大小写不敏感但不允许连字符/空白）。
    Ulid,
    /// 业务编码：ASCII 字母数字与 `-_.`（MLT-03-04 标识符口径），可声明前缀与长度上下界。
    #[serde(rename_all = "camelCase")]
    BusinessCode {
        /// 必须携带的前缀。
        #[serde(default)]
        prefix: Option<String>,
        /// 长度下界（含）。
        #[serde(default)]
        min_len: Option<usize>,
        /// 长度上界（含）。
        #[serde(default)]
        max_len: Option<usize>,
    },
}

/// [`TypeRef::Record`] 的未知字段策略（MLT-04-03 §6.2 固定结构）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnknownFieldPolicy {
    /// 出现未声明属性即报问题（固定结构的默认口径）。
    Reject,
    /// 允许未声明属性，但仍校验已声明属性。
    Allow,
}

/// Record 的内联字段声明。
///
/// 不带 [`crate::FieldIdentity`]：Record 是匿名内联结构，没有 Schema 级属性坐标可供
/// 身份派生（字段身份属于 [`TypeDefinition`] 的声明面，§5.2）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordField {
    /// 属性键。
    pub key: FieldKey,
    /// 字段类型。
    #[serde(rename = "type")]
    pub type_ref: TypeRef,
    /// 是否必填。
    pub required: bool,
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

    /// 是否是数组形态（`Array` 与 `List`/`Set` 同属 JSON array 承载）。
    pub fn is_array(&self) -> bool {
        matches!(
            self,
            TypeRef::Array { .. } | TypeRef::List { .. } | TypeRef::Set { .. }
        )
    }

    /// 元素类型引用（若该形态携带元素声明）。
    #[must_use]
    pub fn element(&self) -> Option<&TypeRef> {
        match self {
            TypeRef::Array { of } | TypeRef::List { of, .. } | TypeRef::Set { of, .. } => Some(of),
            _ => None,
        }
    }

    /// 直接嵌套的下层类型（供注册表闭合检查、声明期递归与 JSON Schema 投影复用）。
    ///
    /// 只给一层；递归由调用方驱动，因此能保留各自的定位串。
    #[must_use]
    pub fn nested(&self) -> Vec<&TypeRef> {
        match self {
            TypeRef::Base { .. }
            | TypeRef::Named { .. }
            | TypeRef::Number { .. }
            | TypeRef::Duration
            | TypeRef::Identifier { .. }
            | TypeRef::Uri { .. } => Vec::new(),
            TypeRef::Array { of }
            | TypeRef::List { of, .. }
            | TypeRef::Set { of, .. }
            | TypeRef::Optional { of, .. } => vec![of.as_ref()],
            TypeRef::Map { key, value } => vec![key.as_ref(), value.as_ref()],
            TypeRef::Record { fields, .. } => fields.iter().map(|f| &f.type_ref).collect(),
            TypeRef::Union { branches, .. } => branches.iter().collect(),
        }
    }

    /// 键类型是否可表示为 JSON object 的键（B05 第 5 条：不可表示则定义阶段拒）。
    #[must_use]
    pub fn is_string_representable(&self) -> bool {
        match self {
            TypeRef::Base { base } => matches!(
                base,
                PrimitiveType::String
                    | PrimitiveType::Enum
                    | PrimitiveType::Date
                    | PrimitiveType::DateTime
            ),
            TypeRef::Identifier { .. } | TypeRef::Named { .. } => true,
            _ => false,
        }
    }

    /// 声明不变式（定义阶段拦截，不留到运行期）。
    ///
    /// 返回 `Err` 的分支都是「声明本身就不成立」：`Map` 用了非字符串键、`Union`
    /// 少于两个分支、`Record` 属性键重复、基数与数值上下界颠倒。这些不是实例问题，
    /// 而是契约问题，因此走 [`SchemaFailure::InvalidDefinition`]。
    pub fn check_declaration(&self) -> SchemaResult<()> {
        let failure = SchemaFailure::InvalidDefinition;
        let subject = "TypeRef";
        match self {
            TypeRef::Base { .. } | TypeRef::Named { .. } | TypeRef::Duration => {}
            TypeRef::Number { min, max, .. } => {
                // 颠倒的边界会让任何值都不命中，却只能以「不满足下限」或「不满足上限」
                // 的形式在实例层反复报错，因此与集合基数同口径在定义阶段拦下。
                if let (Some(a), Some(b)) = (min, max)
                    && a > b
                {
                    return Err(failure.error(subject, "Number 的 min 大于 max"));
                }
            }
            TypeRef::Array { of } => of.check_declaration()?,
            TypeRef::Identifier { rule } => {
                if let IdentifierRule::BusinessCode {
                    prefix,
                    min_len,
                    max_len,
                } = rule
                {
                    let (Some(a), Some(b)) = (min_len, max_len) else {
                        return Ok(());
                    };
                    if a > b {
                        return Err(failure.error(subject, "业务编码的 minLen 大于 maxLen"));
                    }
                    if let Some(text) = prefix
                        && text.chars().count() > *b
                    {
                        return Err(
                            failure.error(subject, format!("前缀 `{text}` 长于声明的最大长度 {b}"))
                        );
                    }
                }
            }
            TypeRef::Uri { schemes } => {
                for scheme in schemes {
                    if scheme.is_empty()
                        || !scheme
                            .chars()
                            .next()
                            .is_some_and(|c| c.is_ascii_alphabetic())
                        || !scheme
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
                    {
                        return Err(failure.error(
                            subject,
                            "scheme 不符 RFC 3986 §3.1 的 `ALPHA *( ALPHA / DIGIT / \"+\" / \"-\" / \".\" )`"
                                .to_string(),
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
                of.check_declaration()?;
                if let (Some(a), Some(b)) = (min_items, max_items)
                    && a > b
                {
                    return Err(failure.error(subject, "集合的 minItems 大于 maxItems"));
                }
            }
            TypeRef::Map { key, value } => {
                if !key.is_string_representable() {
                    return Err(failure.error(
                        subject,
                        format!(
                            "Map 键类型 `{}` 不可表示为字符串，JSON object 承载无法容纳（B05 第 5 条）",
                            key.describe()
                        ),
                    ));
                }
                key.check_declaration()?;
                value.check_declaration()?;
            }
            TypeRef::Record {
                fields,
                unknown_fields: _,
            } => {
                let mut seen = std::collections::BTreeSet::new();
                for field in fields {
                    if !seen.insert(field.key.as_str()) {
                        return Err(
                            failure.error(subject, format!("Record 内属性键 `{}` 重复", field.key))
                        );
                    }
                    field.type_ref.check_declaration()?;
                }
            }
            TypeRef::Union { branches, .. } => {
                if branches.len() < 2 {
                    return Err(failure.error(
                        subject,
                        format!("Union 需要至少两个分支，实际 {}", branches.len()),
                    ));
                }
                for branch in branches {
                    branch.check_declaration()?;
                }
            }
            TypeRef::Optional { of, .. } => of.check_declaration()?,
        }
        Ok(())
    }

    /// 引用可读文本（进 `ValidationIssue.message`，不进契约）。
    pub fn describe(&self) -> String {
        match self {
            TypeRef::Base { base } => base.as_str().to_string(),
            TypeRef::Array { of } => format!("array<{}>", of.describe()),
            TypeRef::Named { key } => format!("type:{}", key),
            TypeRef::Number {
                min,
                max,
                integer_only,
            } => {
                let bounds = match (min, max) {
                    (Some(a), Some(b)) => format!("[{},{}]", a.get(), b.get()),
                    (Some(a), None) => format!(">={}", a.get()),
                    (None, Some(b)) => format!("<={}", b.get()),
                    (None, None) => String::new(),
                };
                if *integer_only {
                    format!("number{bounds}#integer")
                } else {
                    format!("number{bounds}")
                }
            }
            TypeRef::Duration => "duration".to_string(),
            TypeRef::Identifier { rule } => format!("identifier:{}", rule.describe()),
            TypeRef::Uri { schemes } if schemes.is_empty() => "uri".to_string(),
            TypeRef::Uri { schemes } => format!("uri<{}>", schemes.join("|")),
            TypeRef::List { of, .. } => format!("list<{}>", of.describe()),
            TypeRef::Set { of, .. } => format!("set<{}>", of.describe()),
            TypeRef::Map { key, value } => {
                format!("map<{},{}>", key.describe(), value.describe())
            }
            TypeRef::Record { fields, .. } => {
                let keys: Vec<&str> = fields.iter().map(|f| f.key.as_str()).collect();
                format!("record{{{}}}", keys.join(","))
            }
            TypeRef::Union { branches, .. } => {
                let parts: Vec<String> = branches.iter().map(TypeRef::describe).collect();
                format!("union<{}>", parts.join("|"))
            }
            TypeRef::Optional { of, .. } => format!("optional<{}>", of.describe()),
        }
    }
}

impl IdentifierRule {
    /// 规则可读文本。
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            IdentifierRule::Uuid => "uuid".to_string(),
            IdentifierRule::Ulid => "ulid".to_string(),
            IdentifierRule::BusinessCode {
                prefix,
                min_len,
                max_len,
            } => {
                let mut text = "business".to_string();
                if let Some(p) = prefix {
                    text.push_str(&format!(":{p}*"));
                }
                match (min_len, max_len) {
                    (Some(a), Some(b)) => text.push_str(&format!("[{a},{b}]")),
                    (Some(a), None) => text.push_str(&format!(">={a}")),
                    (None, Some(b)) => text.push_str(&format!("<={b}")),
                    (None, None) => {}
                }
                text
            }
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
        // B05：字段与元素类型的声明不变式在此一并拦下（Map 键不可表示、
        // Union 单分支、Record 重复键、基数颠倒均不得进成契约）。
        for field in &self.fields {
            field
                .type_ref
                .check_declaration()
                .map_err(|error| error.with_path(format!("$.fields.{}.type", field.key())))?;
        }
        if let Some(element) = &self.element_type {
            element
                .check_declaration()
                .map_err(|error| error.with_path("$.elementType"))?;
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
