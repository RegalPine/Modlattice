//! 通用实体身份基础（MLT-IMPL-03 §4.1/§4.2、ADR-002）。
//!
//! 编码方案由 POC-01 实测确定（IMPL-03 §4.2 尾句「具体 ID 编码方案由技术 PoC 确定」）：
//! 内部为 RFC 4122 UUID，随机身份取 **v7**（时间有序，利于范围查询与日志排序），
//! 内容派生身份取 **v5 风格**（SHA-256 前 16 字节 + version/variant 位修正）。
//!
//! 身份六条不变量（IMPL-03 §4.1）在本类型上的落实方式：
//!
//! | 不变量 | 落实 |
//! |---|---|
//! | 创建后保持稳定 | 无 `&mut self` API，`Copy` 值语义 |
//! | 不依赖显示名称 | 无任何 `from_name`/`from_path` 入口 |
//! | 不依赖数据库自增主键 | 只有 `now_v7`/`from_content`/`parse`/`from_uuid` 四个入口 |
//! | 不因内容变化而改变 | 内容摘要走 `ContentDigest`，与本类型无转换关系 |
//! | 可跨 Revision/Version/Workspace 引用 | 序列化格式固定为小写连字符文本 |
//! | 可用于追踪与权限判断 | newtype 保留主体/对象类型信息（见 `newtypes`） |

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::error::{KernelErrorKind, KernelViolation};
use crate::value::canonical::CANONICAL_VERSION;

/// 身份文本长度（36 = 32 位十六进制 + 4 个连字符）。
const HYPHENATED_LEN: usize = 36;

/// 通用实体身份：所有 newtype 身份的底层载体。
///
/// 上层不得直接使用 `EntityId` 表达具体领域对象（IMPL-03 §4.2「不允许将不同类型 ID
/// 随意混用」），应使用 [`crate::ModelId`]、[`crate::SchemaId`] 等专属 newtype。
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(Uuid);

impl EntityId {
    /// 生成新的随机身份（UUIDv7：时间有序 + 随机尾部）。
    pub fn now_v7() -> Self {
        Self(Uuid::now_v7())
    }

    /// 由内容派生确定性身份（ADR-017 §Decision 6）。
    ///
    /// 输入域分隔固定为 `namespace ‖ "v" ‖ CANONICAL_VERSION ‖ canonical_bytes`：
    /// 把口径版本号写进派生输入，使摘要口径演进（v2）不会静默撞既有身份空间。
    /// `canonical_bytes` 必须是 [`crate::value::canonical::serialize`] 的输出，否则同一逻辑
    /// 内容会得到不同身份。
    pub fn from_content(namespace: &str, canonical_bytes: &[u8]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(namespace.as_bytes());
        hasher.update(b"v");
        hasher.update(CANONICAL_VERSION.to_string().as_bytes());
        hasher.update(canonical_bytes);
        let digest = hasher.finalize();
        let mut bytes = [0u8; 16];
        bytes.copy_from_slice(&digest[..16]);
        bytes[6] = (bytes[6] & 0x0f) | 0x50; // UUID version 5
        bytes[8] = (bytes[8] & 0x3f) | 0x80; // RFC 4122 variant
        Self(Uuid::from_bytes(bytes))
    }

    /// 严格解析外部输入：仅接受小写连字符 UUID 文本。
    ///
    /// 刻意不接受大写字母、花括号、`urn:` 前缀与无连字符形式（POC-01 曾实测
    /// `Uuid::parse_str` 对这些输入全部放行），否则「同一身份的多种文本写法」会让
    /// 去重、幂等与缓存键失效。违规输入返回 `InvalidIdentity`。
    pub fn parse(input: &str) -> crate::DomainResult<Self> {
        let well_formed = input.len() == HYPHENATED_LEN
            && input.bytes().enumerate().all(|(index, byte)| match index {
                8 | 13 | 18 | 23 => byte == b'-',
                _ => byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte),
            });
        if !well_formed {
            return Err(invalid_identity(input));
        }
        // 长度与字符集已校验，此处仅做结构转换；失败按无效身份处理，不外泄解析细节。
        Uuid::parse_str(input)
            .map(Self)
            .map_err(|_| invalid_identity(input))
    }

    /// 受控重建入口：由已持久化的二进制/UUID 值还原身份。
    ///
    /// 供适配层（仓库读路径）与反序列化使用；不接受自增主键或外部字符串。
    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    /// 取回底层 UUID 值（持久化与跨语言边界使用）。
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    /// 稳定文本表示：小写连字符形式，与序列化格式逐字一致。
    pub fn to_text(&self) -> String {
        self.0.hyphenated().to_string()
    }

    /// 是否为 nil 身份。
    ///
    /// nil **不得**作为真实领域身份持久化；本方法只用于识别「零值初始化」缺陷
    /// （例如适配层读到了未写入的默认行）。
    pub fn is_nil(&self) -> bool {
        self.0.is_nil()
    }
}

