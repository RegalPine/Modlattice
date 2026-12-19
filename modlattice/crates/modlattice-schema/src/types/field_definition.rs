//! 字段定义（MLT-IMPL-05 §5.2 六要素）。
//!
//! §5.2 要求字段「必须具有稳定的内部身份，不能只依赖显示名称」。本模块因此把
//! **三个容易混为一谈的东西分开**：
//!
//! | 概念 | 类型 | 可变性 | 作用 |
//! |---|---|---|---|
//! | 结构坐标 | [`FieldKey`] | 与实例属性名绑定，改名即改坐标 | JSON 属性逐字匹配 |
//! | 内部身份 | [`FieldIdentity`] | 由 (SchemaId, 类型键, 结构坐标) 确定性派生 | 差异分析、迁移映射、验证定位 |
//! | 显示名称 | `name` | 随时可改 | 人读 |
//!
//! 身份**不含显示名称**，因此改显示名不产生新字段（`renaming_the_label_keeps_identity`）；
//! 身份**含结构坐标**，因此改属性名会产生不同身份——这是刻意的：属性名是契约的一部分，
//! 静默保留旧身份会让已发布 Revision 的字段映射错位。

use modlattice_kernel::{EntityId, SchemaId};
use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};
use crate::text::{validate_display_text, validate_property_key};
use crate::types::{ConstraintKey, TypeRef};

/// 字段身份派生的命名域（ADR-017 §Decision 6：派生身份必须带域分隔）。
pub const FIELD_NAMESPACE: &str = "modlattice.schema.field.v1";

/// 字段的 JSON 属性键（结构坐标）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FieldKey(String);

impl FieldKey {
    /// 受控构造：单个 ASCII 标识符，长度 ≤ 64。
    pub fn new(text: &str) -> SchemaResult<Self> {
        Ok(Self(validate_property_key("FieldKey", "key", text)?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for FieldKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for FieldKey {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for FieldKey {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 字段的稳定内部身份（§5.2 第一项）。
///
/// 身份体系仍在 kernel（ADR-002 单点定义），此处不新建 newtype，而是用 `EntityId`
/// 配合 [`FIELD_NAMESPACE`] 域分隔派生——这样字段身份可进差异分析与迁移映射，
/// 但不冒充跨资产的身份。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FieldIdentity(EntityId);

impl FieldIdentity {
    /// 由结构坐标确定性派生（同一 Schema、同一类型、同一属性键 ⇒ 同一身份）。
    ///
    /// 输入走 kernel 的 canonical v1 口径（ADR-017），因此不受 Map 遍历顺序影响。
    pub fn derive(schema_id: SchemaId, type_key: &str, key: &FieldKey) -> SchemaResult<Self> {
        let input = serde_json::json!({
            "schemaId": schema_id.to_text(),
            "typeKey": type_key,
            "fieldKey": key.as_str(),
        });
        let canonical = modlattice_kernel::canonical::serialize(&input)?;
        Ok(Self(EntityId::from_content(
            FIELD_NAMESPACE,
            canonical.as_bytes(),
        )))
    }

    /// 严格解析外部输入（迁移映射表、验证定位串走这条通道）。
    pub fn parse(text: &str) -> SchemaResult<Self> {
        let id = EntityId::parse(text).map_err(|_| {
            SchemaFailure::InvalidIdentity.error("FieldIdentity", "字段身份文本不合法")
        })?;
        if id.is_nil() {
            return Err(SchemaFailure::InvalidIdentity
                .error("FieldIdentity", "nil 字段身份不得用于 Schema"));
        }
        Ok(Self(id))
    }

    /// 取回基础身份。
    pub fn as_entity_id(&self) -> EntityId {
        self.0
    }

    /// 稳定文本形式（进 `ValidationIssue.location` 与迁移映射）。
    pub fn to_text(&self) -> String {
        self.0.to_text()
    }
}

impl std::fmt::Display for FieldIdentity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_text())
    }
}

impl Serialize for FieldIdentity {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_text())
    }
}

impl<'de> Deserialize<'de> for FieldIdentity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}

/// 字段定义（§5.2 六要素齐备）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FieldDefinition {
    /// 稳定内部身份（不由显示名称推出）。
    pub identity: FieldIdentity,
    /// JSON 属性键（结构坐标）。
    pub key: FieldKey,
    /// 显示名称（人读，可改）。
    pub name: String,
    /// 类型引用（基础 / 数组 / 具名）。
    pub type_ref: TypeRef,
    /// 是否必填（§7.2「必填字段缺失」的判定依据）。
    pub required: bool,
    /// 说明（可多行）。
    pub description: String,
    /// 附加约束（指向 [`crate::ConstraintDefinition`] 的键）。
    pub constraints: Vec<ConstraintKey>,
}

impl FieldDefinition {
    /// 显示名称长度上限。
    pub const NAME_MAX_CHARS: usize = 200;

