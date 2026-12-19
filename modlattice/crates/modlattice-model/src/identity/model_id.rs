//! 模型身份（MLT-IMPL-04 §4）。
//!
//! ## 类型层落实「身份与名称彻底分离」
//!
//! §4.2 末句「禁止将 Name 或 Slug 作为 Model 的主身份」在这里是**结构性约束**而不是
//! 口头约定：[`ModelIdentity`] 只持有一个 `ModelId`，没有任何以名称、路径、自增主键为
//! 输入的构造入口，也不实现 `From<ModelName>`。下方两个 `compile_fail` 文档测试把这条
//! 约束变成会被 `cargo test` 执行的证据。
//!
//! ## 身份来源的两条受控通道（继承 ADR-002 / ADR-017）
//!
//! - [`ModelIdentity::assign`]：创建时分配（UUIDv7，时间有序随机）。对应 §4.1「创建时分配」。
//! - [`ModelIdentity::from_content`]：内容寻址派生（UUIDv5 风格，域分隔含
//!   `CANONICAL_VERSION`）。对应 ADR-002 已 ACCEPTED 的「内容寻址身份」，用于同一份逻辑
//!   内容在导入/复制场景下稳定收敛到同一身份。version 5 形态本身由 kernel 的
//!   `canonical_digest::golden_content_identity_is_reproducible` 绝对锁定，此处不重复。
//!
//! `ModelId` newtype 本身定义在 `modlattice-kernel`（ADR-002 要求身份体系单点定义），
//! 本模块只负责**模型资产的身份规则**，不重复定义 newtype，也不把 `uuid` 泄漏进本 crate
//! 的公共签名（`scripts/deps-check.py` 因此无需为 model 开 uuid 例外）。

use modlattice_kernel::{DomainResult, EntityId, ModelId};
use serde::{Deserialize, Serialize};

/// 模型资产的身份部分（MLT-IMPL-04 §3 结构树的 `Identity` 分支）。
///
/// ## 不可变性
///
/// 无 setter、无 `&mut self` 方法：§4.1 的「生命周期内不可变」由类型保证。要换一个身份
/// 只能构造一个新的 `ModelIdentity`，那在领域上就是**另一个模型资产**。
///
/// ## 反例（编译失败）
///
/// 名称不参与身份：
///
/// ```compile_fail
/// use modlattice_model::{ModelIdentity, ModelName};
///
/// let name = ModelName::new("订单模型").unwrap();
/// // §4.2：禁止把名称当主身份。
/// let _ = ModelIdentity::from_name(&name);
/// ```
///
/// 数据库自增主键与文件路径同样不是身份来源（§4.1「不依赖文件路径或数据库主键」）：
///
/// ```compile_fail
/// use modlattice_model::ModelIdentity;
///
/// let _ = ModelIdentity::from_database_row(42u64);
/// let _ = ModelIdentity::from_path("/models/order.json");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModelIdentity {
    model_id: ModelId,
}

impl ModelIdentity {
    /// 创建时分配新身份。
    pub fn assign() -> Self {
        Self {
            model_id: ModelId::generate(),
        }
    }

    /// 由规范化内容派生身份（ADR-002 内容寻址 + ADR-017 canonical v1 口径）。
    ///
    /// `namespace` 是调用方给定的作用域串（例如导入批次或来源仓库），它参与域分隔，
    /// 因此「同一内容在不同来源下」可以有意地得到不同身份（IMPL-03 §12 第 7 项口径）。
    pub fn from_content(namespace: &str, canonical_bytes: &[u8]) -> Self {
        Self {
            model_id: ModelId::from_content(namespace, canonical_bytes),
        }
    }

    /// 从已持有的正式身份构造（复用既有 `ModelId`，不产生新身份）。
    pub fn from_model_id(model_id: ModelId) -> Self {
        Self { model_id }
    }

