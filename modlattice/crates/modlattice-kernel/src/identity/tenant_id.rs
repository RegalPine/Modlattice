//! 租户标识（MLT-ARCH-012 §5、MLT-ARCH-013 §5）。
//!
//! 租户身份来自受控的身份/成员关系存储，不来自协议请求体：本模块只保证**形状可信**
//! （非空、字符集受限），不声称持有者已被授权属于该租户——那由 `modlattice-security`
//! 的主体模型与仓储成员关系回答。把它放在内核而不是数据库适配器，是为了让
//! `ExecutionRecord`、`SecurityContext` 等跨层类型都能引用同一身份定义，
//! 而不是让核心身份长期归属于 PG adapter（完整 P0 收口 B03 的落点）。
//!
//! ## 为什么不是 UUID newtype
//!
//! 租户标识常由外部 IdP 或运营侧给定（`acme-corp`、`tenant-001`），不保证是 UUID。
//! 因此这里用受限字符串而不是 [`crate::identity::EntityId`] 派生：字符集限定为
//! `[A-Za-z0-9_-]`，长度 1..=64，显式拒绝空白、引号与控制字符——这些取值会进入
//! SQL 文本、路径片段与日志，放宽字符集等于把注入面交给租户命名方。

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// 允许的最大长度（含）：租户标识要能安全进入路径、日志与 SQL 参数位。
pub const MAX_LEN: usize = 64;

/// 租户标识：受限字符串值对象。
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TenantId {
    text: String,
}

impl TenantId {
    /// 严格构造：非法形状返回 `None`（调用方据此给出可诊断错误，不静默清洗）。
    #[must_use]
    pub fn parse(input: &str) -> Option<Self> {
        let shaped = !input.is_empty()
            && input.len() <= MAX_LEN
            && input
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
        shaped.then(|| Self {
            text: input.to_string(),
        })
    }

    /// 取回文本（列写入、作用域拼接用）。
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for TenantId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl fmt::Debug for TenantId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TenantId({:?})", self.text)
    }
}

impl Serialize for TenantId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text)
    }
}

impl<'de> Deserialize<'de> for TenantId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).ok_or_else(|| {
            serde::de::Error::invalid_value(
                serde::de::Unexpected::Str(&text),
                &"租户标识必须是非空、≤64 的 [A-Za-z0-9_-] 串",
            )
        })
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn accepts_operational_and_slug_style_ids() {
        for text in ["tenant-001", "acme_corp", "T1", "a".repeat(64).as_str()] {
            let id = TenantId::parse(text).unwrap_or_else(|| panic!("{text} 应合法"));
            assert_eq!(id.as_str(), text);
        }
    }

    #[test]
    fn rejects_empty_overlong_and_unsafe_shapes() {
        assert!(TenantId::parse("").is_none(), "空串不是租户身份");
        assert!(TenantId::parse(&"t".repeat(65)).is_none(), "越界长度必须拒");
        // 引号/空格/控制字符/非 ASCII 都会进入 SQL 文本、路径或日志，一律拒。
        for bad in ["t 1", "t'; DROP", "t\n1", "租户", "t+1", "t/1"] {
            assert!(TenantId::parse(bad).is_none(), "{bad:?} 不应被接受");
        }
    }

    #[test]
    fn serde_round_trip_rejects_smuggled_shapes() {
        let id = TenantId::parse("acme").unwrap();
        let text = serde_json::to_string(&id).unwrap();
        assert_eq!(text, "\"acme\"");
        assert_eq!(serde_json::from_str::<TenantId>(&text).unwrap(), id);
        assert!(
            serde_json::from_str::<TenantId>("\"bad id\"").is_err(),
            "反序列化是外部输入入口，非法形状不得静默通过"
        );
    }
}
