//! 模型管理属性（MLT-IMPL-04 §5）。
//!
//! ## Metadata 与 Content 的分工（§16 第 2 条）
//!
//! §5 首句「Model Metadata 描述模型的管理属性，**不替代模型内容**」在本类型里是结构性事实：
//! 本类型不持有任何 `serde_json::Value`，也不提供能塞进载荷的入口；§5 末四条约束中
//! 「不应复制整个模型内容」「不应保存大量派生信息」因此无法被绕过——派生信息（内容摘要、
//! 元素计数）只存在于 [`crate::ModelContent`] 与 [`crate::ModelDocument`] 的计算方法里。
//!
//! ## 名称为什么是 newtype
//!
//! §4.2 表把 ModelId 与 Name 的稳定性/唯一性列为两行，并要求「禁止将 Name 或 Slug 作为
//! 主身份」。若 `name` 字段是裸 `String`，任何调用点都能拼出一个名字去查资产，形式上就
//! 允许了「名称当身份」的用法。[`ModelName`] 与 [`Slug`] 只回答「怎么显示/怎么读」，
//! 不提供任何身份构造入口（反例见 [`crate::ModelIdentity`] 的 `compile_fail` 文档测试）。

use modlattice_kernel::{ActorId, DomainResult, ModelId, SchemaId, Timestamp};
use serde::{Deserialize, Serialize};

use crate::entity::audit_stamp::AuditStamp;
use crate::error::ModelFailure;
use crate::lifecycle::ModelStatus;
use crate::model_type::ModelTypeKey;
use crate::naming::{LONG_TEXT_MAX_CHARS, validate_display_text, validate_multiline_text};

/// 模型名称（人类可读、可变、不保证唯一）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModelName(String);

impl ModelName {
    /// 长度上限：与元素名共用 §5 的可读文本纪律。
    pub const MAX_CHARS: usize = 200;

