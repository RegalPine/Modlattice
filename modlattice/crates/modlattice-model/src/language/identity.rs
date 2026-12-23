//! 语言与元模型身份（MLT-MODEL-02 §4、§7.2 / MDP3-04）。
//!
//! ## 为什么用新类型而不是并入 PrimitiveType/ExtendedType
//!
//! `architecture.rs` 的 `type_registry_extension_is_backward_compatible` 把
//! `PrimitiveType::ALL`(=10) 与 `ExtendedType::ALL`(=8) 锁死，`model_layer_purity_preserved`
//! 锁死 `ModelLayer`。把「UML / BPMN / C4」这类**建模语言**语义塞进这些枚举会直接踩红线
//! （计划关键约束「门禁词表红线」/ D3、MC-06）。因此语言、元模型、原生类型引用一律以本模块
//! 的**新类型**表达，与既有词表零耦合。
//!
//! ## 身份纪律
//!
//! 这些类型都是**校验过的稳定键**（点分小写形式，复用 `crate::naming` 的
//! `validate_dotted_key` 语法口径），不是显示名。语言/元模型的显示文案变化不得改变其键，正如元素名变化不改变
//! [`crate::ElementId`]。`NativeTypeReference` 指向某语言元模型下的一个原生类型（如 UML 的
//! `Class`），它是解析期识别类型的坐标，**不是** Modlattice 永久身份——永久身份仍由
//! [`crate::NativeElementIdentity`] 走 `ElementId::from_semantic_key` 派生（IMPL-04 §4.3）。

use std::fmt;

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::naming::{validate_display_text, validate_dotted_key};

/// 建模语言标识（如 `uml`、`bpmn`、`c4`）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LanguageId(String);

impl LanguageId {
    /// 语法上限：单段语言根（如 `uml`），最多 2 段（如 `sysml.v1`），64 字节。
    pub const MAX_SEGMENTS: usize = 2;
    /// 键长度上限。
    pub const MAX_LEN: usize = 64;