    /// 构造字段定义并校验六要素的形态。
    ///
    /// `description` 允许空串（字段级说明不是契约必需项），但 `name` 必须是非空显示文本。
    ///
    /// 八个入参逐一对应 §5.2 的六要素加身份来源，不折叠成 builder：漏传一段会让
    /// [`FieldIdentity`] 静默退化，而身份稳定正是 §5.2 的核心要求。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        schema_id: SchemaId,
        type_key: &str,
        key: &str,
        name: &str,
        type_ref: TypeRef,
        required: bool,
        description: &str,
        constraints: Vec<ConstraintKey>,
    ) -> SchemaResult<Self> {
        let key = FieldKey::new(key)?;
        let identity = FieldIdentity::derive(schema_id, type_key, &key)?;
        Ok(Self {
            identity,
            key,
            name: validate_display_text("FieldDefinition", "name", name, Self::NAME_MAX_CHARS)?,
            type_ref,
            required,
            description: description.to_string(),
            constraints,
        })
    }

    /// 属性键文本。
    pub fn key(&self) -> &str {
        self.key.as_str()
    }

    /// 字段身份。
    pub fn identity(&self) -> FieldIdentity {
        self.identity
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::text::PROPERTY_KEY_MAX_LEN;
    use crate::types::PrimitiveType;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn schema() -> SchemaId {
        SchemaId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    /// 受控构造入口（负例测试需要拿到错误，因此返回 `Result`）。
    fn try_field(key: &str, name: &str) -> SchemaResult<FieldDefinition> {
        FieldDefinition::new(
            schema(),
            "taskflow.task",
            key,
            name,
            TypeRef::base(PrimitiveType::String),
            true,
            "标题",
            Vec::new(),
        )
    }

    fn field(key: &str, name: &str) -> FieldDefinition {
        try_field(key, name).unwrap()
    }

    #[test]
    fn all_six_declared_elements_are_present() {
        let subject = field("title", "标题");
        assert!(!subject.identity().to_text().is_empty());
        assert_eq!(subject.key(), "title");
        assert_eq!(subject.name, "标题");
        assert_eq!(subject.type_ref, TypeRef::base(PrimitiveType::String));
        assert!(subject.required);
        assert_eq!(subject.description, "标题");
        assert!(subject.constraints.is_empty());
    }

    #[test]
    fn renaming_the_label_keeps_identity() {
        // §5.2：身份不能只依赖显示名称。
        let before = field("title", "标题");
        let after = field("title", "任务标题（改名）");
        assert_eq!(before.identity(), after.identity());
        assert_ne!(before.name, after.name);
    }

    #[test]
    fn derivation_is_deterministic_and_scoped() {
        let again = field("title", "标题");
        assert_eq!(field("title", "标题").identity(), again.identity());
        // 换属性键 → 换身份（属性名是契约的一部分）。
        assert_ne!(
            field("title", "标题").identity(),
            field("name", "标题").identity()
        );
        // 换类型键 / 换 Schema → 换身份（同名字段在不同类型下是不同字段）。
        let other_type = FieldDefinition::new(
            schema(),
            "taskflow.project",
            "title",
            "标题",
            TypeRef::base(PrimitiveType::String),
            true,
            "",
            Vec::new(),
        )
        .unwrap();
        assert_ne!(field("title", "标题").identity(), other_type.identity());
        let other_schema = FieldDefinition::new(
            SchemaId::parse("00000002-0000-4000-8000-000000000000").unwrap(),
            "taskflow.task",
            "title",
            "标题",
            TypeRef::base(PrimitiveType::String),
            true,
            "",
            Vec::new(),
        )
        .unwrap();
        assert_ne!(field("title", "标题").identity(), other_schema.identity());
    }

    #[test]
    fn malformed_inputs_are_refused_with_paths() {
        // 属性键：点分、空、非 ASCII 一律拒。
        for bad in ["", "due.date", "1st", "标题"] {
            let error = try_field(bad, "标题").expect_err("{bad:?} 必须被拒");
            assert_eq!(error.category, ErrorCategory::Validation);
            assert_eq!(error.code, code::INVALID_ARGUMENT);
            assert_eq!(error.path.as_deref(), Some("$.key"), "{bad:?}");
        }
        // 显示名：空串拒，路径指向 name。
        let error = FieldDefinition::new(
            schema(),
            "taskflow.task",
            "title",
            "",
            TypeRef::base(PrimitiveType::String),
            true,
            "",
            Vec::new(),
        )
        .expect_err("空显示名必须被拒");
        assert_eq!(error.path.as_deref(), Some("$.name"));
    }

    #[test]
    fn identity_round_trips_as_text_and_rejects_nil() {
        let identity = field("title", "标题").identity();
        let back = FieldIdentity::parse(&identity.to_text()).unwrap();
        assert_eq!(back, identity);
        let error = FieldIdentity::parse("00000000-0000-0000-0000-000000000000").unwrap_err();
        assert_eq!(error.code, code::INVALID_ARGUMENT);
        assert!(FieldIdentity::parse("乱写").is_err());
    }

    #[test]
    fn key_length_cap_is_the_documented_one() {
        assert!(FieldKey::new(&"k".repeat(PROPERTY_KEY_MAX_LEN)).is_ok());
        assert!(FieldKey::new(&"k".repeat(PROPERTY_KEY_MAX_LEN + 1)).is_err());
    }
}