    /// 受控构造：非空、无首尾空白、无控制字符、长度合规。
    pub fn new(text: &str) -> DomainResult<Self> {
        Ok(Self(validate_display_text(
            "ModelName",
            "name",
            text,
            Self::MAX_CHARS,
        )?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ModelName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for ModelName {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ModelName {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 可读引用串（§4.2 `Slug` 行：可变、按作用域约束、不参与身份）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Slug(String);

impl Slug {
    /// 长度上限。
    pub const MAX_CHARS: usize = 128;

    /// 受控构造：ASCII 小写，首字符为字母或数字，其后允许 `-`，无空格与大写。
    ///
    /// 作用域内唯一性由 MLT-IMPL-06 的仓储约束保证（唯一索引），本类型只保证语法可用——
    /// 领域层看不到「同一工程里还有哪些 slug」，无法自证唯一。
    pub fn new(text: &str) -> DomainResult<Self> {
        let invalid = || {
            ModelFailure::InvalidIdentity.error_at(
                "Slug",
                "slug 只允许 ASCII 小写字母、数字与连字符，且以字母或数字开头结尾",
                "$.slug",
            )
        };
        if text.is_empty() || text.len() > Self::MAX_CHARS {
            return Err(invalid());
        }
        let bytes = text.as_bytes();
        // 仅允许小写字母与数字：`is_ascii_alphanumeric` 会放过 `UPPER`，与文档口径不符。
        let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
        if !plain(bytes[0]) || !plain(bytes[bytes.len() - 1]) {
            return Err(invalid());
        }
        if !bytes.iter().all(|byte| plain(*byte) || *byte == b'-') {
            return Err(invalid());
        }
        if text.contains("--") {
            return Err(invalid());
        }
        Ok(Self(text.to_string()))
    }

    /// 派生建议值（**不保证唯一**，冲突时由调用方改写）。
    ///
    /// 名称里的 ASCII 字母数字被保留并转小写，其它字符折叠为单个 `-`；若结果过短
    /// （纯中文名称会折叠为空），退化为 `model-<ModelId 前 8 位>`——回退值含身份前缀，
    /// 因此仍然不与「用名称当身份」混淆，它只是一个可读标签。
    pub fn derive(model_id: ModelId, name: &ModelName) -> Self {
        let mut text = String::with_capacity(name.as_str().len());
        let mut pending_dash = false;
        for ch in name.as_str().chars() {
            if ch.is_ascii_alphanumeric() {
                if pending_dash && !text.is_empty() {
                    text.push('-');
                }
                pending_dash = false;
                text.push(ch.to_ascii_lowercase());
            } else {
                pending_dash = true;
            }
        }
        if text.chars().filter(|ch| ch.is_ascii_alphanumeric()).count() < 2 {
            let head = &model_id.to_text()[..8];
            return Self(format!("model-{head}"));
        }
        text.truncate(Self::MAX_CHARS.min(text.len()));
        while text.ends_with('-') {
            text.pop();
        }
        Self(text)
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Slug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for Slug {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Slug {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 模型管理属性（§5 十字段 + §4.2 的 `Slug`，共十一项）。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelMetadata {
    id: ModelId,
    name: ModelName,
    slug: Slug,
    description: Option<String>,
    model_type: ModelTypeKey,
    status: ModelStatus,
    schema_id: SchemaId,
    created_at: Timestamp,
    updated_at: Timestamp,
    created_by: ActorId,
    updated_by: ActorId,
}

/// 说明文本规则：可多行（见 `naming::validate_multiline_text`），上限与发布说明共用一个常量。
fn validate_description(text: &str) -> DomainResult<()> {
    validate_multiline_text("ModelMetadata", "description", text, LONG_TEXT_MAX_CHARS).map(drop)
}

impl ModelMetadata {
    /// 新建资产的元数据：状态固定从 DRAFT 起（§12 生命周期起点），created/updated 同源。
    pub fn record(
        id: ModelId,
        name: ModelName,
        model_type: ModelTypeKey,
        schema_id: SchemaId,
        slug: Option<Slug>,
        description: Option<&str>,
        created: AuditStamp,
    ) -> DomainResult<Self> {
        let slug = slug.unwrap_or_else(|| Slug::derive(id, &name));
        Self::builder(id, name, model_type, schema_id)
            .slug(slug)
            .description(description)
            .created(created)
            .build()
    }

    /// 构造器（读取仓储既有状态时可显式给定 status 与两次审计戳）。
    pub fn builder(
        id: ModelId,
        name: ModelName,
        model_type: ModelTypeKey,
        schema_id: SchemaId,
    ) -> ModelMetadataBuilder {
        ModelMetadataBuilder {
            id,
            name,
            model_type,
            schema_id,
            slug: None,
            description: None,
            status: None,
            created: None,
            updated: None,
        }
    }

    /// 就地改名：身份不变，仅更新时间与主体（§4.1「不随名称修改而改变」的对应操作）。
    pub(crate) fn rename(&mut self, name: ModelName, stamp: AuditStamp) -> DomainResult<()> {
        self.advance(stamp, "$.name")?;
        self.name = name;
        Ok(())
    }

    /// 就地更新说明与 slug（同为管理属性，不产生修订）。
    pub(crate) fn edit_description(
        &mut self,
        description: Option<String>,
        slug: Option<Slug>,
        stamp: AuditStamp,
    ) -> DomainResult<()> {
        if let Some(text) = description.as_deref() {
            validate_description(text)?;
        }
        self.advance(stamp, "$.description")?;
        self.description = description;
        if let Some(new_slug) = slug {
            self.slug = new_slug;
        }
        Ok(())
    }

    /// 生命周期迁移落库点：**只能由领域操作调用**（§12 末段）。
    ///
    /// 本方法不校验转换合法性——那是 [`ModelStatus::transition_to`] 的职责，由
    /// [`crate::Model::transition_to`] 唯一串起；这里只负责盖上审计戳。
    pub(crate) fn move_status(
        &mut self,
        target: ModelStatus,
        stamp: AuditStamp,
    ) -> DomainResult<()> {
        self.advance(stamp, "$.status")?;
        self.status = target;
        Ok(())
    }

    /// 换绑 Schema（§13.2：已发布 Revision 不受影响，只有新内容才带新引用）。
    pub(crate) fn rebind_schema(
        &mut self,
        schema_id: SchemaId,
        stamp: AuditStamp,
    ) -> DomainResult<()> {
        self.advance(stamp, "$.schema_id")?;
        self.schema_id = schema_id;
        Ok(())
    }

    /// 审计时间线推进：拒绝倒退，并写入 updated_at/updated_by。
    ///
    /// 关联集合变更（`Model::replace_associations`）也走同一条纪律，因此对内公开。
    pub(crate) fn advance(&mut self, stamp: AuditStamp, path: &str) -> DomainResult<()> {
        if stamp.at() < self.updated_at {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelMetadata",
                format!(
                    "审计时刻 {} 早于 updated_at {}，时间线不得倒退",
                    stamp.at().to_canonical_text(),
                    self.updated_at.to_canonical_text()
                ),
                path,
            ));
        }
        self.updated_at = stamp.at();
        self.updated_by = stamp.actor();
        Ok(())
    }

    /// 稳定身份（§5 第一行；与 name/slug 无派生关系）。
    pub fn id(&self) -> ModelId {
        self.id
    }

    /// 名称。
    pub fn name(&self) -> &ModelName {
        &self.name
    }

    /// 可读引用串。
    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    /// 说明。
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// 模型类型键（层级由注册表给出，见 `crate::ModelTypeRegistry`）。
    pub fn model_type(&self) -> &ModelTypeKey {
        &self.model_type
    }

    /// 生命周期状态（只读：改写只能通过领域操作）。
    pub fn status(&self) -> ModelStatus {
        self.status
    }

    /// 关联 Schema 身份（版本钉在 Revision 的 SchemaReference 上，§13.2）。
    pub fn schema_id(&self) -> SchemaId {
        self.schema_id
    }

    /// 创建时间。
    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }

    /// 最近更新具体时间。
    pub fn updated_at(&self) -> Timestamp {
        self.updated_at
    }

    /// 创建主体。
    pub fn created_by(&self) -> ActorId {
        self.created_by
    }

    /// 最后修改主体。
    pub fn updated_by(&self) -> ActorId {
        self.updated_by
    }
}

/// [`ModelMetadata`] 的构造器。
#[derive(Debug, Clone)]
pub struct ModelMetadataBuilder {
    id: ModelId,
    name: ModelName,
    model_type: ModelTypeKey,
    schema_id: SchemaId,
    slug: Option<Slug>,
    description: Option<String>,
    status: Option<ModelStatus>,
    created: Option<AuditStamp>,
    updated: Option<AuditStamp>,
}

impl ModelMetadataBuilder {
    /// 显式 slug（缺省则按名称派生）。
    pub fn slug(mut self, slug: Slug) -> Self {
        self.slug = Some(slug);
        self
    }

    /// 说明文本（空白视为未提供）。
    pub fn description(mut self, text: Option<&str>) -> Self {
        self.description = text
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_string);
        self
    }

    /// 生命周期状态（缺省 DRAFT）。恢复历史资产时显式给定。
    pub fn status(mut self, status: ModelStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// 创建审计。
    pub fn created(mut self, stamp: AuditStamp) -> Self {
        self.created = Some(stamp);
        self
    }

    /// 最近更新审计（缺省与创建相同；给定则不得早于创建）。
    pub fn updated(mut self, stamp: AuditStamp) -> Self {
        self.updated = Some(stamp);
        self
    }

    /// 收口构造并校验。
    pub fn build(self) -> DomainResult<ModelMetadata> {
        if self.id.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelMetadata",
                "模型身份不得为 nil",
                "$.id",
            ));
        }
        if self.schema_id.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelMetadata",
                "Schema 身份不得为 nil",
                "$.schema_id",
            ));
        }
        let created = self.created.ok_or_else(|| {
            ModelFailure::InvariantViolation.error_at(
                "ModelMetadata",
                "缺少创建审计（created_by/created_at）",
                "$.created_at",
            )
        })?;
        let updated = self.updated.unwrap_or(created);
        if updated.at() < created.at() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelMetadata",
                "updated_at 不得早于 created_at",
                "$.updated_at",
            ));
        }
        if let Some(text) = self.description.as_deref() {
            validate_description(text)?;
        }
        let slug = match self.slug {
            Some(slug) => slug,
            None => Slug::derive(self.id, &self.name),
        };
        Ok(ModelMetadata {
            id: self.id,
            name: self.name,
            slug,
            description: self.description,
            model_type: self.model_type,
            status: self.status.unwrap_or(ModelStatus::Draft),
            schema_id: self.schema_id,
            created_at: created.at(),
            updated_at: updated.at(),
            created_by: created.actor(),
            updated_by: updated.actor(),
        })
    }
}