/// 无效身份的统一构造：内部类别 `InvalidIdentity` → 对外 `Validation / INVALID_ARGUMENT`。
fn invalid_identity(input: &str) -> crate::DomainError {
    KernelViolation::new(
        KernelErrorKind::InvalidIdentity,
        "EntityId",
        format!(
            "期望小写连字符 UUID 文本，实际长度 {} 且格式不符",
            input.len()
        ),
    )
    .to_domain_error()
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `hyphenated()` 输出固定小写，构成本类型唯一的文本口径。
        write!(f, "{}", self.0.hyphenated())
    }
}

impl fmt::Debug for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "EntityId({self})")
    }
}

impl TryFrom<&str> for EntityId {
    type Error = crate::DomainError;

    /// 外部输入入口：与 [`EntityId::parse`] 同一条严格校验，供 `?` 直接串联。
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl TryFrom<String> for EntityId {
    type Error = crate::DomainError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<EntityId> for Uuid {
    fn from(value: EntityId) -> Self {
        value.0
    }
}

impl Serialize for EntityId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_text())
    }
}

impl<'de> Deserialize<'de> for EntityId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::ErrorCategory;

    #[test]
    fn parse_accepts_canonical_text_and_rejects_variants() {
        let text = "0f8fad5b-d9cb-469f-a165-70867728950e";
        let id = EntityId::parse(text).unwrap();
        assert_eq!(id.to_text(), text);
        assert_eq!(Uuid::parse_str(text).unwrap(), id.as_uuid());

        for bad in [
            text.to_uppercase().as_str(),
            "0f8fad5bd9cb469fa16570867728950e",
            "{0f8fad5b-d9cb-469f-a165-70867728950e}",
            "urn:uuid:0f8fad5b-d9cb-469f-a165-70867728950e",
            "0f8fad5b-d9cb-469f-a165-70867728950",
            "",
            "model-name",
        ] {
            let error = EntityId::parse(bad).expect_err("{bad} 不应被接受");
            assert_eq!(error.category, ErrorCategory::Validation);
            assert_eq!(error.code, crate::code::INVALID_ARGUMENT);
        }
    }

    #[test]
    fn content_identity_is_deterministic_and_namespace_scoped() {
        let a = EntityId::from_content("modlattice:model", b"{\"a\":1}");
        let b = EntityId::from_content("modlattice:model", b"{\"a\":1}");
        let c = EntityId::from_content("modlattice:schema", b"{\"a\":1}");
        assert_eq!(a, b, "同一内容必须得到同一身份");
        assert_ne!(a, c, "域分隔 namespace 必须参与派生");
        assert!(!a.is_nil());
        assert_eq!(
            a.as_uuid().get_version_num(),
            5,
            "内容派生身份应置 UUID version 5 位（ADR-017 §Decision 6）"
        );
        assert_eq!(
            a.as_uuid().as_bytes()[8] & 0xc0,
            0x80,
            "RFC 4122 variant 位必须已修正"
        );
    }

    #[test]
    fn generated_id_is_v7_and_orderable() {
        let first = EntityId::now_v7();
        let second = EntityId::now_v7();
        assert_ne!(first, second);
        assert_eq!(first.as_uuid().get_version_num(), 7, "随机身份应为 UUIDv7");
        assert!(!first.is_nil());
    }

    #[test]
    fn serde_uses_stable_lowercase_text() {
        let id = EntityId::now_v7();
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{id}\""));
        assert_eq!(json, json.to_lowercase());
        let round: EntityId = serde_json::from_str(&json).unwrap();
        assert_eq!(round, id);
    }
}