    /// 受控构造。
    pub fn new(text: &str) -> DomainResult<Self> {
        Ok(Self(validate_dotted_key(
            "LanguageId",
            "language_id",
            text,
            Self::MAX_SEGMENTS,
            Self::MAX_LEN,
        )?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LanguageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for LanguageId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for LanguageId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 元模型标识（如 `uml.xmi`、`bpmn.model`、`c4.structurizr`）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MetamodelId(String);

impl MetamodelId {
    /// 语法上限：最多 3 段，128 字节（与 `ModelTypeKey` 同纪律）。
    pub const MAX_SEGMENTS: usize = 3;
    /// 键长度上限。
    pub const MAX_LEN: usize = 128;

    /// 受控构造。
    pub fn new(text: &str) -> DomainResult<Self> {
        Ok(Self(validate_dotted_key(
            "MetamodelId",
            "metamodel_id",
            text,
            Self::MAX_SEGMENTS,
            Self::MAX_LEN,
        )?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for MetamodelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for MetamodelId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for MetamodelId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 元模型版本（如 `2.5.1`、`v1`）。是**非空白、可进摘要的稳定串**，不是显示名。
///
/// 版本号常含点与数字段（`2.5.1`），不能套点分小写键语法（段首必须是字母），故此处按
/// 「标识符文本」校验：非空、无首尾空白、无控制字符、≤64 字符。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MetamodelVersion(String);

impl MetamodelVersion {
    /// 版本串长度上限。
    pub const MAX_CHARS: usize = 64;

    /// 受控构造。
    pub fn new(text: &str) -> DomainResult<Self> {
        Ok(Self(validate_display_text(
            "MetamodelVersion",
            "version",
            text,
            Self::MAX_CHARS,
        )?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for MetamodelVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for MetamodelVersion {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for MetamodelVersion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 元模型引用：标识 + 版本钉定（MLT-MODEL-02 §7.2）。
///
/// 与 [`crate::SchemaReference`] 同一纪律：引用必须钉定到确定版本，不得指「最新」——否则
/// 同一份外部文件在不同时间的解析语义会漂移，破坏身份稳定性。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MetamodelReference {
    metamodel_id: MetamodelId,
    version: MetamodelVersion,
}

impl MetamodelReference {
    /// 受控构造。
    pub fn new(metamodel_id: MetamodelId, version: MetamodelVersion) -> Self {
        Self {
            metamodel_id,
            version,
        }
    }

    /// 元模型标识。
    pub fn metamodel_id(&self) -> &MetamodelId {
        &self.metamodel_id
    }

    /// 钉定版本。
    pub fn version(&self) -> &MetamodelVersion {
        &self.version
    }

    /// 确定性结构表示（键跟随语义，供摘要与序列化共用同一形状）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "metamodelId": self.metamodel_id.as_str(),
            "version": self.version.as_str(),
        })
    }
}

/// 原生类型引用：`语言 + 元模型 + 类型键`（MLT-MODEL-02 §4）。
///
/// 它定位「某语言元模型下的一个原生类型」，供 Adapter 解析时把外部类型标签映射到已登记元模型。
/// `type_key` 是原生类型标签（如 UML `Class`、BPMN `StartEvent`），按标识符文本校验、可进诊断；
/// 但**不作永久身份**——元素永久身份见 [`crate::NativeElementIdentity`]。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NativeTypeReference {
    language_id: LanguageId,
    metamodel: MetamodelReference,
    type_key: String,
}

impl NativeTypeReference {
    /// 类型键长度上限。
    pub const TYPE_KEY_MAX_CHARS: usize = 128;

    /// 受控构造：类型键非空、无空白/控制字符、≤128 字符。
    pub fn new(
        language_id: LanguageId,
        metamodel: MetamodelReference,
        type_key: &str,
    ) -> DomainResult<Self> {
        let type_key = validate_display_text(
            "NativeTypeReference",
            "type_key",
            type_key,
            Self::TYPE_KEY_MAX_CHARS,
        )?;
        Ok(Self {
            language_id,
            metamodel,
            type_key,
        })
    }

    /// 语言标识。
    pub fn language_id(&self) -> &LanguageId {
        &self.language_id
    }

    /// 元模型引用。
    pub fn metamodel(&self) -> &MetamodelReference {
        &self.metamodel
    }

    /// 原生类型键。
    pub fn type_key(&self) -> &str {
        &self.type_key
    }

    /// 确定性结构表示。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "languageId": self.language_id.as_str(),
            "metamodel": self.metamodel.to_value(),
            "typeKey": self.type_key,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn language_id_and_metamodel_id_follow_the_dotted_key_grammar() {
        assert_eq!(LanguageId::new("uml").unwrap().as_str(), "uml");
        assert_eq!(MetamodelId::new("uml.xmi").unwrap().as_str(), "uml.xmi");
        // 大写、空格、超段一律拒绝——它们是键，不是显示名。
        assert!(LanguageId::new("UML").is_err());
        assert!(LanguageId::new("a.b.c").is_err());
        assert!(MetamodelId::new("uml xmi").is_err());
    }

    #[test]
    fn metamodel_version_allows_digits_and_dots_but_not_whitespace() {
        assert_eq!(MetamodelVersion::new("2.5.1").unwrap().as_str(), "2.5.1");
        assert!(MetamodelVersion::new(" 1.0").is_err());
        assert!(MetamodelVersion::new("").is_err());
    }

    #[test]
    fn native_type_reference_pins_language_metamodel_and_key() {
        let reference = NativeTypeReference::new(
            LanguageId::new("uml").unwrap(),
            MetamodelReference::new(
                MetamodelId::new("uml.xmi").unwrap(),
                MetamodelVersion::new("2.5.1").unwrap(),
            ),
            "Class",
        )
        .unwrap();
        let value = reference.to_value();
        assert_eq!(value["languageId"], serde_json::json!("uml"));
        assert_eq!(value["metamodel"]["version"], serde_json::json!("2.5.1"));
        assert_eq!(value["typeKey"], serde_json::json!("Class"));
        // 空类型键被拒。
        assert!(
            NativeTypeReference::new(
                LanguageId::new("uml").unwrap(),
                MetamodelReference::new(
                    MetamodelId::new("uml.xmi").unwrap(),
                    MetamodelVersion::new("2.5.1").unwrap(),
                ),
                "  ",
            )
            .is_err()
        );
    }
}
