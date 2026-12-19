//! Schema 引用（MLT-IMPL-04 §7.3 / §13.2，解析纪律见 MLT-IMPL-05 §6.2）。
//!
//! ## 版本必填，没有「最新」这一档
//!
//! `MLT-IMPL-05` §6.2 禁止「自动选最新」与「版本缺失静默回退」。因此本类型**只有带版本
//! 的构造入口**：不存在 `SchemaReference::latest()`，也不存在 `Option<version>` 字段。
//! 一旦引用可以缺版本，已发布 Revision 的语义就会随 Schema 演进漂移（§13.2
//! 「Schema 更新不应静默改变已有 Revision 的语义」）。
//!
//! 版本标签的**语法**不在阶段 1 冻结（是否与 SemVer 绑定属版本治理规范，IMPL-04 §9 末段
//! 对 VersionLabel 的同一口径），此处只保证「非空、可持久化、无空白」。

use modlattice_kernel::{DomainResult, SchemaId};
use serde::{Deserialize, Serialize};

use crate::naming::validate_display_text;

/// Schema 版本标签。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SchemaVersion(String);

impl SchemaVersion {
    /// 长度上限：与列值与契约文本共用。
    pub const MAX_CHARS: usize = 64;

    /// 受控构造：非空、无首尾空白、无控制字符。
    pub fn new(text: &str) -> DomainResult<Self> {
        Ok(Self(validate_display_text(
            "SchemaVersion",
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

impl std::fmt::Display for SchemaVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for SchemaVersion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for SchemaVersion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 对某个 Schema 具体版本的正式引用。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaReference {
    schema_id: SchemaId,
    version: SchemaVersion,
}

impl SchemaReference {
    /// 构造引用（版本必填）。
    pub fn new(schema_id: SchemaId, version: SchemaVersion) -> Self {
        Self { schema_id, version }
    }

    /// 由文本版本构造（外部输入路径）。
    pub fn parse(schema_id: SchemaId, version: &str) -> DomainResult<Self> {
        Ok(Self::new(schema_id, SchemaVersion::new(version)?))
    }

    /// Schema 身份。
    pub fn schema_id(&self) -> SchemaId {
        self.schema_id
    }

    /// 钉定的版本标签。
    pub fn version(&self) -> &SchemaVersion {
        &self.version
    }

    /// 结构表示（进摘要与持久化共用同一形状）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "schemaId": self.schema_id.to_text(),
            "version": self.version.as_str(),
        })
    }
}

impl Serialize for SchemaReference {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("SchemaReference", 2)?;
        state.serialize_field("schema_id", &self.schema_id.to_text())?;
        state.serialize_field("version", &self.version)?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for SchemaReference {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            schema_id: String,
            version: SchemaVersion,
        }
        let wire = Wire::deserialize(deserializer)?;
        let schema_id = SchemaId::parse(&wire.schema_id).map_err(serde::de::Error::custom)?;
        Ok(Self::new(schema_id, wire.version))
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn schema() -> SchemaId {
        SchemaId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    #[test]
    fn version_is_mandatory_and_blanks_are_refused() {
        for bad in ["", " 1.0.0", "1.0.0 ", "含\n换行"] {
            let error = SchemaReference::parse(schema(), bad).unwrap_err();
            assert_eq!(error.category, ErrorCategory::Validation);
            assert_eq!(error.code, code::INVALID_ARGUMENT);
        }
        let reference = SchemaReference::parse(schema(), "1.0.0").unwrap();
        assert_eq!(reference.schema_id(), schema());
        assert_eq!(reference.version().as_str(), "1.0.0");
        // 非 SemVer 形式同样可用（阶段 1 不冻结版本语法）。
        assert_eq!(
            SchemaVersion::new("2026.12-draft").unwrap().as_str(),
            "2026.12-draft"
        );
    }

    #[test]
    fn serde_carries_both_identity_and_version() {
        let reference = SchemaReference::parse(schema(), "1.2.0").unwrap();
        let value = serde_json::to_value(&reference).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"schema_id": schema().to_text(), "version": "1.2.0"})
        );
        let back: SchemaReference = serde_json::from_value(value).unwrap();
        assert_eq!(back, reference);
        // 缺版本的形态必须被拒（否则等于允许「自动选最新」的后门）。
        assert!(
            serde_json::from_value::<SchemaReference>(serde_json::json!({
                "schema_id": schema().to_text()
            }))
            .is_err()
        );
    }

    #[test]
    fn value_shape_is_stable_for_digesting() {
        let value = SchemaReference::parse(schema(), "1.0.0")
            .unwrap()
            .to_value();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(|key| key.as_str())
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, vec!["schemaId", "version"]);
    }
}
