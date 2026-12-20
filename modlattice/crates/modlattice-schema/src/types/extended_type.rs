//! P2-7 扩展类型系统（ARCH-004 §5.2 / §5.4）。
//!
//! **与 [`crate::PrimitiveType`] 的关系**：
//! - [`crate::PrimitiveType`] 是 **JSON Schema 层面的十类基础类型**（阶段 1 F4 已 VERIFIED），
//!   承载契约文本的 `type` 字段（string/integer/decimal/boolean/date/datetime/object/array/
//!   enum/reference）。
//! - 本模块 [`ExtendedType`] 是 **语义层面的八类扩展类型**（ARCH-004 §5.2/§5.4 完整清单），
//!   承载建模语义（number 与 integer/decimal 分离、duration 时段、identifier 主键、
//!   URI 定位符、list/set/map 容器语义、domain-type 领域类型引用）。
//! - 两套词表**互不重叠**且**互不替代**：PrimitiveType 的十项文本键 `string` /
//!   `integer` / ... 保持不变，扩展项一律走新的稳定字符串（PascalCase-as-lowercase），
//!   既有契约摘要不回退（架构门禁 `type_registry_extension_is_backward_compatible`）。
//!
//! **使用位置**：`FieldDefinition.extendedType: Option<ExtendedType>`（可选，缺省即
//! 由 `PrimitiveType` 单独判定）；语义验证层 [`crate::validation`] 在 `PrimitiveType`
//! 判定通过后再走 `ExtendedType` 细粒度判定。
//!
//! **B05／ADR-024 §Decision 3 的口径变更**：八类的判定规则**完整住在 [`crate::TypeResolver`]**
//! （`check_extended`），不再是“只落词表与 hook、具体规则归 runtime 能力侧”。
//! 曾经的运行时粗筛（Duration 只看 `P` 开头、Uri 只看含冒号、Identifier/DomainType
//! 只看文本非空）已删除：能力 Handler 只能委托领域引擎，否则同一声明在 REST/CLI/MCP
//! 三个入口会得到不同结论（违反 MLT-BASE-03 的同一口径要求）。

use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};

/// ARCH-004 §5.2 / §5.4 八类扩展类型。稳定字符串用于契约对账。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExtendedType {
    /// 通用数值（覆盖 integer + decimal + 科学计数；ARCH-004 §5.2）。
    Number,
    /// 时段（ISO-8601 duration 文本）：完整语法判定，含周形与分数秒；不做时长算术。
    Duration,
    /// 标识符（UUID / ULID / 业务编码；主键与外键场景）。
    /// 具体规则由 [`crate::IdentifierRule`] 声明，不以“文本非空”代替。
    Identifier,
    /// URI 定位符（RFC 3986 URI-reference，绝对与相对均合法）。
    /// 判定走完整语法解析，不是 `scheme:` 前缀探针。
    Uri,
    /// 有序可重复集合（PrimitiveType::Array 的语义超集）。
    List,
    /// 无序去重集合。
    Set,
    /// 键值映射（PrimitiveType::Object 的语义超集）。
    Map,
    /// 领域类型引用（指向已注册的具名领域类型；配合 `TypeRegistry`）。
    DomainType,
}

impl ExtendedType {
    /// 稳定标识串（进契约文本与扩展位）。全部小写，与 PrimitiveType 十项互不冲突。
    pub fn as_str(self) -> &'static str {
        match self {
            ExtendedType::Number => "number",
            ExtendedType::Duration => "duration",
            ExtendedType::Identifier => "identifier",
            ExtendedType::Uri => "uri",
            ExtendedType::List => "list",
            ExtendedType::Set => "set",
            ExtendedType::Map => "map",
            ExtendedType::DomainType => "domain-type",
        }
    }

    /// 八类词表（供测试断言未增删）。
    pub const ALL: [ExtendedType; 8] = [
        ExtendedType::Number,
        ExtendedType::Duration,
        ExtendedType::Identifier,
        ExtendedType::Uri,
        ExtendedType::List,
        ExtendedType::Set,
        ExtendedType::Map,
        ExtendedType::DomainType,
    ];

    /// 严格解析契约文本；表外类型名返回 `Incompatible`，不近似匹配。
    pub fn parse(text: &str) -> SchemaResult<Self> {
        ExtendedType::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
            .ok_or_else(|| {
                SchemaFailure::Incompatible.error(
                    "ExtendedType",
                    format!("`{text}` 不在 ARCH-004 §5.2/§5.4 八类扩展类型内"),
                )
            })
    }

    /// 是否为容器类语义（List/Set/Map）——判定实例结构时的分支入口。
    #[must_use]
    pub fn is_container(self) -> bool {
        matches!(
            self,
            ExtendedType::List | ExtendedType::Set | ExtendedType::Map
        )
    }
}

impl std::fmt::Display for ExtendedType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::PrimitiveType;
    use std::collections::BTreeSet;

    #[test]
    fn eight_extended_types_present() {
        assert_eq!(ExtendedType::ALL.len(), 8);
        let names: BTreeSet<&str> = ExtendedType::ALL
            .iter()
            .copied()
            .map(ExtendedType::as_str)
            .collect();
        assert_eq!(
            names,
            BTreeSet::from([
                "number",
                "duration",
                "identifier",
                "uri",
                "list",
                "set",
                "map",
                "domain-type"
            ])
        );
    }

    #[test]
    fn extended_and_primitive_vocabularies_are_disjoint() {
        // 关键契约：两套词表互不重叠，保证 `parse()` 与摘要无歧义。
        // （注：`string` / `integer` 属 PrimitiveType，`number` 属 ExtendedType；
        //  JSON Schema 原生 `number` 与 ARCH-004 `number` 语义一致，此处刻意让
        //  ExtendedType::Number 独占小写 `number` 键，PrimitiveType 十项不含之。）
        let primitive: BTreeSet<&str> = PrimitiveType::ALL
            .iter()
            .copied()
            .map(PrimitiveType::as_str)
            .collect();
        for ext in ExtendedType::ALL {
            assert!(
                !primitive.contains(ext.as_str()),
                "扩展类型 `{}` 与基础类型词面冲突，破坏向后兼容",
                ext.as_str()
            );
        }
    }

    #[test]
    fn parse_roundtrip_for_every_variant() {
        for ext in ExtendedType::ALL {
            let parsed = ExtendedType::parse(ext.as_str()).unwrap();
            assert_eq!(parsed, ext);
        }
    }

    #[test]
    fn parse_rejects_unknown() {
        assert!(ExtendedType::parse("decimal").is_err()); // decimal 属 PrimitiveType。
        assert!(ExtendedType::parse("Money").is_err());
        assert!(ExtendedType::parse("").is_err());
    }

    #[test]
    fn container_flag_marks_list_set_map() {
        assert!(ExtendedType::List.is_container());
        assert!(ExtendedType::Set.is_container());
        assert!(ExtendedType::Map.is_container());
        assert!(!ExtendedType::Number.is_container());
        assert!(!ExtendedType::DomainType.is_container());
    }
}