// 持久化/传输形态：扁平十一字段，未知字段拒绝（运行态字段无法从序列化通道混入）。
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
struct MetadataWire {
    id: ModelId,
    name: ModelName,
    slug: Slug,
    description: Option<String>,
    model_type: ModelTypeKey,
    status: ModelStatus,
    schema_id: SchemaId,
    created_at: Timestamp,
    updated_at: Timestamp,
    created_by: ActorId,
    updated_by: ActorId,
}

impl Serialize for ModelMetadata {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        MetadataWire {
            id: self.id,
            name: self.name.clone(),
            slug: self.slug.clone(),
            description: self.description.clone(),
            model_type: self.model_type.clone(),
            status: self.status,
            schema_id: self.schema_id,
            created_at: self.created_at,
            updated_at: self.updated_at,
            created_by: self.created_by,
            updated_by: self.updated_by,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ModelMetadata {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = MetadataWire::deserialize(deserializer)?;
        Self::builder(wire.id, wire.name, wire.model_type, wire.schema_id)
            .slug(wire.slug)
            .description(wire.description.as_deref())
            .status(wire.status)
            .created(AuditStamp::new(wire.created_by, wire.created_at))
            .updated(AuditStamp::new(wire.updated_by, wire.updated_at))
            .build()
            .map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn model_id() -> ModelId {
        ModelId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    fn schema_id() -> SchemaId {
        SchemaId::parse("00000002-0000-4000-8000-000000000000").unwrap()
    }

    fn actor() -> ActorId {
        ActorId::parse("00000003-0000-4000-8000-000000000000").unwrap()
    }

    fn stamp_at(hour: &str) -> AuditStamp {
        AuditStamp::new(
            actor(),
            Timestamp::parse_canonical(&format!("2026-12-19T{hour}:00:00.000000Z")).unwrap(),
        )
    }

    fn metadata() -> ModelMetadata {
        ModelMetadata::record(
            model_id(),
            ModelName::new("订单模型").unwrap(),
            ModelTypeKey::new("domain.entity").unwrap(),
            schema_id(),
            None,
            Some("承载订单结构"),
            stamp_at("08"),
        )
        .unwrap()
    }

    #[test]
    fn ten_metadata_fields_are_all_readable() {
        let meta = metadata();
        assert_eq!(meta.id(), model_id());
        assert_eq!(meta.name().as_str(), "订单模型");
        // 中文名称折叠后不可用 → 回退为含身份前缀的可读标签。
        assert_eq!(meta.slug().as_str(), "model-00000001");
        assert_eq!(meta.description(), Some("承载订单结构"));
        assert_eq!(meta.model_type().as_str(), "domain.entity");
        assert_eq!(meta.status(), ModelStatus::Draft);
        assert_eq!(meta.schema_id(), schema_id());
        assert_eq!(meta.created_at(), meta.updated_at());
        assert_eq!(meta.created_by(), actor());
        assert_eq!(meta.updated_by(), actor());
    }

    #[test]
    fn name_and_slug_never_enter_identity_derivation() {
        // 同一名与不同名都不改变身份字段本身；改 id 才改变资产。
        let mut meta = metadata();
        let id_before = meta.id();
        meta.rename(ModelName::new("新名字").unwrap(), stamp_at("09"))
            .unwrap();
        assert_eq!(meta.id(), id_before);
        assert_eq!(meta.name().as_str(), "新名字");
        assert_eq!(meta.slug().as_str(), "model-00000001", "改名不自动改 slug");
        assert_eq!(meta.updated_at(), stamp_at("09").at());
        assert_eq!(meta.created_at(), stamp_at("08").at());
    }

    #[test]
    fn invalid_text_and_timeline_are_refused_at_construction() {
        for bad in ["", " 前置空格", "尾随空格 ", &"汉".repeat(201)] {
            let error = ModelName::new(bad).unwrap_err();
            assert_eq!(
                (error.category, error.code),
                (ErrorCategory::Validation, code::INVALID_ARGUMENT)
            );
            assert_eq!(error.path.as_deref(), Some("$.name"));
        }
        for bad in [
            "",
            "-lead",
            "trail-",
            "UPPER",
            "with space",
            "a--b",
            &"x".repeat(129),
        ] {
            let error = Slug::new(bad).unwrap_err();
            assert_eq!(error.code, code::INVALID_ARGUMENT);
            assert_eq!(error.path.as_deref(), Some("$.slug"));
        }
        // updated_at 早于 created_at：拒绝。
        let error = ModelMetadata::builder(
            model_id(),
            ModelName::new("n").unwrap(),
            ModelTypeKey::new("domain.entity").unwrap(),
            schema_id(),
        )
        .created(stamp_at("10"))
        .updated(stamp_at("09"))
        .build()
        .unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);

        // 缺创建审计：拒绝。
        assert!(
            ModelMetadata::builder(
                model_id(),
                ModelName::new("n").unwrap(),
                ModelTypeKey::new("domain.entity").unwrap(),
                schema_id(),
            )
            .build()
            .is_err()
        );
    }

    #[test]
    fn slug_derivation_prefers_ascii_and_falls_back_to_id_prefix() {
        let ascii = ModelName::new("Order Model 2026").unwrap();
        assert_eq!(
            Slug::derive(model_id(), &ascii).as_str(),
            "order-model-2026"
        );
        // 非 ASCII 名称折叠为空 → 回退；回退值只作标签，不含名称语义。
        assert_eq!(
            Slug::derive(model_id(), &ModelName::new("订单").unwrap()).as_str(),
            "model-00000001"
        );
        // 过冲长度被截断且不留尾随连字符。
        let long = ModelName::new(&"a".repeat(ModelName::MAX_CHARS)).unwrap();
        let slug = Slug::derive(model_id(), &long);
        assert_eq!(slug.as_str().chars().count(), Slug::MAX_CHARS);
        assert!(!slug.as_str().ends_with('-'));
        assert!(Slug::new(slug.as_str()).is_ok());
    }

    #[test]
    fn serde_round_trip_revalidates_and_rejects_unknown_fields() {
        let meta = metadata();
        let value = serde_json::to_value(&meta).unwrap();
        assert_eq!(
            value.as_object().unwrap().len(),
            11,
            "§5 十字段 + slug，不多不少"
        );
        let back: ModelMetadata = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(back, meta);
        let mut tampered = value.as_object().unwrap().clone();
        tampered.insert("db_row_id".into(), serde_json::json!(7));
        assert!(
            serde_json::from_value::<ModelMetadata>(serde_json::Value::Object(tampered)).is_err()
        );
    }
}