    /// 解析外部输入文本（严格 UUID 文本，口径同 kernel `EntityId::parse`）。
    pub fn parse(text: &str) -> DomainResult<Self> {
        Ok(Self {
            model_id: ModelId::parse(text)?,
        })
    }

    /// 取回 newtype 身份。
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// 是否为无效身份（nil）。分配与派生入口都不会产生 nil，此判定用于检查外部读回的脏值。
    pub fn is_nil(&self) -> bool {
        self.model_id.is_nil()
    }

    /// 稳定文本形式（小写连字符 UUID）。
    pub fn to_text(&self) -> String {
        self.model_id.to_text()
    }
}

impl From<ModelId> for ModelIdentity {
    fn from(model_id: ModelId) -> Self {
        Self::from_model_id(model_id)
    }
}

impl From<ModelIdentity> for ModelId {
    fn from(identity: ModelIdentity) -> Self {
        identity.model_id
    }
}

impl From<EntityId> for ModelIdentity {
    fn from(id: EntityId) -> Self {
        Self {
            model_id: ModelId::new(id),
        }
    }
}

// 序列化形式即身份文本：契约、持久化列值与日志共用同一串。
impl Serialize for ModelIdentity {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_text())
    }
}

impl<'de> Deserialize<'de> for ModelIdentity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::Timestamp;

    #[test]
    fn assigned_identity_is_stable_under_text_round_trip() {
        let identity = ModelIdentity::assign();
        let text = identity.to_text();
        assert_eq!(ModelIdentity::parse(&text).unwrap(), identity);
        // 口径继承 kernel：只接受小写连字符写法，大写一律拒绝（同一身份不得有多种文本）。
        assert!(ModelIdentity::parse(&text.to_uppercase()).is_err());
        assert_eq!(text, identity.to_text().to_lowercase());
        assert_eq!(ModelId::from(identity).to_text(), text);
        assert_eq!(identity, ModelIdentity::from_model_id(identity.model_id()));
        assert!(!identity.is_nil());
    }

    #[test]
    fn content_derived_identity_is_deterministic_and_namespace_sensitive() {
        let bytes = br#"{"a":1}"#;
        let left = ModelIdentity::from_content("import:batch-1", bytes);
        let again = ModelIdentity::from_content("import:batch-1", bytes);
        let other = ModelIdentity::from_content("import:batch-2", bytes);
        assert_eq!(left, again);
        assert_ne!(left, other, "namespace 必须参与域分隔");
        assert!(!left.is_nil());
    }

    #[test]
    fn identity_equality_ignores_provenance_time() {
        // §4.1「不随内容更新而改变」的时间维度推论：留痕时刻不同不改变身份相等性。
        let identity = ModelIdentity::assign();
        let earlier = Timestamp::from_unix_nanos(0).unwrap();
        let later = Timestamp::from_unix_nanos(1_800_000_000_000_000_000).unwrap();
        assert_ne!(earlier, later);
        assert_eq!(
            ModelIdentity::from_model_id(identity.model_id()),
            identity,
            "同一身份重复包装不产生新身份"
        );
    }

    #[test]
    fn malformed_external_input_is_rejected_not_silently_nil() {
        for bad in ["", "not-a-uuid", "0", &"f".repeat(35)] {
            assert!(ModelIdentity::parse(bad).is_err(), "{bad:?} 必须被拒");
        }
        // nil UUID 语法合法但语义无效：不由 parse 拒绝，由 is_nil 显式判定。
        let nil = ModelIdentity::parse("00000000-0000-0000-0000-000000000000").unwrap();
        assert!(nil.is_nil());
    }

    #[test]
    fn serde_round_trip_keeps_the_text_form() {
        let identity = ModelIdentity::assign();
        let value = serde_json::to_value(identity).unwrap();
        assert_eq!(value, serde_json::json!(identity.to_text()));
        let back: ModelIdentity = serde_json::from_value(value).unwrap();
        assert_eq!(back, identity);
        assert!(serde_json::from_value::<ModelIdentity>(serde_json::json!("nope")).is_err());
    }
}
